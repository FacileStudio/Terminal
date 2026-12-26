use crate::crosswords::{
    grid::{Dimensions, Scroll},
    pos::{Column, Pos, Side},
    Mode,
};
use crate::selection::SelectionType;
use terminal_backend::clipboard::{Clipboard, ClipboardType};
use terminal_backend::crosswords::pos::{Direction, Line};
use terminal_backend::crosswords::search::RegexSearch;

use super::Screen;

const MAX_SEARCH_WHILE_TYPING: Option<usize> = Some(1000);
const MAX_SEARCH_HISTORY_SIZE: usize = 255;

impl Screen<'_> {
    #[inline]
    pub fn search_active(&self) -> bool {
        self.search_state.history_index.is_some()
    }

    #[inline]
    pub(super) fn start_search(&mut self, direction: Direction) {
        if self.search_state.history.front().is_none_or(|r| !r.is_empty()) {
            self.search_state.history.push_front(String::new());
            self.search_state.history.truncate(MAX_SEARCH_HISTORY_SIZE);
        }
        self.search_state.history_index = Some(0);
        self.search_state.direction = direction;
        self.search_state.focused_match = None;

        let terminal = self.context_manager.current().terminal.lock();
        if terminal.mode().contains(Mode::VI) {
            self.search_state.origin = terminal.vi_mode_cursor.pos;
            self.search_state.display_offset_delta = 0;
            if terminal.grid.cursor.pos.row + 1 == terminal.screen_lines() {
                self.search_state.origin.row -= 1;
            }
        } else {
            let top = Line(-(terminal.grid.display_offset() as i32)) - 1;
            let bottom = top + terminal.bottommost_line();
            self.search_state.origin = match direction {
                Direction::Right => Pos::new(top, Column(0)),
                Direction::Left => Pos::new(bottom, terminal.last_column()),
            };
        }
        drop(terminal);
        self.mark_dirty();
    }

    #[inline]
    pub(super) fn confirm_search(&mut self, clipboard: &mut Clipboard) {
        if !self.get_mode().contains(Mode::VI) {
            self.cancel_search(clipboard);
            return;
        }
        self.exit_search();
    }

    #[inline]
    pub(super) fn cancel_search(&mut self, clipboard: &mut Clipboard) {
        if self.get_mode().contains(Mode::VI) {
            self.search_reset_state();
        } else if let Some(focused_match) = &self.search_state.focused_match {
            let start = *focused_match.start();
            let end = *focused_match.end();
            self.start_selection(SelectionType::Simple, start, Side::Left, clipboard);
            self.update_selection(end, Side::Right);
            self.copy_selection(ClipboardType::Selection, clipboard);
        }
        self.search_state.dfas = None;
        self.exit_search();
        self.update_hint_state();
    }

    pub(super) fn exit_search(&mut self) {
        self.search_state.history_index = None;
        self.search_state.focused_match = None;
        self.mark_dirty();
    }

    #[inline]
    pub(super) fn search_input(&mut self, c: char) {
        match self.search_state.history_index {
            Some(0) => (),
            Some(index) => {
                self.search_state.history[0] = self.search_state.history[index].clone();
                self.search_state.history_index = Some(0);
            }
            None => return,
        }
        let regex = &mut self.search_state.history[0];
        match c {
            '\x08' | '\x7f' => {
                let _ = regex.pop();
            }
            ' '..='~' | '\u{a0}'..='\u{10ffff}' => regex.push(c),
            _ => return,
        }
        if !self.get_mode().contains(Mode::VI) {
            self.context_manager.current_mut().set_selection(None);
        }
        self.update_search();
        self.mark_dirty();
    }

    pub(super) fn update_search(&mut self) {
        let Some(regex) = self.search_state.regex() else {
            return;
        };
        if regex.is_empty() {
            self.search_reset_state();
            self.search_state.dfas = None;
        } else {
            self.search_state.dfas = RegexSearch::new(regex).ok();
            self.goto_match(MAX_SEARCH_WHILE_TYPING);
        }
    }

    pub(super) fn search_reset_state(&mut self) {
        self.search_state.focused_match = None;
        if !self.get_mode().contains(Mode::VI) {
            return;
        }
        {
            let mut terminal = self.context_manager.current_mut().terminal.lock();
            terminal.vi_mode_cursor.pos = self.search_state.origin;
            terminal.scroll_display(Scroll::Delta(self.search_state.display_offset_delta));
        }
        self.search_state.display_offset_delta = 0;
    }
}
