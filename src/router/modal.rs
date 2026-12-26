use crate::router::modal_keys::{
    handle_assistant_key, handle_command_palette_key, handle_confirm_paste_key,
    handle_confirm_quit_key, handle_island_rename_key, handle_route_key,
};
use crate::router::route::Route;
use crate::router::routes::RoutePath;
use terminal_backend::clipboard::Clipboard;
use terminal_backend::error::{RioError, RioErrorType};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modal {
    IslandRename,
    CommandPalette,
    ConfirmQuit,
    ConfirmPaste,
    Assistant,
    Route,
}

impl Route<'_> {
    #[inline]
    pub fn report_error(&mut self, error: &RioError) {
        if error.report == RioErrorType::ConfigurationNotFound {
            self.path = RoutePath::Welcome;
            return;
        }
        self.assistant.set(error.to_owned());
        self.window
            .screen
            .renderer
            .assistant
            .set_error(error.to_owned());
    }

    #[inline]
    pub fn clear_errors(&mut self) {
        self.assistant.clear();
        self.window.screen.renderer.assistant.clear();
        self.path = RoutePath::Terminal;
    }

    #[inline]
    pub fn confirm_quit(&mut self) {
        self.window.screen.renderer.confirm_quit.set_active(true);
        self.request_overlay_redraw();
    }

    #[inline]
    pub fn quit(&mut self) {
        self.quit_requested = true;
    }

    pub fn active_modal(&self) -> Option<Modal> {
        let renderer = &self.window.screen.renderer;
        if renderer.island.as_ref().is_some_and(|i| i.is_color_picker_open()) {
            return Some(Modal::IslandRename);
        }
        if renderer.command_palette.is_enabled() {
            return Some(Modal::CommandPalette);
        }
        if renderer.confirm_quit.is_active() {
            return Some(Modal::ConfirmQuit);
        }
        if renderer.confirm_paste.is_active() {
            return Some(Modal::ConfirmPaste);
        }
        if renderer.assistant.is_error() {
            return Some(Modal::Assistant);
        }
        if self.path != RoutePath::Terminal {
            return Some(Modal::Route);
        }
        None
    }

    pub fn overlay_commit_text(&mut self, text: &str) -> bool {
        match self.active_modal() {
            Some(Modal::IslandRename) => {
                if let Some(ref mut island) = self.window.screen.renderer.island {
                    if island.append_rename_text(text) {
                        self.request_overlay_redraw();
                    }
                }
                true
            }
            Some(Modal::CommandPalette) => {
                if self.window.screen.renderer.command_palette.append_query(text) {
                    self.request_overlay_redraw();
                }
                true
            }
            _ => false,
        }
    }

    #[inline]
    pub fn modal_owns_input(&self) -> bool {
        self.active_modal().is_some()
    }

    #[inline]
    pub fn has_key_wait(
        &mut self,
        key_event: &terminal_window::event::KeyEvent,
        clipboard: &mut Clipboard,
    ) -> bool {
        let Some(modal) = self.active_modal() else {
            return false;
        };
        match modal {
            Modal::IslandRename => handle_island_rename_key(self, key_event),
            Modal::CommandPalette => handle_command_palette_key(self, key_event, clipboard),
            Modal::ConfirmQuit => handle_confirm_quit_key(self, key_event),
            Modal::ConfirmPaste => handle_confirm_paste_key(self, key_event),
            Modal::Assistant => handle_assistant_key(self, key_event),
            Modal::Route => handle_route_key(self, key_event),
        }
        true
    }
}
