use std::cell::RefCell;
use std::io::{Read as _, Write as _};
use std::rc::Rc;
use std::time::{Duration, Instant};

use terminal_backend::ansi::CursorShape;
use terminal_backend::crosswords::{Crosswords, CrosswordsSize};
use terminal_backend::event::{EventListener, RioEvent, WindowId};
use terminal_backend::performer::handler::Processor;

use super::zsh_tests::{osc_133_marks, run_zsh, ZshFixture, ZSH_ARGS};

#[derive(Clone, Default)]
struct Finished(Rc<RefCell<Vec<Option<i32>>>>);

impl EventListener for Finished {
    fn send_event(&self, event: RioEvent, _: WindowId) {
        if let RioEvent::CommandFinished { exit_status, .. } = event {
            self.0.borrow_mut().push(exit_status);
        }
    }
}

fn spawn_zsh_pty(fixture: &ZshFixture) -> Option<teletypewriter::Pty> {
    let mut env = fixture.env();
    env.push(("TERM".to_string(), "xterm-256color".to_string()));
    match teletypewriter::create_pty_with_spawn(
        Some("zsh"),
        ZSH_ARGS.iter().map(|arg| arg.to_string()).collect(),
        &Some(fixture.base.to_string_lossy().into_owned()),
        Some(env),
        80,
        24,
        800,
        480,
    ) {
        Ok(pty) => Some(pty),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => panic!("spawning zsh on a pty: {e}"),
    }
}

fn drain_until_finished(
    pty: &mut teletypewriter::Pty,
    term: &mut Crosswords<Finished>,
    finished: &Finished,
) -> Vec<u8> {
    let mut parser = Processor::default();
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut buf = [0u8; 4096];
    let mut transcript = Vec::new();
    while Instant::now() < deadline && finished.0.borrow().len() < 2 {
        match pty.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                transcript.extend_from_slice(&buf[..n]);
                parser.advance(term, &buf[..n]);
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(_) => break,
        }
    }
    transcript
}

#[test]
fn zsh_integration_unmarks_a_prompt_a_hook_edited() {
    let rc = "autoload -Uz add-zsh-hook\n\
              venvish() { [[ $PS1 == '(v) '* ]] || PS1=\"(v) $PS1\" }\n\
              add-zsh-hook precmd venvish\n";
    let Some((stdout, stderr)) = run_zsh("venv", rc, b":\n\n\n:\nexit\n") else {
        return;
    };
    let a_count = osc_133_marks(&stdout)
        .iter()
        .filter(|mark| mark.ends_with(";A"))
        .count();
    assert_eq!(a_count, 1, "stdout: {stdout:?}");
    assert_eq!(
        osc_133_marks(&stderr),
        ["\x1b]133;A", "\x1b]133;B"].repeat(4),
        "stderr: {stderr:?}"
    );
    assert_eq!(stderr.matches("(v) ").count(), 5, "stderr: {stderr:?}");
    assert!(!stderr.contains("(v) (v)"), "stderr: {stderr:?}");
}

#[test]
fn zsh_integration_reports_finished_commands_through_the_parser() {
    let fixture = ZshFixture::new("pty", "");
    let Some(mut pty) = spawn_zsh_pty(&fixture) else {
        return;
    };
    let finished = Finished::default();
    let mut term = Crosswords::new(
        CrosswordsSize::new(80, 24),
        CursorShape::Block,
        finished.clone(),
        WindowId::from(0),
        0,
        100,
    );
    pty.write_all(b"true\rfalse\rexit\r").unwrap();
    let transcript = drain_until_finished(&mut pty, &mut term, &finished);
    drop(pty);
    assert_eq!(
        *finished.0.borrow(),
        [Some(0), Some(1)],
        "transcript: {:?}",
        String::from_utf8_lossy(&transcript)
    );
}
