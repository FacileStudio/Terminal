use crate::renderer::command_palette::PaletteAction;
use crate::router::route::Route;
use crate::router::routes::RoutePath;
use terminal_backend::clipboard::{Clipboard, ClipboardType};
use terminal_window::event::{ElementState, KeyEvent};
use terminal_window::keyboard::{Key, NamedKey};

pub fn handle_island_rename_key(route: &mut Route<'_>, key_event: &KeyEvent) {
    if let Some(ref mut island) = route.window.screen.renderer.island {
        island.handle_rename_input(key_event, &mut route.window.screen.context_manager);
    }
    route.request_overlay_redraw();
}

fn handle_palette_enter(route: &mut Route<'_>, clipboard: &mut Clipboard) {
    let selected_font = route.window.screen.renderer.command_palette.get_selected_font();
    let selected_action = route.window.screen.renderer.command_palette.get_selected_action();

    if let Some(font) = selected_font {
        clipboard.set(ClipboardType::Clipboard, font);
        route.window.screen.renderer.command_palette.set_enabled(false);
        route.request_overlay_redraw();
        return;
    }

    match selected_action {
        Some(PaletteAction::ListFonts) => {
            let fonts = route.window.screen.sugarloaf.font_family_names();
            route.window.screen.renderer.command_palette.enter_fonts_mode(fonts);
        }
        Some(action) => {
            route.window.screen.renderer.command_palette.set_enabled(false);
            route.window.screen.execute_palette_action(action, clipboard);
        }
        None => {
            route.window.screen.renderer.command_palette.set_enabled(false);
        }
    }
    route.request_overlay_redraw();
}

fn handle_palette_backspace(route: &mut Route<'_>) {
    let mut query = route.window.screen.renderer.command_palette.query.clone();
    if query.pop().is_some() {
        route.window.screen.renderer.command_palette.set_query(query);
        route.request_overlay_redraw();
    }
}

pub fn handle_command_palette_key(
    route: &mut Route<'_>,
    key_event: &KeyEvent,
    clipboard: &mut Clipboard,
) {
    if key_event.state != ElementState::Pressed {
        return;
    }
    let palette = &mut route.window.screen.renderer.command_palette;
    match &key_event.logical_key {
        Key::Named(NamedKey::Escape) => {
            palette.set_enabled(false);
            route.request_overlay_redraw();
        }
        Key::Named(NamedKey::ArrowUp) => {
            palette.move_selection_up();
            route.request_overlay_redraw();
        }
        Key::Named(NamedKey::ArrowDown | NamedKey::Tab) => {
            palette.move_selection_down();
            route.request_overlay_redraw();
        }
        Key::Named(NamedKey::Enter) => handle_palette_enter(route, clipboard),
        Key::Named(NamedKey::Backspace) => handle_palette_backspace(route),
        _ => {
            if let Some(text) = key_event.text.as_ref() {
                if palette.append_query(text.as_str()) {
                    route.request_overlay_redraw();
                }
            }
        }
    }
}

pub fn handle_confirm_quit_key(route: &mut Route<'_>, key_event: &KeyEvent) {
    if key_event.state != ElementState::Pressed {
        return;
    }
    match &key_event.logical_key {
        Key::Character(c) if matches!(c.as_str(), "n" | "N") => {
            route.window.screen.renderer.confirm_quit.set_active(false);
            route.request_overlay_redraw();
        }
        Key::Named(NamedKey::Escape) => {
            route.window.screen.renderer.confirm_quit.set_active(false);
            route.request_overlay_redraw();
        }
        Key::Character(c) if matches!(c.as_str(), "y" | "Y") => route.quit(),
        _ => {}
    }
}

pub fn handle_confirm_paste_key(route: &mut Route<'_>, key_event: &KeyEvent) {
    if key_event.state != ElementState::Pressed {
        return;
    }
    match &key_event.logical_key {
        Key::Character(c) if matches!(c.as_str(), "y" | "Y") => {
            if let Some(text) = route.window.screen.renderer.confirm_paste.take() {
                route.window.screen.paste(text, true);
            }
            route.request_overlay_redraw();
        }
        Key::Named(NamedKey::Enter) => {
            if let Some(text) = route.window.screen.renderer.confirm_paste.take() {
                route.window.screen.paste(text, true);
            }
            route.request_overlay_redraw();
        }
        Key::Character(c) if matches!(c.as_str(), "n" | "N") => {
            route.window.screen.renderer.confirm_paste.cancel();
            route.request_overlay_redraw();
        }
        Key::Named(NamedKey::Escape) => {
            route.window.screen.renderer.confirm_paste.cancel();
            route.request_overlay_redraw();
        }
        _ => {}
    }
}

pub fn handle_assistant_key(route: &mut Route<'_>, key_event: &KeyEvent) {
    if key_event.state == ElementState::Pressed
        && key_event.logical_key == Key::Named(NamedKey::Enter)
    {
        route.assistant.clear();
        route.window.screen.renderer.assistant.clear();
        route.request_overlay_redraw();
    }
}

pub fn handle_route_key(route: &mut Route<'_>, key_event: &KeyEvent) {
    let is_enter = key_event.state == ElementState::Pressed
        && key_event.logical_key == Key::Named(NamedKey::Enter);
    if route.path == RoutePath::Welcome && is_enter {
        terminal_backend::config::create_config_file(None);
        route.path = RoutePath::Terminal;
    }
}
