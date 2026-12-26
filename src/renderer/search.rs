use std::time::Instant;
use terminal_backend::sugarloaf::Sugarloaf;

mod draw;

pub(super) const OVERLAY_WIDTH: f32 = 320.0;
pub(super) const OVERLAY_HEIGHT: f32 = 36.0;
pub(super) const OVERLAY_MARGIN_TOP: f32 = 8.0;
pub(super) const OVERLAY_MARGIN_RIGHT: f32 = 8.0;
pub(super) const OVERLAY_PADDING_X: f32 = 10.0;
pub(super) const BUTTON_SIZE: f32 = 24.0;
pub(super) const BUTTON_GAP: f32 = 2.0;
pub(super) const BUTTONS_AREA_WIDTH: f32 = BUTTON_SIZE * 3.0 + BUTTON_GAP * 2.0;

/// Actions triggered by clicking search overlay buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchOverlayAction {
    Previous,
    Next,
    Close,
}

pub struct SearchOverlay {
    pub(super) active_search: Option<String>,
    pub(super) caret_blink_start: Instant,
    pub(super) hovered_button: Option<SearchOverlayAction>,
}

impl Default for SearchOverlay {
    fn default() -> Self {
        Self {
            active_search: None,
            caret_blink_start: Instant::now(),
            hovered_button: None,
        }
    }
}

impl SearchOverlay {
    #[inline]
    pub fn is_active(&self) -> bool {
        self.active_search.is_some()
    }

    #[inline]
    pub fn set_active_search(&mut self, active_search: Option<String>) {
        let was_active = self.active_search.is_some();
        self.active_search = active_search;
        if !was_active && self.active_search.is_some() {
            self.caret_blink_start = Instant::now();
        }
    }

    pub(super) fn overlay_rect(&self, window_width: f32, scale_factor: f32) -> (f32, f32, f32, f32) {
        let logical_width = window_width / scale_factor;
        let x = logical_width - OVERLAY_WIDTH - OVERLAY_MARGIN_RIGHT;
        (x, OVERLAY_MARGIN_TOP, OVERLAY_WIDTH, OVERLAY_HEIGHT)
    }

    pub(super) fn button_rects(
        &self,
        rect: (f32, f32, f32, f32),
    ) -> [(f32, f32, f32, f32); 3] {
        let (ox, oy, ow, oh) = rect;
        let buttons_x = ox + ow - OVERLAY_PADDING_X - BUTTONS_AREA_WIDTH;
        let button_y = oy + (oh - BUTTON_SIZE) / 2.0;
        let step = BUTTON_SIZE + BUTTON_GAP;
        [
            (buttons_x, button_y, BUTTON_SIZE, BUTTON_SIZE),
            (buttons_x + step, button_y, BUTTON_SIZE, BUTTON_SIZE),
            (buttons_x + step * 2.0, button_y, BUTTON_SIZE, BUTTON_SIZE),
        ]
    }

    /// Hit-test a mouse click. Returns Some(action) if a button was clicked.
    /// Returns Err(()) if clicked outside the overlay entirely.
    pub fn hit_test(
        &self,
        mouse_x: f32,
        mouse_y: f32,
        window_width: f32,
        scale_factor: f32,
    ) -> Result<Option<SearchOverlayAction>, ()> {
        if !self.is_active() {
            return Err(());
        }
        let rect = self.overlay_rect(window_width, scale_factor);
        if !draw::point_in_rect((mouse_x, mouse_y), rect) {
            return Err(());
        }
        let buttons = self.button_rects(rect);
        Ok(draw::button_at((mouse_x, mouse_y), &buttons))
    }

    /// Update hover state based on mouse position. Returns true if changed.
    pub fn hover(
        &mut self,
        mouse_x: f32,
        mouse_y: f32,
        window_width: f32,
        scale_factor: f32,
    ) -> bool {
        if !self.is_active() {
            return false;
        }
        let rect = self.overlay_rect(window_width, scale_factor);
        let buttons = self.button_rects(rect);
        let new_hover = draw::button_at((mouse_x, mouse_y), &buttons);
        if new_hover != self.hovered_button {
            self.hovered_button = new_hover;
            return true;
        }
        false
    }

    pub fn render(&mut self, sugarloaf: &mut Sugarloaf, dimensions: (f32, f32, f32)) {
        if !self.is_active() {
            return;
        }
        draw::draw_overlay(sugarloaf, self, dimensions);
    }
}
