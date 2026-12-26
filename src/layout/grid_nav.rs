use super::{ContextGrid, ContextGridItem};
use crate::mouse::Mouse;
use rustc_hash::FxHashMap;
use taffy::NodeId;
use terminal_backend::event::EventListener;

impl<T: EventListener> ContextGrid<T> {
    #[inline]
    pub fn contexts_mut(&mut self) -> &mut FxHashMap<NodeId, ContextGridItem<T>> {
        &mut self.inner
    }

    #[allow(dead_code)]
    #[inline]
    pub fn contexts(&self) -> &FxHashMap<NodeId, ContextGridItem<T>> {
        &self.inner
    }

    pub fn get_ordered_keys(&self) -> Vec<NodeId> {
        let mut panels: Vec<(NodeId, f32, f32)> = self
            .inner
            .iter()
            .map(|(&id, item)| (id, item.layout_rect[1], item.layout_rect[0]))
            .collect();
        panels.sort_by(|a, b| {
            a.1.partial_cmp(&b.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal))
        });
        panels.into_iter().map(|(id, _, _)| id).collect()
    }

    #[inline]
    pub fn select_next_split(&mut self) {
        if self.inner.len() == 1 {
            return;
        }
        let keys = self.get_ordered_keys();
        if let Some(pos) = keys.iter().position(|&k| k == self.current) {
            self.current = if pos + 1 >= keys.len() { keys[0] } else { keys[pos + 1] };
        }
    }

    #[inline]
    pub fn select_next_split_no_loop(&mut self) -> bool {
        if self.inner.len() == 1 {
            return false;
        }
        let keys = self.get_ordered_keys();
        if let Some(pos) = keys.iter().position(|&k| k == self.current) {
            if pos + 1 < keys.len() {
                self.current = keys[pos + 1];
                return true;
            }
        }
        false
    }

    #[inline]
    pub fn select_prev_split(&mut self) {
        if self.inner.len() == 1 {
            return;
        }
        let keys = self.get_ordered_keys();
        if let Some(pos) = keys.iter().position(|&k| k == self.current) {
            self.current = if pos == 0 { keys[keys.len() - 1] } else { keys[pos - 1] };
        }
    }

    #[inline]
    pub fn select_prev_split_no_loop(&mut self) -> bool {
        if self.inner.len() == 1 {
            return false;
        }
        let keys = self.get_ordered_keys();
        if let Some(pos) = keys.iter().position(|&k| k == self.current) {
            if pos > 0 {
                self.current = keys[pos - 1];
                return true;
            }
        }
        false
    }

    #[inline]
    pub fn select_current_based_on_mouse(&mut self, mouse: &Mouse) -> bool {
        if self.inner.len() <= 1 {
            return false;
        }
        if let Some(context_id) = self.find_context_at_position(mouse.x as f32, mouse.y as f32) {
            if context_id != self.current {
                self.current = context_id;
                return true;
            }
        }
        false
    }
}
