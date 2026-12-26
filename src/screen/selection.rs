use crate::crosswords::{
    grid::Dimensions,
    pos::{Column, Pos, Side},
    Mode,
};
use crate::selection::{Selection, SelectionType};
use terminal_backend::clipboard::{Clipboard, ClipboardType};
use terminal_backend::event::ClickState;

use super::Screen;

impl Screen<'_> {
    pub fn copy_selection(&mut self, ty: ClipboardType, clipboard: &mut Clipboard) {
        let terminal = self.context_manager.current_mut().terminal.lock();
        let Some(text) = terminal.selection_to_string().filter(|s| !s.is_empty()) else {
            return;
        };
        drop(terminal);
        clipboard.set(ty, text);
    }

    pub fn copy_last_command_output(&mut self, clipboard: &mut Clipboard) {
        let terminal = self.context_manager.current_mut().terminal.lock();
        let text = terminal
            .last_command_output()
            .and_then(|output| terminal.command_output_text(&output))
            .filter(|s| !s.is_empty());
        drop(terminal);
        if let Some(text) = text {
            clipboard.set(ClipboardType::Clipboard, text);
        }
    }

    #[inline]
    pub fn select_all(&mut self) {
        let current = self.context_manager.current_mut();
        let mut terminal = current.terminal.lock();
        let start = Pos::new(terminal.grid.topmost_line(), Column(0));
        let end = Pos::new(terminal.grid.bottommost_line(), terminal.grid.last_column());
        let mut selection = Selection::new(SelectionType::Simple, start, Side::Left);
        selection.update(end, Side::Right);
        let selection_range = selection.to_range(&terminal);
        terminal.selection = Some(selection);
        drop(terminal);
        current.set_selection(selection_range);
        self.context_manager.request_render();
    }

    #[inline]
    pub fn clear_selection(&mut self) {
        self.context_manager
            .current_mut()
            .terminal
            .lock()
            .selection
            .take();
        self.context_manager.current_mut().set_selection(None);
    }

    #[inline]
    pub(super) fn start_selection(
        &mut self,
        ty: SelectionType,
        point: Pos,
        side: Side,
        clipboard: &mut Clipboard,
    ) {
        self.copy_selection(ClipboardType::Selection, clipboard);
        let current = self.context_manager.current_mut();
        let mut terminal = current.terminal.lock();
        let selection = Selection::new(ty, point, side);
        let selection_range = selection.to_range(&terminal);
        terminal.selection = Some(selection);
        drop(terminal);
        current.set_selection(selection_range);
        self.context_manager.request_render();
    }

    #[inline]
    pub(super) fn toggle_selection(
        &mut self,
        ty: SelectionType,
        side: Side,
        clipboard: &mut Clipboard,
    ) {
        let mut terminal = self.context_manager.current().terminal.lock();
        match &mut terminal.selection {
            Some(selection) if selection.ty == ty && !selection.is_empty() => {
                drop(terminal);
                self.clear_selection();
            }
            Some(selection) if !selection.is_empty() => {
                selection.ty = ty;
                drop(terminal);
                self.copy_selection(ClipboardType::Selection, clipboard);
            }
            _ => {
                let pos = terminal.vi_mode_cursor.pos;
                drop(terminal);
                self.start_selection(ty, pos, side, clipboard);
            }
        }
        let current = self.context_manager.current_mut();
        let mut terminal = current.terminal.lock();
        let Some(mut selection) = terminal.selection.take() else {
            return;
        };
        selection.include_all();
        current.renderable_content.selection_range = selection.to_range(&terminal);
        terminal.selection = Some(selection);
    }

    #[inline]
    pub fn update_selection(&mut self, mut pos: Pos, side: Side) {
        let is_search_active = self.search_active();
        let current = self.context_manager.current_mut();
        let mut terminal = current.terminal.lock();
        let Some(mut selection) = terminal.selection.take() else {
            return;
        };
        pos.row = std::cmp::min(pos.row, terminal.bottommost_line());
        selection.update(pos, side);
        if terminal.mode().contains(Mode::VI) && !is_search_active {
            terminal.vi_mode_cursor.pos = pos;
            selection.include_all();
        }
        let selection_range = selection.to_range(&terminal);
        terminal.selection = Some(selection);
        drop(terminal);
        current.set_selection(selection_range);
        self.context_manager.request_render();
    }

    #[inline]
    pub fn on_left_click(&mut self, point: Pos, clipboard: &mut Clipboard) {
        let side = self.mouse.square_side;
        match self.mouse.click_state {
            ClickState::Click => {
                if self.modifiers.state().shift_key() && !self.selection_is_empty() {
                    self.update_selection(point, side);
                } else {
                    self.clear_selection();
                    let ty = if self.modifiers.state().control_key() {
                        SelectionType::Block
                    } else {
                        SelectionType::Simple
                    };
                    self.start_selection(ty, point, side, clipboard);
                }
            }
            ClickState::DoubleClick => {
                self.start_selection(SelectionType::Semantic, point, side, clipboard);
            }
            ClickState::TripleClick => {
                self.start_selection(SelectionType::Lines, point, side, clipboard);
            }
            ClickState::None => (),
        }
        let mut terminal = self.context_manager.current_mut().terminal.lock();
        if terminal.mode().contains(Mode::VI) {
            terminal.vi_mode_cursor.pos = point;
        }
    }
}
