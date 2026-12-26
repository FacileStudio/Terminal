use super::grid_taffy::{basis_plus, is_row_direction};
use super::{ContextGrid, PanelImages, RemovedPanel};
use taffy::NodeId;
use terminal_backend::event::EventListener;

impl<T: EventListener> ContextGrid<T> {
    #[must_use = "release the panel's images with RemovedPanel::release"]
    pub fn remove_by_route(&mut self, route_id: usize) -> Option<RemovedPanel> {
        let key = self
            .inner
            .iter()
            .find(|(_, item)| item.val.route_id == route_id)
            .map(|(key, _)| *key)?;

        let previous = self.current;
        self.current = key;
        let removed = self.remove_current();
        if previous != key && self.inner.contains_key(&previous) {
            self.current = previous;
        }
        removed
    }

    #[must_use = "release the panel's images with RemovedPanel::release"]
    pub fn remove_current(&mut self) -> Option<RemovedPanel> {
        if self.inner.len() <= 1 {
            log::warn!("Cannot remove the last remaining context");
            return None;
        }
        let to_remove = self.current;
        let item = self.inner.get(&to_remove)?;
        let removed = RemovedPanel {
            rich_text_id: item.val.rich_text_id,
            route_id: item.val.route_id,
        };
        let next_current = self.pick_next_current(to_remove);

        let _ = self.tree.remove(to_remove);
        self.inner.remove(&to_remove);
        self.shape += 1;
        if Some(to_remove) == self.root {
            self.root = self.inner.keys().next().copied();
        }
        self.current = next_current;
        self.collapse_single_child_containers();
        if self.panel_count() == 1 {
            self.reset_panel_styles_to_flexible();
        }
        if self.panel_count() > 0 {
            self.apply_taffy_layout(false);
        }
        Some(removed)
    }

    fn pick_next_current(&self, to_remove: NodeId) -> NodeId {
        let ordered = self.get_ordered_keys();
        if let Some(pos) = ordered.iter().position(|&k| k == to_remove) {
            if pos + 1 < ordered.len() {
                return ordered[pos + 1];
            }
            if pos > 0 {
                return ordered[pos - 1];
            }
        }
        *self.inner.keys().find(|&&k| k != to_remove).unwrap_or(&to_remove)
    }

    fn reset_panel_styles_to_flexible(&mut self) {
        let mut stack = vec![self.root_node];
        while let Some(node) = stack.pop() {
            if let Ok(mut style) = self.tree.style(node).cloned() {
                style.flex_basis = taffy::Dimension::auto();
                style.flex_grow = 1.0;
                style.flex_shrink = 1.0;
                let _ = self.tree.set_style(node, style);
            }
            if let Ok(children) = self.tree.children(node) {
                stack.extend(children);
            }
        }
    }

    fn collapse_single_child_containers(&mut self) {
        while self.collapse_one_container() {}
    }

    fn collapse_one_container(&mut self) -> bool {
        let mut stack = vec![self.root_node];
        while let Some(node) = stack.pop() {
            let Ok(children) = self.tree.children(node) else {
                continue;
            };
            for (idx, &child) in children.iter().enumerate() {
                if self.inner.contains_key(&child) {
                    continue;
                }
                let Ok(grandchildren) = self.tree.children(child) else {
                    continue;
                };
                match grandchildren.as_slice() {
                    [grandchild] => {
                        self.promote_grandchild(node, child, *grandchild, idx);
                        return true;
                    }
                    [] => {
                        let _ = self.tree.remove_child(node, child);
                        return true;
                    }
                    _ => stack.push(child),
                }
            }
        }
        false
    }

    fn promote_grandchild(&mut self, parent: NodeId, container: NodeId, grandchild: NodeId, idx: usize) {
        if let (Ok(container_style), Ok(mut gc_style)) =
            (self.tree.style(container).cloned(), self.tree.style(grandchild).cloned())
        {
            let margin = if self.inner.contains_key(&grandchild) {
                self.margin_along(grandchild, parent)
            } else {
                0.0
            };
            gc_style.flex_basis = basis_plus(container_style.flex_basis, -margin);
            gc_style.flex_grow = container_style.flex_grow;
            let row = self
                .tree
                .style(parent)
                .map(|s| is_row_direction(s.flex_direction))
                .unwrap_or(true);
            gc_style.flex_shrink = self.flex_weights(grandchild, gc_style.flex_basis, row).1;
            let _ = self.tree.set_style(grandchild, gc_style);
        }
        let _ = self.tree.remove_child(container, grandchild);
        let _ = self.tree.remove_child(parent, container);
        let _ = self.tree.insert_child_at_index(parent, idx, grandchild);
    }

    #[inline]
    pub fn set_all_rich_text_visibility(&self, images: &mut impl PanelImages, visible: bool) {
        if visible {
            return;
        }
        for item in self.inner.values() {
            images.clear_image_overlays_for(item.val.rich_text_id);
        }
    }
}
