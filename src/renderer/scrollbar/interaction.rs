use crate::renderer::scrollbar::draw::{
    compute_panel_thumb, draw_thumb, ThumbDraw, FADE_OUT_DELAY_MS, FADE_OUT_DURATION_MS,
    SCROLLBAR_WIDTH, TERMINAL_DEPTH, TERMINAL_ORDER,
};
use crate::renderer::scrollbar::{
    PanelScrollState, Scrollbar, ScrollbarDragState, ThumbGeometry,
};
use terminal_backend::sugarloaf::Sugarloaf;

const SCROLLBAR_HIT_WIDTH: f32 = 14.0;

impl Scrollbar {
    pub fn hit_test(
        &self,
        mouse: (f32, f32),
        state: &PanelScrollState,
        scale_factor: f32,
        grid_margin: (f32, f32),
    ) -> Option<(Option<f32>, ThumbGeometry)> {
        if !self.enabled || state.history_size == 0 {
            return None;
        }
        let (mouse_x, mouse_y) = mouse;
        let geom = compute_panel_thumb(state, scale_factor, grid_margin);
        let hit_x = geom.bar_x - (SCROLLBAR_HIT_WIDTH - SCROLLBAR_WIDTH) / 2.0;

        if mouse_x < hit_x || mouse_x > hit_x + SCROLLBAR_HIT_WIDTH {
            return None;
        }
        if mouse_y < geom.bar_y || mouse_y > geom.bar_y + geom.track_height {
            return None;
        }
        if mouse_y >= geom.thumb_y && mouse_y <= geom.thumb_y + geom.thumb_height {
            Some((Some(mouse_y - geom.thumb_y), geom))
        } else {
            Some((None, geom))
        }
    }

    pub fn start_drag(
        &mut self,
        rich_text_id: usize,
        grab_offset_y: Option<f32>,
        geom: &ThumbGeometry,
        history_size: usize,
    ) {
        self.drag_state = Some(ScrollbarDragState {
            rich_text_id,
            grab_offset_y: grab_offset_y.unwrap_or(geom.thumb_height / 2.0),
            bar_y: geom.bar_y,
            track_height: geom.track_height,
            thumb_height: geom.thumb_height,
            history_size,
        });
        self.notify_scroll(rich_text_id);
    }

    pub fn drag_update(&mut self, mouse_y: f32) -> Option<usize> {
        let state = self.drag_state?;
        let available = state.track_height - state.thumb_height;
        if available <= 0.0 {
            return Some(0);
        }
        let clamped = (mouse_y - state.grab_offset_y - state.bar_y).clamp(0.0, available);
        let scroll_ratio = 1.0 - (clamped / available);
        let display_offset =
            ((scroll_ratio * state.history_size as f32).round() as usize).min(state.history_size);

        self.notify_scroll(state.rich_text_id);
        Some(display_offset)
    }

    pub fn end_drag(&mut self) {
        if let Some(state) = self.drag_state.take() {
            self.notify_scroll(state.rich_text_id);
        }
    }

    pub fn render(
        &self,
        sugarloaf: &mut Sugarloaf,
        state: &PanelScrollState,
        scale_factor: f32,
        grid_margin: (f32, f32),
    ) {
        if !self.enabled || state.history_size == 0 {
            return;
        }
        let opacity = self.opacity_for(state.rich_text_id);
        if opacity <= 0.0 {
            return;
        }
        let geom = compute_panel_thumb(state, scale_factor, grid_margin);
        let dragging = self
            .drag_state
            .is_some_and(|d| d.rich_text_id == state.rich_text_id);
        draw_thumb(
            sugarloaf,
            ThumbDraw {
                x: geom.bar_x,
                y: geom.thumb_y,
                height: geom.thumb_height,
                opacity,
                dragging,
                depth: TERMINAL_DEPTH,
                order: TERMINAL_ORDER,
            },
        );
    }

    pub fn needs_redraw(&mut self) -> bool {
        if !self.enabled {
            return false;
        }
        if self.drag_state.is_some() {
            return true;
        }
        let deadline = FADE_OUT_DELAY_MS + FADE_OUT_DURATION_MS;
        self.last_scroll_times
            .retain(|(_, t)| t.elapsed().as_millis() < deadline);
        self.last_scroll_times
            .iter()
            .any(|(_, t)| t.elapsed().as_millis() >= FADE_OUT_DELAY_MS)
    }

    pub fn next_wake_in(&self) -> Option<std::time::Duration> {
        if !self.enabled || self.drag_state.is_some() {
            return None;
        }
        self.last_scroll_times
            .iter()
            .filter_map(|(_, t)| {
                let elapsed = t.elapsed().as_millis();
                (elapsed < FADE_OUT_DELAY_MS)
                    .then(|| std::time::Duration::from_millis((FADE_OUT_DELAY_MS - elapsed) as u64))
            })
            .min()
    }
}
