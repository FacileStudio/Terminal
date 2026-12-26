use crate::event::{EventPayload, RioEvent, RioEventType};
use crate::router::{routes::RoutePath, Route};
use crate::scheduler::{TimerId, Topic};
use std::time::Duration;
use terminal_window::dpi::PhysicalPosition;
use terminal_window::event::ElementState;
use terminal_window::window::CursorIcon;

use super::cursor_hover::{handle_chrome_or_drag_motion, handle_overlay_hover};
use super::Application;

fn report_mouse_drag(route: &mut Route, lmb_pressed: bool) {
    if lmb_pressed {
        if route.window.screen.mouse.hint_click_latched.is_none() {
            route.window.screen.mouse_report(32, ElementState::Pressed);
        }
    } else if route.window.screen.mouse.middle_button_state == ElementState::Pressed {
        route.window.screen.mouse_report(33, ElementState::Pressed);
    } else if route.window.screen.mouse.right_button_state == ElementState::Pressed {
        route.window.screen.mouse_report(34, ElementState::Pressed);
    } else if route.window.screen.has_mouse_motion() {
        route.window.screen.mouse_report(35, ElementState::Pressed);
    }
}

fn apply_cell_cursor_action(
    route: &mut Route,
    point: terminal_backend::crosswords::pos::Pos,
    square_side: terminal_backend::crosswords::pos::Side,
    cell_changed: bool,
) {
    let lmb = route.window.screen.mouse.left_button_state == ElementState::Pressed;
    let rmb = route.window.screen.mouse.right_button_state == ElementState::Pressed;
    let is_selecting = (lmb || rmb)
        && (route.window.screen.modifiers.state().shift_key()
            || !route.window.screen.mouse_mode());

    if !is_selecting {
        let hint_changed = route.window.screen.update_highlighted_hints();
        route
            .window
            .winit_window
            .set_cursor(route.window.screen.mouse_cursor_icon());
        if hint_changed {
            route.window.screen.context_manager.request_render();
        }
    }
    if is_selecting {
        route.window.screen.update_selection(point, square_side);
        route.window.screen.context_manager.request_render();
    } else if cell_changed && route.window.screen.has_mouse_motion_and_drag() {
        report_mouse_drag(route, lmb);
    }
}

impl Application<'_> {
    pub(super) fn handle_cursor_moved(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        position: PhysicalPosition<f64>,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        if self.config.hide_cursor_when_typing {
            route.window.winit_window.set_cursor_visible(true);
        }
        let layout = route.window.screen.sugarloaf.window_size();
        let x = position.x.clamp(0.0, (layout.width as i32 - 1) as f64);
        let y = position.y.clamp(0.0, (layout.height as i32 - 1) as f64);
        route.window.screen.mouse.x = x;
        route.window.screen.mouse.y = y;
        route.window.screen.mouse.raw_y = position.y;

        if route.path != RoutePath::Terminal
            || route.window.screen.renderer.confirm_quit.is_active()
            || route.window.screen.renderer.confirm_paste.is_active()
        {
            route.window.winit_window.set_cursor(CursorIcon::Default);
            return;
        }
        if handle_overlay_hover(route, x, y) || handle_chrome_or_drag_motion(route, x, y) {
            return;
        }
        self.handle_terminal_cursor_motion(window_id, x, y, position.y);
    }

    fn handle_terminal_cursor_motion(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        x: f64,
        y: f64,
        raw_y: f64,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        let was_on_border = route.window.screen.mouse.on_border;
        route.window.screen.mouse.on_border = false;

        let lmb = route.window.screen.mouse.left_button_state == ElementState::Pressed;
        let rmb = route.window.screen.mouse.right_button_state == ElementState::Pressed;
        if !route.window.screen.selection_is_empty()
            && (lmb || rmb)
            && route.window.screen.selection_scroll_delta(raw_y) != 0
        {
            let timer_id = TimerId::new(
                Topic::SelectionScrolling,
                route.window.screen.ctx().current_route(),
            );
            if !self.scheduler.scheduled(timer_id) {
                let event = EventPayload::new(
                    RioEventType::Rio(RioEvent::SelectionScrollTick),
                    window_id,
                );
                self.scheduler
                    .schedule(event, Duration::from_millis(15), true, timer_id);
            }
        }
        self.update_cell_cursor_motion(window_id, x, y, was_on_border);
    }

    fn update_cell_cursor_motion(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        x: f64,
        y: f64,
        was_on_border: bool,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        let point = route
            .window
            .screen
            .mouse_position(route.window.screen.display_offset());
        let cell_changed = route.window.screen.mouse.last_cell != Some(point);
        route.window.screen.mouse.last_cell = Some(point);
        let inside_text_area = route.window.screen.contains_point(x, y);
        let square_side = route.window.screen.side_by_pos(x);

        if !cell_changed
            && !was_on_border
            && route.window.screen.mouse.square_side == square_side
            && route.window.screen.mouse.inside_text_area == inside_text_area
        {
            return;
        }
        route.window.screen.mouse.inside_text_area = inside_text_area;
        route.window.screen.mouse.square_side = square_side;
        apply_cell_cursor_action(route, point, square_side, cell_changed);
    }
}
