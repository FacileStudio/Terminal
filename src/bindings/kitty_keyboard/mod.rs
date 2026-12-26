mod builder;
mod tables;

pub use builder::SequenceBuilder;

use std::borrow::Cow;
use terminal_backend::crosswords::Mode;
use terminal_window::event::{ElementState, KeyEvent};
use terminal_window::keyboard::{Key, ModifiersState, NamedKey};
use terminal_window::platform::modifier_supplement::KeyEventExtModifierSupplement;

/// Build an escape sequence payload for `key` under the active terminal `mode`.
#[inline(never)]
pub fn build_key_sequence(key: &KeyEvent, mods: ModifiersState, mode: Mode) -> Vec<u8> {
    let mut modifiers = SequenceModifiers::from(mods);
    let kitty_seq = mode.intersects(
        Mode::REPORT_ALL_KEYS_AS_ESC | Mode::DISAMBIGUATE_ESC_CODES | Mode::REPORT_EVENT_TYPES,
    );
    let kitty_event_type = mode.contains(Mode::REPORT_EVENT_TYPES)
        && (key.repeat || key.state == ElementState::Released);
    let context = SequenceBuilder {
        mode,
        modifiers,
        kitty_seq,
        kitty_encode_all: mode.contains(Mode::REPORT_ALL_KEYS_AS_ESC),
        kitty_event_type,
    };
    let associated_text = extract_associated_text(key, mode);
    let Some(base) = context.build_base(key, associated_text, &mut modifiers) else {
        return Vec::new();
    };
    encode_sequence(base, modifiers, kitty_event_type, key, associated_text)
}

fn extract_associated_text(key: &KeyEvent, mode: Mode) -> Option<&str> {
    #[cfg(target_os = "macos")]
    let text = if key.logical_key == Key::Named(NamedKey::Delete) {
        None
    } else {
        key.text_with_all_modifiers()
    };
    #[cfg(not(target_os = "macos"))]
    let text = key.text_with_all_modifiers();

    text.filter(|text| {
        mode.contains(Mode::REPORT_ASSOCIATED_TEXT)
            && key.state != ElementState::Released
            && !text.is_empty()
            && !is_control_character(text)
    })
}

fn encode_sequence(
    base: SequenceBase,
    modifiers: SequenceModifiers,
    kitty_event_type: bool,
    key: &KeyEvent,
    associated_text: Option<&str>,
) -> Vec<u8> {
    let mut payload = format!("\x1b[{}", base.payload);
    if kitty_event_type || !modifiers.is_empty() || associated_text.is_some() {
        payload.push_str(&format!(";{}", modifiers.encode_esc_sequence()));
    }
    if kitty_event_type {
        let event_type = match key.state {
            _ if key.repeat => '2',
            ElementState::Pressed => '1',
            ElementState::Released => '3',
        };
        payload.push(':');
        payload.push(event_type);
    }
    if let Some(text) = associated_text {
        let joined = text
            .chars()
            .map(|c| u32::from(c).to_string())
            .collect::<Vec<_>>()
            .join(":");
        if !joined.is_empty() {
            payload.push(';');
            payload.push_str(&joined);
        }
    }
    payload.push(base.terminator.encode_esc_sequence());
    payload.into_bytes()
}

pub struct SequenceBase {
    payload: Cow<'static, str>,
    terminator: SequenceTerminator,
}

impl SequenceBase {
    pub(super) fn new(payload: Cow<'static, str>, terminator: SequenceTerminator) -> Self {
        Self { payload, terminator }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceTerminator {
    Normal(char),
    Kitty,
}

impl SequenceTerminator {
    fn encode_esc_sequence(self) -> char {
        match self {
            SequenceTerminator::Normal(ch) => ch,
            SequenceTerminator::Kitty => 'u',
        }
    }
}

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(super) struct SequenceModifiers : u8 {
        const SHIFT   = 0b0000_0001;
        const ALT     = 0b0000_0010;
        const CONTROL = 0b0000_0100;
        const SUPER   = 0b0000_1000;
    }
}

impl SequenceModifiers {
    pub fn encode_esc_sequence(self) -> u8 {
        self.bits() + 1
    }
}

impl From<ModifiersState> for SequenceModifiers {
    fn from(mods: ModifiersState) -> Self {
        let mut modifiers = Self::empty();
        modifiers.set(Self::SHIFT, mods.shift_key());
        modifiers.set(Self::ALT, mods.alt_key());
        modifiers.set(Self::CONTROL, mods.control_key());
        modifiers.set(Self::SUPER, mods.super_key());
        modifiers
    }
}

fn is_control_character(text: &str) -> bool {
    let codepoint = text.bytes().next().unwrap();
    text.len() == 1 && (codepoint < 0x20 || (0x7f..=0x9f).contains(&codepoint))
}
