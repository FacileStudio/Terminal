use crate::router::routes::RoutePath;
use crate::scheduler::{TimerId, Topic};
use crate::screen::touch::on_touch;
use terminal_window::event::{ElementState, WindowEvent};
use terminal_window::event_loop::ActiveEventLoop;
use terminal_window::window::WindowId;

use super::Application;

impl Application<'_> {
    fn skip_window_event(event: &WindowEvent) -> bool {
        matches!(
            event,
            WindowEvent::KeyboardInput {
                is_synthetic: true,
                ..
            } | WindowEvent::ActivationTokenDone { .. }
                | WindowEvent::DoubleTapGesture { .. }
                | WindowEvent::TouchpadPressure { .. }
                | WindowEvent::RotationGesture { .. }
                | WindowEvent::CursorEntered { .. }
                | WindowEvent::PinchGesture { .. }
                | WindowEvent::AxisMotion { .. }
                | WindowEvent::PanGesture { .. }
                | WindowEvent::HoveredFileCancelled
                | WindowEvent::Destroyed
                | WindowEvent::HoveredFile(_)
                | WindowEvent::Moved(_)
        )
    }

    pub(super) fn handle_window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if Self::skip_window_event(&event) {
            return;
        }
        let id: terminal_backend::event::WindowId = window_id.into();
        if !self.router.routes.contains_key(&id) {
            return;
        }
        match event {
            WindowEvent::CloseRequested => self.handle_close_requested(event_loop, id),
            WindowEvent::RedrawRequested => self.handle_redraw_requested(event_loop, id),
            WindowEvent::Ime(ime) => self.handle_ime(id, ime),
            WindowEvent::Touch(touch) => {
                if let Some(route) = self.router.routes.get_mut(&id) {
                    on_touch(route, touch, &mut self.router.clipboard);
                }
            }
            other => self.dispatch_input_or_state(id, other),
        }
    }

    fn dispatch_input_or_state(
        &mut self,
        id: terminal_backend::event::WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::ModifiersChanged(m) => self.handle_modifiers_changed(id, m),
            WindowEvent::MouseInput { state, button, .. } => {
                self.handle_mouse_input(id, state, button)
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.handle_cursor_moved(id, position)
            }
            WindowEvent::MouseWheel { delta, phase, .. } => {
                self.handle_mouse_wheel(id, delta, phase)
            }
            WindowEvent::KeyboardInput {
                is_synthetic: false,
                event,
                ..
            } => self.handle_keyboard_input(id, event),
            other => self.handle_window_state_event(id, other),
        }
    }

    fn handle_close_requested(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: terminal_backend::event::WindowId,
    ) {
        if !cfg!(target_os = "macos") && self.config.confirm_before_quit {
            if let Some(route) = self.router.routes.get_mut(&window_id) {
                route.confirm_quit();
            }
            return;
        }
        self.router.routes.remove(&window_id);
        if self.router.routes.is_empty() {
            event_loop.exit();
        }
    }

    fn handle_modifiers_changed(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        modifiers: terminal_window::event::Modifiers,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        route.window.screen.set_modifiers(modifiers);
        if route.path != RoutePath::Terminal {
            return;
        }
        let changed = if route.window.screen.mouse.inside_text_area {
            route.window.screen.update_highlighted_hints()
        } else {
            route.window.screen.clear_highlighted_hint()
        };
        if changed {
            route
                .window
                .winit_window
                .set_cursor(route.window.screen.mouse_cursor_icon());
            route.window.screen.context_manager.request_render();
        }
    }

    fn handle_keyboard_input(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        key_event: terminal_window::event::KeyEvent,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        if route.has_key_wait(&key_event, &mut self.router.clipboard) {
            if route.path != RoutePath::Terminal
                && key_event.state == ElementState::Released
            {
                self.scheduler.unschedule(TimerId::new(
                    Topic::Render,
                    route.window.screen.ctx().current_route(),
                ));
            }
            return;
        }
        route.window.screen.context_manager.set_last_typing();
        route
            .window
            .screen
            .process_key_event(&key_event, &mut self.router.clipboard);
        route.request_redraw();
        if key_event.state == ElementState::Released
            && self.config.hide_cursor_when_typing
        {
            route.window.winit_window.set_cursor_visible(false);
        }
    }
}
