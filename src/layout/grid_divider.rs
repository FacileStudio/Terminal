use super::grid_siblings::layout_extent;
use super::ContextGrid;
use taffy::NodeId;
use terminal_backend::event::EventListener;

impl<T: EventListener> ContextGrid<T> {
    pub(super) fn shrink_room(&self, node: NodeId, row: bool) -> f32 {
        let Ok(layout) = self.tree.layout(node) else {
            return 0.0;
        };
        if self.inner.contains_key(&node) {
            return layout_extent(layout, row) - 50.0 * self.scale;
        }
        let Ok(children) = self.tree.children(node) else {
            return 0.0;
        };
        let along = self.children_along(node, row).is_some();
        let sizes: Vec<f32> = children
            .iter()
            .map(|&c| self.tree.layout(c).map(|l| layout_extent(l, row)).unwrap_or(0.0))
            .collect();
        let total: f32 = sizes.iter().sum();
        children
            .iter()
            .zip(sizes)
            .map(|(&child, size)| {
                let room = self.shrink_room(child, row);
                if along && size > 0.0 { room * total / size } else { room }
            })
            .fold(f32::INFINITY, f32::min)
    }

    pub(super) fn resize_divider(&mut self, row: bool, toward_start: bool, amount: f32) -> bool {
        let Some((first, second)) = self.divider_siblings(self.current, row, toward_start) else {
            return false;
        };
        let (Ok(first_layout), Ok(second_layout)) =
            (self.tree.layout(first), self.tree.layout(second))
        else {
            return false;
        };
        let shrinking = if toward_start { first } else { second };
        let step = (amount * self.scale).min(self.shrink_room(shrinking, row));
        if step < 0.5 {
            return false;
        }
        let (first_size, second_size) =
            (layout_extent(first_layout, row), layout_extent(second_layout, row));
        let (new_first, new_second) = if toward_start {
            (first_size - step, second_size + step)
        } else {
            (first_size + step, second_size - step)
        };
        self.apply_divider_pair((first, second), (new_first, new_second), row)
    }

    fn apply_divider_pair(&mut self, nodes: (NodeId, NodeId), sizes: (f32, f32), row: bool) -> bool {
        let Ok(first_style) = self.tree.style(nodes.0).cloned() else {
            return false;
        };
        let (w0, h0) = if row { (Some(sizes.0), None) } else { (None, Some(sizes.0)) };
        let (w1, h1) = if row { (Some(sizes.1), None) } else { (None, Some(sizes.1)) };
        if self.set_panel_size(nodes.0, w0, h0).is_err() {
            return false;
        }
        if self.set_panel_size(nodes.1, w1, h1).is_err() {
            let _ = self.tree.set_style(nodes.0, first_style);
            return false;
        }
        true
    }

    pub fn move_divider_up(&mut self, amount: f32) -> bool {
        self.resize_divider(false, true, amount) && self.apply_taffy_layout(false)
    }

    pub fn move_divider_down(&mut self, amount: f32) -> bool {
        self.resize_divider(false, false, amount) && self.apply_taffy_layout(false)
    }

    pub fn move_divider_left(&mut self, amount: f32) -> bool {
        self.resize_divider(true, true, amount) && self.apply_taffy_layout(false)
    }

    pub fn move_divider_right(&mut self, amount: f32) -> bool {
        self.resize_divider(true, false, amount) && self.apply_taffy_layout(false)
    }
}
