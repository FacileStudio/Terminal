use terminal_window::event_loop::ActiveEventLoop;
use terminal_window::monitor::MonitorHandle;
use terminal_window::window::Window;

use super::Application;

impl Application<'_> {
    pub(super) fn setup_quake_hotkey(&mut self) {
        self.global_hotkey = None;
        self.global_hotkey = crate::global_hotkey::setup(
            self.event_proxy.clone(),
            &self.config.bindings.keys,
        );
    }

    fn quake_monitor(&self, event_loop: &ActiveEventLoop) -> Option<MonitorHandle> {
        event_loop
            .cursor_monitor()
            .or_else(|| event_loop.primary_monitor())
    }

    pub(super) fn show_quake_window(
        &mut self,
        id: terminal_backend::event::WindowId,
        event_loop: &ActiveEventLoop,
    ) {
        #[cfg(target_os = "macos")]
        {
            self.quake_previous_app =
                terminal_window::platform::macos::frontmost_application_pid();
        }
        let Some(route) = self.router.routes.get(&id) else {
            return;
        };
        let window = &route.window.winit_window;
        if let Some(monitor) = self.quake_monitor(event_loop) {
            self.position_quake_window(window, &monitor);
        }
        window.set_visible(true);
        window.focus_window();
    }

    fn position_quake_window(&self, window: &Window, monitor: &MonitorHandle) {
        let msize = monitor.size();
        let mpos = monitor.position();
        let width = (msize.width as f32
            * self.config.window.quake_width_percentage.clamp(0.1, 1.0)) as u32;
        let height = (msize.height as f32
            * self.config.window.quake_height_percentage.clamp(0.1, 1.0)) as u32;
        let x = mpos.x + (msize.width.saturating_sub(width) / 2) as i32;
        let phys_size = terminal_window::dpi::PhysicalSize::new(width, height);
        let phys_pos = terminal_window::dpi::PhysicalPosition::new(x, mpos.y);

        #[cfg(target_os = "macos")]
        {
            let scale = monitor.scale_factor();
            let _ = window.request_inner_size(phys_size.to_logical::<f64>(scale));
            window.set_outer_position(phys_pos.to_logical::<f64>(scale));
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = window.request_inner_size(phys_size);
            window.set_outer_position(phys_pos);
        }
    }

    pub(super) fn toggle_quake_window(&mut self, event_loop: &ActiveEventLoop) {
        let quake_id = self
            .router
            .quake_window_id
            .filter(|id| self.router.routes.contains_key(id));

        let Some(id) = quake_id else {
            self.router.quake_window_id = None;
            self.router.create_quake_window(
                event_loop,
                self.event_proxy.clone(),
                &self.config,
            );
            if let Some(id) = self.router.quake_window_id {
                self.show_quake_window(id, event_loop);
            }
            return;
        };

        let Some(route) = self.router.routes.get_mut(&id) else {
            return;
        };
        let window = &route.window.winit_window;
        if window.is_visible().unwrap_or(true) && window.has_focus() {
            window.set_visible(false);
            #[cfg(target_os = "macos")]
            if let Some(pid) = self.quake_previous_app.take() {
                terminal_window::platform::macos::activate_application(pid);
            }
        } else {
            self.show_quake_window(id, event_loop);
        }
    }
}
