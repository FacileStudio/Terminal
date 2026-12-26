use super::*;
use terminal_window::keyboard::ModifiersState;

type MockBinding = Binding<usize>;

impl Default for MockBinding {
    fn default() -> Self {
        Self {
            mods: Default::default(),
            action: Action::None,
            mode: BindingMode::empty(),
            notmode: BindingMode::empty(),
            trigger: Default::default(),
        }
    }
}

#[test]
fn binding_matches_itself() {
    let b1 = MockBinding::default();
    let b2 = MockBinding::default();
    assert!(b1.triggers_match(&b2));
    assert!(b2.triggers_match(&b1));
}

#[test]
fn binding_matches_different_action() {
    let b1 = MockBinding::default();
    let b2 = MockBinding { action: Action::ClearHistory, ..MockBinding::default() };
    assert!(b1.triggers_match(&b2));
    assert!(b2.triggers_match(&b1));
}

#[test]
fn mods_binding_requires_strict_match() {
    let superset = MockBinding { mods: ModifiersState::all(), ..MockBinding::default() };
    let subset = MockBinding { mods: ModifiersState::ALT, ..MockBinding::default() };
    assert!(!superset.triggers_match(&subset));
    assert!(!subset.triggers_match(&superset));
}

#[test]
fn binding_matches_identical_mode() {
    let b1 = MockBinding { mode: BindingMode::ALT_SCREEN, ..MockBinding::default() };
    let b2 = MockBinding { mode: BindingMode::ALT_SCREEN, ..MockBinding::default() };
    assert!(b1.triggers_match(&b2));
    assert!(b2.triggers_match(&b1));
}

#[test]
fn binding_without_mode_matches_any_mode() {
    let b1 = MockBinding::default();
    let b2 = MockBinding {
        mode: BindingMode::APP_KEYPAD,
        notmode: BindingMode::ALT_SCREEN,
        ..MockBinding::default()
    };
    assert!(b1.triggers_match(&b2));
    assert!(b2.triggers_match(&b1));
}

#[test]
fn binding_matches_modes() {
    let b1 = MockBinding {
        mode: BindingMode::ALT_SCREEN | BindingMode::APP_KEYPAD,
        ..MockBinding::default()
    };
    let b2 = MockBinding { mode: BindingMode::APP_KEYPAD, ..MockBinding::default() };
    assert!(b1.triggers_match(&b2));
    assert!(b2.triggers_match(&b1));
}

#[test]
fn binding_matches_partial_intersection() {
    let b1 = MockBinding {
        mode: BindingMode::ALT_SCREEN | BindingMode::APP_KEYPAD,
        ..MockBinding::default()
    };
    let b2 = MockBinding {
        mode: BindingMode::APP_KEYPAD | BindingMode::APP_CURSOR,
        ..MockBinding::default()
    };
    assert!(b1.triggers_match(&b2));
    assert!(b2.triggers_match(&b1));
}
