use super::ContextManager;
use crate::ansi::mode::{NamedPrivateMode, PrivateMode};
use crate::ansi::{KeyboardModes, KeyboardModesApplyBehavior};
use crate::event::RioEvent;
use crate::layout::PanelImages;
use crate::performer::handler::Handler;
use terminal_backend::crosswords::pos::{CharsetIndex, StandardCharset};
use terminal_backend::crosswords::{Crosswords, Mode};
use terminal_backend::event::EventListener;

#[inline]
pub(super) fn current_index_after_tab_removal(current: usize, removed: usize) -> usize {
    if removed <= current { current.saturating_sub(1) } else { current }
}

fn prepare_terminal_for_hold<T: EventListener>(terminal: &mut Crosswords<T>) -> bool {
    let in_vi_mode = terminal.mode().contains(Mode::VI);
    if in_vi_mode {
        terminal.toggle_vi_mode();
    }
    terminal.terminal_attribute(terminal_backend::crosswords::attr::Attr::Reset);
    terminal.configure_charset(CharsetIndex::G0, StandardCharset::Ascii);
    terminal.set_active_charset(CharsetIndex::G0);
    terminal.carriage_return();
    terminal.index();
    terminal.input_str("Process exited. Press any key to close the terminal.");
    for mode in [
        NamedPrivateMode::ShowCursor,
        NamedPrivateMode::ReportX10MouseClicks,
        NamedPrivateMode::ReportMouseClicks,
        NamedPrivateMode::ReportCellMouseMotion,
        NamedPrivateMode::ReportAllMouseMotion,
        NamedPrivateMode::ReportFocusInOut,
    ] {
        terminal.unset_private_mode(PrivateMode::Named(mode));
    }
    Handler::set_keyboard_mode(
        terminal,
        KeyboardModes::empty(),
        KeyboardModesApplyBehavior::Replace,
    );
    in_vi_mode
}

impl<T: EventListener + Clone + Send + 'static> ContextManager<T> {
    pub fn hold_exited(&mut self, route_id: usize) -> bool {
        let Some(item) = self.get_by_route_id(route_id) else {
            return false;
        };
        let context = item.context_mut();
        if context.exited {
            return false;
        }
        context.exited = true;
        let left_vi_mode = prepare_terminal_for_hold(&mut context.terminal.lock());
        if left_vi_mode {
            context
                .renderable_content
                .pending_update
                .set_terminal_damage(terminal_backend::event::TerminalDamage::Full);
        }
        context.renderable_content.pending_update.set_dirty();
        true
    }

    pub fn close_if_exited(&mut self) -> bool {
        if !self.current().exited {
            return false;
        }
        self.event_proxy
            .send_event(RioEvent::CloseTerminal(self.current_route), self.window_id);
        true
    }

    #[inline]
    pub fn should_close_context_manager(
        &mut self,
        route_id: usize,
        sugarloaf: &mut impl PanelImages,
    ) -> bool {
        let Some(tab_index) = self.tab_index_for_route(route_id) else {
            return self.contexts.is_empty();
        };
        if self.contexts[tab_index].len() > 1 {
            if let Some(removed) = self.contexts[tab_index].remove_by_route(route_id) {
                removed.release(sugarloaf);
            }
            if tab_index == self.current_index {
                self.sync_current_route();
            }
            return false;
        }
        self.contexts[tab_index].remove_from_sugarloaf(sugarloaf);
        self.contexts.remove(tab_index);
        if self.contexts.is_empty() {
            return true;
        }
        let new_index = current_index_after_tab_removal(self.current_index, tab_index);
        if tab_index == self.current_index {
            self.set_current(new_index);
        } else {
            self.current_index = new_index;
        }
        self.keep_only_active_context_visible(sugarloaf);
        false
    }

    #[inline]
    pub fn close_unfocused_tabs(&mut self, sugarloaf: &mut impl PanelImages) {
        let current_route_id = self.current().route_id;
        self.contexts.retain(|ctx| {
            let keep = ctx.current().route_id == current_route_id;
            if !keep {
                ctx.remove_from_sugarloaf(sugarloaf);
            }
            keep
        });
        self.current_route = self.contexts[0].current().route_id;
        self.set_current(0);
    }

    #[inline]
    pub fn remove_current_grid(&mut self, sugarloaf: &mut impl PanelImages) {
        if let Some(removed) = self.contexts[self.current_index].remove_current() {
            removed.release(sugarloaf);
        }
        self.sync_current_route();
    }

    #[inline]
    pub fn close_current_context(&mut self, sugarloaf: &mut impl PanelImages) {
        if self.contexts.len() == 1 {
            #[cfg(target_os = "macos")]
            self.event_proxy.send_event(RioEvent::CloseWindow, self.window_id);
            return;
        }
        let index_to_remove = self.current_index;
        self.contexts[index_to_remove].remove_from_sugarloaf(sugarloaf);
        self.contexts.remove(index_to_remove);
        self.set_current(index_to_remove.saturating_sub(1));
        self.keep_only_active_context_visible(sugarloaf);
    }
}
