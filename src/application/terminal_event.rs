use crate::event::{EventPayload, RioEvent, RioEventType};
use crate::renderer::island::PROGRESS_BAR_TIMEOUT;
use crate::scheduler::{TimerId, Topic};
use std::time::Duration;

use super::Application;

impl Application<'_> {
    pub(super) fn schedule_once(
        &mut self,
        timer_id: TimerId,
        event: EventPayload,
        duration: Duration,
    ) {
        if !self.scheduler.scheduled(timer_id) {
            self.scheduler.schedule(event, duration, false, timer_id);
        }
    }

    pub(super) fn handle_terminal_user_event(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        event: RioEvent,
    ) {
        match event {
            RioEvent::PrepareUpdateConfig
            | RioEvent::PrepareRender(_)
            | RioEvent::PrepareRenderOnRoute(_, _)
            | RioEvent::BlinkCursor(_, _) => self.handle_scheduled_event(window_id, event),
            RioEvent::ReportToAssistant(err) => {
                if let Some(r) = self.router.routes.get_mut(&window_id) { r.report_error(&err); }
            }
            RioEvent::CursorBlinkingChange => {
                if let Some(r) = self.router.routes.get_mut(&window_id) { r.request_redraw(); }
            }
            RioEvent::CursorBlinkingChangeOnRoute(id) => self.handle_cursor_blink_on_route(window_id, id),
            RioEvent::ProgressReport(report) => self.handle_progress_report(window_id, report),
            RioEvent::SelectionScrollTick => {
                if let Some(r) = self.router.routes.get_mut(&window_id) {
                    r.window.screen.selection_scroll_tick();
                    r.request_redraw();
                }
            }
            RioEvent::Bell(route_id) => self.ring_bell(window_id, route_id),
            RioEvent::CommandFinished { route_id, exit_status, duration } => {
                self.handle_command_finished(window_id, route_id, exit_status, duration);
            }
            RioEvent::DesktopNotification { title, body } => self.handle_desktop_notification(&title, &body),
            RioEvent::Title(id, title) => self.handle_title_change(window_id, id, Some(&title)),
            RioEvent::CurrentDirectoryChanged(id) => self.handle_title_change(window_id, id, None),
            other => self.handle_terminal_io_event(window_id, other),
        }
    }

    fn handle_scheduled_event(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        event: RioEvent,
    ) {
        let (id, payload, millis) = match event {
            RioEvent::PrepareUpdateConfig => {
                (TimerId::new(Topic::UpdateConfig, 0), RioEvent::UpdateConfig, 250)
            }
            RioEvent::PrepareRender(millis) => {
                let Some(route) = self.router.routes.get(&window_id) else {
                    return;
                };
                let cur = route.window.screen.ctx().current_route();
                (TimerId::new(Topic::Render, cur), RioEvent::Render, millis)
            }
            RioEvent::PrepareRenderOnRoute(millis, route_id) => (
                TimerId::new(Topic::ScheduledRenderRoute, route_id),
                RioEvent::RenderRoute(route_id),
                millis,
            ),
            RioEvent::BlinkCursor(millis, route_id) => (
                TimerId::new(Topic::CursorBlinking, route_id),
                RioEvent::CursorBlinkingChangeOnRoute(route_id),
                millis,
            ),
            _ => return,
        };
        let ev = EventPayload::new(RioEventType::Rio(payload), window_id);
        self.schedule_once(id, ev, Duration::from_millis(millis));
    }

    fn handle_cursor_blink_on_route(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        route_id: usize,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        if route_id == route.window.screen.ctx().current_route() {
            route
                .window
                .screen
                .ctx_mut()
                .current_mut()
                .renderable_content
                .pending_update
                .set_terminal_damage(terminal_backend::event::TerminalDamage::CursorOnly);
            route.request_redraw();
        }
    }

    fn handle_progress_report(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        report: terminal_backend::event::ProgressReport,
    ) {
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        let state = report.state;
        route.window.screen.renderer.progress_bar.set(report);
        if let Some(island) = &mut route.window.screen.renderer.island {
            island.set_progress_report(report);
        }
        route.request_overlay_redraw();

        let timer_id = TimerId::new(Topic::ProgressTimeout, u64::from(window_id) as usize);
        self.scheduler.unschedule(timer_id);
        if state != terminal_backend::event::ProgressState::Remove {
            self.scheduler.schedule(
                EventPayload::new(RioEventType::Rio(RioEvent::Render), window_id),
                PROGRESS_BAR_TIMEOUT,
                false,
                timer_id,
            );
        }
    }
}
