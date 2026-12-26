mod drag;
mod draw;
mod layout;
mod picker;
mod picker_render;
mod progress;
mod progress_render;
mod remap;
mod render;
#[cfg(test)]
mod tests_drag;
#[cfg(test)]
mod tests_layout;
#[cfg(test)]
mod tests_progress;

pub use draw::close_button_hit;
pub use layout::{tab_strip_layout, TabStripLayout, ISLAND_HEIGHT};
pub use progress::PROGRESS_BAR_TIMEOUT;

use crate::context::ContextManager;
use crate::renderer::helpers::spring::Spring;
use drag::TabDrag;
use rustc_hash::FxHashMap;
use std::time::Instant;
use terminal_backend::event::{EventProxy, ProgressState};

pub struct Island {
    pub hide_if_single: bool,
    pub max_tab_width: f32,
    pub inactive_text_color: [f32; 4],
    pub active_text_color: [f32; 4],
    pub(crate) progress_state: Option<ProgressState>,
    pub(crate) progress_value: Option<u8>,
    pub(crate) progress_started_at: Option<Instant>,
    pub(crate) progress_last_seen: Option<Instant>,
    pub(crate) progress_exiting: bool,
    pub(crate) progress_len_target: f32,
    pub(crate) progress_len: Spring,
    pub(crate) progress_x: Spring,
    pub(crate) progress_last_frame: Instant,
    pub progress_bar_color: [f32; 4],
    pub progress_bar_error_color: [f32; 4],
    pub(crate) color_picker_tab: Option<usize>,
    pub(crate) rename_input: String,
    pub(crate) rename_caret_time: Instant,
    pub(crate) drag: Option<TabDrag>,
    pub(crate) slide_springs: FxHashMap<usize, Spring>,
    pub(crate) last_anim_frame: Instant,
    pub(crate) close_hover: bool,
}

impl Island {
    pub fn new(
        inactive_text_color: [f32; 4],
        active_text_color: [f32; 4],
        hide_if_single: bool,
        max_tab_width: f32,
    ) -> Self {
        Self {
            hide_if_single,
            max_tab_width,
            inactive_text_color,
            active_text_color,
            progress_state: None,
            progress_value: None,
            progress_started_at: None,
            progress_last_seen: None,
            progress_exiting: false,
            progress_len_target: 0.0,
            progress_len: Spring::new(),
            progress_x: Spring::new(),
            progress_last_frame: Instant::now(),
            progress_bar_color: [0.3, 0.6, 1.0, 1.0],
            progress_bar_error_color: [1.0, 0.3, 0.3, 1.0],
            color_picker_tab: None,
            rename_input: String::new(),
            rename_caret_time: Instant::now(),
            drag: None,
            slide_springs: FxHashMap::default(),
            last_anim_frame: Instant::now(),
            close_hover: false,
        }
    }

    pub fn set_close_hover(&mut self, hover: bool) -> bool {
        let changed = self.close_hover != hover;
        self.close_hover = hover;
        changed
    }

    pub fn update_colors(
        &mut self,
        inactive_text_color: [f32; 4],
        active_text_color: [f32; 4],
    ) {
        self.inactive_text_color = inactive_text_color;
        self.active_text_color = active_text_color;
    }

    pub fn needs_redraw(&self) -> bool {
        self.progress_animating() || !self.slide_springs.is_empty()
    }

    pub(crate) fn get_title_for_tab(
        &self,
        context_manager: &ContextManager<EventProxy>,
        tab_index: usize,
    ) -> String {
        context_manager.displayed_title_for_tab(tab_index)
    }
}
