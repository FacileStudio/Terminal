use crate::event::EventProxy;
use crate::router::grid_size::{centered_position, compute_window_size_from_grid};
use crate::router::window::{configure_window, create_window_builder, WindowSpec};
use crate::screen::{Screen, ScreenWindowProperties};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use std::time::{Duration, Instant};
use terminal_backend::config::Config as RioConfig;
use terminal_window::dpi::PhysicalSize;
use terminal_window::event_loop::ActiveEventLoop;
#[cfg(not(any(target_os = "macos", windows)))]
use terminal_window::platform::startup_notify::{
    self, EventLoopExtStartupNotify, WindowAttributesExtStartupNotify,
};
use terminal_window::window::Window;

pub struct TargetWindowSpec<'a> {
    pub event_loop: &'a ActiveEventLoop,
    pub event_proxy: EventProxy,
    pub config: &'a RioConfig,
    pub font_library: &'a terminal_backend::sugarloaf::font::FontLibrary,
    pub window_name: &'a str,
    pub tab_id: Option<&'a str>,
    pub open_url: Option<String>,
    pub app_id: Option<&'a str>,
    pub quake: bool,
}

pub struct RouteWindow<'a> {
    pub is_focused: bool,
    pub focus_seen: bool,
    pub last_window_title: String,
    pub is_occluded: bool,
    pub needs_render_after_occlusion: bool,
    #[cfg(target_os = "windows")]
    pub initial_frame_rendered: bool,
    pub render_timestamp: Instant,
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    pub vblank_interval: Duration,
    pub winit_window: Window,
    pub screen: Screen<'a>,
}

fn monitor_vblank_interval(winit_window: &Window) -> Duration {
    #[cfg(target_os = "macos")]
    {
        let _ = winit_window;
        Duration::from_micros(16667)
    }

    #[cfg(not(target_os = "macos"))]
    {
        let refresh_rate_hz = winit_window
            .current_monitor()
            .and_then(|monitor| monitor.refresh_rate_millihertz())
            .unwrap_or(60_000) as f64
            / 1000.0;
        Duration::from_micros((1_000_000.0 / refresh_rate_hz) as u64)
    }
}

fn apply_grid_size_override(
    event_loop: &ActiveEventLoop,
    winit_window: &Window,
    config: &RioConfig,
    screen: &Screen<'_>,
) {
    if config.window.columns.is_none() && config.window.rows.is_none() {
        return;
    }
    let (physical_width, physical_height) = compute_window_size_from_grid(
        config.window.columns,
        config.window.rows,
        &config.panel,
        &screen.ctx().current().dimension,
        winit_window.inner_size(),
    );
    let _ = winit_window.request_inner_size(PhysicalSize {
        width: physical_width,
        height: physical_height,
    });
    if let Some(pos) = centered_position(event_loop, physical_width, physical_height) {
        winit_window.set_outer_position(pos);
    }
}

fn build_winit_window(spec: &TargetWindowSpec<'_>) -> Window {
    #[allow(unused_mut)]
    let mut window_builder = create_window_builder(&WindowSpec {
        title: spec.window_name,
        config: spec.config,
        tab_id: spec.tab_id,
        app_id: spec.app_id,
        quake: spec.quake,
    });

    if spec.quake {
        window_builder = window_builder.with_visible(false);
    }

    #[cfg(not(any(target_os = "macos", windows)))]
    if let Some(token) = spec.event_loop.read_token_from_env() {
        log::debug!("Activating window with token: {token:?}");
        window_builder = window_builder.with_activation_token(token);
        startup_notify::reset_activation_token_env();
    }

    let winit_window = spec.event_loop.create_window(window_builder).unwrap();
    configure_window(&winit_window, spec.config);
    winit_window
}

fn build_screen<'a>(
    winit_window: &Window,
    spec: TargetWindowSpec<'_>,
) -> Screen<'a> {
    let properties = ScreenWindowProperties {
        size: winit_window.inner_size(),
        scale: winit_window.scale_factor(),
        raw_window_handle: winit_window.window_handle().unwrap().into(),
        raw_display_handle: winit_window.display_handle().unwrap().into(),
        window_id: winit_window.id(),
    };
    let mut screen = Screen::new(
        properties,
        spec.config,
        spec.event_proxy,
        spec.font_library,
        spec.open_url,
    )
    .expect("Screen not created");
    apply_grid_size_override(spec.event_loop, winit_window, spec.config, &screen);
    let is_focused = winit_window.has_focus();
    screen.renderer.is_window_focused = is_focused;
    screen.context_manager.set_window_focus(is_focused);
    screen
}

impl<'a> RouteWindow<'a> {
    pub fn configure_window(&mut self, config: &RioConfig) {
        configure_window(&self.winit_window, config);
    }

    pub fn wait_until(&self) -> Option<Duration> {
        if self.needs_render_after_occlusion {
            return None;
        }

        #[cfg(target_os = "macos")]
        {
            None
        }

        #[cfg(not(target_os = "macos"))]
        {
            let now = Instant::now();
            let elapsed = now.duration_since(self.render_timestamp);
            let vblank = self.vblank_interval;
            let frames_elapsed = elapsed.as_nanos() / vblank.as_nanos();
            let next_frame_time = self.render_timestamp
                + Duration::from_nanos((frames_elapsed + 1) as u64 * vblank.as_nanos() as u64);

            if next_frame_time > now {
                Some(next_frame_time.duration_since(now))
            } else {
                None
            }
        }
    }

    #[inline]
    pub fn update_vblank_interval(&mut self) {
        #[cfg(not(target_os = "macos"))]
        {
            self.vblank_interval = monitor_vblank_interval(&self.winit_window);
        }
    }

    pub fn from_target(spec: TargetWindowSpec<'_>) -> RouteWindow<'a> {
        let winit_window = build_winit_window(&spec);
        let screen = build_screen(&winit_window, spec);
        let is_focused = screen.renderer.is_window_focused;

        Self {
            vblank_interval: monitor_vblank_interval(&winit_window),
            render_timestamp: Instant::now(),
            is_focused,
            focus_seen: false,
            last_window_title: String::new(),
            is_occluded: false,
            needs_render_after_occlusion: false,
            #[cfg(target_os = "windows")]
            initial_frame_rendered: false,
            winit_window,
            screen,
        }
    }
}
