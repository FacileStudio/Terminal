mod config_route;
mod grid_size;
mod modal;
mod modal_keys;
mod route;
mod route_window;
pub mod routes;
mod window;

pub use route::Route;
pub use route_window::RouteWindow;

use crate::event::EventProxy;
use crate::router::route_window::TargetWindowSpec;
use routes::{assistant::Assistant, RoutePath};
use rustc_hash::FxHashMap;
use terminal_backend::clipboard::Clipboard;
use terminal_backend::error::{RioError, RioErrorLevel, RioErrorType};
use terminal_backend::event::WindowId;
use terminal_window::event_loop::ActiveEventLoop;

const TERMINAL_TITLE: &str = "Terminal";

#[derive(Default)]
pub struct WindowCreateOptions<'a> {
    pub open_url: Option<String>,
    pub app_id: Option<&'a str>,
    pub tab_id: Option<&'a str>,
}

pub struct Router<'a> {
    pub routes: FxHashMap<WindowId, Route<'a>>,
    propagated_report: Option<RioError>,
    pub font_library: Box<terminal_backend::sugarloaf::font::FontLibrary>,
    pub config_route: Option<WindowId>,
    pub quake_window_id: Option<WindowId>,
    pub clipboard: Clipboard,
    current_tab_id: u64,
}

impl Router<'_> {
    pub fn new<'b>(
        fonts: terminal_backend::sugarloaf::font::SugarloafFonts,
        clipboard: Clipboard,
    ) -> Router<'b> {
        let (font_library, fonts_not_found) =
            terminal_backend::sugarloaf::font::FontLibrary::new(fonts);

        let propagated_report = fonts_not_found.map(|err| RioError {
            report: RioErrorType::FontsNotFound(err.fonts_not_found),
            level: RioErrorLevel::Warning,
        });

        Router {
            routes: FxHashMap::default(),
            propagated_report,
            config_route: None,
            quake_window_id: None,
            font_library: Box::new(font_library),
            clipboard,
            current_tab_id: 0,
        }
    }

    #[inline]
    pub fn propagate_error_to_next_route(&mut self, error: RioError) {
        self.propagated_report = Some(error);
    }

    #[inline]
    pub fn update_titles(&mut self) {
        for route in self.routes.values_mut() {
            if route.window.screen.refresh_titles() {
                route.request_overlay_redraw();
            }
        }
    }

    #[inline]
    pub fn get_focused_route(&self) -> Option<WindowId> {
        self.routes
            .iter()
            .find_map(|(key, val)| val.window.winit_window.has_focus().then_some(key))
            .copied()
    }

    #[inline]
    pub fn create_window<'a>(
        &'a mut self,
        event_loop: &'a ActiveEventLoop,
        event_proxy: EventProxy,
        config: &'a terminal_backend::config::Config,
        options: WindowCreateOptions<'_>,
    ) {
        let generated_tab_id = config.navigation.is_native().then(|| {
            let id = self.current_tab_id;
            self.current_tab_id = self.current_tab_id.wrapping_add(1);
            id.to_string()
        });

        let window = RouteWindow::from_target(TargetWindowSpec {
            event_loop,
            event_proxy,
            config,
            font_library: &self.font_library,
            window_name: TERMINAL_TITLE,
            tab_id: options.tab_id.or(generated_tab_id.as_deref()),
            open_url: options.open_url,
            app_id: options.app_id,
            quake: false,
        });
        let id: WindowId = window.winit_window.id().into();

        let mut route = Route::new(Assistant::new(), RoutePath::Terminal, window);
        if let Some(err) = &self.propagated_report {
            route.report_error(err);
            self.propagated_report = None;
        }
        self.routes.insert(id, route);
    }

    pub fn create_quake_window<'a>(
        &'a mut self,
        event_loop: &'a ActiveEventLoop,
        event_proxy: EventProxy,
        config: &'a terminal_backend::config::Config,
    ) {
        let window = RouteWindow::from_target(TargetWindowSpec {
            event_loop,
            event_proxy,
            config,
            font_library: &self.font_library,
            window_name: TERMINAL_TITLE,
            tab_id: None,
            open_url: None,
            app_id: None,
            quake: true,
        });
        let id: WindowId = window.winit_window.id().into();
        let route = Route::new(Assistant::new(), RoutePath::Terminal, window);
        self.routes.insert(id, route);
        self.quake_window_id = Some(id);
    }

    #[cfg(target_os = "macos")]
    #[inline]
    pub fn create_native_tab<'a>(
        &'a mut self,
        event_loop: &'a ActiveEventLoop,
        event_proxy: EventProxy,
        config: &'a terminal_backend::config::Config,
        options: WindowCreateOptions<'_>,
    ) {
        let window = RouteWindow::from_target(TargetWindowSpec {
            event_loop,
            event_proxy,
            config,
            font_library: &self.font_library,
            window_name: TERMINAL_TITLE,
            tab_id: options.tab_id,
            open_url: options.open_url,
            app_id: options.app_id,
            quake: false,
        });
        let id: WindowId = window.winit_window.id().into();
        let route = Route::new(Assistant::new(), RoutePath::Terminal, window);
        self.routes.insert(id, route);
    }
}
