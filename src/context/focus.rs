use super::{Context, ContextManager};
use terminal_backend::event::EventListener;

impl<T: EventListener + Clone + Send + 'static> ContextManager<T> {
    #[inline]
    pub fn select_route_from_current_grid(&mut self) {
        self.sync_current_route();
    }

    pub(super) fn sync_current_route(&mut self) {
        self.current_route = self.current().route_id;
        if self.current().title_dirty {
            let template = self.config.title.content.clone();
            let context = self.contexts[self.current_index].current_mut();
            context.title_dirty = false;
            Self::refresh_item_title(&template, context, None);
        }
        self.sync_window_title();
        self.sync_focus_reports();
    }

    pub fn set_window_focus(&mut self, focused: bool) {
        self.window_focused = focused;
        self.sync_focus_reports();
    }

    fn sync_focus_reports(&mut self) {
        let wanted = self.window_focused.then(|| self.current().route_id);
        if wanted == self.focused_route {
            return;
        }
        if let Some(previous) = self.focused_route.take() {
            if let Some(item) = self.get_by_route_id(previous) {
                Self::write_focus(item.context(), false);
            }
        }
        if wanted.is_some() {
            Self::write_focus(self.current(), true);
        }
        self.focused_route = wanted;
    }

    fn write_focus(context: &Context<T>, focused: bool) {
        let mut terminal = context.terminal.lock();
        if let Some(report) = terminal.set_focus(focused) {
            context.messenger.send_write(report.as_bytes());
        }
    }
}
