use crate::router::Route;
use terminal_window::event::ElementState;
use terminal_window::window::CursorIcon;

fn handle_assistant_hover(route: &mut Route, mx: f32, my: f32, win_w: f32) -> bool {
    if !route.window.screen.renderer.assistant.is_active() {
        return false;
    }
    let scale = route.window.screen.sugarloaf.scale_factor();
    if route.window.screen.renderer.assistant.hover(mx, my, win_w, scale) {
        route.request_overlay_redraw();
    }
    let icon = if route.window.screen.renderer.assistant.hovered_button().is_some() {
        CursorIcon::Pointer
    } else {
        CursorIcon::Default
    };
    route.window.winit_window.set_cursor(icon);
    true
}

pub(super) fn handle_overlay_hover(route: &mut Route, x: f64, y: f64) -> bool {
    let scale = route.window.screen.sugarloaf.scale_factor();
    let win_w = route.window.screen.sugarloaf.window_size().width;
    let (mx, my) = (x as f32 / scale, y as f32 / scale);

    if handle_assistant_hover(route, mx, my, win_w) {
        return true;
    }
    let palette = &mut route.window.screen.renderer.command_palette;
    if palette.is_enabled() {
        if palette.hover(mx, my, win_w, scale) {
            route.request_overlay_redraw();
        }
        route.window.winit_window.set_cursor(CursorIcon::Default);
        return true;
    }
    let search = &mut route.window.screen.renderer.search;
    if search.is_active() && search.hover(mx, my, win_w, scale) {
        route.window.screen.ctx_mut().current_mut().renderable_content.pending_update.set_dirty();
        route.request_redraw();
    }
    false
}

fn border_cursor(direction: crate::layout::BorderDirection) -> CursorIcon {
    match direction {
        crate::layout::BorderDirection::Vertical => CursorIcon::ColResize,
        crate::layout::BorderDirection::Horizontal => CursorIcon::RowResize,
    }
}

pub(super) fn handle_chrome_or_drag_motion(route: &mut Route, x: f64, y: f64) -> bool {
    let scale = route.window.screen.sugarloaf.scale_factor();
    let island_dragging = route.window.screen.mouse.left_button_state == ElementState::Pressed
        && route.window.screen.renderer.island.as_ref().is_some_and(|i| i.is_dragging());
    if island_dragging {
        route.window.screen.handle_tab_drag_move(x as f32 / scale);
        route.window.winit_window.set_cursor(CursorIcon::Default);
        route.request_redraw();
        return true;
    }
    if route.window.screen.update_close_button_hover(x, y) {
        route.request_redraw();
    }
    let island_height_px = (crate::renderer::island::ISLAND_HEIGHT * scale) as f64;
    let num_tabs = route.window.screen.ctx().len();
    if route.window.screen.renderer.navigation.chrome_band_reserved(num_tabs)
        && y <= island_height_px
    {
        route.window.winit_window.set_cursor(CursorIcon::Default);
        return true;
    }
    if route.window.screen.renderer.scrollbar.is_dragging() {
        route.window.screen.handle_scrollbar_drag(y as f32 / scale);
        route.window.winit_window.set_cursor(CursorIcon::Default);
        route.request_redraw();
        return true;
    }
    handle_border_or_scrollbar_hover(route, x, y)
}

fn handle_border_or_scrollbar_hover(route: &mut Route, x: f64, y: f64) -> bool {
    let cm = &mut route.window.screen.context_manager;
    if let Some(step) = cm.drag_border_to(x as f32, y as f32) {
        if step.visible {
            route.window.screen.renderer.trail_cursor.snap();
            route.window.winit_window.set_cursor(border_cursor(step.direction));
            route.window.screen.context_manager.request_render();
        } else {
            route.window.winit_window.set_cursor(CursorIcon::Default);
        }
        route.request_redraw();
        return true;
    }
    if let Some(border) = cm.current_grid().find_border_at_position(x as f32, y as f32) {
        route.window.winit_window.set_cursor(border_cursor(border.direction));
        route.window.screen.mouse.on_border = true;
        return true;
    }
    if route.window.screen.is_hovering_scrollbar() {
        route.window.winit_window.set_cursor(CursorIcon::Default);
        return true;
    }
    false
}
