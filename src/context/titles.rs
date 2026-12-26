use super::title::{update_title, ContextTitle};
use super::{Context, ContextManager};
use crate::event::RioEvent;
use terminal_backend::event::EventListener;

impl<T: EventListener + Clone + Send + 'static> ContextManager<T> {
    #[cfg(test)]
    pub fn title(&self, index: usize) -> Option<&ContextTitle> {
        self.contexts.get(index).map(|grid| &grid.current().title)
    }

    pub(super) fn refresh_item_title(
        template: &str,
        context: &mut Context<T>,
        prefetched_title: Option<&str>,
    ) -> bool {
        let content = update_title(template, context, prefetched_title);
        if content == context.title.content {
            return false;
        }
        context.title = ContextTitle { content };
        true
    }

    pub fn on_title_change(&mut self, route_id: usize, raw_title: Option<&str>) -> bool {
        let Some(tab_index) = self.tab_index_for_route(route_id) else {
            return false;
        };
        if self.contexts[tab_index].current().route_id != route_id {
            if let Some(item) = self.contexts[tab_index].get_by_route_id(route_id) {
                item.context_mut().title_dirty = true;
            }
            return false;
        }
        let template = self.config.title.content.clone();
        let context = self.contexts[tab_index].current_mut();
        context.title_dirty = false;
        Self::refresh_item_title(&template, context, raw_title)
    }

    pub fn mark_all_titles_dirty(&mut self) {
        for grid in self.contexts.iter_mut() {
            for item in grid.contexts_mut().values_mut() {
                item.context_mut().title_dirty = true;
            }
        }
    }

    pub fn update_titles(&mut self, only_current: bool) -> bool {
        let template = self.config.title.content.clone();
        let mut repaint = false;
        let range = if only_current {
            self.current_index..self.current_index + 1
        } else {
            0..self.contexts.len()
        };
        for index in range {
            let context = self.contexts[index].current_mut();
            context.title_dirty = false;
            repaint |= Self::refresh_item_title(&template, context, None);
        }
        self.sync_window_title();
        repaint
    }

    pub fn displayed_title_for_tab(&self, index: usize) -> String {
        if let Some(custom) = self.custom_title(index) {
            return custom.to_string();
        }
        if let Some(grid) = self.contexts.get(index) {
            let context = grid.current();
            if !context.title.content.is_empty() {
                return context.title.content.clone();
            }
            if !context.spawned_program.is_empty() {
                return context.spawned_program.clone();
            }
        }
        String::from("~")
    }

    #[inline]
    pub fn displayed_title_for_current_tab(&self) -> String {
        self.displayed_title_for_tab(self.current_index)
    }

    pub(super) fn sync_window_title(&mut self) {
        self.event_proxy.send_event(RioEvent::SyncWindowTitle, self.window_id);
    }
}
