use crate::bindings::{Action as Act, FontSizeAction, SearchAction, ViAction};
use crate::crosswords::{
    grid::{Dimensions, Scroll},
    pos::Side,
    vi_mode::ViMotion,
    Mode,
};
use crate::selection::SelectionType;
use terminal_backend::clipboard::Clipboard;
use terminal_backend::crosswords::pos::Direction;

use super::Screen;

impl Screen<'_> {
    pub(super) fn dispatch_search_or_vi_action(
        &mut self,
        action: &Act,
        clipboard: &mut Clipboard,
    ) -> bool {
        match action {
            Act::SearchForward => self.start_and_resize_search(Direction::Right),
            Act::SearchBackward => self.start_and_resize_search(Direction::Left),
            Act::Search(search_action) => {
                self.dispatch_search_action(search_action, clipboard);
            }
            Act::ToggleViMode => {
                self.toggle_vi_mode_action();
                self.mark_dirty();
            }
            Act::ViMotion(motion) => self.apply_vi_motion(*motion),
            Act::Vi(vi_action) => self.dispatch_vi_action(vi_action, clipboard),
            _ => return false,
        }
        true
    }

    fn start_and_resize_search(&mut self, direction: Direction) {
        self.start_search(direction);
        self.resize_top_or_bottom_line(self.ctx().len());
        self.mark_dirty();
    }

    fn dispatch_search_action(&mut self, action: &SearchAction, clipboard: &mut Clipboard) {
        let mut resize = true;
        match action {
            SearchAction::SearchConfirm => self.confirm_search(clipboard),
            SearchAction::SearchCancel => self.cancel_search(clipboard),
            SearchAction::SearchClear => {
                let dir = self.search_state.direction;
                self.cancel_search(clipboard);
                self.start_search(dir);
            }
            SearchAction::SearchFocusNext => self.advance_search_origin(self.search_state.direction),
            SearchAction::SearchFocusPrevious => {
                self.advance_search_origin(self.search_state.direction.opposite());
            }
            SearchAction::SearchDeleteWord => { self.search_pop_word(); resize = false; }
            SearchAction::SearchHistoryPrevious => { self.search_history_previous(); resize = false; }
            SearchAction::SearchHistoryNext => { self.search_history_next(); resize = false; }
        }
        if resize {
            self.resize_top_or_bottom_line(self.ctx().len());
        }
        self.mark_dirty();
    }

    fn apply_vi_motion(&mut self, motion: ViMotion) {
        let context = self.context_manager.current_mut();
        let mut terminal = context.terminal.lock();
        if terminal.mode().contains(Mode::VI) {
            terminal.vi_motion(motion);
        }
        if let Some(selection) = &terminal.selection {
            context.renderable_content.selection_range = selection.to_range(&terminal);
        }
        drop(terminal);
        context
            .renderable_content
            .pending_update
            .set_terminal_damage(terminal_backend::event::TerminalDamage::Full);
        self.mark_dirty();
    }

    fn dispatch_vi_action(&mut self, action: &ViAction, clipboard: &mut Clipboard) {
        match action {
            ViAction::CenterAroundViCursor => {
                let context = self.context_manager.current_mut();
                let mut terminal = context.terminal.lock();
                let target = -(terminal.display_offset() as i32)
                    + terminal.grid.screen_lines() as i32 / 2
                    - 1;
                let scroll_lines = target - terminal.vi_mode_cursor.pos.row.0;
                terminal.scroll_display(Scroll::Delta(scroll_lines));
            }
            ViAction::ToggleNormalSelection => {
                self.toggle_selection(SelectionType::Simple, Side::Left, clipboard);
            }
            ViAction::ToggleLineSelection => {
                self.toggle_selection(SelectionType::Lines, Side::Left, clipboard);
            }
            ViAction::ToggleBlockSelection => {
                self.toggle_selection(SelectionType::Block, Side::Left, clipboard);
            }
            ViAction::ToggleSemanticSelection => {
                self.toggle_selection(SelectionType::Semantic, Side::Left, clipboard);
            }
        }
        self.context_manager
            .current_mut()
            .renderable_content
            .pending_update
            .set_terminal_damage(terminal_backend::event::TerminalDamage::Full);
        self.mark_dirty();
    }

    pub(super) fn dispatch_scroll_or_window_action(&mut self, action: &Act) -> bool {
        if self.dispatch_scroll_action(action) {
            return true;
        }
        match action {
            Act::ClearHistory => {
                self.context_manager.current_mut().terminal.lock().clear_saved_history();
                self.mark_dirty();
            }
            Act::ConfigEditor => self.context_manager.switch_to_settings(),
            Act::WindowCreateNew => self.context_manager.create_new_window(),
            Act::ToggleQuake => self.context_manager.toggle_quake(),
            Act::Quit => self.context_manager.quit(),
            Act::IncreaseFontSize => self.change_font_size(FontSizeAction::Increase),
            Act::DecreaseFontSize => self.change_font_size(FontSizeAction::Decrease),
            Act::ResetFontSize => self.change_font_size(FontSizeAction::Reset),
            Act::ToggleFullscreen => self.context_manager.toggle_full_screen(),
            Act::ToggleAppearanceTheme => self.context_manager.toggle_appearance_theme(),
            Act::OpenCommandPalette => {
                if !self.renderer.command_palette.is_enabled() {
                    self.renderer.command_palette.set_enabled(true);
                    self.mark_dirty();
                }
            }
            Act::Minimize => self.context_manager.minimize(),
            Act::Hide => self.context_manager.hide(),
            #[cfg(target_os = "macos")]
            Act::HideOtherApplications => self.context_manager.hide_other_apps(),
            _ => return false,
        }
        true
    }

    fn dispatch_scroll_action(&mut self, action: &Act) -> bool {
        let current = self.context_manager.current_mut();
        let rtid = current.rich_text_id;
        let mut terminal = current.terminal.lock();
        let lines = terminal.grid.screen_lines() as i32;
        let half = lines / 2;
        match action {
            Act::ScrollToPrevPrompt => terminal.scroll_to_prompt(false),
            Act::ScrollToNextPrompt => terminal.scroll_to_prompt(true),
            Act::ScrollPageUp => scroll_with_vi(&mut terminal, lines, Scroll::PageUp),
            Act::ScrollPageDown => scroll_with_vi(&mut terminal, -lines, Scroll::PageDown),
            Act::ScrollHalfPageUp => scroll_with_vi(&mut terminal, half, Scroll::Delta(half)),
            Act::ScrollHalfPageDown => scroll_with_vi(&mut terminal, -half, Scroll::Delta(-half)),
            Act::ScrollToTop => {
                terminal.scroll_display(Scroll::Top);
                terminal.vi_mode_cursor.pos.row = terminal.grid.topmost_line();
                terminal.vi_motion(ViMotion::FirstOccupied);
            }
            Act::ScrollToBottom => {
                terminal.scroll_display(Scroll::Bottom);
                terminal.vi_mode_cursor.pos.row = terminal.grid.bottommost_line();
                terminal.vi_motion(ViMotion::FirstOccupied);
                terminal.vi_motion(ViMotion::FirstOccupied);
            }
            Act::Scroll(delta) => terminal.scroll_display(Scroll::Delta(*delta)),
            _ => return false,
        }
        drop(terminal);
        self.renderer.scrollbar.notify_scroll(rtid);
        self.mark_dirty();
        true
    }
}

fn scroll_with_vi(
    terminal: &mut terminal_backend::crosswords::Crosswords<terminal_backend::event::EventProxy>,
    vi_delta: i32,
    scroll: Scroll,
) {
    terminal.vi_mode_cursor = terminal.vi_mode_cursor.scroll(terminal, vi_delta);
    terminal.scroll_display(scroll);
}
