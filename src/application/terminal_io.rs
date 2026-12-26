use crate::context::renderable::BackgroundState;
use crate::event::RioEvent;
use crate::router::{Route, Router};
use terminal_backend::clipboard::Clipboard;
use terminal_backend::config::colors::{ColorRgb, NamedColor};

use super::Application;

fn handle_clipboard_event(route: &mut Route, clipboard: &mut Clipboard, event: RioEvent) {
    let allowed = route.window.is_focused || !route.window.focus_seen;
    match event {
        RioEvent::ClipboardLoad(route_id, clipboard_type, format) => {
            let text = if allowed {
                format(clipboard.get(clipboard_type).as_str()).into_bytes()
            } else {
                Vec::new()
            };
            if let Some(item) = route.window.screen.context_manager.get_by_route_id(route_id) {
                item.val.messenger.send_reply(text);
            }
        }
        RioEvent::ClipboardStore(clipboard_type, content) if allowed => {
            clipboard.set(clipboard_type, content);
        }
        _ => {}
    }
}

fn handle_color_request(
    route: &mut Route,
    route_id: usize,
    index: usize,
    format: std::sync::Arc<dyn Fn(ColorRgb) -> String + Send + Sync>,
) {
    let renderer_color = route.window.screen.renderer.colors[index];
    let Some(item) = route.window.screen.context_manager.get_by_route_id(route_id) else {
        return;
    };
    let terminal = item.val.terminal.lock();
    let color = match terminal.colors()[index] {
        Some(color) => Some(ColorRgb::from_color_arr(color)),
        None if index == crate::crosswords::NamedColor::Cursor as usize => None,
        None => Some(ColorRgb::from_color_arr(renderer_color)),
    };
    drop(terminal);
    let text = color.map(|c| format(c).into_bytes()).unwrap_or_default();
    item.val.messenger.send_reply(text);
}

fn handle_color_change(
    route: &mut Route,
    route_id: usize,
    index: usize,
    color: Option<ColorRgb>,
) {
    if index != NamedColor::Foreground as usize + 1 {
        return;
    }
    let grid = route.window.screen.context_manager.current_grid_mut();
    if let Some(context_item) = grid.get_by_route_id(route_id) {
        context_item.context_mut().renderable_content.background = Some(match color {
            Some(c) => BackgroundState::Set(c.to_wgpu()),
            None => BackgroundState::Reset,
        });
    }
}

fn handle_pty_reply_event(route: &mut Route, event: RioEvent) {
    match event {
        RioEvent::FocusReport(route_id, _) => {
            if let Some(item) = route.window.screen.context_manager.get_by_route_id(route_id) {
                let terminal = item.val.terminal.lock();
                item.val.messenger.send_write(terminal.focus_report().as_bytes());
            }
        }
        RioEvent::PtyWrite(route_id, text) => {
            if let Some(item) = route.window.screen.context_manager.get_by_route_id(route_id) {
                item.val.messenger.send_reply(text.into_bytes());
            }
        }
        RioEvent::TextAreaSizeRequest(route_id, format) => {
            if let Some(item) = route.window.screen.context_manager.get_by_route_id(route_id) {
                let dims = crate::renderer::utils::terminal_dimensions(&item.val.dimension);
                item.val.messenger.send_reply(format(dims).into_bytes());
            }
        }
        RioEvent::ColorRequest(id, index, fmt) => handle_color_request(route, id, index, fmt),
        RioEvent::ColorChange(id, index, color) => handle_color_change(route, id, index, color),
        _ => {}
    }
}

impl Application<'_> {
    pub(super) fn handle_terminal_io_event(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        event: RioEvent,
    ) {
        let Router { routes, clipboard, .. } = &mut self.router;
        let Some(route) = routes.get_mut(&window_id) else {
            return;
        };
        match event {
            RioEvent::SyncWindowTitle => route.sync_window_title(),
            RioEvent::TitleWithSubtitle(title, subtitle) => {
                route.set_window_title(&title);
                route.set_window_subtitle(&subtitle);
            }
            RioEvent::MouseCursorDirty => route.window.screen.reset_mouse(),
            RioEvent::Scroll(scroll) => {
                route
                    .window
                    .screen
                    .context_manager
                    .current_mut()
                    .terminal
                    .lock()
                    .scroll_display(scroll);
            }
            RioEvent::ClipboardLoad(_, _, _) | RioEvent::ClipboardStore(_, _) => {
                handle_clipboard_event(route, clipboard, event);
            }
            other => handle_pty_reply_event(route, other),
        }
    }
}
