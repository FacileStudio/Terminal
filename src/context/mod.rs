mod drag;
mod events;
mod focus;
mod lifecycle;
mod pending_update;
pub mod renderable;
mod renderable_kitty;
mod spawn;
mod split_create;
mod splits;
mod start;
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
pub use start::create_mock_context;
pub use start::ContextStartSpec;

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
    pub main_fd: Arc<i32>,
    pub shell_pid: u32,
    pub(super) child_terminator: teletypewriter::ChildTerminator,
    pub rich_text_id: usize,
    pub dimension: ContextDimension,
    pub title: ContextTitle,
    pub title_dirty: bool,
    pub spawned_program: String,
    pub exited: bool,
    pub(super) _io_thread:
        Option<JoinHandle<(Machine<teletypewriter::Pty, T>, performer::State)>>,
}

impl<T: EventListener> Drop for Context<T> {
    fn drop(&mut self) {
        let _ = self.messenger.channel.send(Msg::Shutdown);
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
        shell = Shell {
            program: editor.program,
            args,
        };
    } else if path_buf.is_dir() {
        working_dir = Some(path_buf.display().to_string());
    }
    (shell, working_dir)
}
