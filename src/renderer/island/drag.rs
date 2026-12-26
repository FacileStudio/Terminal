use super::layout::TabStripLayout;
use super::Island;
use crate::renderer::helpers::spring::Spring;

pub(crate) const DRAG_THRESHOLD: f32 = 4.0;
pub(crate) const DRAG_ANIMATION_LENGTH: f32 = 0.15;
pub(crate) const DRAG_MAX_DT: f32 = 0.05;

pub(crate) struct TabDrag {
    pub tab_index: usize,
    pub press_x: f32,
    pub grab_offset: f32,
    pub current_x: f32,
    pub started: bool,
}

impl Island {
    pub fn start_drag(&mut self, tab_index: usize, grab_offset: f32, x: f32) {
        self.drag = Some(TabDrag {
            tab_index,
            press_x: x,
            grab_offset,
            current_x: x,
            started: false,
        });
    }

    pub fn update_drag(&mut self, x: f32) -> bool {
        match self.drag.as_mut() {
            Some(drag) => {
                drag.current_x = x;
                if !drag.started && (x - drag.press_x).abs() > DRAG_THRESHOLD {
                    drag.started = true;
                }
                drag.started
            }
            None => false,
        }
    }

    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub fn drag_index(&self) -> Option<usize> {
        self.drag.as_ref().filter(|d| d.started).map(|d| d.tab_index)
    }

    pub(crate) fn drag_floating_left(&self, layout: &TabStripLayout) -> Option<f32> {
        let drag = self.drag.as_ref().filter(|d| d.started)?;
        let left = drag.current_x - drag.grab_offset;
        let max_left = layout.left_margin + (layout.tabs_width - layout.tab_width).max(0.0);
        Some(left.clamp(layout.left_margin, max_left))
    }

    pub fn drag_center(&self, layout: &TabStripLayout) -> Option<f32> {
        self.drag_floating_left(layout)
            .map(|left| left + layout.tab_width / 2.0)
    }

    pub fn end_drag(&mut self, layout: &TabStripLayout) {
        if let (Some(floating_left), Some(drag)) = (
            self.drag_floating_left(layout),
            self.drag.as_ref().filter(|d| d.started),
        ) {
            let slot_x = layout.left_margin + drag.tab_index as f32 * layout.tab_width;
            let offset = floating_left - slot_x;
            if offset.abs() > 0.01 {
                let spring = self.slide_springs.entry(drag.tab_index).or_insert_with(Spring::new);
                spring.position = offset;
            }
        }
        self.drag = None;
    }

    pub fn cancel_drag(&mut self) {
        self.drag = None;
    }
}
