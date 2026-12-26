use super::*;

type MockBinding = Binding<usize>;

#[test]
fn binding_mismatches_notmode() {
    let b1 = MockBinding { mode: BindingMode::ALT_SCREEN, ..MockBinding::default() };
    let b2 = MockBinding { notmode: BindingMode::ALT_SCREEN, ..MockBinding::default() };
    assert!(!b1.triggers_match(&b2));
    assert!(!b2.triggers_match(&b1));
}

#[test]
fn binding_mismatches_unrelated() {
    let b1 = MockBinding { mode: BindingMode::ALT_SCREEN, ..MockBinding::default() };
    let b2 = MockBinding { mode: BindingMode::APP_KEYPAD, ..MockBinding::default() };
    assert!(!b1.triggers_match(&b2));
    assert!(!b2.triggers_match(&b1));
}

#[test]
fn binding_matches_notmodes() {
    let subset = MockBinding {
        notmode: BindingMode::VI | BindingMode::APP_CURSOR,
        ..MockBinding::default()
    };
    let superset = MockBinding { notmode: BindingMode::APP_CURSOR, ..MockBinding::default() };
    assert!(subset.triggers_match(&superset));
    assert!(superset.triggers_match(&subset));
}

#[test]
fn binding_matches_mode_notmode() {
    let b1 = MockBinding {
        mode: BindingMode::VI,
        notmode: BindingMode::APP_CURSOR,
        ..MockBinding::default()
    };
    let b2 = MockBinding { notmode: BindingMode::APP_CURSOR, ..MockBinding::default() };
    assert!(b1.triggers_match(&b2));
    assert!(b2.triggers_match(&b1));
}

#[test]
fn binding_trigger_modes() {
    let binding = MockBinding { mode: BindingMode::ALT_SCREEN, ..MockBinding::default() };
    let (t, mods) = (binding.trigger, binding.mods);
    assert!(!binding.is_triggered_by(BindingMode::VI, mods, &t));
    assert!(binding.is_triggered_by(BindingMode::ALT_SCREEN, mods, &t));
    assert!(binding.is_triggered_by(BindingMode::ALT_SCREEN | BindingMode::VI, mods, &t));
}

#[test]
fn binding_trigger_notmodes() {
    let binding = MockBinding { notmode: BindingMode::ALT_SCREEN, ..MockBinding::default() };
    let (t, mods) = (binding.trigger, binding.mods);
    assert!(binding.is_triggered_by(BindingMode::VI, mods, &t));
    assert!(!binding.is_triggered_by(BindingMode::ALT_SCREEN, mods, &t));
    assert!(!binding.is_triggered_by(BindingMode::ALT_SCREEN | BindingMode::VI, mods, &t));
}
