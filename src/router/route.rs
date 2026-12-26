use crate::router::route_window::RouteWindow;
use crate::router::routes::{assistant, RoutePath};
use std::time::Instant;
use terminal_backend::config::Config as RioConfig;

pub struct Route<'a> {
    pub assistant: assistant::Assistant,
    pub path: RoutePath,
    pub window: RouteWindow<'a>,
    pub quit_requested: bool,
}

impl Route<'_> {
    #[inline]
    pub fn new(
        assistant: assistant::Assistant,
        path: RoutePath,
        window: RouteWindow,
    ) -> Route {
        Route {
            assistant,
            path,
            window,
            quit_requested: false,
        }
    }

    #[inline]
    pub fn request_redraw(&mut self) {
        self.window.winit_window.request_redraw();
    }

    #[inline]
    pub fn request_overlay_redraw(&mut self) {
        self.window
            .screen
            .ctx_mut()
            .current_mut()
            .renderable_content
            .pending_update
            .set_dirty();
        self.request_redraw();
    }

    #[inline]
    pub fn begin_render(&mut self) {
        self.window.render_timestamp = Instant::now();
    }

    #[inline]
    pub fn update_config(
        &mut self,
        config: &RioConfig,
        db: &terminal_backend::sugarloaf::font::FontLibrary,
        should_update_font: bool,
    ) {
        self.window
            .screen
            .update_config(config, db, should_update_font);
    }

    #[inline]
    #[allow(unused_variables)]
    pub fn set_window_subtitle(&mut self, subtitle: &str) {
        #[cfg(target_os = "macos")]
        self.window.winit_window.set_subtitle(subtitle);
    }

    #[inline]
    pub fn set_window_title(&mut self, title: &str) {
        if self.window.last_window_title == title {
            return;
        }
        self.window.last_window_title = title.to_string();
        self.window.winit_window.set_title(title);
    }

    #[inline]
    pub fn sync_window_title(&mut self) {
        let title = self
            .window
            .screen
            .context_manager
            .displayed_title_for_current_tab();
        self.set_window_title(&title);
    }
}
