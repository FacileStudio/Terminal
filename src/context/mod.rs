mod drag;
mod events;
mod focus;
mod lifecycle;
mod pending_update;
pub mod renderable;
mod spawn;
mod split_create;
mod splits;
mod tab_lookup;
mod tab_meta;
mod tab_order;
mod tabs;
pub mod title;
mod titles;
mod window_actions;

#[cfg(test)]
mod renderable_fuzz_tests;
#[cfg(test)]
mod renderable_test_helpers;
#[cfg(test)]
mod renderable_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod title_tests;

pub use crate::layout::{ContextDimension, ContextGrid, ContextGridItem};
#[cfg(test)]
pub use spawn::create_mock_context;

use crate::ansi::CursorShape;
use crate::context::title::ContextTitle;
use crate::event::sync::TerminalLock;
use crate::event::Msg;
use crate::layout::{BorderDirection, GridId, ResizeState};
use crate::messenger::Messenger;
use crate::performer::{self, Machine};
use renderable::RenderableContent;
use smallvec::SmallVec;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use terminal_backend::config::Shell;
use terminal_backend::crosswords::Crosswords;
use terminal_backend::event::{EventListener, WindowId};
use terminal_backend::selection::SelectionRange;

static ROUTE_ID_COUNTER: AtomicUsize = AtomicUsize::new(1);

/// A route id no pane has had before; starts at 1 since 0 is the sentinel.
pub fn next_route_id() -> usize {
    ROUTE_ID_COUNTER.fetch_add(1, Ordering::SeqCst)
}

static RICH_TEXT_ID_COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Generate a unique rich text ID for terminal contexts.
pub fn next_rich_text_id() -> usize {
    RICH_TEXT_ID_COUNTER.fetch_add(1, Ordering::Relaxed)
}

pub struct Context<T: EventListener> {
    pub route_id: usize,
    pub terminal: Arc<TerminalLock<Crosswords<T>>>,
    pub renderable_content: RenderableContent,
    pub messenger: Messenger,
    #[cfg(not(target_os = "windows"))]
    pub main_fd: Arc<i32>,
    #[cfg(not(target_os = "windows"))]
    pub shell_pid: u32,
    #[cfg(not(target_os = "windows"))]
    pub(super) child_terminator: teletypewriter::ChildTerminator,
    pub rich_text_id: usize,
    pub dimension: ContextDimension,
    pub title: ContextTitle,
    pub title_dirty: bool,
    pub spawned_program: String,
    pub exited: bool,
    pub(super) _io_thread: Option<JoinHandle<(Machine<teletypewriter::Pty, T>, performer::State)>>,
}

impl<T: EventListener> Drop for Context<T> {
    fn drop(&mut self) {
        let _ = self.messenger.channel.send(Msg::Shutdown);
        #[cfg(not(target_os = "windows"))]
        let _ = self.child_terminator.hangup();
    }
}

impl<T: EventListener> Context<T> {
    #[inline]
    pub fn set_selection(&mut self, selection_range: Option<SelectionRange>) {
        let old_selection = self.renderable_content.selection_range;
        if old_selection != selection_range {
            let mut terminal = self.terminal.lock();
            for range in old_selection.iter().chain(selection_range.iter()) {
                terminal.damage_range_rows(range);
            }
            drop(terminal);
            self.renderable_content
                .pending_update
                .set_terminal_damage(terminal_backend::event::TerminalDamage::Partial);
        }
        self.renderable_content.selection_range = selection_range;
    }
}

#[derive(Clone, Default)]
pub struct ContextManagerConfig {
    #[cfg(test)]
    pub dead_pty: bool,
    pub shell: Shell,
    #[cfg(not(target_os = "windows"))]
    pub use_fork: bool,
    pub shell_integration: bool,
    pub working_dir: Option<String>,
    pub spawn_performer: bool,
    pub cwd: bool,
    pub is_native: bool,
    pub split_color: [f32; 4],
    pub split_active_color: [f32; 4],
    pub panel: terminal_backend::config::layout::Panel,
    pub title: terminal_backend::config::title::Title,
    pub keyboard: terminal_backend::config::keyboard::Keyboard,
    pub scrollback_history_limit: usize,
    pub scrollback_compression: bool,
    pub grapheme_clustering: bool,
    pub colors: terminal_backend::config::colors::term::List,
    pub cursor_shape: CursorShape,
    pub cursor_blinking: Option<bool>,
}

pub(super) const DEFAULT_CONTEXT_CAPACITY: usize = 28;

#[derive(Debug, Clone, Copy)]
pub(super) struct BorderDrag {
    pub(super) grid: GridId,
    pub(super) shape: u64,
    pub(super) state: ResizeState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DragStep {
    pub direction: BorderDirection,
    pub visible: bool,
}

pub struct ContextManager<T: EventListener> {
    pub(super) contexts: SmallVec<[ContextGrid<T>; DEFAULT_CONTEXT_CAPACITY]>,
    pub(super) current_index: usize,
    pub(super) current_route: usize,
    pub(super) window_focused: bool,
    pub(super) focused_route: Option<usize>,
    pub(super) border_drag: Option<BorderDrag>,
    #[allow(unused)]
    pub(super) capacity: usize,
    pub(super) event_proxy: T,
    pub(super) window_id: WindowId,
    pub config: ContextManagerConfig,
}

pub fn process_open_url(
    mut shell: Shell,
    mut working_dir: Option<String>,
    editor: Shell,
    open_url: Option<&str>,
) -> (Shell, Option<String>) {
    let Some(raw) = open_url else {
        return (shell, working_dir);
    };
    let Ok(url) = url::Url::parse(raw) else {
        return (shell, working_dir);
    };
    let Ok(path_buf) = url.to_file_path() else {
        return (shell, working_dir);
    };
    if !path_buf.exists() {
        return (shell, working_dir);
    }
    if path_buf.is_file() {
        let mut args = editor.args;
        args.push(path_buf.display().to_string());
        shell = Shell { program: editor.program, args };
    } else if path_buf.is_dir() {
        working_dir = Some(path_buf.display().to_string());
    }
    (shell, working_dir)
}

impl<T: EventListener + Clone + Send + 'static> ContextManager<T> {
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn start(
        event_proxy: T,
        window_id: WindowId,
        rich_text_id: usize,
        ctx_config: ContextManagerConfig,
        size: ContextDimension,
        scaled_margin: terminal_backend::config::layout::Margin,
        sugarloaf_errors: Option<terminal_backend::sugarloaf::SugarloafErrors>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let initial_context = Self::create_initial_context(
            &event_proxy, window_id, rich_text_id, size, &ctx_config,
        );
        if let Some(errors) = sugarloaf_errors.filter(|e| !e.fonts_not_found.is_empty()) {
            let report = terminal_backend::error::RioErrorType::FontsNotFound(errors.fonts_not_found);
            let err = terminal_backend::error::RioError {
                report,
                level: terminal_backend::error::RioErrorLevel::Warning,
            };
            event_proxy.send_event(crate::event::RioEvent::ReportToAssistant(err), window_id);
        }
        let grid = ContextGrid::new(
            initial_context, scaled_margin, ctx_config.split_color,
            ctx_config.split_active_color, ctx_config.panel,
        );
        let mut manager = ContextManager {
            current_index: 0, current_route: 0, window_focused: false, focused_route: None,
            border_drag: None, contexts: smallvec::smallvec![grid],
            capacity: DEFAULT_CONTEXT_CAPACITY, event_proxy, window_id, config: ctx_config,
        };
        manager.sync_window_title();
        Ok(manager)
    }

    #[cfg(test)]
    pub fn start_with_capacity(
        capacity: usize,
        event_proxy: T,
        window_id: WindowId,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let config = ContextManagerConfig { dead_pty: true, ..ContextManagerConfig::default() };
        let initial_context = Self::create_context(
            event_proxy.clone(), window_id, 0, ContextDimension::default(), &config,
        )?;
        let grid = ContextGrid::new(
            initial_context, terminal_backend::config::layout::Margin::default(),
            config.split_color, config.split_active_color, config.panel,
        );
        Ok(ContextManager {
            current_index: 0, current_route: 0, window_focused: false, focused_route: None,
            border_drag: None, contexts: smallvec::smallvec![grid],
            capacity, event_proxy, window_id, config,
        })
    }
}
