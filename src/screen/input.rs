use crate::bindings::kitty_keyboard::build_key_sequence;
use crate::crosswords::Mode;
use terminal_backend::clipboard::Clipboard;
use terminal_window::event::ElementState;
#[cfg(target_os = "macos")]
use terminal_window::keyboard::ModifiersKeyState;
use terminal_window::keyboard::{Key, KeyLocation, ModifiersState, NamedKey};
use terminal_window::platform::modifier_supplement::KeyEventExtModifierSupplement;

use super::Screen;

impl Screen<'_> {
    #[inline]
    pub fn process_key_event(
        &mut self,
        key: &terminal_window::event::KeyEvent,
        clipboard: &mut Clipboard,
    ) {
        if self.ime.preedit().is_some() {
            return;
        }
        let (mode, mods) = (self.get_mode(), self.modifiers.state());
        if key.state == ElementState::Released {
            return self.handle_key_release(key, mode, mods);
        }
        if self.hint_state.is_active() {
            return self.handle_hint_key(key, clipboard);
        }
        if self.process_key_bindings(key, &mode, mods, clipboard) {
            return;
        }
        let text = key.text_with_all_modifiers().unwrap_or_default();
        if self.search_active() {
            text.chars().for_each(|c| self.search_input(c));
            return self.mark_dirty();
        }
        if mode.contains(Mode::VI) {
            return;
        }
        let bytes = self.encode_key_bytes(key, text, mode, mods);
        if !bytes.is_empty() && !self.context_manager.close_if_exited() {
            self.scroll_bottom_when_cursor_not_visible();
            self.clear_selection();
            self.ctx_mut().current_mut().messenger.send_write(bytes);
        }
    }

    fn handle_key_release(
        &mut self,
        key: &terminal_window::event::KeyEvent,
        mode: Mode,
        mods: ModifiersState,
    ) {
        if !mode.contains(Mode::REPORT_EVENT_TYPES)
            || mode.contains(Mode::VI)
            || self.search_active()
            || self.hint_state.is_active()
        {
            return;
        }
        let text = key.text_with_all_modifiers().unwrap_or_default();
        let mods = if self.alt_send_esc(key, text) {
            mods
        } else {
            mods & !ModifiersState::ALT
        };
        let skip = matches!(
            key.logical_key.as_ref(),
            Key::Named(NamedKey::Enter | NamedKey::Tab | NamedKey::Backspace)
        ) && !mode.contains(Mode::REPORT_ALL_KEYS_AS_ESC);
        if skip {
            return;
        }
        let bytes = build_key_sequence(key, mods, mode);
        self.ctx_mut().current_mut().messenger.send_write(bytes);
    }

    fn handle_hint_key(
        &mut self,
        key: &terminal_window::event::KeyEvent,
        clipboard: &mut Clipboard,
    ) {
        match key.logical_key {
            Key::Named(NamedKey::Escape) => self.hint_state.stop(),
            Key::Named(NamedKey::Backspace) => {
                let terminal = self.context_manager.current().terminal.lock();
                self.hint_state.keyboard_input(&*terminal, '\x08');
            }
            _ => {
                for character in key.text_with_all_modifiers().unwrap_or_default().chars()
                {
                    let found = {
                        let terminal = self.context_manager.current().terminal.lock();
                        self.hint_state.keyboard_input(&*terminal, character)
                    };
                    if let Some(hint_match) = found {
                        self.execute_hint_action(&hint_match, clipboard);
                        self.hint_state.stop();
                        break;
                    }
                }
            }
        }
        self.update_hint_state();
        self.mark_dirty();
    }

    fn encode_key_bytes(
        &mut self,
        key: &terminal_window::event::KeyEvent,
        text: &str,
        mode: Mode,
        mods: ModifiersState,
    ) -> Vec<u8> {
        let mods = if self.alt_send_esc(key, text) {
            mods
        } else {
            mods & !ModifiersState::ALT
        };
        let kitty_seq = mode.intersects(
            Mode::REPORT_ALL_KEYS_AS_ESC
                | Mode::DISAMBIGUATE_ESC_CODES
                | Mode::REPORT_EVENT_TYPES,
        );
        let ctrl_c0 = (!kitty_seq)
            .then(|| crate::bindings::ctrl_seq(&key.logical_key, text, mods))
            .flatten();
        if let Some(c0) = ctrl_c0 {
            return if mods.alt_key() {
                vec![b'\x1b', c0]
            } else {
                vec![c0]
            };
        }
        if Self::should_build_sequence(key, text, mode, mods) {
            return build_key_sequence(key, mods, mode);
        }
        let mut bytes = Vec::with_capacity(text.len() + 1);
        if mods.alt_key() {
            bytes.push(b'\x1b');
        }
        bytes.extend_from_slice(text.as_bytes());
        bytes
    }

    fn should_build_sequence(
        key: &terminal_window::event::KeyEvent,
        text: &str,
        mode: Mode,
        mods: ModifiersState,
    ) -> bool {
        if mode.contains(Mode::REPORT_ALL_KEYS_AS_ESC) {
            return true;
        }
        let disambiguate = mode.contains(Mode::DISAMBIGUATE_ESC_CODES)
            && (key.logical_key == Key::Named(NamedKey::Escape)
                || key.location == KeyLocation::Numpad
                || (!mods.is_empty()
                    && (mods != ModifiersState::SHIFT
                        || matches!(
                            key.logical_key,
                            Key::Named(
                                NamedKey::Tab | NamedKey::Enter | NamedKey::Backspace
                            )
                        ))));
        match key.logical_key {
            _ if disambiguate => true,
            Key::Named(named) => named.to_text().is_none(),
            _ => text.is_empty(),
        }
    }

    fn alt_send_esc(
        &mut self,
        key: &terminal_window::event::KeyEvent,
        text: &str,
    ) -> bool {
        #[cfg(not(target_os = "macos"))]
        let alt_send_esc = self.modifiers.state().alt_key();

        #[cfg(target_os = "macos")]
        let alt_send_esc = {
            let opt = &self.renderer.option_as_alt;
            self.modifiers.state().alt_key()
                && (opt == "both"
                    || (opt == "left"
                        && self.modifiers.lalt_state() == ModifiersKeyState::Pressed)
                    || (opt == "right"
                        && self.modifiers.ralt_state() == ModifiersKeyState::Pressed))
        };

        match key.logical_key {
            Key::Named(named) if named.to_text().is_none() => {
                self.modifiers.state().alt_key()
            }
            Key::Named(_) => alt_send_esc,
            _ => alt_send_esc && text.chars().count() == 1,
        }
    }

    #[inline]
    pub fn paste_from_clipboard(&mut self, text: String) {
        let bracketed = self.get_mode().contains(Mode::BRACKETED_PASTE);
        if !self.search_active()
            && self
                .renderer
                .confirm_paste
                .needs_confirmation(&text, bracketed)
        {
            self.renderer.confirm_paste.hold(text, bracketed);
            self.mark_dirty();
            return;
        }
        self.paste(text, true);
    }

    pub fn paste(&mut self, text: String, bracketed: bool) {
        if self.search_active() {
            text.chars().for_each(|c| self.search_input(c));
            return;
        }
        if !text.is_empty() && self.context_manager.close_if_exited() {
            return;
        }
        if bracketed && self.get_mode().contains(Mode::BRACKETED_PASTE) {
            self.scroll_bottom_when_cursor_not_visible();
            self.clear_selection();
            let encoded = terminal_backend::paste::encode_owned(text, true);
            let messenger = &self.ctx_mut().current_mut().messenger;
            messenger.send_write(encoded.start);
            messenger.send_write(encoded.text);
            messenger.send_write(encoded.end);
            return;
        }
        let payload = if bracketed {
            terminal_backend::paste::encode_owned(text, false).text
        } else {
            text.into_bytes()
        };
        self.ctx_mut().current_mut().messenger.send_write(payload);
    }
}
