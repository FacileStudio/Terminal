use super::held::{Held, Reason};
use super::render::draw_clipped;
use super::text::{caret, pieces, Lines, Piece, LINE_CHARS_MAX};
use super::ConfirmPaste;

#[test]
fn confirmation_rules_match_protection_and_bracketed_flags() {
    let confirm = ConfirmPaste::new(true, true);
    assert!(!confirm.needs_confirmation("one line", false));
    assert!(!confirm.needs_confirmation("one line", true));
    assert!(confirm.needs_confirmation("ls\nrm -rf ~", false));
    assert!(confirm.needs_confirmation("ls\r", false));
    assert!(!confirm.needs_confirmation("ls\nrm -rf ~", true));
    assert!(confirm.needs_confirmation("a\x1b[201~rm -rf ~\n", true));

    let untrusted = ConfirmPaste::new(true, false);
    assert!(untrusted.needs_confirmation("ls\nrm -rf ~", true));
    assert!(!untrusted.needs_confirmation("one line", true));

    let off = ConfirmPaste::new(false, true);
    assert!(!off.needs_confirmation("ls\nrm -rf ~", false));
    assert!(!off.needs_confirmation("a\x1b[201~", true));
}

#[test]
fn holds_one_paste_until_taken_or_cancelled() {
    let mut confirm = ConfirmPaste::new(true, true);
    assert!(!confirm.is_active());
    confirm.hold("first\n".into(), false);
    confirm.hold("second\n".into(), false);
    assert!(confirm.is_active());
    assert_eq!(confirm.take().as_deref(), Some("second\n"));
    assert!(!confirm.is_active());
    confirm.hold("third\n".into(), false);
    confirm.cancel();
    assert_eq!(confirm.take(), None);
}

#[test]
fn lines_split_on_any_break_without_trailing_empty() {
    let lines = |text| Lines::new(text).collect::<Vec<_>>();
    assert_eq!(lines("a\r\nb\nc\rd"), ["a", "b", "c", "d"]);
    assert_eq!(lines("ls\n"), ["ls"]);
    assert_eq!(lines("a\n\nb"), ["a", "", "b"]);
    assert_eq!(lines("a\r\n\r\n"), ["a", ""]);
    assert_eq!(lines(""), [""]);
}

#[test]
fn held_copies_only_shown_lines_and_formats_metadata() {
    let text: String = (1..=1000).map(|n| format!("line {n}\n")).collect();
    let held = Held::new(text, false);
    assert_eq!(held.line_count, 1000);
    assert_eq!(held.preview, ["line 1", "line 2", "line 3", "line 4"]);
    let long = Held::new("x".repeat(5000), false);
    assert_eq!(long.preview[0].chars().count(), LINE_CHARS_MAX);

    let sample = Held::new("cd ~/rio\ngit pull\ncargo build\n".into(), false);
    assert_eq!(sample.reason, Reason::Lines);
    assert_eq!(sample.title(), "Paste 3 lines?");
    assert_eq!(sample.meta(), "3 lines · 30 bytes");
    assert_eq!(sample.hidden(), None);

    let bracketed = Held::new("a\nb".into(), true);
    assert_eq!(bracketed.reason, Reason::BracketedLines);

    let end = Held::new("echo hi\x1b[201~\nrm -rf ~".into(), true);
    assert_eq!(end.reason, Reason::BracketEnd);
    assert_eq!(end.title(), "Paste holds a bracketed paste end");
    assert_eq!(
        end.meta(),
        "2 lines · 22 bytes · 1 control character sent as spaces"
    );
}

#[test]
fn preview_shows_the_lines_that_matter() {
    let text: String = (1..=14)
        .map(|n| if n == 9 { "printf '\x1b]0;rio\x07'\n".to_owned() } else { format!("line {n}\n") })
        .collect();
    let held = Held::new(text, false);
    assert_eq!(held.shown(), 7..11);
    assert_eq!(held.hidden().as_deref(), Some("lines 1–7 and lines 12–14 hidden"));

    let plain: String = (1..=6).map(|n| format!("l{n}\n")).collect();
    let held = Held::new(plain, false);
    assert_eq!(held.shown(), 0..4);
    assert_eq!(held.hidden().as_deref(), Some("+2 more lines"));

    let late: String = (1..=5)
        .map(|n| if n == 5 { "\x03\n".to_owned() } else { format!("l{n}\n") })
        .collect();
    let held = Held::new(late, false);
    assert_eq!(held.shown(), 1..5);
    assert_eq!(held.hidden().as_deref(), Some("line 1 hidden"));
}

#[test]
fn long_line_is_cut_to_fit() {
    use terminal_backend::sugarloaf::font::FontLibrary;
    use terminal_backend::sugarloaf::text::{DrawOpts, Text};
    let mut ui = Text::new(&FontLibrary::default());
    ui.init_cpu();
    let opts = DrawOpts::default();
    let text = "cargo build --release --features wgpu";
    let whole = ui.measure(text, &opts);
    assert_eq!(draw_clipped(&mut ui, (0.0, 0.0), text, &opts, whole + 1.0), whole);
    let max_w = whole / 2.0;
    let drawn = draw_clipped(&mut ui, (0.0, 0.0), text, &opts, max_w);
    assert!(drawn <= max_w, "{drawn} > {max_w}");
    let char_w = ui.measure("c", &opts);
    assert!(drawn > max_w - char_w * 2.0, "{drawn} cut too short of {max_w}");
    assert_eq!(draw_clipped(&mut ui, (0.0, 0.0), text, &opts, 0.0), 0.0);
}

#[test]
fn control_characters_show_in_caret_notation() {
    assert_eq!(caret('\x1b'), "^[");
    assert_eq!(caret('\x03'), "^C");
    assert_eq!(caret('\x7f'), "^?");
    assert_eq!(caret('\u{9b}'), "<9B>");
    assert_eq!(
        pieces("a\x1b]0\x07\tb"),
        vec![
            ("a".to_owned(), Piece::Text),
            ("^[".to_owned(), Piece::Replaced),
            ("]0".to_owned(), Piece::Text),
            ("^G".to_owned(), Piece::Control),
            (" b".to_owned(), Piece::Text),
        ]
    );
}
