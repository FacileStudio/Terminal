use crate::event::ClickState;
use crate::router::{routes::RoutePath, Route};
use std::time::Instant;
use terminal_window::dpi::PhysicalPosition;
use terminal_window::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase};
use terminal_window::window::CursorIcon;

use super::Application;

pub(super) fn mouse_button_code(button: MouseButton) -> Option<u8> {
    match button {
        MouseButton::Left => Some(0),
        MouseButton::Middle => Some(1),
        MouseButton::Right => Some(2),
        MouseButton::Back | MouseButton::Forward | MouseButton::Other(_) => None,
    }
}

pub(super) fn handle_blocked_mouse_input(
    route: &mut Route,
    state: ElementState,
    button: MouseButton,
) {
    if state == ElementState::Pressed {
        #[cfg(target_os = "macos")]
        if button == MouseButton::Left && route.window.screen.allow_manual_dragging {
            let scale = route.window.screen.sugarloaf.scale_factor();
            if route.window.screen.mouse.y
                <= (crate::renderer::island::ISLAND_HEIGHT * scale) as f64
            {
                let _ = route.window.winit_window.drag_window();
            }
        }
        let _ = route.window.screen.take_chrome_press();
        return;
    }
    if button != MouseButton::Left {
        return;
    }
    route.window.screen.mouse.left_button_state = ElementState::Released;
    route.window.screen.mouse.hint_click_latched = None;
    if let Some(ref mut island) = route.window.screen.renderer.island {
        island.cancel_drag();
    }
    route.window.screen.renderer.scrollbar.end_drag();
    if route.window.screen.context_manager.end_border_drag() {
        route.window.winit_window.set_cursor(CursorIcon::Default);
    }
}

pub(super) fn update_click_state(route: &mut Route, button: MouseButton) {
    let now = Instant::now();
    let elapsed = now - route.window.screen.mouse.last_click_timestamp;
    route.window.screen.mouse.last_click_timestamp = now;
    let threshold = crate::constants::MULTI_CLICK_THRESHOLD;
    let mouse = &route.window.screen.mouse;
    route.window.screen.mouse.click_state = match mouse.click_state {
        _ if button != mouse.last_click_button => {
            route.window.screen.mouse.last_click_button = button;
            ClickState::Click
        }
        ClickState::Click if elapsed < threshold => ClickState::DoubleClick,
        ClickState::DoubleClick if elapsed < threshold => ClickState::TripleClick,
        _ => ClickState::Click,
    };
}

fn handle_left_chrome_press(
    route: &mut Route,
    clipboard: &mut terminal_backend::clipboard::Clipboard,
    chrome_press: Option<crate::screen::ChromePress>,
) -> bool {
    let (mx, my) = (
        route.window.screen.mouse.x as f32,
        route.window.screen.mouse.y as f32,
    );
    if route.window.screen.context_manager.begin_border_drag(mx, my).is_some() {
        return true;
    }
    let overlay_hit = route.window.screen.handle_assistant_click()
        || route.window.screen.handle_palette_click(clipboard)
        || route.window.screen.handle_search_click(clipboard)
        || route.window.screen.handle_island_click(
            &route.window.winit_window,
            clipboard,
            false,
            chrome_press,
        );
    if overlay_hit {
        route.request_redraw();
        return true;
    }
    #[cfg(target_os = "macos")]
    maybe_start_macos_window_drag(route);
    if route.window.screen.handle_scrollbar_click() {
        route.request_redraw();
        return true;
    }
    false
}

#[cfg(target_os = "macos")]
fn maybe_start_macos_window_drag(route: &mut Route) {
    if route.window.screen.allow_manual_dragging
        && !route.window.screen.is_chromeless_single_tab()
    {
        let scale = route.window.screen.sugarloaf.scale_factor();
        if route.window.screen.mouse.y
            <= (crate::renderer::island::ISLAND_HEIGHT * scale) as f64
        {
            route.window.screen.start_window_drag(&route.window.winit_window);
        }
    }
}

pub(super) fn handle_chrome_press(
    route: &mut Route,
    clipboard: &mut terminal_backend::clipboard::Clipboard,
    button: MouseButton,
    chrome_press: Option<crate::screen::ChromePress>,
) -> bool {
    if button == MouseButton::Left {
        return handle_left_chrome_press(route, clipboard, chrome_press);
    }
    if button == MouseButton::Right
        && route.window.screen.handle_island_click(
            &route.window.winit_window,
            clipboard,
            true,
            chrome_press,
        )
    {
        route.request_redraw();
        return true;
    }
    false
}

fn handle_pixel_scroll(
    route: &mut Route,
    mut lpos: PhysicalPosition<f64>,
    phase: TouchPhase,
) {
    match phase {
        TouchPhase::Started => {
            route.window.screen.mouse.accumulated_scroll = Default::default();
        }
        TouchPhase::Moved => {
            if lpos.x.abs() / lpos.x.hypot(lpos.y) > 0.9 {
                lpos.y = 0.;
            } else {
                lpos.x = 0.;
            }
            route.window.screen.scroll(lpos.x, lpos.y);
        }
        _ => (),
    }
}

impl Application<'_> {
    pub(super) fn handle_mouse_wheel(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        delta: MouseScrollDelta,
        phase: TouchPhase,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        if route.path != RoutePath::Terminal
            || route.window.screen.renderer.confirm_quit.is_active()
            || route.window.screen.renderer.confirm_paste.is_active()
        {
            return;
        }
        if self.config.hide_cursor_when_typing {
            route.window.winit_window.set_cursor_visible(true);
        }
        match delta {
            MouseScrollDelta::LineDelta(columns, lines) => {
                let cell = route.window.screen.ctx().current().dimension.dimension;
                if cell.width > 0.0 && cell.height > 0.0 {
                    route.window.screen.scroll(
                        (columns * cell.width) as f64,
                        (lines * cell.height) as f64,
                    );
                }
            }
            MouseScrollDelta::PixelDelta(lpos) => handle_pixel_scroll(route, lpos, phase),
        }
        route.request_redraw();
    }
}
