use crate::context::{next_rich_text_id, ContextManager};
use crate::renderer::utils::padding_top_from_config;
use terminal_backend::clipboard::Clipboard;
use terminal_backend::config::layout::Margin;
use terminal_backend::event::EventProxy;

use super::Screen;

impl Screen<'_> {
    #[inline]
    pub fn refresh_titles(&mut self) -> bool {
        let only_current = self.renderer.island.is_none();
        self.context_manager.mark_all_titles_dirty();
        self.context_manager.update_titles(only_current)
    }

    pub(super) fn switch_tab_with<F>(&mut self, switch: F) -> (usize, usize)
    where
        F: FnOnce(&mut ContextManager<EventProxy>),
    {
        let old_index = self.context_manager.current_index();
        switch(&mut self.context_manager);
        let new_index = self.context_manager.current_index();
        self.context_manager.switch_context_visibility(
            &mut self.sugarloaf,
            old_index,
            new_index,
        );
        (old_index, new_index)
    }

    pub(super) fn close_unfocused_tabs(&mut self) {
        if self.ctx().len() <= 1 {
            return;
        }
        self.context_manager.close_unfocused_tabs(&mut self.sugarloaf);
        if let Some(ref mut island) = self.renderer.island {
            island.dismiss_color_picker();
        }
        self.resize_top_or_bottom_line(1);
    }

    pub fn create_tab(&mut self, clipboard: &mut Clipboard) {
        let num_tabs = self.ctx().len();
        let old_index = self.context_manager.current_index();
        self.resize_top_or_bottom_line(num_tabs + 1);

        #[cfg(not(target_os = "macos"))]
        self.context_manager.contexts_mut()[old_index].update_dimensions(&self.sugarloaf);

        self.context_manager.add_context(true, next_rich_text_id());
        let new_index = self.context_manager.current_index();
        self.context_manager.switch_context_visibility(
            &mut self.sugarloaf,
            old_index,
            new_index,
        );
        self.cancel_search(clipboard);
        self.mark_dirty();
    }

    pub fn close_split_or_tab(&mut self, clipboard: &mut Clipboard) {
        if self.context_manager.current_grid_len() > 1 {
            self.clear_selection();
            self.context_manager.remove_current_grid(&mut self.sugarloaf);
            self.refresh_titles();
            self.mark_dirty();
        } else {
            self.close_tab(clipboard);
        }
    }

    pub fn close_tab(&mut self, clipboard: &mut Clipboard) {
        self.clear_selection();
        self.context_manager.close_current_context(&mut self.sugarloaf);
        if let Some(ref mut island) = self.renderer.island {
            island.dismiss_color_picker();
        }
        self.cancel_search(clipboard);
        if self.ctx().len() <= 1 {
            #[cfg(not(target_os = "macos"))]
            {
                self.resize_top_or_bottom_line(1);
                self.context_manager
                    .current_grid_mut()
                    .update_dimensions(&self.sugarloaf);
                self.mark_dirty();
            }
            return;
        }
        self.resize_top_or_bottom_line(self.ctx().len());
        self.mark_dirty();
    }

    pub fn resize_top_or_bottom_line(&mut self, num_tabs: usize) {
        let padding_y_top = padding_top_from_config(
            &self.renderer.navigation,
            self.renderer.margin.top,
            num_tabs,
            self.renderer.macos_use_unified_titlebar,
            self.renderer.decorations,
        );
        let scale = self.sugarloaf.scale_factor();
        let scaled_top = padding_y_top * scale;
        let scaled_bottom = self.renderer.margin.bottom * scale;

        let current_margin = self.context_manager.current_grid().scaled_margin;
        let current_dim = self.context_manager.current().dimension;
        if (current_margin.top == scaled_top && current_margin.bottom == scaled_bottom)
            || current_dim.font_size <= 0.0
        {
            return;
        }
        let s = self.sugarloaf.style_mut();
        s.font_size = current_dim.font_size;
        s.line_height = current_dim.line_height;

        for grid in self.context_manager.contexts_mut() {
            let m = grid.scaled_margin;
            grid.update_scaled_margin(Margin::new(scaled_top, m.right, scaled_bottom, m.left));
            grid.update_dimensions(&self.sugarloaf);
        }
        self.renderer.trail_cursor.snap();
    }
}
