use super::renderable_test_helpers::{grid_text, new_term, visible_range, Frame};
use terminal_backend::crosswords::grid::Scroll;
use terminal_backend::crosswords::pos::Line;
use terminal_backend::crosswords::{Crosswords, CrosswordsSize};
use terminal_backend::event::{TerminalDamage, VoidListener};
use terminal_backend::performer::handler::Processor;

fn event_would_fire(term: &Crosswords<VoidListener>) -> bool {
    !term.damage_event_in_flight && term.peek_damage_event().is_some()
}

fn assert_quiescent_converged(
    term: &mut Crosswords<VoidListener>,
    frame: &mut Frame,
    context: &str,
) {
    let mut spins = 0;
    while matches!(
        term.peek_damage_event(),
        Some(TerminalDamage::Full | TerminalDamage::Partial | TerminalDamage::Scroll(_))
    ) {
        frame.consume(term, &mut None);
        spins += 1;
        assert!(spins < 8, "{context}: damage never quiesces");
    }
    assert!(!event_would_fire(term), "{context}: event storm");
    assert!(
        !visible_range(term).any(|y| term.grid.header(Line(y)).dirty()),
        "{context}: visible rows dirty with no damage event"
    );
    assert_eq!(frame.painted, grid_text(term), "{context}: painted diverges from grid");
}

#[test]
fn snapshot_tracks_vi_mode_and_sync_update_holds_ui_damage() {
    let (mut term, mut frame, mut parser) = (new_term(), Frame::new(), Processor::default());
    frame.consume(&mut term, &mut Some(TerminalDamage::Full));
    assert!(!frame.content.is_vi_mode);
    term.toggle_vi_mode();
    frame.consume(&mut term, &mut Some(TerminalDamage::Full));
    assert!(frame.content.is_vi_mode);
    term.toggle_vi_mode();
    frame.consume(&mut term, &mut Some(TerminalDamage::Full));
    assert!(!frame.content.is_vi_mode);

    let before = frame.painted.clone();
    parser.advance(&mut term, b"\x1b[?2026h\x1b[1;1Hheld");
    frame.consume(&mut term, &mut Some(TerminalDamage::Full));
    assert_eq!(frame.painted, before);
    assert!(frame.content.pending_update.has_terminal_damage());

    parser.advance(&mut term, b"\x1b[?2026l");
    frame.consume(&mut term, &mut None);
    assert!(!frame.content.pending_update.has_terminal_damage());
    assert_eq!(frame.painted, grid_text(&term));
}

#[test]
fn vim_scroll_session_converges() {
    let (mut term, mut parser, mut frame) = (new_term(), Processor::default(), Frame::new());
    frame.consume(&mut term, &mut Some(TerminalDamage::Full));
    let fill: Vec<u8> = (1..=11)
        .flat_map(|y| format!("\x1b[{y};1Hline {y} conteudo previs\u{00f5}es\x1b[K").into_bytes())
        .collect();
    let steps: [&[u8]; 14] = [
        b"\x1b[?1049h",
        b"\x1b[1;11r",
        &fill,
        "\x1b[12;1Hstatus \u{00e0} espera\x1b[K".as_bytes(),
        b"\x1b[11;1H\n",
        "\x1b[11;1Hnova linha final\x1b[K".as_bytes(),
        b"\x1b[2S",
        "\x1b[10;1Hpenultima\x1b[K\x1b[11;1Hultima\x1b[K".as_bytes(),
        b"\x1b[T",
        "\x1b[1;1Hprimeira de novo\x1b[K".as_bytes(),
        b"\x1b[5;1H\x1b[2L",
        b"\x1b[7;1H\x1b[M",
        "\x1b[5;1Hinserida A\x1b[K\x1b[6;1Hinserida B\x1b[K".as_bytes(),
        b"\x1b[r\x1b[?1049l",
    ];
    for (i, chunk) in steps.iter().enumerate() {
        parser.advance(&mut term, chunk);
        assert_quiescent_converged(&mut term, &mut frame, &format!("vim step {i}"));
    }
}

fn fuzz_chunks() -> [&'static [u8]; 19] {
    [
        b"\x1b[1;11r",
        b"\x1b[11;1H\n",
        b"\x1b[S",
        b"\x1b[2S",
        b"\x1b[T",
        "\x1b[3;1Hcontent tail que fica \u{00e0} espera\x1b[K".as_bytes(),
        "\x1b[9;1Hcurta\x1b[K".as_bytes(),
        "\x1b[12;1Hstatus\x1b[K".as_bytes(),
        b"\x1b[4;1H\x1b[L",
        b"\x1b[8;1H\x1b[M",
        b"\x1b[2;3H",
        "e\u{301}".as_bytes(),
        "\u{301}".as_bytes(),
        b"\x1b[6;10Hmeio",
        b"\x1b[2J\x1b[H",
        b"\x1b[?1049h",
        b"\x1b[?1049l",
        b"um\r\ndois\r\ntres\r\nquatro\r\ncinco\r\n",
        "\x1b[11;1H\n\x1b[11;1Hrolou\x1b[K".as_bytes(),
    ]
}

fn next_rand(state: &mut u64, n: usize) -> usize {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
    ((*state >> 33) as usize) % n
}

fn fuzz_step(
    state: &mut u64,
    chunks: &[&[u8]],
    term: &mut Crosswords<VoidListener>,
    parser: &mut Processor,
    frame: &mut Frame,
) {
    for _ in 0..(1 + next_rand(state, 3)) {
        parser.advance(term, chunks[next_rand(state, chunks.len())]);
        assert!(term.display_offset() <= term.history_size());
    }
    let mut ui = match next_rand(state, 12) {
        0 => {
            term.scroll_display(Scroll::Delta(next_rand(state, 7) as i32 - 3));
            None
        }
        1 => {
            let (c, r) = if next_rand(state, 2) == 0 { (34, 10) } else { (40, 12) };
            term.resize(CrosswordsSize::new(c, r));
            Some(TerminalDamage::Full)
        }
        2 => Some(TerminalDamage::CursorOnly),
        3 => Some(TerminalDamage::Full),
        _ => None,
    };
    match next_rand(state, 4) {
        0 => {}
        1 if event_would_fire(term) => frame.consume(term, &mut ui),
        1 => {}
        _ => frame.consume(term, &mut ui),
    }
    if let Some(pending_ui) = ui {
        frame.consume(term, &mut Some(pending_ui));
    }
    assert!(term.display_offset() <= term.history_size());
}

#[test]
fn racing_consumption_converges() {
    let chunks = fuzz_chunks();
    for seed in 0..200u64 {
        let mut state = 0x9E37_79B9_7F4A_7C15u64.wrapping_add(seed);
        let (mut term, mut parser, mut frame) = (new_term(), Processor::default(), Frame::new());
        frame.consume(&mut term, &mut Some(TerminalDamage::Full));
        for step in 0..400 {
            fuzz_step(&mut state, &chunks, &mut term, &mut parser, &mut frame);
            if step % 16 == 0 {
                assert_quiescent_converged(&mut term, &mut frame, &format!("seed {seed} step {step}"));
            }
        }
        assert_quiescent_converged(&mut term, &mut frame, &format!("seed {seed} end"));
    }
}
