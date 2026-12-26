use std::path::PathBuf;

use super::env_pairs;
use super::scripts::materialize;

pub(super) struct ZshFixture {
    pub(super) base: PathBuf,
    user_zdotdir: PathBuf,
}

impl ZshFixture {
    pub(super) fn new(tag: &str, rc: &str) -> Self {
        let base =
            std::env::temp_dir().join(format!("rio-si-zsh-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        materialize(&base).unwrap();
        let user_zdotdir = base.join("user-config");
        std::fs::create_dir_all(&user_zdotdir).unwrap();
        std::fs::write(user_zdotdir.join(".zshrc"), rc).unwrap();
        Self { base, user_zdotdir }
    }

    pub(super) fn env(&self) -> Vec<(String, String)> {
        env_pairs(
            "zsh",
            &self.base,
            Some(self.user_zdotdir.to_string_lossy().into_owned()),
            None,
        )
    }
}

impl Drop for ZshFixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

pub(super) const ZSH_ARGS: [&str; 3] = ["-i", "-o", "NO_GLOBAL_RCS"];

pub(super) fn run_zsh(tag: &str, rc: &str, input: &[u8]) -> Option<(String, String)> {
    use std::io::Write as _;
    use std::process::Stdio;

    let fixture = ZshFixture::new(tag, rc);
    let mut child = match std::process::Command::new("zsh")
        .args(ZSH_ARGS)
        .args(["-o", "NO_ZLE"])
        .env_remove("PROMPT")
        .env_remove("PS1")
        .env_remove("PS2")
        .env_remove("RPS1")
        .env_remove("RPROMPT")
        .envs(fixture.env())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(e) => panic!("spawning zsh: {e}"),
    };
    let _ = child.stdin.take().unwrap().write_all(input);
    let output = child.wait_with_output().unwrap();
    Some((
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    ))
}

pub(super) fn osc_133_marks(text: &str) -> Vec<&str> {
    text.match_indices("\x1b]133;")
        .map(|(start, _)| {
            let rest = &text[start..];
            let end = rest[1..]
                .find(['\x07', '\x1b'].as_slice())
                .map_or(rest.len(), |end| end + 1);
            &rest[..end]
        })
        .collect()
}

#[test]
fn zsh_integration_marks_prompts_and_commands() {
    let Some((stdout, stderr)) = run_zsh("plain", "", b"true\nfalse\n\nexit\n") else {
        return;
    };
    assert!(
        stdout.contains("\x1b]7;kitty-shell-cwd://"),
        "no OSC 7 in zsh output; stdout: {stdout:?}, stderr: {stderr:?}"
    );
    assert_eq!(
        osc_133_marks(&stdout),
        [
            "\x1b]133;C",
            "\x1b]133;D;0",
            "\x1b]133;C",
            "\x1b]133;D;1",
            "\x1b]133;D",
            "\x1b]133;C",
        ],
        "stdout: {stdout:?}, stderr: {stderr:?}"
    );
    assert_eq!(
        stderr.matches("\x1b]133;A\x07").count(),
        4,
        "stderr: {stderr:?}"
    );
    assert_eq!(stderr.matches("\x1b]133;B\x07").count(), 4);
}

#[test]
fn zsh_integration_marks_a_theme_prompt_once() {
    let rc = "autoload -Uz add-zsh-hook\n\
              theme_precmd() { PS1=$'L1\\nL2 %# ' }\n\
              add-zsh-hook precmd theme_precmd\n";
    let input = b":\n:\n\nprint -r -- \"AT_CMD ${(q)PS1} ${(q)PS2}\"\nexit\n";
    let Some((stdout, stderr)) = run_zsh("theme", rc, input) else {
        return;
    };
    assert!(
        stdout.contains("AT_CMD L1$'\\n'L2\\ %\\#\\  %_\\>\\ \n"),
        "prompts not clean at command time; stdout: {stdout:?}"
    );
    let a_count = osc_133_marks(&stdout)
        .iter()
        .filter(|mark| mark.ends_with(";A"))
        .count();
    assert_eq!(a_count, 1, "stdout: {stdout:?}");
    assert_eq!(
        osc_133_marks(&stderr),
        ["\x1b]133;A", "\x1b]133;P;k=s", "\x1b]133;B"].repeat(4),
        "stderr: {stderr:?}"
    );
}

#[test]
fn zsh_integration_drops_a_lone_percent_and_marks_before_preexec_hooks() {
    let rc = "autoload -Uz add-zsh-hook\n\
              PS1='x%'\n\
              other_preexec() { print -r -- \"PRE:$PS1\" }\n\
              add-zsh-hook preexec other_preexec\n";
    let Some((stdout, stderr)) = run_zsh("percent", rc, b":\nexit\n") else {
        return;
    };
    assert!(
        stderr.contains("\x07x\x1b]133;B\x07"),
        "lone percent kept or mark lost; stderr: {stderr:?}"
    );
    assert!(!stderr.contains("x%"), "stderr: {stderr:?}");
    let c = stdout.find("\x1b]133;C\x07").expect("no C mark");
    let pre = stdout.find("PRE:").expect("no preexec hook output");
    assert!(c < pre, "C after the hook's output; stdout: {stdout:?}");
    assert!(stdout.contains("PRE:x%\n"), "stdout: {stdout:?}");
}
