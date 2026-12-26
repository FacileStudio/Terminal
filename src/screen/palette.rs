use crate::bindings::FontSizeAction;
use crate::crosswords::{grid::Scroll, Mode};
use crate::renderer::command_palette::PaletteAction;
use terminal_backend::clipboard::{Clipboard, ClipboardType};
use terminal_backend::crosswords::pos::Direction;

use super::Screen;

impl Screen<'_> {
    #[inline]
    pub fn scroll_bottom_when_cursor_not_visible(&mut self) {
        let mut terminal = self.ctx_mut().current_mut().terminal.lock();
        if terminal.display_offset() != 0 {
            terminal.scroll_display(Scroll::Bottom);
        }
    }

    #[inline]
    pub fn get_mode(&self) -> Mode {
        self.ctx().current().terminal.lock().mode()
    }

    pub fn execute_palette_action(
        &mut self,
        action: PaletteAction,
        clipboard: &mut Clipboard,
    ) {
        match action {
            PaletteAction::TabCreate => self.create_tab(clipboard),
            PaletteAction::TabClose => self.close_tab(clipboard),
            PaletteAction::TabCloseUnfocused => self.close_unfocused_tabs(),
            PaletteAction::SelectNextTab => {
                self.clear_selection();
                self.switch_tab_with(|cm| cm.switch_to_next());
            }
            PaletteAction::SelectPrevTab => {
                self.clear_selection();
                self.switch_tab_with(|cm| cm.switch_to_prev());
            }
            PaletteAction::SplitRight => self.split_right(),
            PaletteAction::SplitDown => self.split_down(),
            PaletteAction::SelectNextSplit => self.context_manager.select_next_split(),
            PaletteAction::SelectPrevSplit => self.context_manager.select_prev_split(),
            PaletteAction::CloseCurrentSplitOrTab => self.close_split_or_tab(clipboard),
            other => self.execute_palette_secondary_action(other, clipboard),
        }
    }

    fn execute_palette_secondary_action(
        &mut self,
        action: PaletteAction,
        clipboard: &mut Clipboard,
    ) {
        match action {
            PaletteAction::ConfigEditor => self.context_manager.switch_to_settings(),
            PaletteAction::WindowCreateNew => self.context_manager.create_new_window(),
            PaletteAction::IncreaseFontSize => self.change_font_size(FontSizeAction::Increase),
            PaletteAction::DecreaseFontSize => self.change_font_size(FontSizeAction::Decrease),
            PaletteAction::ResetFontSize => self.change_font_size(FontSizeAction::Reset),
            PaletteAction::ToggleViMode => self.toggle_vi_mode_action(),
            PaletteAction::ToggleFullscreen => self.context_manager.toggle_full_screen(),
            PaletteAction::ToggleAppearanceTheme => {
                self.context_manager.toggle_appearance_theme();
            }
            PaletteAction::Copy => self.copy_selection(ClipboardType::Clipboard, clipboard),
            PaletteAction::Paste => {
                let content = clipboard.get(ClipboardType::Clipboard);
                self.paste_from_clipboard(content);
            }
            PaletteAction::SearchForward => self.start_search(Direction::Right),
            PaletteAction::SearchBackward => self.start_search(Direction::Left),
            PaletteAction::ClearHistory => {
                self.context_manager.current_mut().terminal.lock().clear_saved_history();
            }
            PaletteAction::Quit => self.context_manager.quit(),
            _ => {}
        }
    }

    pub(super) fn toggle_vi_mode_action(&mut self) {
        let context = self.context_manager.current_mut();
        context.terminal.lock().toggle_vi_mode();
        context
            .renderable_content
            .pending_update
            .set_terminal_damage(terminal_backend::event::TerminalDamage::Full);
    }
}
