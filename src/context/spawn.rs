use super::renderable::RenderableContent;
use super::title::{update_title, ContextTitle};
use super::{
    next_route_id, Context, ContextDimension, ContextManager, ContextManagerConfig,
};
use crate::ansi::CursorShape;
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

#[cfg(target_os = "windows")]
use teletypewriter::create_pty;
#[cfg(not(target_os = "windows"))]
use teletypewriter::{create_pty_with_fork, create_pty_with_spawn};

fn spawned_program_name(config: &ContextManagerConfig) -> String {
    let program = match config.shell.program.as_deref() {
        Some(program) if !program.is_empty() => program.to_string(),
        _ => {
            #[cfg(unix)]
            {
                teletypewriter::default_shell_program()
            }
            #[cfg(not(unix))]
            {
                String::from("powershell")
            }
        }
    };
    std::path::Path::new(&program)
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or(program)
}

pub fn create_dead_context<T: EventListener>(
    event_proxy: T,
    window_id: WindowId,
    route_id: usize,
    rich_text_id: usize,
    dimension: ContextDimension,
) -> Context<T> {
    let terminal = Crosswords::new(dimension, CursorShape::Block, event_proxy, window_id, route_id, 0);
    let terminal = Arc::new(TerminalLock::new(terminal));
    let (sender, _receiver) = corcovado::channel::channel();

    Context {
        route_id,
        #[cfg(not(target_os = "windows"))]
        main_fd: Arc::new(-1),
        #[cfg(not(target_os = "windows"))]
        shell_pid: 1,
        #[cfg(not(target_os = "windows"))]
        child_terminator: teletypewriter::ChildTerminator::retired(),
        messenger: Messenger::new(sender),
        renderable_content: RenderableContent::new(CursorState::default()),
        terminal,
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
    let config = ContextManagerConfig { dead_pty: true, ..ContextManagerConfig::default() };
    ContextManager::create_context(event_proxy, window_id, rich_text_id, dimension, &config).unwrap()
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
    #[cfg(not(target_os = "windows"))]
    let winsize = crate::renderer::utils::terminal_dimensions(dimension);
    #[cfg(not(target_os = "windows"))]
    if config.use_fork {
        log::info!("rio -> teletypewriter: create_pty_with_fork");
        return create_pty_with_fork(
            shell_program, shell_args, &config.working_dir, env, cols, rows, winsize.width,
            winsize.height,
        );
    }
    #[cfg(not(target_os = "windows"))]
    {
        log::info!("rio -> teletypewriter: create_pty_with_spawn");
        create_pty_with_spawn(
            shell_program, shell_args.to_vec(), &config.working_dir,
            (!env.is_empty()).then(|| env.to_vec()), cols, rows, winsize.width, winsize.height,
        )
    }
    #[cfg(target_os = "windows")]
    create_pty(
        shell_program, shell_args.to_vec(), &config.working_dir,
        (!env.is_empty()).then(|| env.to_vec()), cols, rows,
    )
}

fn spawn_pty(
    dimension: &ContextDimension,
    config: &ContextManagerConfig,
) -> Result<teletypewriter::Pty, Box<dyn Error>> {
    let integration = if config.shell_integration {
        crate::shell_integration::prepare(config.shell.program.as_deref(), &config.shell.args)
    } else {
        crate::shell_integration::SpawnIntegration::default()
    };
    let (shell_program, shell_args) = match &integration.command {
        Some((program, args)) => (program.as_deref(), args.as_slice()),
        None => (config.shell.program.as_deref(), config.shell.args.as_slice()),
    };
    create_platform_pty(shell_program, shell_args, &integration.env, dimension, config).map_err(
        |err| {
            log::error!("{err:?}");
            Box::new(err) as Box<dyn Error>
        },
    )
}

impl<T: EventListener + Clone + Send + 'static> ContextManager<T> {
    pub(super) fn create_initial_context(
        event_proxy: &T,
        window_id: WindowId,
        rich_text_id: usize,
        size: ContextDimension,
        ctx_config: &ContextManagerConfig,
    ) -> Context<T> {
        Self::create_context(event_proxy.clone(), window_id, rich_text_id, size, ctx_config)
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
                    event_proxy.clone(), window_id, next_route_id(), 0, ContextDimension::default(),
                )
            })
    }

    #[inline]
    pub(super) fn create_context(
        event_proxy: T,
        window_id: WindowId,
        rich_text_id: usize,
        dimension: ContextDimension,
        config: &ContextManagerConfig,
    ) -> Result<Context<T>, Box<dyn Error>> {
        let route_id = next_route_id();
        #[cfg(test)]
        if config.dead_pty {
            let ctx = create_dead_context(event_proxy, window_id, route_id, rich_text_id, dimension);
            ctx.terminal.lock().set_default_cursor_style(config.cursor_shape, config.cursor_blinking);
            return Ok(ctx);
        }
        let terminal = build_terminal(dimension, event_proxy.clone(), window_id, route_id, config);
        let pty = spawn_pty(&dimension, config)?;
        #[cfg(not(target_os = "windows"))]
        let (main_fd, shell_pid, child_terminator) =
            (pty.child.id.clone(), *pty.child.pid.clone() as u32, pty.child.terminator());
        let machine = Machine::new(Arc::clone(&terminal), pty, event_proxy, window_id, route_id)?;
        let messenger = Messenger::new(machine.channel());
        let _io_thread = config.spawn_performer.then(|| machine.spawn());
        let mut context = Context {
            route_id,
            #[cfg(not(target_os = "windows"))]
            main_fd,
            #[cfg(not(target_os = "windows"))]
            shell_pid,
            #[cfg(not(target_os = "windows"))]
            child_terminator,
            messenger, terminal, rich_text_id, dimension,
            renderable_content: RenderableContent::new(CursorState::new(config.cursor_shape.into())),
            title: ContextTitle::default(), title_dirty: false,
            spawned_program: spawned_program_name(config), exited: false, _io_thread,
        };
        context.title = ContextTitle { content: update_title(&config.title.content, &context, None) };
        Ok(context)
    }
}
