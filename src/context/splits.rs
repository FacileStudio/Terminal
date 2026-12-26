use super::ContextManager;
use terminal_backend::event::EventListener;

impl<T: EventListener + Clone + Send + 'static> ContextManager<T> {
    #[inline]
    pub fn select_next_split(&mut self) {
        self.contexts[self.current_index].select_next_split();
        self.sync_current_route();
    }

    #[inline]
    pub fn select_prev_split(&mut self) {
        self.contexts[self.current_index].select_prev_split();
        self.sync_current_route();
    }

    #[inline]
    pub fn switch_to_next_split_or_tab(&mut self) {
        if self.contexts[self.current_index].select_next_split_no_loop() {
            self.sync_current_route();
            return;
        }
        if !self.step_tab(true) {
            return;
        }
        let current_tab = &mut self.contexts[self.current_index];
        if let Some(root) = current_tab.root {
            current_tab.current = root;
        }
        self.sync_current_route();
    }

    #[inline]
    pub fn switch_to_prev_split_or_tab(&mut self) {
        if self.contexts[self.current_index].select_prev_split_no_loop() {
            self.sync_current_route();
            return;
        }
        if !self.step_tab(false) {
            return;
        }
        let current_tab = &mut self.contexts[self.current_index];
        if let Some(&last_key) = current_tab.get_ordered_keys().last() {
            current_tab.current = last_key;
        }
        self.sync_current_route();
    }

    #[inline]
    pub fn move_divider_up(&mut self, amount: f32) -> bool {
        self.contexts[self.current_index].move_divider_up(amount)
    }

    #[inline]
    pub fn move_divider_down(&mut self, amount: f32) -> bool {
        self.contexts[self.current_index].move_divider_down(amount)
    }

    #[inline]
    pub fn move_divider_left(&mut self, amount: f32) -> bool {
        self.contexts[self.current_index].move_divider_left(amount)
    }

    #[inline]
    pub fn move_divider_right(&mut self, amount: f32) -> bool {
        self.contexts[self.current_index].move_divider_right(amount)
    }
}
