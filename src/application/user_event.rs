use crate::event::{EventPayload, RioEvent, RioEventType};
use crate::scheduler::{TimerId, Topic};
use terminal_window::event_loop::ActiveEventLoop;

use super::Application;

fn should_skip_render(
    config: &terminal_backend::config::Config,
    route: &crate::router::Route,
) -> bool {
    let unfocused = config.renderer.disable_unfocused_render
        && !route.window.is_focused
        && route.window.focus_seen;
    let occluded = config.renderer.disable_occluded_render
        && route.window.is_occluded
        && !route.window.needs_render_after_occlusion;
    unfocused || occluded
}

impl Application<'_> {
    pub(super) fn handle_user_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        event: EventPayload,
    ) {
        let window_id = event.window_id;
        let RioEventType::Rio(rio_event) = event.payload else {
            return;
        };
        match rio_event {
            RioEvent::Render | RioEvent::RenderRoute(_) | RioEvent::TerminalDamaged(_) => {
                self.handle_render_event(window_id, rio_event);
            }
            RioEvent::UpdateGraphics { route_id, queues } => {
                self.handle_update_graphics(window_id, route_id, queues);
            }
            RioEvent::UpdateConfig => self.handle_update_config(event_loop),
            RioEvent::CloseTerminal(id) => self.handle_close_terminal(event_loop, window_id, id),
            RioEvent::GlyphProtocolInstalled { .. }
            | RioEvent::GlyphProtocolQuery { .. }
            | RioEvent::GlyphProtocolGraphemeQuery { .. } => {
                self.handle_glyph_protocol_event(window_id, rio_event);
            }
            other => self.dispatch_remaining_user_event(event_loop, window_id, other),
        }
    }

    fn dispatch_remaining_user_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: terminal_backend::event::WindowId,
        event: RioEvent,
    ) {
        if self.try_handle_window_control_event(event_loop, window_id, &event) {
            return;
        }
        #[cfg(target_os = "macos")]
        if self.try_handle_macos_window_event(event_loop, window_id, &event) {
            return;
        }
        self.handle_terminal_user_event(window_id, event);
    }

    fn handle_render_event(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        event: RioEvent,
    ) {
        let is_event_based = self.config.renderer.strategy.is_event_based();
        match event {
            RioEvent::Render => {
                let Some(route) = self.router.routes.get_mut(&window_id) else {
                    return;
                };
                if !should_skip_render(&self.config, route) {
                    route.window.needs_render_after_occlusion = false;
                    route.request_redraw();
                }
            }
            RioEvent::RenderRoute(route_id) if is_event_based => {
                self.handle_render_route(window_id, route_id);
            }
            RioEvent::TerminalDamaged(route_id) if is_event_based => {
                let Some(route) = self.router.routes.get_mut(&window_id) else {
                    return;
                };
                if !should_skip_render(&self.config, route) {
                    if let Some(item) = route.window.screen.ctx_mut().get_by_route_id(route_id) {
                        item.val.renderable_content.pending_update.set_dirty();
                        route.request_redraw();
                    }
                }
            }
            _ => {}
        }
    }

    fn handle_render_route(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        route_id: usize,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        if should_skip_render(&self.config, route) {
            if !route.window.is_focused && route.window.screen.renderer.scrollbar.needs_redraw() {
                route.request_redraw();
            }
            return;
        }
        route.window.needs_render_after_occlusion = false;
        if let Some(item) = route.window.screen.ctx_mut().get_by_route_id(route_id) {
            item.val.renderable_content.pending_update.set_dirty();
        }
        if let Some(wait) = route.window.wait_until() {
            let id = TimerId::new(Topic::RenderRoute, route_id);
            let ev = EventPayload::new(RioEventType::Rio(RioEvent::Render), window_id);
            self.schedule_once(id, ev, wait);
        } else {
            route.request_redraw();
        }
    }

    fn handle_update_graphics(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        route_id: usize,
        queues: terminal_backend::ansi::graphics::UpdateQueues,
    ) {
        use terminal_backend::sugarloaf::{route_image_key, GraphicDataEntry};

        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        if route.window.screen.context_manager.get_by_route_id(route_id).is_none() {
            return;
        }
        let sugarloaf = &mut route.window.screen.sugarloaf;
        for data in queues.pending {
            let key = route_image_key(route_id, crate::renderer::atlas_image_key(data.id.get()));
            sugarloaf.image_data.insert(key, GraphicDataEntry::from_graphic_data(data));
        }
        for key in queues.remove_queue {
            sugarloaf.remove_image(route_image_key(route_id, key));
        }
        for (image_id, data) in queues.pending_images {
            let key = route_image_key(route_id, crate::renderer::kitty_image_key(image_id));
            sugarloaf.image_data.insert(key, GraphicDataEntry::from_graphic_data(data));
        }
        if let Some(item) = route.window.screen.ctx_mut().get_by_route_id(route_id) {
            item.val.renderable_content.pending_update.set_dirty();
        }
        route.request_redraw();
    }

    fn handle_close_terminal(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: terminal_backend::event::WindowId,
        route_id: usize,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        if self.config.hold && route.window.screen.context_manager.hold_exited(route_id) {
            route.request_redraw();
            return;
        }
        route
            .window
            .screen
            .sugarloaf
            .font_library()
            .remove_glyph_registry(route_id);
        let should_close = route
            .window
            .screen
            .context_manager
            .should_close_context_manager(route_id, &mut route.window.screen.sugarloaf);
        if should_close {
            self.router.routes.remove(&window_id);
            self.scheduler.unschedule_window(route_id);
            if self.router.routes.is_empty() {
                event_loop.exit();
            }
        } else {
            route.window.screen.refresh_titles();
            let size = route.window.screen.context_manager.len();
            route.window.screen.resize_top_or_bottom_line(size);
        }
    }
}
