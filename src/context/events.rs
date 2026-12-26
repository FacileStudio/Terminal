use super::ContextManager;
use crate::event::RioEvent;
use terminal_backend::error::{RioError, RioErrorLevel, RioErrorType};
use terminal_backend::event::EventListener;
use terminal_backend::sugarloaf::font::SugarloafFont;

impl<T: EventListener + Clone + Send + 'static> ContextManager<T> {
    #[inline]
    pub fn request_render(&mut self) {
        self.event_proxy
            .send_event(RioEvent::RenderRoute(self.current_route), self.window_id);
    }

    #[inline]
    pub fn blink_cursor(&mut self, scheduled_time: u64) {
        self.event_proxy.send_event(
            RioEvent::BlinkCursor(scheduled_time, self.current_route),
            self.window_id,
        );
    }

    #[inline]
    pub fn schedule_render_on_route(&mut self, millis: u64) {
        self.event_proxy.send_event(
            RioEvent::PrepareRenderOnRoute(millis, self.current_route),
            self.window_id,
        );
    }

    #[inline]
    pub fn report_error_fonts_not_found(&mut self, fonts_not_found: Vec<SugarloafFont>) {
        if !fonts_not_found.is_empty() {
            self.event_proxy.send_event(
                RioEvent::ReportToAssistant(RioError {
                    report: RioErrorType::FontsNotFound(fonts_not_found),
                    level: RioErrorLevel::Warning,
                }),
                self.window_id,
            );
        }
    }

    #[inline]
    pub fn create_new_window(&self) {
        self.event_proxy.send_event(RioEvent::CreateWindow, self.window_id);
    }

    #[inline]
    pub fn toggle_quake(&self) {
        self.event_proxy.send_event(RioEvent::ToggleQuake, self.window_id);
    }

    #[inline]
    pub fn toggle_full_screen(&mut self) {
        self.event_proxy.send_event(RioEvent::ToggleFullScreen, self.window_id);
    }

    #[inline]
    pub fn toggle_appearance_theme(&mut self) {
        self.event_proxy
            .send_event(RioEvent::ToggleAppearanceTheme, self.window_id);
    }
}
