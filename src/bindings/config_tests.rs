use super::key_parse::config_key_bindings;
use super::*;
use terminal_backend::config::bindings::KeyBinding as ConfigKeyBinding;
use terminal_window::keyboard::Key::*;
use terminal_window::keyboard::NamedKey::*;
use terminal_window::keyboard::{Key, KeyLocation, ModifiersState};

fn cfg_binding(key: &str, action: &str, with: &str) -> ConfigKeyBinding {
    ConfigKeyBinding {
        key: key.to_string(),
        action: action.to_string(),
        with: with.to_string(),
        esc: String::new(),
        mode: String::new(),
    }
}

fn triggered(mode: BindingMode, mods: ModifiersState, location: KeyLocation) -> Vec<Action> {
    let config = terminal_backend::config::Config::default();
    let input = BindingKey::Keycode { key: Key::Named(Enter), location };
    default_key_bindings(&config)
        .into_iter()
        .filter(|b| b.is_triggered_by(mode.clone(), mods, &input))
        .map(|b| b.action)
        .collect()
}

#[test]
fn bindings_overwrite_and_conflict_resolution() {
    let bindings = bindings!(
        KeyBinding;
        "q", ModifiersState::SUPER; Action::Quit;
        ",", ModifiersState::SUPER; Action::ConfigEditor;
    );
    let updated = config_key_bindings(vec![cfg_binding("q", "receivechar", "super")], bindings);
    assert_eq!(updated.len(), 2);
    assert_eq!(updated[1].action, Action::ReceiveChar);

    let scroll_defaults = bindings!(
        KeyBinding;
        Key::Named(PageUp), ModifiersState::empty(); Action::Esc("\x1b[5~".into());
        Key::Named(PageDown), ModifiersState::empty(); Action::Esc("\x1b[6~".into());
    );
    let replaced = config_key_bindings(
        vec![cfg_binding("pageup", "scroll(1)", ""), cfg_binding("pagedown", "scroll(-1)", "")],
        scroll_defaults,
    );
    assert_eq!(replaced.len(), 2);
    assert!(replaced.iter().any(|b| matches!(b.action, Action::Scroll(_))));
}

#[test]
fn unknown_action_is_rejected_and_default_survives() {
    let bindings = bindings!(
        KeyBinding;
        "q", ModifiersState::SUPER; Action::Quit;
    );
    let updated = config_key_bindings(vec![cfg_binding("q", "quitt", "super")], bindings);
    assert_eq!(updated.len(), 1);
    assert_eq!(updated[0].action, Action::Quit);
}

#[test]
fn function_keys_parse_in_config() {
    for (name, named) in [("f1", F1), ("f5", F5), ("f12", F12), ("f20", F20)] {
        let updated = config_key_bindings(vec![cfg_binding(name, "quit", "")], Vec::new());
        assert_eq!(updated.len(), 1, "{name} must parse");
        assert_eq!(
            updated[0].trigger,
            BindingKey::Keycode { key: Key::Named(named), location: KeyLocation::Standard }
        );
    }
}

#[test]
fn defaults_have_no_duplicate_triggers() {
    let config = terminal_backend::config::Config::default();
    let bindings = default_key_bindings(&config);
    for (i, a) in bindings.iter().enumerate() {
        for b in bindings.iter().skip(i + 1) {
            assert!(
                !(a.trigger == b.trigger
                    && a.mods == b.mods
                    && a.mode == b.mode
                    && a.notmode == b.notmode
                    && a.action == b.action),
                "duplicate default binding: {a:?}"
            );
        }
    }
}

#[test]
fn numpad_enter_drives_search_and_ignores_app_keypad() {
    let none = ModifiersState::empty();
    for (mode, mods) in [
        (BindingMode::SEARCH, none),
        (BindingMode::SEARCH | BindingMode::VI, none),
        (BindingMode::SEARCH, ModifiersState::SHIFT),
    ] {
        assert_eq!(
            triggered(mode.clone(), mods, KeyLocation::Numpad),
            triggered(mode, mods, KeyLocation::Standard),
        );
    }
    assert_eq!(
        triggered(BindingMode::SEARCH, none, KeyLocation::Numpad),
        vec![Action::Search(SearchAction::SearchFocusNext)]
    );
    assert!(triggered(BindingMode::APP_KEYPAD, none, KeyLocation::Numpad).is_empty());
    assert_eq!(
        triggered(BindingMode::APP_KEYPAD | BindingMode::SEARCH, none, KeyLocation::Numpad),
        vec![Action::Search(SearchAction::SearchFocusNext)]
    );
}

#[test]
fn bindings_alt_enter_conflict_resolution() {
    let bindings = bindings!(
        KeyBinding;
        Key::Named(Enter), ModifiersState::ALT; Action::ToggleFullscreen;
    );
    let updated = config_key_bindings(vec![cfg_binding("return", "scroll(1)", "alt")], bindings);
    assert_eq!(updated.len(), 1);
    assert_eq!(&updated[0].action, &Action::Scroll(1));
}
