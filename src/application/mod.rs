#[macro_use]
mod handler_exiting;
mod audio;
mod bell;
mod config_event;
mod cursor_event;
mod cursor_hover;
mod handler;
mod mouse_chrome;
mod mouse_event;
mod quake;
mod redraw;
mod terminal_event;
mod terminal_io;
mod user_event;
mod window_control;
mod window_event;

use crate::event::{EventPayload, EventProxy};
use crate::renderer::utils::update_colors_based_on_theme;
use crate::router::{Router, WindowCreateOptions};
use crate::scheduler::Scheduler;
use crate::watcher::configuration_file_updates;
use raw_window_handle::HasDisplayHandle;
use std::error::Error;
use terminal_backend::clipboard::Clipboard;
use terminal_window::event::StartCause;
use terminal_window::event_loop::{ActiveEventLoop, DeviceEvents, EventLoop};
#[cfg(target_os = "macos")]
use terminal_window::platform::macos::WindowExtMacOS;

pub struct Application<'a> {
    pub(super) config: terminal_backend::config::Config,
    pub(super) overrides: crate::cli::Overrides,
    pub(super) title_tracks_size: bool,
    pub(super) event_proxy: EventProxy,
    pub(super) router: Router<'a>,
    pub(super) scheduler: Scheduler,
    pub(super) app_id: Option<String>,
    pub start_quake: bool,
    pub(super) global_hotkey: Option<crate::global_hotkey::GlobalHotkeys>,
    #[cfg(target_os = "macos")]
    pub(super) quake_previous_app: Option<i32>,
}

pub(super) fn title_tracks_size(config: &terminal_backend::config::Config) -> bool {
    let template = config.title.content.to_lowercase();
    crate::context::title::is_template(&template)
        && (template.contains("columns") || template.contains("lines"))
}

impl Application<'_> {
    pub fn new<'app>(
        config: terminal_backend::config::Config,
        config_error: Option<terminal_backend::config::ConfigError>,
        event_loop: &EventLoop<EventPayload>,
        app_id: Option<String>,
        overrides: crate::cli::Overrides,
    ) -> Application<'app> {
        let clipboard =
            unsafe { Clipboard::new(event_loop.display_handle().unwrap().as_raw()) };

        let mut router = Router::new(config.fonts.to_owned(), clipboard);
        if let Some(error) = config_error {
            router.propagate_error_to_next_route(error.into());
        }

        let proxy = event_loop.create_proxy();
        let event_proxy = EventProxy::new(proxy.clone());
        let _ = configuration_file_updates(
            terminal_backend::config::config_dir_path(),
            event_proxy.clone(),
        );
        let scheduler = Scheduler::new(proxy);
        event_loop.listen_device_events(DeviceEvents::Never);

        #[cfg(target_os = "macos")]
        event_loop.set_confirm_before_quit(config.confirm_before_quit);

        terminal_window::notification::request_permission();

        Application {
            title_tracks_size: title_tracks_size(&config),
            config,
            overrides,
            event_proxy,
            router,
            scheduler,
            app_id,
            start_quake: false,
            global_hotkey: None,
            #[cfg(target_os = "macos")]
            quake_previous_app: None,
        }
    }

    pub fn run(
        &mut self,
        event_loop: EventLoop<EventPayload>,
    ) -> Result<(), Box<dyn Error>> {
        event_loop.run_app(self).map_err(Into::into)
    }

    pub(super) fn handle_title_change(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        route_id: usize,
        raw_title: Option<&str>,
    ) {
        if let Some(route) = self.router.routes.get_mut(&window_id) {
            if route
                .window
                .screen
                .context_manager
                .on_title_change(route_id, raw_title)
            {
                route.request_overlay_redraw();
            }
            route.sync_window_title();
        }
    }

    pub(super) fn handle_new_events(&mut self, el: &ActiveEventLoop, cause: StartCause) {
        let is_init = cause == StartCause::Init;
        let is_reopen = cause == StartCause::MacOSReopen;
        if !is_init && cause != StartCause::CreateWindow && !is_reopen {
            return;
        }
        if is_reopen && !self.router.routes.is_empty() {
            return self.restore_minimized_on_reopen();
        }
        self.start_theme_monitor(el, cause);
        let forced = self.config.force_theme.map(|t| t.to_window_theme());
        let theme = forced.or_else(|| el.system_theme());
        update_colors_based_on_theme(&mut self.config, theme);
        if is_init && self.start_quake {
            #[cfg(unix)]
            crate::quake_ipc::start_listener(self.event_proxy.clone());
            self.toggle_quake_window(el);
        } else {
            let app_id = self.app_id.as_deref();
            let opts = WindowCreateOptions {
                app_id,
                ..Default::default()
            };
            let (proxy, cfg) = (self.event_proxy.clone(), &self.config);
            self.router.create_window(el, proxy, cfg, opts);
        }
        if is_init {
            self.setup_quake_hotkey();
        }
    }

    fn restore_minimized_on_reopen(&self) {
        let all_minimized = self
            .router
            .routes
            .values()
            .all(|route| route.window.winit_window.is_minimized() == Some(true));
        if all_minimized {
            if let Some(route) = self.router.routes.values().next() {
                route.window.winit_window.set_minimized(false);
                route.window.winit_window.focus_window();
            }
        }
    }

    fn start_theme_monitor(&self, event_loop: &ActiveEventLoop, cause: StartCause) {
        #[cfg(all(
            any(feature = "x11", feature = "wayland"),
            unix,
            not(any(target_os = "redox", target_family = "wasm", target_os = "macos"))
        ))]
        if cause == StartCause::Init
            && self.config.adaptive_colors.is_some()
            && self.config.force_theme.is_none()
        {
            use terminal_window::platform::linux::ActiveEventLoopExtLinux;
            event_loop.start_system_theme_monitor();
        }
        #[cfg(not(all(
            any(feature = "x11", feature = "wayland"),
            unix,
            not(any(target_os = "redox", target_family = "wasm", target_os = "macos"))
        )))]
        let _ = (event_loop, cause);
    }

    #[cfg(target_os = "macos")]
    pub(super) fn handle_open_urls(&mut self, el: &ActiveEventLoop, urls: Vec<String>) {
        let native = self.config.navigation.is_native();
        let tab_id = native
            .then(|| {
                let routes = &self.router.routes;
                let focused = routes.values().find(|r| r.window.is_focused);
                focused
                    .or_else(|| routes.values().next())
                    .map(|r| r.window.winit_window.tabbing_identifier())
            })
            .flatten();
        if native && tab_id.is_none() {
            return;
        }
        for url in urls {
            let (proxy, cfg) = (self.event_proxy.clone(), &self.config);
            let opts = WindowCreateOptions {
                open_url: Some(url),
                app_id: (!native).then_some(self.app_id.as_deref()).flatten(),
                tab_id: tab_id.as_deref(),
            };
            if native {
                self.router.create_native_tab(el, proxy, cfg, opts);
            } else {
                self.router.create_window(el, proxy, cfg, opts);
            }
        }
    }
}
