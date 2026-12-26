use crate::crosswords::grid::Scroll;

use super::Screen;

struct ScrollbarHit {
    rich_text_id: usize,
    history_size: usize,
    grab_offset: Option<f32>,
    geom: crate::renderer::scrollbar::ThumbGeometry,
}

impl Screen<'_> {
    fn hit_test_scrollbar(&self) -> Option<ScrollbarHit> {
        let scale = self.sugarloaf.scale_factor();
        let mouse = (self.mouse.x as f32 / scale, self.mouse.y as f32 / scale);
        let grid = self.context_manager.current_grid();
        let grid_margin = (grid.scaled_margin.left, grid.scaled_margin.top);
        let item = grid.current_item()?;
        let rich_text_id = item.context().rich_text_id;
        let state = {
            let terminal = item.context().terminal.lock();
            crate::renderer::scrollbar::PanelScrollState {
                rich_text_id,
                panel_rect: item.layout_rect,
                display_offset: terminal.display_offset(),
                history_size: terminal.history_size(),
                screen_lines: terminal.screen_lines(),
            }
        };
        let (grab_offset, geom) =
            self.renderer.scrollbar.hit_test(mouse, &state, scale, grid_margin)?;
        Some(ScrollbarHit {
            rich_text_id,
            history_size: state.history_size,
            grab_offset,
            geom,
        })
    }

    pub fn handle_scrollbar_click(&mut self) -> bool {
        let Some(hit) = self.hit_test_scrollbar() else {
            return false;
        };
        let mouse_y = self.mouse.y as f32 / self.sugarloaf.scale_factor();
        self.renderer.scrollbar.start_drag(
            hit.rich_text_id,
            hit.grab_offset,
            &hit.geom,
            hit.history_size,
        );
        if hit.grab_offset.is_none() {
            if let Some(new_offset) = self.renderer.scrollbar.drag_update(mouse_y) {
                let mut terminal = self.context_manager.current_mut().terminal.lock();
                let delta = new_offset as i32 - terminal.display_offset() as i32;
                terminal.scroll_display(Scroll::Delta(delta));
            }
        }
        self.mark_dirty();
        true
    }

    pub fn handle_scrollbar_drag(&mut self, mouse_y: f32) -> bool {
        if !self.renderer.scrollbar.is_dragging() {
            return false;
        }
        if let Some(new_offset) = self.renderer.scrollbar.drag_update(mouse_y) {
            let mut terminal = self.context_manager.current_mut().terminal.lock();
            let delta = new_offset as i32 - terminal.display_offset() as i32;
            if delta != 0 {
                terminal.scroll_display(Scroll::Delta(delta));
            }
            drop(terminal);
            self.mark_dirty();
        }
        true
    }

    pub fn handle_scrollbar_release(&mut self) {
        self.renderer.scrollbar.end_drag();
    }

    pub fn is_hovering_scrollbar(&self) -> bool {
        self.renderer.scrollbar.is_enabled() && self.hit_test_scrollbar().is_some()
    }
}
