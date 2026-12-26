use super::label::LabelGenerator;
use super::scan::find_regex_matches;
use super::state::{HintMatch, HintState};
use std::rc::Rc;
use terminal_backend::ansi::CursorShape;
use terminal_backend::config::hints::{Hint, HintAction, HintInternalAction};
use terminal_backend::crosswords::pos::{Column, Line, Pos};
use terminal_backend::crosswords::{Crosswords, CrosswordsSize};
use terminal_backend::event::{VoidListener, WindowId};

fn sample_hint(regex: &str, post_processing: bool) -> Rc<Hint> {
    Rc::new(Hint {
        regex: Some(regex.to_string()),
        hyperlinks: false,
        post_processing,
        persist: false,
        action: HintAction::Action {
            action: HintInternalAction::Copy,
        },
        mouse: Default::default(),
        binding: None,
    })
}

#[test]
fn regex_hints_keep_columns_after_marks() {
    use terminal_backend::performer::handler::Handler;
    let mut term = Crosswords::new(
        CrosswordsSize::new(20, 1),
        CursorShape::Block,
        VoidListener {},
        WindowId::from(0),
        0,
        0,
    );
    for c in "e\u{301}\u{302} \u{4E2D}\u{301} abc".chars() {
        term.input(c);
    }
    let hint = sample_hint("[a-c]+|\u{4E2D}\u{301}", false);
    let regex = onig::Regex::new(hint.regex.as_deref().unwrap()).unwrap();
    let mut matches = Vec::new();
    find_regex_matches(&term, &regex, hint, &mut matches);
    let found: Vec<_> = matches
        .iter()
        .map(|m| (m.text.clone(), m.start.col.0, m.end.col.0))
        .collect();
    assert_eq!(
        found,
        vec![("\u{4E2D}\u{301}".to_string(), 2, 2), ("abc".to_string(), 5, 7)]
    );
}

#[test]
fn test_label_generator() {
    let mut gen = LabelGenerator::new("abc");
    let expected = [
        vec!['a'],
        vec!['b'],
        vec!['c'],
        vec!['a', 'a'],
        vec!['a', 'b'],
        vec!['a', 'c'],
        vec!['b', 'a'],
    ];
    for label in expected {
        assert_eq!(gen.next(), label);
    }
}

#[test]
fn test_hint_state_lifecycle() {
    let mut state = HintState::new("abc".to_string());
    assert!(!state.is_active());

    state.start(sample_hint("test", true));
    assert!(state.is_active());

    state.stop();
    assert!(!state.is_active());
}

#[test]
fn test_visible_labels() {
    let mut state = HintState::new("abc".to_string());
    state.labels = vec![vec!['a'], vec!['b'], vec!['a', 'b'], vec!['a', 'c']];

    assert_eq!(state.visible_labels().len(), 4);

    state.keys = vec!['a'];
    let visible = state.visible_labels();
    assert_eq!(visible.len(), 3);
    assert_eq!(visible[0].1, Vec::<char>::new());
    assert_eq!(visible[1].1, vec!['b']);
    assert_eq!(visible[2].1, vec!['c']);
}

#[test]
fn test_keyboard_input_logic() {
    let mut state = HintState::new("jfkdls".to_string());
    let hint = sample_hint("test", true);
    state.labels = vec![vec!['j'], vec!['f'], vec!['k'], vec!['d'], vec!['l'], vec!['s']];
    state.matches = vec![
        HintMatch {
            text: "match0".to_string(),
            start: Pos::new(Line(0), Column(0)),
            end: Pos::new(Line(0), Column(5)),
            hint: hint.clone(),
        },
        HintMatch {
            text: "match1".to_string(),
            start: Pos::new(Line(0), Column(10)),
            end: Pos::new(Line(0), Column(15)),
            hint: hint.clone(),
        },
    ];
    state.active_hint = Some(hint);

    let test_keys = vec!['j'];
    let matching: Vec<usize> = state
        .labels
        .iter()
        .enumerate()
        .filter(|(_, l)| l.len() >= test_keys.len() && l[..test_keys.len()] == test_keys[..])
        .map(|(i, _)| i)
        .collect();
    assert_eq!(matching, vec![0]);
    assert_eq!(state.labels[matching[0]].len(), test_keys.len());
}
