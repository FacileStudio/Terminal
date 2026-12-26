use crate::event::ClickState;
use crate::router::{routes::RoutePath, Route};
use crate::scheduler::{TimerId, Topic};
use terminal_backend::clipboard::ClipboardType;
use terminal_window::event::{ElementState, MouseButton};
use terminal_window::window::CursorIcon;

use super::mouse_chrome::{
    handle_blocked_mouse_input, handle_chrome_press, mouse_button_code,
    update_click_state,
};
use super::Application;

fn dispatch_mouse_press_to_screen(
    route: &mut Route,
    clipboard: &mut terminal_backend::clipboard::Clipboard,
    button: MouseButton,
    hint_click: bool,
) {
    if route.window.screen.select_current_based_on_mouse() {
        route.request_redraw();
    } else if !route.window.screen.modifiers.state().shift_key()
        && !hint_click
        && route.window.screen.mouse_mode()
    {
        route.window.screen.mouse.click_state = ClickState::None;
        let Some(code) = mouse_button_code(button) else {
            return;
        };
        route.window.screen.mouse_report(code, ElementState::Pressed);
        route.window.screen.process_mouse_bindings(button, clipboard);
    } else {
        if button == MouseButton::Left {
            let offset = route.window.screen.display_offset();
            let pos = route.window.screen.mouse_position(offset);
            route.window.screen.on_left_click(pos, clipboard);
        }
        route.request_redraw();
    }
    route.window.screen.process_mouse_bindings(button, clipboard);
}

fn finish_release_action(
    route: &mut Route,
    clipboard: &mut terminal_backend::clipboard::Clipboard,
    button: MouseButton,
    latched_hint: Option<crate::hints::HintMatch>,
    copy_on_select: bool,
) {
    if !route.window.screen.selection_is_empty() {
        if matches!(button, MouseButton::Left | MouseButton::Right) && copy_on_select {
            route
                .window
                .screen
                .copy_selection(ClipboardType::Clipboard, clipboard);
        }
        return;
    }
    if let Some(latched) = latched_hint {
        let same_span = route.window.screen.highlighted_hint().is_some_and(|h| {
            h.text == latched.text && h.start == latched.start && h.end == latched.end
        });
        if same_span {
            route.window.screen.open_latched_hint(latched, clipboard);
            route.window.screen.context_manager.request_render();
        }
    }
}

impl Application<'_> {
    pub(super) fn handle_mouse_input(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        state: ElementState,
        button: MouseButton,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        if route.path != RoutePath::Terminal
            || route.window.screen.renderer.confirm_quit.is_active()
            || route.window.screen.renderer.confirm_paste.is_active()
        {
            handle_blocked_mouse_input(route, state, button);
            return;
        }
        if self.config.hide_cursor_when_typing {
            route.window.winit_window.set_cursor_visible(true);
        }
        match button {
            MouseButton::Left => route.window.screen.mouse.left_button_state = state,
            MouseButton::Middle => route.window.screen.mouse.middle_button_state = state,
            MouseButton::Right => route.window.screen.mouse.right_button_state = state,
            _ => (),
        }
        match state {
            ElementState::Pressed => self.handle_mouse_pressed(window_id, button),
            ElementState::Released => self.handle_mouse_released(window_id, button),
        }
    }

    fn handle_mouse_pressed(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        button: MouseButton,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        update_click_state(route, button);
        let chrome_press = route.window.screen.take_chrome_press();
        if handle_chrome_press(route, &mut self.router.clipboard, button, chrome_press) {
            return;
        }
        let latched = (button == MouseButton::Left)
            .then(|| route.window.screen.highlighted_hint().cloned())
            .flatten();
        let hint_click = latched.is_some();
        if button == MouseButton::Left {
            route.window.screen.mouse.hint_click_latched = latched;
        }
        dispatch_mouse_press_to_screen(
            route,
            &mut self.router.clipboard,
            button,
            hint_click,
        );
    }

    fn handle_mouse_released(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        button: MouseButton,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        if matches!(button, MouseButton::Left | MouseButton::Right) {
            let route_id = route.window.screen.ctx().current_route();
            self.scheduler.unschedule(TimerId::new(Topic::SelectionScrolling, route_id));
        }
        if self.finish_mouse_drag(window_id, button) {
            return;
        }
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        let latched_hint = (button == MouseButton::Left)
            .then(|| route.window.screen.mouse.hint_click_latched.take())
            .flatten();
        let report_release = !route.window.screen.modifiers.state().shift_key()
            && latched_hint.is_none()
            && route.window.screen.mouse_mode();
        if report_release {
            if let Some(code) = mouse_button_code(button) {
                route.window.screen.mouse_report(code, ElementState::Released);
            }
            return;
        }
        finish_release_action(
            route, &mut self.router.clipboard, button, latched_hint, self.config.copy_on_select,
        );
    }

    fn finish_mouse_drag(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        button: MouseButton,
    ) -> bool {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return false;
        };
        let island_dragging = button == MouseButton::Left
            && route.window.screen.renderer.island.as_ref().is_some_and(|i| i.is_dragging());
        if island_dragging && route.window.screen.handle_tab_drag_release() {
            route.request_redraw();
            return true;
        }
        if route.window.screen.renderer.scrollbar.is_dragging() {
            route.window.screen.handle_scrollbar_release();
            route.request_redraw();
            return true;
        }
        if route.window.screen.context_manager.end_border_drag() {
            route.window.winit_window.set_cursor(CursorIcon::Default);
            return true;
        }
        false
    }
}
