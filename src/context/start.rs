#[cfg(test)]
use super::next_route_id;
use super::renderable::RenderableContent;
use super::title::ContextTitle;
use super::{
    Context, ContextDimension, ContextGrid, ContextManager, ContextManagerConfig,
    DEFAULT_CONTEXT_CAPACITY,
};
use crate::ansi::CursorShape;
use crate::event::sync::TerminalLock;
use crate::event::RioEvent;
use crate::messenger::Messenger;
use std::sync::Arc;
use terminal_backend::config::layout::Margin;
use terminal_backend::crosswords::pos::CursorState;
use terminal_backend::crosswords::Crosswords;
use terminal_backend::error::{RioError, RioErrorLevel, RioErrorType};
use terminal_backend::event::{EventListener, WindowId};
use terminal_backend::sugarloaf::SugarloafErrors;

pub struct ContextStartSpec<T> {
    pub event_proxy: T,
    pub window_id: WindowId,
    pub rich_text_id: usize,
    pub config: ContextManagerConfig,
    pub size: ContextDimension,
    pub scaled_margin: Margin,
    pub sugarloaf_errors: Option<SugarloafErrors>,
}

fn report_missing_fonts<T: EventListener>(
    event_proxy: &T,
    window_id: WindowId,
    errors: Option<SugarloafErrors>,
) {
    if let Some(found) = errors.filter(|e| !e.fonts_not_found.is_empty()) {
        let err = RioError {
            report: RioErrorType::FontsNotFound(found.fonts_not_found),
            level: RioErrorLevel::Warning,
        };
        event_proxy.send_event(RioEvent::ReportToAssistant(err), window_id);
    }
}

pub(super) fn create_dead_context<T: EventListener>(
    event_proxy: T,
    window_id: WindowId,
    route_id: usize,
    rich_text_id: usize,
    dimension: ContextDimension,
) -> Context<T> {
    let terminal = Crosswords::new(
        dimension,
        CursorShape::Block,
        event_proxy,
        window_id,
        route_id,
        0,
    );
    let (sender, _receiver) = corcovado::channel::channel();
    Context {
        route_id,
        main_fd: Arc::new(-1),
        shell_pid: 1,
        child_terminator: teletypewriter::ChildTerminator::retired(),
        messenger: Messenger::new(sender),
        renderable_content: RenderableContent::new(CursorState::default()),
        terminal: Arc::new(TerminalLock::new(terminal)),
        rich_text_id,
        dimension,
        title: ContextTitle::default(),
        title_dirty: false,
        spawned_program: String::new(),
        exited: false,
        _io_thread: None,
    }
}

#[cfg(test)]
pub fn create_mock_context<T: EventListener + Clone + Send + 'static>(
    event_proxy: T,
    window_id: WindowId,
    rich_text_id: usize,
    dimension: ContextDimension,
) -> Context<T> {
    let config = ContextManagerConfig {
        dead_pty: true,
        ..ContextManagerConfig::default()
    };
    let route_id = next_route_id();
    let ctx =
        create_dead_context(event_proxy, window_id, route_id, rich_text_id, dimension);
    ctx.terminal
        .lock()
        .set_default_cursor_style(config.cursor_shape, config.cursor_blinking);
    ctx
}

impl<T: EventListener + Clone + Send + 'static> ContextManager<T> {
    fn from_grid(
        grid: ContextGrid<T>,
        capacity: usize,
        event_proxy: T,
        window_id: WindowId,
        config: ContextManagerConfig,
    ) -> Self {
        Self {
            current_index: 0,
            current_route: 0,
            window_focused: false,
            focused_route: None,
            border_drag: None,
            contexts: smallvec::smallvec![grid],
            capacity,
            event_proxy,
            window_id,
            config,
        }
    }

    #[inline]
    pub fn start(spec: ContextStartSpec<T>) -> Result<Self, Box<dyn std::error::Error>> {
        let initial_context = Self::create_initial_context(
            &spec.event_proxy,
            spec.window_id,
            spec.rich_text_id,
            spec.size,
            &spec.config,
        );
        report_missing_fonts(&spec.event_proxy, spec.window_id, spec.sugarloaf_errors);
        let grid = ContextGrid::new(
            initial_context,
            spec.scaled_margin,
            spec.config.split_color,
            spec.config.split_active_color,
            spec.config.panel,
        );
        let mut manager = Self::from_grid(
            grid,
            DEFAULT_CONTEXT_CAPACITY,
            spec.event_proxy,
            spec.window_id,
            spec.config,
        );
        manager.sync_window_title();
        Ok(manager)
    }

    #[cfg(test)]
    pub fn start_with_capacity(
        capacity: usize,
        event_proxy: T,
        window_id: WindowId,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let config = ContextManagerConfig {
            dead_pty: true,
            ..ContextManagerConfig::default()
        };
        let initial_context = Self::create_context(
            event_proxy.clone(),
            window_id,
            0,
            ContextDimension::default(),
            &config,
        )?;
        let grid = ContextGrid::new(
            initial_context,
            Margin::default(),
            config.split_color,
            config.split_active_color,
            config.panel,
        );
        Ok(Self::from_grid(
            grid,
            capacity,
            event_proxy,
            window_id,
            config,
        ))
    }
}
