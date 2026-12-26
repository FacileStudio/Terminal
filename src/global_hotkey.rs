//! System-wide hotkey registration for the quake window. Uses the
//! `global-hotkey` crate: Carbon `RegisterEventHotKey` on macOS (no
//! accessibility permission needed), `RegisterHotKey` on Windows and
//! `XGrabKey` on X11. Pure Wayland has no global hotkey API; users
//! bind a compositor key to a regular Rio binding instead.

use crate::event::EventProxy;
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyManager,
};
use terminal_backend::event::{RioEvent, RioEventType};

const LETTERS: [Code; 26] = [
    Code::KeyA, Code::KeyB, Code::KeyC, Code::KeyD, Code::KeyE, Code::KeyF, Code::KeyG,
    Code::KeyH, Code::KeyI, Code::KeyJ, Code::KeyK, Code::KeyL, Code::KeyM, Code::KeyN,
    Code::KeyO, Code::KeyP, Code::KeyQ, Code::KeyR, Code::KeyS, Code::KeyT, Code::KeyU,
    Code::KeyV, Code::KeyW, Code::KeyX, Code::KeyY, Code::KeyZ,
];

const DIGITS: [Code; 10] = [
    Code::Digit0, Code::Digit1, Code::Digit2, Code::Digit3, Code::Digit4,
    Code::Digit5, Code::Digit6, Code::Digit7, Code::Digit8, Code::Digit9,
];

const NAMED_KEYS: &[(&str, Code)] = &[
    ("escape", Code::Escape), ("esc", Code::Escape), ("space", Code::Space),
    ("enter", Code::Enter), ("return", Code::Enter), ("tab", Code::Tab),
    ("back", Code::Backspace), ("backspace", Code::Backspace), ("delete", Code::Delete),
    ("insert", Code::Insert), ("home", Code::Home), ("end", Code::End),
    ("pageup", Code::PageUp), ("pagedown", Code::PageDown),
    ("up", Code::ArrowUp), ("down", Code::ArrowDown),
    ("left", Code::ArrowLeft), ("right", Code::ArrowRight),
    ("f1", Code::F1), ("f2", Code::F2), ("f3", Code::F3), ("f4", Code::F4),
    ("f5", Code::F5), ("f6", Code::F6), ("f7", Code::F7), ("f8", Code::F8),
    ("f9", Code::F9), ("f10", Code::F10), ("f11", Code::F11), ("f12", Code::F12),
    ("`", Code::Backquote), ("grave", Code::Backquote), ("backquote", Code::Backquote),
    ("'", Code::Quote), ("quote", Code::Quote),
    (",", Code::Comma), ("comma", Code::Comma),
    (".", Code::Period), ("period", Code::Period),
    ("/", Code::Slash), ("slash", Code::Slash),
    ("\\", Code::Backslash), ("backslash", Code::Backslash),
    (";", Code::Semicolon), ("semicolon", Code::Semicolon),
    ("-", Code::Minus), ("minus", Code::Minus),
    ("=", Code::Equal), ("equal", Code::Equal),
    ("[", Code::BracketLeft), ("bracketleft", Code::BracketLeft),
    ("]", Code::BracketRight), ("bracketright", Code::BracketRight),
    ("numpadenter", Code::NumpadEnter), ("numpadadd", Code::NumpadAdd),
    ("numpadsubtract", Code::NumpadSubtract), ("numpadmultiply", Code::NumpadMultiply),
    ("numpaddivide", Code::NumpadDivide), ("numpaddecimal", Code::NumpadDecimal),
    ("numpadcomma", Code::NumpadComma), ("numpadequals", Code::NumpadEqual),
    ("numpad0", Code::Numpad0), ("numpad1", Code::Numpad1), ("numpad2", Code::Numpad2),
    ("numpad3", Code::Numpad3), ("numpad4", Code::Numpad4), ("numpad5", Code::Numpad5),
    ("numpad6", Code::Numpad6), ("numpad7", Code::Numpad7), ("numpad8", Code::Numpad8),
    ("numpad9", Code::Numpad9),
];

/// Keeps the OS hotkey registrations alive for the app's lifetime.
pub struct GlobalHotkeys {
    _manager: GlobalHotKeyManager,
}

fn register_hotkeys(manager: &GlobalHotKeyManager, hotkeys: Vec<(String, HotKey)>) -> bool {
    let mut registered = false;
    for (trigger, hotkey) in hotkeys {
        match manager.register(hotkey) {
            Ok(()) => {
                registered = true;
                log::info!("registered global hotkey: {trigger}");
            }
            Err(err) => log::warn!("quake hotkey '{trigger}': {err}"),
        }
    }
    registered
}

fn listen_hotkey_events(event_proxy: EventProxy) {
    use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
    while let Ok(event) = GlobalHotKeyEvent::receiver().recv() {
        if event.state != HotKeyState::Pressed {
            continue;
        }
        let id = unsafe { terminal_window::window::WindowId::dummy().into() };
        event_proxy.send_event(RioEventType::Rio(RioEvent::ToggleQuake), id);
    }
}

/// Register a system-wide hotkey for every `ToggleQuake` binding.
/// Nothing is created when no binding exists or none of the triggers
/// parse: the manager itself owns OS resources (a Carbon handler on
/// macOS, a hidden window on Windows, an X connection thread on X11)
/// that a quake-less config should never pay for.
pub fn setup(
    event_proxy: EventProxy,
    keys: &[terminal_backend::config::bindings::KeyBinding],
) -> Option<GlobalHotkeys> {
    let hotkeys: Vec<(String, HotKey)> = quake_triggers(keys)
        .into_iter()
        .filter_map(|trigger| match parse_hotkey(&trigger) {
            Ok(hotkey) => Some((trigger, hotkey)),
            Err(err) => {
                log::warn!("quake hotkey '{trigger}': {err}");
                None
            }
        })
        .collect();
    if hotkeys.is_empty() {
        return None;
    }

    let manager = GlobalHotKeyManager::new()
        .map_err(|err| log::warn!("global hotkeys unavailable: {err}"))
        .ok()?;
    if !register_hotkeys(&manager, hotkeys) {
        return None;
    }

    static LISTENER: std::sync::Once = std::sync::Once::new();
    LISTENER.call_once(move || {
        std::thread::spawn(move || listen_hotkey_events(event_proxy));
    });

    Some(GlobalHotkeys { _manager: manager })
}

/// Triggers for every `ToggleQuake` binding in the config, in the
/// format `parse_hotkey` accepts.
pub fn quake_triggers(
    keys: &[terminal_backend::config::bindings::KeyBinding],
) -> Vec<String> {
    keys.iter()
        .filter(|binding| binding.action.to_lowercase() == "togglequake")
        .map(|binding| {
            let mods = binding.with.replace(' ', "").replace('|', "+");
            if mods.is_empty() {
                binding.key.clone()
            } else {
                format!("{}+{}", mods, binding.key)
            }
        })
        .collect()
}

fn parse_key_code(key: &str) -> Result<Code, String> {
    if let Some((_, code)) = NAMED_KEYS.iter().find(|(name, _)| *name == key) {
        return Ok(*code);
    }
    if key.len() != 1 {
        return Err(format!("unknown key or modifier '{key}'"));
    }
    match key.as_bytes()[0] {
        b @ b'a'..=b'z' => Ok(LETTERS[(b - b'a') as usize]),
        b @ b'0'..=b'9' => Ok(DIGITS[(b - b'0') as usize]),
        _ => Err(format!("unsupported key '{key}'")),
    }
}

/// Parse a binding-style trigger ("super+shift+q", "f12") into a
/// `HotKey`. Accepts the same modifier names as `[bindings]` `with`.
fn parse_hotkey(trigger: &str) -> Result<HotKey, String> {
    let lowered = trigger.to_lowercase();
    let mut modifiers = Modifiers::empty();
    let mut code = None;

    for part in lowered.split('+') {
        match part.trim() {
            "cmd" | "super" | "command" => modifiers |= Modifiers::SUPER,
            "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
            "alt" | "option" => modifiers |= Modifiers::ALT,
            "shift" => modifiers |= Modifiers::SHIFT,
            "none" => {}
            other => code = Some(parse_key_code(other)?),
        }
    }

    let code = code.ok_or_else(|| "no key in trigger".to_string())?;
    Ok(HotKey::new((!modifiers.is_empty()).then_some(modifiers), code))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hotkey_forms() {
        let hk = parse_hotkey("super+shift+q").unwrap();
        assert_eq!(hk, HotKey::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyQ));
        let hk = parse_hotkey("control+`").unwrap();
        assert_eq!(hk, HotKey::new(Some(Modifiers::CONTROL), Code::Backquote));
        let hk = parse_hotkey("f12").unwrap();
        assert_eq!(hk, HotKey::new(None, Code::F12));
        assert!(parse_hotkey("super+banana").is_err());
        assert!(parse_hotkey("super+shift").is_err());
        let hk = parse_hotkey("none+f12").unwrap();
        assert_eq!(hk, HotKey::new(None, Code::F12));
        let hk = parse_hotkey("control+numpad5").unwrap();
        assert_eq!(hk, HotKey::new(Some(Modifiers::CONTROL), Code::Numpad5));
        let hk = parse_hotkey("shift+insert").unwrap();
        assert_eq!(hk, HotKey::new(Some(Modifiers::SHIFT), Code::Insert));
    }

    #[test]
    fn quake_triggers_from_bindings() {
        use terminal_backend::config::bindings::KeyBinding;
        let binding = |key: &str, with: &str, action: &str| KeyBinding {
            key: key.into(),
            with: with.into(),
            action: action.into(),
            esc: String::new(),
            mode: String::new(),
        };
        let keys = vec![
            binding("q", "super | shift", "ToggleQuake"),
            binding("f12", "", "togglequake"),
            binding("f12", "none", "togglequake"),
            binding("w", "super", "quit"),
        ];
        let triggers = quake_triggers(&keys);
        assert_eq!(triggers, vec!["super+shift+q", "f12", "none+f12"]);
        for trigger in &triggers {
            assert!(parse_hotkey(trigger).is_ok(), "{trigger} must parse");
        }
    }
}
