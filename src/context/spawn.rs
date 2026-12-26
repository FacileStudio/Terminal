use super::renderable::RenderableContent;
use super::start::create_dead_context;
use super::title::{update_title, ContextTitle};
use super::{
    next_route_id, Context, ContextDimension, ContextManager, ContextManagerConfig,
};
use crate::event::sync::TerminalLock;
use crate::event::RioEvent;
use crate::messenger::Messenger;
use crate::performer::Machine;
use std::error::Error;
use std::sync::Arc;
use terminal_backend::crosswords::pos::CursorState;
use terminal_backend::crosswords::{Crosswords, MIN_COLUMNS, MIN_LINES};
use terminal_backend::error::{RioError, RioErrorLevel, RioErrorType};
use terminal_backend::event::{EventListener, WindowId};

use teletypewriter::{create_pty_with_fork, create_pty_with_spawn};

fn spawned_program_name(config: &ContextManagerConfig) -> String {
    let program = match config.shell.program.as_deref() {
        Some(program) if !program.is_empty() => program.to_string(),
        _ => teletypewriter::default_shell_program(),
    };
    std::path::Path::new(&program)
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or(program)
}

fn build_terminal<T: EventListener>(
    dimension: ContextDimension,
    event_proxy: T,
    window_id: WindowId,
    route_id: usize,
    config: &ContextManagerConfig,
) -> Arc<TerminalLock<Crosswords<T>>> {
    let mut terminal = Crosswords::new(
        dimension,
        config.cursor_shape,
        event_proxy,
        window_id,
        route_id,
        config.scrollback_history_limit,
    );
    terminal.set_grapheme_clustering(config.grapheme_clustering);
    terminal.set_compress_when_quiet(config.scrollback_compression);
    terminal.set_default_colors(config.colors);
    terminal.set_glyph_grapheme_query(true);
    terminal.set_default_cursor_style(config.cursor_shape, config.cursor_blinking);
    Arc::new(TerminalLock::new(terminal))
}

fn create_platform_pty(
    shell_program: Option<&str>,
    shell_args: &[String],
    env: &[(String, String)],
    dimension: &ContextDimension,
    config: &ContextManagerConfig,
) -> std::io::Result<teletypewriter::Pty> {
    let cols: u16 = dimension.columns.try_into().unwrap_or(MIN_COLUMNS as u16);
    let rows: u16 = dimension.lines.try_into().unwrap_or(MIN_LINES as u16);
    let winsize = crate::renderer::utils::terminal_dimensions(dimension);
    if config.use_fork {
        log::info!("rio -> teletypewriter: create_pty_with_fork");
        return create_pty_with_fork(
            shell_program,
            shell_args,
            &config.working_dir,
            env,
            cols,
            rows,
            winsize.width,
            winsize.height,
        );
    }
    log::info!("rio -> teletypewriter: create_pty_with_spawn");
    create_pty_with_spawn(
        shell_program,
        shell_args.to_vec(),
        &config.working_dir,
        (!env.is_empty()).then(|| env.to_vec()),
        cols,
        rows,
        winsize.width,
        winsize.height,
    )
}

fn spawn_pty(
    dimension: &ContextDimension,
    config: &ContextManagerConfig,
) -> Result<teletypewriter::Pty, Box<dyn Error>> {
    let integration = if config.shell_integration {
        crate::shell_integration::prepare(
            config.shell.program.as_deref(),
            &config.shell.args,
        )
    } else {
        crate::shell_integration::SpawnIntegration::default()
    };
    let (shell_program, shell_args) = match &integration.command {
        Some((program, args)) => (program.as_deref(), args.as_slice()),
        None => (
            config.shell.program.as_deref(),
            config.shell.args.as_slice(),
        ),
    };
    create_platform_pty(
        shell_program,
        shell_args,
        &integration.env,
        dimension,
        config,
    )
    .map_err(|err| {
        log::error!("{err:?}");
        Box::new(err) as Box<dyn Error>
    })
}

impl<T: EventListener + Clone + Send + 'static> ContextManager<T> {
    pub(super) fn create_initial_context(
        event_proxy: &T,
        window_id: WindowId,
        rich_text_id: usize,
        size: ContextDimension,
        ctx_config: &ContextManagerConfig,
    ) -> Context<T> {
        Self::create_context(
            event_proxy.clone(),
            window_id,
            rich_text_id,
            size,
            ctx_config,
        )
        .unwrap_or_else(|err| {
            log::error!("{err:?}");
            event_proxy.send_event(
                RioEvent::ReportToAssistant(RioError {
                    report: RioErrorType::InitializationError(err.to_string()),
                    level: RioErrorLevel::Error,
                }),
                window_id,
            );
            create_dead_context(
                event_proxy.clone(),
                window_id,
                next_route_id(),
                0,
                ContextDimension::default(),
            )
        })
    }

    fn assemble_context(
        meta: (usize, usize, ContextDimension),
        config: &ContextManagerConfig,
        terminal: Arc<TerminalLock<Crosswords<T>>>,
        pty_info: (Arc<i32>, u32, teletypewriter::ChildTerminator),
        machine: Machine<teletypewriter::Pty, T>,
    ) -> Context<T> {
        let mut context = Context {
            route_id: meta.0,
            main_fd: pty_info.0,
            shell_pid: pty_info.1,
            child_terminator: pty_info.2,
            messenger: Messenger::new(machine.channel()),
            terminal,
            rich_text_id: meta.1,
            dimension: meta.2,
            renderable_content: RenderableContent::new(CursorState::new(
                config.cursor_shape.into(),
            )),
            title: ContextTitle::default(),
            title_dirty: false,
            spawned_program: spawned_program_name(config),
            exited: false,
            _io_thread: config.spawn_performer.then(|| machine.spawn()),
        };
        context.title = ContextTitle {
            content: update_title(&config.title.content, &context, None),
        };
        context
    }

    #[inline]
    pub(super) fn create_context(
        event_proxy: T,
        window_id: WindowId,
        rich_text_id: usize,
        dimension: ContextDimension,
        config: &ContextManagerConfig,
    ) -> Result<Context<T>, Box<dyn Error>> {
        let (route, ev, win, dim) = (next_route_id(), event_proxy, window_id, dimension);
        #[cfg(test)]
        if config.dead_pty {
            let ctx = create_dead_context(ev, win, route, rich_text_id, dim);
            let (sh, bl) = (config.cursor_shape, config.cursor_blinking);
            ctx.terminal.lock().set_default_cursor_style(sh, bl);
            return Ok(ctx);
        }
        let term = build_terminal(dim, ev.clone(), win, route, config);
        let pty = spawn_pty(&dim, config)?;
        let pty_info = (
            pty.child.id.clone(),
            *pty.child.pid.clone() as u32,
            pty.child.terminator(),
        );
        let mac = Machine::new(Arc::clone(&term), pty, ev, win, route)?;
        let meta = (route, rich_text_id, dim);
        Ok(Self::assemble_context(meta, config, term, pty_info, mac))
    }
}
