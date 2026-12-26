use super::ContextManager;
use crate::event::RioEvent;
use terminal_backend::event::EventListener;

impl<T: EventListener + Clone + Send + 'static> ContextManager<T> {
    pub(super) fn step_tab(&mut self, forward: bool) -> bool {
        if self.config.is_native {
            let event = if forward {
                RioEvent::SelectNativeTabNext
            } else {
                RioEvent::SelectNativeTabPrev
            };
            self.event_proxy.send_event(event, self.window_id);
            return false;
        }
        let last = self.contexts.len() - 1;
        self.current_index = match (forward, self.current_index) {
            (true, index) if index == last => 0,
            (true, index) => index + 1,
            (false, 0) => last,
            (false, index) => index - 1,
        };
        true
    }

    #[inline]
    pub fn switch_to_next(&mut self) {
        if self.step_tab(true) {
            self.sync_current_route();
        }
    }

    #[inline]
    pub fn switch_to_prev(&mut self) {
        if self.step_tab(false) {
            self.sync_current_route();
        }
    }

    #[inline]
    pub fn move_current_to_prev(&mut self) {
        let len = self.contexts.len();
        if len <= 1 {
            return;
        }
        let current = self.current_index;
        let target_index = if current == 0 { len - 1 } else { current - 1 };
        self.contexts.swap(current, target_index);
        self.select_tab(target_index);
    }

    #[inline]
    pub fn move_current_to_next(&mut self) {
        let len = self.contexts.len();
        if len <= 1 {
            return;
        }
        let current = self.current_index;
        let target_index = if current == len - 1 { 0 } else { current + 1 };
        self.contexts.swap(current, target_index);
        self.select_tab(target_index);
    }

    #[inline]
    pub fn move_current_tab_to(&mut self, target: usize) {
        if self.config.is_native {
            return;
        }
        let current = self.current_index;
        if target == current || target >= self.contexts.len() {
            return;
        }
        let grid = self.contexts.remove(current);
        self.contexts.insert(target, grid);
        self.set_current(target);
    }
}
