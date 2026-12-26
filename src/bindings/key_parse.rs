use super::action::Action;
use super::{BindingKey, BindingMode, KeyBinding};
use terminal_backend::config::bindings::KeyBinding as ConfigKeyBinding;
use terminal_backend::config::hints::Hint;
use terminal_window::keyboard::NamedKey::*;
use terminal_window::keyboard::{Key, KeyLocation, ModifiersState, NamedKey};

const NAMED_KEY_TABLE: &[(&str, NamedKey)] = &[
    ("home", Home),
    ("space", Space),
    ("delete", Delete),
    ("esc", Escape),
    ("escape", Escape),
    ("insert", Insert),
    ("pageup", PageUp),
    ("pagedown", PageDown),
    ("end", End),
    ("up", ArrowUp),
    ("back", Backspace),
    ("backspace", Backspace),
    ("down", ArrowDown),
    ("left", ArrowLeft),
    ("right", ArrowRight),
    ("return", Enter),
    ("enter", Enter),
    ("tab", Tab),
    ("f1", F1),
    ("f2", F2),
    ("f3", F3),
    ("f4", F4),
    ("f5", F5),
    ("f6", F6),
    ("f7", F7),
    ("f8", F8),
    ("f9", F9),
    ("f10", F10),
    ("f11", F11),
    ("f12", F12),
    ("f13", F13),
    ("f14", F14),
    ("f15", F15),
    ("f16", F16),
    ("f17", F17),
    ("f18", F18),
    ("f19", F19),
    ("f20", F20),
];

const NUMPAD_CHAR_TABLE: &[(&str, &str)] = &[
    ("numpadadd", "+"),
    ("numpadcomma", ","),
    ("numpaddecimal", "."),
    ("numpaddivide", "/"),
    ("numpadequals", "="),
    ("numpadsubtract", "-"),
    ("numpadmultiply", "*"),
    ("numpad0", "0"),
    ("numpad1", "1"),
    ("numpad2", "2"),
    ("numpad3", "3"),
    ("numpad4", "4"),
    ("numpad5", "5"),
    ("numpad6", "6"),
    ("numpad7", "7"),
    ("numpad8", "8"),
    ("numpad9", "9"),
];

fn parse_key_name(raw: &str) -> Option<(Key, KeyLocation)> {
    let lower = raw.to_lowercase();
    if raw.chars().count() == 1 {
        return Some((Key::Character(lower.into()), KeyLocation::Standard));
    }
    if lower == "colon" {
        return Some((Key::Character(":".into()), KeyLocation::Standard));
    }
    if lower == "numpadenter" {
        return Some((Key::Named(Enter), KeyLocation::Numpad));
    }
    if let Some((_, named)) = NAMED_KEY_TABLE.iter().find(|(k, _)| *k == lower) {
        return Some((Key::Named(*named), KeyLocation::Standard));
    }
    NUMPAD_CHAR_TABLE
        .iter()
        .find(|(k, _)| *k == lower)
        .map(|(_, ch)| (Key::Character((*ch).into()), KeyLocation::Numpad))
}

fn parse_modifiers(with: &str) -> ModifiersState {
    let mut res = ModifiersState::empty();
    for modifier in with.split('|') {
        match modifier.trim().to_lowercase().as_str() {
            "command" | "super" | "cmd" => res.insert(ModifiersState::SUPER),
            "shift" => res.insert(ModifiersState::SHIFT),
            "alt" | "option" => res.insert(ModifiersState::ALT),
            "control" | "ctrl" => res.insert(ModifiersState::CONTROL),
            _ => (),
        }
    }
    res
}

fn parse_modes(mode_str: &str) -> (BindingMode, BindingMode) {
    let mut mode = BindingMode::empty();
    let mut not_mode = BindingMode::empty();
    for part in mode_str.split('|') {
        match part.trim().to_lowercase().as_str() {
            "appcursor" => mode |= BindingMode::APP_CURSOR,
            "~appcursor" => not_mode |= BindingMode::APP_CURSOR,
            "appkeypad" => mode |= BindingMode::APP_KEYPAD,
            "~appkeypad" => not_mode |= BindingMode::APP_KEYPAD,
            "alt" => mode |= BindingMode::ALT_SCREEN,
            "~alt" => not_mode |= BindingMode::ALT_SCREEN,
            "vi" => mode |= BindingMode::VI,
            "~vi" => not_mode |= BindingMode::VI,
            _ => (),
        }
    }
    (mode, not_mode)
}

#[inline]
fn convert(config_key_binding: ConfigKeyBinding) -> Result<KeyBinding, String> {
    let (key, location) = parse_key_name(&config_key_binding.key)
        .ok_or_else(|| "Unable to find defined 'keycode'".to_string())?;
    let mods = parse_modifiers(&config_key_binding.with);

    let action_str = config_key_binding.action;
    let mut action: Action = action_str.clone().into();
    if action == Action::None && !action_str.is_empty() && action_str.to_lowercase() != "none" {
        return Err(format!("unknown action '{action_str}'"));
    }
    if !config_key_binding.esc.is_empty() {
        action = Action::Esc(config_key_binding.esc);
    }

    let (mode, notmode) = parse_modes(&config_key_binding.mode);
    Ok(KeyBinding {
        trigger: BindingKey::Keycode { key, location },
        mods,
        action,
        mode,
        notmode,
    })
}

/// Apply user-configured key bindings over `bindings`, replacing conflicting entries.
pub fn config_key_bindings(
    config_key_bindings: Vec<ConfigKeyBinding>,
    mut bindings: Vec<KeyBinding>,
) -> Vec<KeyBinding> {
    for ckb in config_key_bindings {
        match convert(ckb) {
            Ok(key_binding) => {
                bindings.retain(|b| !b.triggers_match(&key_binding));
                log::info!("added a new key_binding: {:?}", key_binding);
                bindings.push(key_binding);
            }
            Err(err_message) => {
                log::error!("error loading a key binding: {:?}", err_message);
            }
        }
    }
    bindings
}

/// Create hint key bindings from configuration rules.
pub fn create_hint_bindings(hints_config: &[Hint]) -> Vec<KeyBinding> {
    let mut hint_bindings = Vec::new();
    for hint_config in hints_config {
        let Some(binding_config) = &hint_config.binding else {
            continue;
        };
        let Some((key, location)) = parse_key_name(&binding_config.key) else {
            log::warn!("Unknown key '{}' in hint binding", binding_config.key);
            continue;
        };
        let mods = parse_hint_modifiers(&binding_config.mods);
        hint_bindings.push(KeyBinding {
            trigger: BindingKey::Keycode { key, location },
            mods,
            mode: BindingMode::empty(),
            notmode: BindingMode::SEARCH | BindingMode::VI,
            action: Action::Hint(std::rc::Rc::new(hint_config.clone())),
        });
    }
    hint_bindings
}

fn parse_hint_modifiers(mod_strs: &[String]) -> ModifiersState {
    let mut mods = ModifiersState::empty();
    for mod_str in mod_strs {
        match mod_str.to_lowercase().as_str() {
            "control" | "ctrl" => mods |= ModifiersState::CONTROL,
            "shift" => mods |= ModifiersState::SHIFT,
            "alt" | "option" => mods |= ModifiersState::ALT,
            "super" | "cmd" | "command" => mods |= ModifiersState::SUPER,
            _ => log::warn!("Unknown modifier '{}' in hint binding", mod_str),
        }
    }
    mods
}
