use crate::bindings::{Action as Act, BindingKey, BindingMode};
use crate::crosswords::Mode;
use terminal_backend::clipboard::{Clipboard, ClipboardType};
use terminal_window::event::MouseButton;
use terminal_window::keyboard::{Key, ModifiersState};
use terminal_window::platform::modifier_supplement::KeyEventExtModifierSupplement;

use super::Screen;

fn resolve_binding_key(
    key: &terminal_window::event::KeyEvent,
    trigger: &BindingKey,
    mods: ModifiersState,
) -> BindingKey {
    if matches!(trigger, BindingKey::Scancode(_)) {
        return BindingKey::Scancode(key.physical_key);
    }
    let logical_key = if let Key::Character(ch) = key.logical_key.as_ref() {
        let strip_mods = (mods.shift_key() || mods.alt_key())
            || (mods.alt_key() && cfg!(windows) && mods.control_key());
        if strip_mods {
            key.key_without_modifiers()
        } else {
            Key::Character(ch.to_lowercase().into())
        }
    } else {
        key.logical_key.clone()
    };
    BindingKey::Keycode {
        key: logical_key,
        location: key.location,
    }
}

impl Screen<'_> {
    #[inline]
    pub fn process_mouse_bindings(
        &mut self,
        button: MouseButton,
        clipboard: &mut Clipboard,
    ) {
        let mode = self.get_mode();
        let binding_mode = BindingMode::new(&mode, self.search_active());
        let mouse_mode = self.mouse_mode();
        let mods = self.modifiers.state();

        for i in 0..self.mouse_bindings.len() {
            let mut binding = self.mouse_bindings[i].clone();
            if mouse_mode {
                binding.mods |= ModifiersState::SHIFT;
            }
            if binding.is_triggered_by(binding_mode.to_owned(), mods, &button)
                && binding.action == Act::PasteSelection
            {
                let content = clipboard.get(ClipboardType::Selection);
                self.paste_from_clipboard(content);
            }
        }
    }

    pub fn process_key_bindings(
        &mut self,
        key: &terminal_window::event::KeyEvent,
        mode: &Mode,
        mods: ModifiersState,
        clipboard: &mut Clipboard,
    ) -> bool {
        let binding_mode = BindingMode::new(mode, self.search_active());
        let mut ignore_chars = None;

        for i in 0..self.bindings.len() {
            let trigger = self.bindings[i].trigger.clone();
            let action = self.bindings[i].action.clone();
            let key_match = resolve_binding_key(key, &trigger, mods);
            if self.bindings[i].is_triggered_by(binding_mode.to_owned(), mods, &key_match) {
                *ignore_chars.get_or_insert(true) &= action != Act::ReceiveChar;
                if self.dispatch_key_action(&action, clipboard) {
                    return true;
                }
            }
        }
        ignore_chars.unwrap_or(false)
    }

    fn dispatch_key_action(&mut self, action: &Act, clipboard: &mut Clipboard) -> bool {
        if self.dispatch_search_or_vi_action(action, clipboard)
            || self.dispatch_scroll_or_window_action(action)
        {
            return false;
        }
        match action {
            Act::Run(program) => self.exec(program.program(), program.args()),
            Act::Esc(s) => self.paste(s.clone(), false),
            Act::Paste => {
                let content = clipboard.get(ClipboardType::Clipboard);
                self.paste_from_clipboard(content);
            }
            Act::ClearSelection => self.clear_selection(),
            Act::PasteSelection => {
                let content = clipboard.get(ClipboardType::Selection);
                self.paste_from_clipboard(content);
            }
            Act::Copy => self.copy_selection(ClipboardType::Clipboard, clipboard),
            Act::CopyLastCommandOutput => self.copy_last_command_output(clipboard),
            Act::SelectAll => self.select_all(),
            Act::Hint(hint_config) => self.start_hint_mode(hint_config.clone()),
            other => return self.dispatch_tab_or_split_action(other, clipboard),
        }
        false
    }

    fn dispatch_tab_or_split_action(
        &mut self,
        action: &Act,
        clipboard: &mut Clipboard,
    ) -> bool {
        match action {
            Act::SplitRight => self.split_right(),
            Act::SplitDown => self.split_down(),
            Act::MoveDividerUp => self.move_divider_up(),
            Act::MoveDividerDown => self.move_divider_down(),
            Act::MoveDividerLeft => self.move_divider_left(),
            Act::MoveDividerRight => self.move_divider_right(),
            Act::CloseCurrentSplitOrTab => self.close_split_or_tab(clipboard),
            Act::TabCreateNew => self.create_tab(clipboard),
            Act::TabCloseCurrent => self.close_tab(clipboard),
            Act::TabCloseUnfocused => {
                self.clear_selection();
                self.cancel_search(clipboard);
                if self.ctx().len() <= 1 {
                    return true;
                }
                self.close_unfocused_tabs();
                self.mark_dirty();
            }
            other => self.dispatch_tab_nav_action(other, clipboard),
        }
        false
    }

    fn dispatch_tab_nav_action(&mut self, action: &Act, clipboard: &mut Clipboard) {
        match action {
            Act::SelectNextSplit => {
                self.cancel_search(clipboard);
                self.context_manager.select_next_split();
                self.mark_dirty();
            }
            Act::SelectPrevSplit => {
                self.cancel_search(clipboard);
                self.context_manager.select_prev_split();
                self.mark_dirty();
            }
            Act::SelectNextSplitOrTab => self.switch_tab_and_clear(clipboard, |cm| cm.switch_to_next_split_or_tab()),
            Act::SelectPrevSplitOrTab => self.switch_tab_and_clear(clipboard, |cm| cm.switch_to_prev_split_or_tab()),
            Act::SelectTab(i) => {
                self.switch_tab_with(|cm| cm.select_tab(*i));
                self.cancel_search(clipboard);
                self.mark_dirty();
            }
            Act::SelectLastTab => {
                self.cancel_search(clipboard);
                self.switch_tab_with(|cm| cm.select_last_tab());
                self.mark_dirty();
            }
            Act::SelectNextTab => self.switch_tab_and_clear(clipboard, |cm| cm.switch_to_next()),
            Act::SelectPrevTab => self.switch_tab_and_clear(clipboard, |cm| cm.switch_to_prev()),
            Act::MoveCurrentTabToPrev => self.move_current_tab(clipboard, |cm| cm.move_current_to_prev()),
            Act::MoveCurrentTabToNext => self.move_current_tab(clipboard, |cm| cm.move_current_to_next()),
            _ => {}
        }
    }

    fn switch_tab_and_clear<F>(&mut self, clipboard: &mut Clipboard, switch: F)
    where
        F: FnOnce(&mut crate::context::ContextManager<terminal_backend::event::EventProxy>),
    {
        self.cancel_search(clipboard);
        self.clear_selection();
        self.switch_tab_with(switch);
        self.mark_dirty();
    }

    fn move_current_tab<F>(&mut self, clipboard: &mut Clipboard, move_fn: F)
    where
        F: FnOnce(&mut crate::context::ContextManager<terminal_backend::event::EventProxy>),
    {
        self.cancel_search(clipboard);
        self.clear_selection();
        let (old_index, new_index) = self.switch_tab_with(move_fn);
        let tab_width = self.island_tab_layout(self.context_manager.len()).tab_width;
        if let Some(ref mut island) = self.renderer.island {
            island.remap_tab_swap(old_index, new_index, tab_width);
        }
        self.mark_dirty();
    }
}
