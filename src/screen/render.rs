use crate::context::renderable::WindowUpdate;
use terminal_backend::event::TerminalDamage;
use terminal_backend::selection::SelectionRange;

use super::render_grid::{emit_panel_grids, GridEmitContext};
use super::render_panel::{collect_panel_frames, return_panel_buffers};
use super::Screen;

impl Screen<'_> {
    pub(crate) fn render_welcome(&mut self) {
        crate::router::routes::welcome::screen(
            &mut self.sugarloaf,
            &self.context_manager.current().dimension,
        );
        self.sugarloaf.render();
    }

    pub(crate) fn render(&mut self) -> Option<WindowUpdate> {
        self.update_close_button_hover(self.mouse.x, self.mouse.y);
        if self.renderer.is_window_focused {
            self.context_manager.clear_current_bell();
        }
        let is_search_active = self.sync_search_highlight_damage();
        let search_dfas = is_search_active.then(|| self.search_state.dfas_mut());
        let (window_update, any_panel_dirty) =
            self.renderer
                .run(&mut self.sugarloaf, &mut self.context_manager, search_dfas);

        self.draw_cursor_overlays();
        let has_animation = self.renderer.needs_redraw();
        self.render_and_present_panels(any_panel_dirty || has_animation);
        self.schedule_post_render_updates(has_animation);
        window_update
    }

    fn damage_match_rows<'a>(&mut self, matches: impl Iterator<Item = &'a terminal_backend::crosswords::search::Match>) {
        let current = self.context_manager.current_mut();
        let mut terminal = current.terminal.lock();
        for m in matches {
            terminal.damage_range_rows(&SelectionRange::new(*m.start(), *m.end(), false));
        }
        drop(terminal);
        current
            .renderable_content
            .pending_update
            .set_terminal_damage(TerminalDamage::Partial);
    }

    fn sync_search_highlight_damage(&mut self) -> bool {
        if !self.search_active() {
            self.renderer.set_active_search(None);
            if let Some(last) = self.last_focused_match.take() {
                self.damage_match_rows(std::iter::once(&last));
            }
            return false;
        }
        if let Some(idx) = self.search_state.history_index {
            self.renderer
                .set_active_search(self.search_state.history.get(idx).cloned());
        }
        let focused = self.search_state.focused_match.clone();
        if focused != self.last_focused_match {
            let prev = std::mem::replace(&mut self.last_focused_match, focused.clone());
            self.damage_match_rows(prev.iter().chain(focused.iter()));
        }
        self.context_manager
            .current_mut()
            .renderable_content
            .pending_update
            .set_dirty();
        true
    }

    fn draw_cursor_overlays(&mut self) {
        let scale = self.sugarloaf.scale_factor();
        if self.renderer.custom_mouse_cursor {
            crate::renderer::custom_cursor::draw(
                &mut self.sugarloaf, self.mouse.x as f32, self.mouse.y as f32, scale,
            );
        }
        if !self.renderer.trail_cursor_enabled {
            return;
        }
        self.draw_trail_cursor(scale);
    }

    fn draw_trail_cursor(&mut self, scale: f32) {
        let grid = self.context_manager.current_grid();
        let margin = grid.get_scaled_margin();
        let Some(item) = grid.current_item() else {
            return;
        };
        let (cell_w, cell_h) = (
            item.val.dimension.cell.cell_width as f32,
            item.val.dimension.cell.cell_height as f32,
        );
        let current = self.context_manager.current();
        let cursor = &current.renderable_content.cursor;
        let px_x = item.layout_rect[0] + margin.left + cursor.pos.col.0 as f32 * cell_w;
        let px_y = item.layout_rect[1] + margin.top + cursor.pos.row.0.max(0) as f32 * cell_h;
        self.renderer.trail_cursor.update(
            (px_x, px_y),
            (cell_w, cell_h),
            cursor.content,
            (cursor.is_visible(), current.route_id),
        );
        let color = self.renderer.cursor_color(
            &current.renderable_content.term_colors,
            current.renderable_content.is_vi_mode,
        );
        self.renderer.trail_cursor.draw(&mut self.sugarloaf, scale, color);
    }

    fn render_and_present_panels(&mut self, should_present: bool) {
        let (scaled_margin, mut panels) = collect_panel_frames(self);
        for p in &panels {
            self.ensure_grid(p.route_id, p.cols, p.rows);
        }
        let mut ctx = GridEmitContext {
            scaled_margin,
            window_size: self.sugarloaf.window_size(),
            font_library: self.sugarloaf.font_library().clone(),
            input_colorspace: self.sugarloaf.input_colorspace(),
            renderer: &self.renderer,
            rasterizer: &mut self.grid_rasterizer,
            last_preedit_row: &mut self.last_preedit_row,
        };
        let mut frame_grids = emit_panel_grids(&mut self.grids, &mut panels, &mut ctx);
        let frame_dropped = if should_present {
            if frame_grids.is_empty() { self.sugarloaf.render(); } else { self.sugarloaf.render_with_grids(&mut frame_grids); }
            self.sugarloaf.take_frame_dropped()
        } else {
            self.sugarloaf.discard_frame();
            false
        };
        drop(frame_grids);
        if frame_dropped {
            self.mark_dirty();
            self.context_manager.request_render();
        }
        return_panel_buffers(&mut self.context_manager, &mut panels);
    }

    fn schedule_post_render_updates(&mut self, has_animation: bool) {
        if has_animation {
            self.mark_dirty();
        }
        if let Some(wake_in) = self.renderer.scrollbar.next_wake_in() {
            self.context_manager
                .schedule_render_on_route(wake_in.as_millis() as u64);
        }
        if self.renderer.is_window_focused
            && self.selection_is_empty()
            && self
                .context_manager
                .current()
                .renderable_content
                .has_blinking_enabled
        {
            self.context_manager
                .blink_cursor(self.renderer.config_blinking_interval);
        }
    }
}
