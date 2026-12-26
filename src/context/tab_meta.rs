use super::ContextManager;
use terminal_backend::event::EventListener;

impl<T: EventListener + Clone + Send + 'static> ContextManager<T> {
    #[inline]
    pub fn custom_title(&self, index: usize) -> Option<&str> {
        self.contexts.get(index).and_then(|grid| grid.custom_title.as_deref())
    }

    #[inline]
    pub fn set_custom_title(&mut self, index: usize, title: Option<String>) {
        if let Some(grid) = self.contexts.get_mut(index) {
            grid.custom_title = title;
        }
        self.sync_window_title();
    }

    pub fn clear_all_bells(&mut self) {
        for grid in self.contexts.iter_mut() {
            grid.bell = false;
        }
    }

    #[inline]
    pub fn custom_color(&self, index: usize) -> Option<[f32; 4]> {
        self.contexts.get(index).and_then(|grid| grid.custom_color)
    }

    #[inline]
    pub fn set_custom_color(&mut self, index: usize, color: Option<[f32; 4]>) {
        if let Some(grid) = self.contexts.get_mut(index) {
            grid.custom_color = color;
        }
    }

    #[inline]
    pub fn ring_bell(&mut self, route_id: usize) -> bool {
        let Some(tab_index) = self.tab_index_for_route(route_id) else {
            return false;
        };
        if self.window_focused && tab_index == self.current_index {
            return false;
        }
        !std::mem::replace(&mut self.contexts[tab_index].bell, true)
    }

    #[inline]
    pub fn bell(&self, index: usize) -> bool {
        self.contexts.get(index).is_some_and(|grid| grid.bell)
    }

    #[inline]
    pub fn clear_current_bell(&mut self) -> bool {
        let grid = &mut self.contexts[self.current_index];
        std::mem::replace(&mut grid.bell, false)
    }
}
