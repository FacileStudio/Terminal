use terminal_backend::error::{RioError, RioErrorLevel};
use terminal_backend::sugarloaf::Sugarloaf;

mod draw;

/// Actions triggered by clicking assistant overlay buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssistantOverlayAction {
    Close,
    OpenDocs,
}

#[derive(Default)]
pub struct AssistantOverlay {
    pub(super) error: Option<RioError>,
    pub(super) hovered_button: Option<AssistantOverlayAction>,
    pub(super) link_button_width: f32,
}

impl AssistantOverlay {
    #[inline]
    pub fn is_active(&self) -> bool {
        self.error.is_some()
    }

    /// Whether the active toast is a hard error. Errors are modal
    /// (keys and IME blocked, Enter dismisses); warnings render but
    /// must never block input over a working terminal.
    #[inline]
    pub fn is_error(&self) -> bool {
        self.error
            .as_ref()
            .is_some_and(|error| error.level == RioErrorLevel::Error)
    }

    #[inline]
    pub fn set_error(&mut self, error: RioError) {
        self.error = Some(error);
    }

    #[inline]
    pub fn clear(&mut self) {
        self.error = None;
    }

    #[inline]
    pub fn hovered_button(&self) -> Option<AssistantOverlayAction> {
        self.hovered_button
    }

    /// Hit-test a mouse click. Returns Some(action) if a button was clicked.
    /// Returns Err(()) if clicked outside the overlay entirely.
    pub fn hit_test(
        &self,
        mouse_x: f32,
        mouse_y: f32,
        window_width: f32,
        scale_factor: f32,
    ) -> Result<Option<AssistantOverlayAction>, ()> {
        if !self.is_active() {
            return Err(());
        }
        let rect = draw::overlay_rect(self, window_width, scale_factor);
        let pos = (mouse_x, mouse_y);
        if !draw::point_in_rect(pos, rect) {
            return Err(());
        }
        let (close_rect, docs_rect) = draw::button_rects(self, rect);
        if draw::point_in_rect(pos, close_rect) {
            return Ok(Some(AssistantOverlayAction::Close));
        }
        if draw::point_in_rect(pos, docs_rect) {
            return Ok(Some(AssistantOverlayAction::OpenDocs));
        }
        Ok(None)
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
        let rect = draw::overlay_rect(self, window_width, scale_factor);
        let pos = (mouse_x, mouse_y);
        let (close_rect, docs_rect) = draw::button_rects(self, rect);
        let new_hover = if draw::point_in_rect(pos, close_rect) {
            Some(AssistantOverlayAction::Close)
        } else if draw::point_in_rect(pos, docs_rect) {
            Some(AssistantOverlayAction::OpenDocs)
        } else {
            None
        };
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
