use crate::event::EventPayload;
use terminal_backend::clipboard::Clipboard;
use terminal_window::application::ApplicationHandler;
use terminal_window::event::{StartCause, WindowEvent};
use terminal_window::event_loop::{ActiveEventLoop, ControlFlow};
use terminal_window::window::WindowId;

use super::Application;

impl ApplicationHandler<EventPayload> for Application<'_> {
    fn resumed(&mut self, _active_event_loop: &ActiveEventLoop) {}

    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        self.handle_new_events(event_loop, cause);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: EventPayload) {
        self.handle_user_event(event_loop, event);
    }

    #[cfg(target_os = "macos")]
    fn open_urls(&mut self, active_event_loop: &ActiveEventLoop, urls: Vec<String>) {
        self.handle_open_urls(active_event_loop, urls);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        self.handle_window_event(event_loop, window_id, event);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.router.routes.values().any(|route| route.quit_requested) {
            event_loop.exit();
            return;
        }
        let control_flow = match self.scheduler.update() {
            Some(instant) => ControlFlow::WaitUntil(instant),
            None => ControlFlow::Wait,
        };
        event_loop.set_control_flow(control_flow);
    }

    fn open_config(&mut self, event_loop: &ActiveEventLoop) {
        if self.config.navigation.open_config_with_split {
            self.router.open_config_split(&self.config);
        } else {
            self.router.open_config_window(
                event_loop,
                self.event_proxy.clone(),
                &self.config,
            );
        }
    }

    fn hook_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        key: &terminal_window::event::KeyEvent,
        modifiers: &terminal_window::event::Modifiers,
    ) {
        let Some(window_id) = self.router.get_focused_route() else {
            return;
        };
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        let original_modifiers = route.window.screen.modifiers;
        route.window.screen.set_modifiers(*modifiers);
        route
            .window
            .screen
            .process_key_event(key, &mut self.router.clipboard);
        route.window.screen.set_modifiers(original_modifiers);
        route.request_redraw();
    }

    impl_exiting_callback!();
}
