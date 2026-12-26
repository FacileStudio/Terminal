mod draw;
mod interaction;
#[cfg(test)]
mod tests;

pub use draw::{
    compute_thumb, draw_thumb, opacity_from_last_scroll, ThumbDraw, SCROLLBAR_MARGIN,
    SCROLLBAR_WIDTH,
};

use std::time::Instant;

pub struct ThumbGeometry {
    pub(crate) bar_x: f32,
    pub(crate) bar_y: f32,
    pub(crate) track_height: f32,
    pub(crate) thumb_y: f32,
    pub(crate) thumb_height: f32,
}

#[derive(Clone, Copy)]
pub struct ScrollbarDragState {
    pub rich_text_id: usize,
    pub(crate) grab_offset_y: f32,
    pub(crate) bar_y: f32,
    pub(crate) track_height: f32,
    pub(crate) thumb_height: f32,
    pub(crate) history_size: usize,
}

#[derive(Clone, Copy)]
pub struct PanelScrollState {
    pub rich_text_id: usize,
    pub panel_rect: [f32; 4],
    pub display_offset: usize,
    pub history_size: usize,
    pub screen_lines: usize,
}

pub struct Scrollbar {
    pub(crate) enabled: bool,
    pub(crate) last_scroll_times: Vec<(usize, Instant)>,
    pub drag_state: Option<ScrollbarDragState>,
    pub(crate) panel_states: Vec<PanelScrollState>,
}

impl Scrollbar {
    pub fn new(enabled: bool) -> Self {
        Scrollbar {
            enabled,
            last_scroll_times: Vec::new(),
            drag_state: None,
            panel_states: Vec::new(),
        }
    }

    pub fn clear_panel_states(&mut self) {
        self.panel_states.clear();
    }

    pub fn push_panel_state(&mut self, state: PanelScrollState) {
        self.panel_states.push(state);
    }

    pub fn panel_states(&self) -> &[PanelScrollState] {
        &self.panel_states
    }

    #[inline]
    pub fn notify_scroll(&mut self, rich_text_id: usize) {
        if !self.enabled {
            return;
        }
        let now = Instant::now();
        if let Some(entry) = self
            .last_scroll_times
            .iter_mut()
            .find(|(id, _)| *id == rich_text_id)
        {
            entry.1 = now;
        } else {
            self.last_scroll_times.push((rich_text_id, now));
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn is_dragging(&self) -> bool {
        self.drag_state.is_some()
    }

    pub(crate) fn opacity_for(&self, rich_text_id: usize) -> f32 {
        let dragging = self
            .drag_state
            .is_some_and(|d| d.rich_text_id == rich_text_id);
        let last_scroll = self
            .last_scroll_times
            .iter()
            .find(|(id, _)| *id == rich_text_id)
            .map(|(_, t)| *t);
        opacity_from_last_scroll(last_scroll, dragging)
    }
}
