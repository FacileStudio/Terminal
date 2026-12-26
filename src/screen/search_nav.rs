use crate::crosswords::{
    grid::{Dimensions, Scroll},
    pos::Side,
    Mode,
};
use terminal_backend::crosswords::pos::{Boundary, Direction};

use super::Screen;

impl Screen<'_> {
    #[inline]
    pub(super) fn search_pop_word(&mut self) {
        if let Some(regex) = self.search_state.regex_mut() {
            *regex = regex.trim_end().to_owned();
            regex.truncate(regex.rfind(' ').map_or(0, |i| i + 1));
            self.update_search();
        }
    }

    #[inline]
    pub(super) fn search_history_previous(&mut self) {
        let Some(index) = &mut self.search_state.history_index else {
            return;
        };
        if *index + 1 >= self.search_state.history.len() {
            return;
        }
        *index += 1;
        self.update_search();
    }

    #[inline]
    pub(super) fn search_history_next(&mut self) {
        let Some(index) = &mut self.search_state.history_index else {
            return;
        };
        if *index == 0 {
            return;
        }
        *index -= 1;
        self.update_search();
    }

    #[inline]
    pub(super) fn advance_search_origin(&mut self, direction: Direction) {
        if let Some(focused_match) = &self.search_state.focused_match {
            let mut terminal = self.context_manager.current_mut().terminal.lock();
            let new_origin = match direction {
                Direction::Right => focused_match.end().add(&*terminal, Boundary::None, 1),
                Direction::Left => focused_match.start().sub(&*terminal, Boundary::None, 1),
            };
            terminal.scroll_to_pos(new_origin);
            self.search_state.display_offset_delta = 0;
            self.search_state.origin = new_origin;
        }
        let prev_dir = std::mem::replace(&mut self.search_state.direction, direction);
        self.goto_match(None);
        self.search_state.direction = prev_dir;
        self.anchor_origin_to_focused_match();
    }

    fn anchor_origin_to_focused_match(&mut self) {
        let Some(focused_match) = &self.search_state.focused_match else {
            return;
        };
        let new_origin = match self.search_state.direction {
            Direction::Right => *focused_match.start(),
            Direction::Left => *focused_match.end(),
        };
        let mut terminal = self.context_manager.current_mut().terminal.lock();
        let old_offset = terminal.display_offset() as i32;
        terminal.scroll_to_pos(new_origin);
        let new_offset = terminal.display_offset() as i32;
        self.search_state.display_offset_delta = new_offset - old_offset;
        terminal.scroll_display(Scroll::Delta(-self.search_state.display_offset_delta));
        self.search_state.origin = new_origin;
    }

    pub(super) fn goto_match(&mut self, mut limit: Option<usize>) {
        let Some(dfas) = &mut self.search_state.dfas else {
            return;
        };
        let mut should_reset = false;
        {
            let mut terminal = self.context_manager.current_mut().terminal.lock();
            limit = limit.filter(|&l| l <= terminal.total_lines());
            let clamped = self.search_state.origin.grid_clamp(&*terminal, Boundary::Grid);
            let dir = self.search_state.direction;
            match terminal.search_next(dfas, clamped, dir, Side::Left, limit) {
                Some(regex_match) => {
                    let old_offset = terminal.display_offset() as i32;
                    if terminal.mode().contains(Mode::VI) {
                        terminal.vi_goto_pos(*regex_match.start());
                    } else {
                        terminal.scroll_to_pos(*regex_match.start());
                    }
                    self.search_state.focused_match = Some(regex_match);
                    let delta = old_offset - terminal.display_offset() as i32;
                    self.search_state.display_offset_delta += delta;
                }
                None if limit.is_none() => should_reset = true,
                None => self.search_state.focused_match = None,
            }
        }
        if should_reset {
            self.search_reset_state();
        }
    }
}
