use crate::context::renderable::{BackgroundState, WindowUpdate};
use crate::ime::{Preedit, PreeditCursor};
use crate::renderer::utils::update_colors_based_on_theme;
use crate::router::{routes::RoutePath, Route};
use terminal_window::event::{ElementState, Ime, WindowEvent};
use terminal_window::event_loop::{ActiveEventLoop, ControlFlow};
#[cfg(target_os = "macos")]
use terminal_window::platform::macos::WindowExtMacOS;
use terminal_window::window::CursorIcon;

use super::Application;

fn build_ime_preedit(
    route: &Route,
    text: String,
    cursor_offset: Option<(usize, usize)>,
) -> Option<Preedit> {
    if text.is_empty() || route.modal_owns_input() {
        return None;
    }
    let cursor = match cursor_offset {
        Some((start, _)) => PreeditCursor::Byte(start),
        None => PreeditCursor::Hidden,
    };
    Some(Preedit::new(text, cursor))
}

fn apply_window_update(
    route: &mut Route,
    update: WindowUpdate,
    config: &terminal_backend::config::Config,
) {
    let WindowUpdate::Background(bg_state) = update;
    #[allow(unused_variables)]
    let bg_color = match bg_state {
        BackgroundState::Set(color) => color,
        BackgroundState::Reset => config.colors.background.1,
    };
    #[cfg(target_os = "macos")]
    route.window.winit_window.set_background_color(
        bg_color.r, bg_color.g, bg_color.b, bg_color.a,
    );
    #[cfg(target_os = "windows")]
    {
        use terminal_window::platform::windows::WindowExtWindows;
        route.window.winit_window.set_title_bar_background_color(
            bg_color.r, bg_color.g, bg_color.b, bg_color.a,
        );
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = route;
}

impl Application<'_> {
    pub(super) fn handle_ime(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        ime: Ime,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        match ime {
            Ime::Commit(text) => {
                if !route.overlay_commit_text(&text) && !route.modal_owns_input() {
                    let bracketed = text.chars().count() > 1;
                    route.window.screen.paste(text, bracketed);
                }
            }
            Ime::Preedit(text, cursor_offset) => {
                let preedit = build_ime_preedit(route, text, cursor_offset);
                if route.window.screen.set_ime_preedit(preedit) {
                    route.request_redraw();
                }
            }
            Ime::Enabled => route.window.screen.ime.set_enabled(true),
            Ime::Disabled => {
                let had_preedit = route.window.screen.ime.preedit().is_some();
                route.window.screen.ime.set_enabled(false);
                if had_preedit {
                    route.window.screen.mark_dirty();
                    route.request_redraw();
                }
            }
        }
    }

    pub(super) fn handle_window_state_event(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::Focused(focused) => self.handle_focused(window_id, focused),
            WindowEvent::Occluded(occluded) => self.handle_occluded(window_id, occluded),
            WindowEvent::CursorLeft { .. } => {
                if let Some(route) = self.router.routes.get_mut(&window_id) {
                    if route.window.screen.clear_close_button_hover() {
                        route.request_redraw();
                    }
                }
            }
            other => self.handle_window_geometry_or_theme(window_id, other),
        }
    }

    fn handle_window_geometry_or_theme(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        event: WindowEvent,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        match event {
            WindowEvent::ThemeChanged(new_theme) if self.config.force_theme.is_none() => {
                update_colors_based_on_theme(&mut self.config, Some(new_theme));
                route.window.screen.update_config(&self.config, &self.router.font_library, false);
                route.window.configure_window(&self.config);
                route.request_redraw();
            }
            WindowEvent::DroppedFile(path) if !route.window.screen.renderer.assistant.is_active() => {
                let escaped = crate::platform::shell_escape(&path.to_string_lossy());
                route.window.screen.paste(escaped + " ", true);
            }
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                route.window.screen.resize(size);
                if self.title_tracks_size {
                    route.window.screen.refresh_titles();
                }
                route.request_redraw();
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                let size = route.window.winit_window.inner_size();
                route.window.screen.set_scale(scale_factor as f32, size);
                route.window.update_vblank_interval();
                route.request_redraw();
            }
            _ => {}
        }
    }

    fn handle_focused(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        focused: bool,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        if self.config.hide_cursor_when_typing {
            route.window.winit_window.set_cursor_visible(true);
        }
        let focus_changed = route.window.is_focused != focused;
        route.window.is_focused = focused;
        route.window.focus_seen = true;

        if !focused && route.window.screen.context_manager.end_border_drag() {
            route.window.screen.mouse.left_button_state = ElementState::Released;
            route.window.screen.mouse.hint_click_latched = None;
            route.window.winit_window.set_cursor(CursorIcon::Default);
        }
        if focused && route.window.screen.reconcile_scale(&route.window.winit_window) {
            route.window.update_vblank_interval();
            route.request_redraw();
        } else if focus_changed {
            route.request_redraw();
        }
        route.window.screen.on_focus_change(focused);
    }

    fn handle_occluded(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        occluded: bool,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        let was_occluded = route.window.is_occluded;
        route.window.is_occluded = occluded;
        if was_occluded && !occluded {
            route.window.needs_render_after_occlusion = true;
            if route.window.screen.reconcile_scale(&route.window.winit_window) {
                route.window.update_vblank_interval();
            }
            route.request_redraw();
        }
    }

    pub(super) fn handle_redraw_requested(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: terminal_backend::event::WindowId,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        route.begin_render();
        match route.path {
            RoutePath::Welcome => route.window.screen.render_welcome(),
            RoutePath::Terminal => {
                if let Some(update) = route.window.screen.render() {
                    apply_window_update(route, update, &self.config);
                }
                route.window.screen.update_ime_cursor_position_if_needed(&route.window.winit_window);
            }
        }
        #[cfg(target_os = "windows")]
        if !route.window.initial_frame_rendered {
            use terminal_window::platform::windows::WindowExtWindows;
            route.window.winit_window.set_cloaked(false);
            route.window.initial_frame_rendered = true;
        }
        if self.config.renderer.strategy.is_game() {
            route.request_redraw();
            event_loop.set_control_flow(ControlFlow::Poll);
        } else {
            if route.window.screen.ctx().current().renderable_content.pending_update.is_dirty() {
                route.request_redraw();
            }
            event_loop.set_control_flow(ControlFlow::Wait);
        }
    }
}
