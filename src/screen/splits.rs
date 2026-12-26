use crate::context::next_rich_text_id;

use super::Screen;

impl Screen<'_> {
    pub fn split_right_with_config(&mut self, config: terminal_backend::config::Config) {
        let rich_text_id = next_rich_text_id();
        self.context_manager
            .split_from_config(rich_text_id, false, config);
        self.refresh_titles();
        self.mark_dirty();
    }

    pub fn split_right(&mut self) {
        let rich_text_id = next_rich_text_id();
        self.context_manager.split(rich_text_id, false);
        self.refresh_titles();
        self.mark_dirty();
    }

    pub fn split_down(&mut self) {
        let rich_text_id = next_rich_text_id();
        self.context_manager.split(rich_text_id, true);
        self.refresh_titles();
        self.mark_dirty();
    }

    pub fn move_divider_up(&mut self) {
        if self.context_manager.move_divider_up(20.0) {
            self.mark_dirty();
            self.renderer.trail_cursor.snap();
        }
    }

    pub fn move_divider_down(&mut self) {
        if self.context_manager.move_divider_down(20.0) {
            self.mark_dirty();
            self.renderer.trail_cursor.snap();
        }
    }

    pub fn move_divider_left(&mut self) {
        if self.context_manager.move_divider_left(40.0) {
            self.mark_dirty();
            self.renderer.trail_cursor.snap();
        }
    }

    pub fn move_divider_right(&mut self) {
        if self.context_manager.move_divider_right(40.0) {
            self.mark_dirty();
            self.renderer.trail_cursor.snap();
        }
    }
}
