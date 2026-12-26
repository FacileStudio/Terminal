use super::tables::{
    lookup_control_key, lookup_modifier_key, lookup_named_kitty, lookup_named_normal,
    lookup_numpad_char, lookup_numpad_named,
};
use super::{SequenceBase, SequenceModifiers, SequenceTerminator};
use terminal_backend::crosswords::Mode;
use terminal_window::event::KeyEvent;
use terminal_window::keyboard::{Key, KeyLocation, NamedKey};
use terminal_window::platform::modifier_supplement::KeyEventExtModifierSupplement;

/// Helper to build escape sequence payloads from [`KeyEvent`].
pub struct SequenceBuilder {
    pub(super) mode: Mode,
    pub(super) kitty_seq: bool,
    pub(super) kitty_encode_all: bool,
    pub(super) kitty_event_type: bool,
    pub(super) modifiers: SequenceModifiers,
}

impl SequenceBuilder {
    pub(super) fn build_base(
        &self,
        key: &KeyEvent,
        associated_text: Option<&str>,
        modifiers: &mut SequenceModifiers,
    ) -> Option<SequenceBase> {
        self.try_build_numpad(key)
            .or_else(|| self.try_build_named_kitty(key))
            .or_else(|| self.try_build_named_normal(key, associated_text.is_some()))
            .or_else(|| self.try_build_control_char_or_mod(key, modifiers))
            .or_else(|| self.try_build_textual(key, associated_text))
    }

    fn try_build_textual(
        &self,
        key: &KeyEvent,
        associated_text: Option<&str>,
    ) -> Option<SequenceBase> {
        let Key::Character(character) = key.logical_key.as_ref() else {
            return None;
        };
        if !self.kitty_seq {
            return None;
        }
        if character.chars().count() == 1 {
            let payload = self.encode_single_char(key, character.chars().next().unwrap());
            return Some(SequenceBase::new(payload.into(), SequenceTerminator::Kitty));
        }
        if self.kitty_encode_all && associated_text.is_some() {
            return Some(SequenceBase::new("0".into(), SequenceTerminator::Kitty));
        }
        None
    }

    fn encode_single_char(&self, key: &KeyEvent, ch: char) -> String {
        let shift = self.modifiers.contains(SequenceModifiers::SHIFT);
        let unshifted_ch = if shift { ch.to_lowercase().next().unwrap() } else { ch };
        let alternate_key_code = u32::from(ch);
        let mut unicode_key_code = u32::from(unshifted_ch);

        if shift && alternate_key_code == unicode_key_code {
            if let Key::Character(unmodded) = key.key_without_modifiers().as_ref() {
                unicode_key_code = u32::from(unmodded.chars().next().unwrap_or(unshifted_ch));
            }
        }
        if self.mode.contains(Mode::REPORT_ALTERNATE_KEYS)
            && alternate_key_code != unicode_key_code
        {
            format!("{unicode_key_code}:{alternate_key_code}")
        } else {
            unicode_key_code.to_string()
        }
    }

    fn try_build_numpad(&self, key: &KeyEvent) -> Option<SequenceBase> {
        if !self.kitty_seq || key.location != KeyLocation::Numpad {
            return None;
        }
        let base = match key.logical_key.as_ref() {
            Key::Character(ch) => lookup_numpad_char(ch)?,
            Key::Named(named) => lookup_numpad_named(named)?,
            _ => return None,
        };
        Some(SequenceBase::new(base.into(), SequenceTerminator::Kitty))
    }

    fn try_build_named_kitty(&self, key: &KeyEvent) -> Option<SequenceBase> {
        let Key::Named(named) = key.logical_key else {
            return None;
        };
        if !self.kitty_seq {
            return None;
        }
        let (base, terminator) = lookup_named_kitty(named)?;
        Some(SequenceBase::new(base.into(), terminator))
    }

    fn try_build_named_normal(
        &self,
        key: &KeyEvent,
        has_associated_text: bool,
    ) -> Option<SequenceBase> {
        let Key::Named(named) = key.logical_key else {
            return None;
        };
        let omit_default =
            self.modifiers.is_empty() && !self.kitty_event_type && !has_associated_text;
        let one_based = if omit_default { "" } else { "1" };
        let (base, terminator) = lookup_named_normal(named, one_based)?;
        Some(SequenceBase::new(base.into(), terminator))
    }

    fn try_build_control_char_or_mod(
        &self,
        key: &KeyEvent,
        mods: &mut SequenceModifiers,
    ) -> Option<SequenceBase> {
        if !self.kitty_encode_all && !self.kitty_seq {
            return None;
        }
        let Key::Named(named) = key.logical_key else {
            return None;
        };
        let control = lookup_control_key(named);
        if !self.kitty_encode_all && control.is_none() {
            return None;
        }
        let base = lookup_modifier_key(named, key.location).or(control);
        let pressed = key.state.is_pressed();
        match named {
            NamedKey::Shift => mods.set(SequenceModifiers::SHIFT, pressed),
            NamedKey::Control => mods.set(SequenceModifiers::CONTROL, pressed),
            NamedKey::Alt => mods.set(SequenceModifiers::ALT, pressed),
            NamedKey::Super => mods.set(SequenceModifiers::SUPER, pressed),
            _ => (),
        }
        base.map(|b| SequenceBase::new(b.into(), SequenceTerminator::Kitty))
    }
}
