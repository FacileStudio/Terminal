use super::grid_taffy::is_row_direction;
use super::{BorderDirection, ContextGrid, PanelBorder};
use taffy::{Layout, NodeId};
use terminal_backend::event::EventListener;
use terminal_backend::sugarloaf::Rect;

struct SeparatorInfo {
    direction: BorderDirection,
    center: f32,
    span: [f32; 2],
    first: NodeId,
    second: NodeId,
}

fn separator_between(
    is_row: bool,
    abs: [f32; 2],
    a: (&Layout, NodeId),
    b: (&Layout, NodeId),
) -> SeparatorInfo {
    if is_row {
        let (left, right) = if a.0.location.x < b.0.location.x { (a, b) } else { (b, a) };
        let center = abs[0] + (left.0.location.x + left.0.size.width + right.0.location.x) / 2.0;
        let min_y = abs[1] + left.0.location.y.min(right.0.location.y);
        let max_y = abs[1]
            + (left.0.location.y + left.0.size.height).max(right.0.location.y + right.0.size.height);
        SeparatorInfo {
            direction: BorderDirection::Vertical,
            center,
            span: [min_y, max_y],
            first: left.1,
            second: right.1,
        }
    } else {
        let (top, bottom) = if a.0.location.y < b.0.location.y { (a, b) } else { (b, a) };
        let center = abs[1] + (top.0.location.y + top.0.size.height + bottom.0.location.y) / 2.0;
        let min_x = abs[0] + top.0.location.x.min(bottom.0.location.x);
        let max_x = abs[0]
            + (top.0.location.x + top.0.size.width).max(bottom.0.location.x + bottom.0.size.width);
        SeparatorInfo {
            direction: BorderDirection::Horizontal,
            center,
            span: [min_x, max_x],
            first: top.1,
            second: bottom.1,
        }
    }
}

impl<T: EventListener> ContextGrid<T> {
    pub fn find_context_at_position(&self, x: f32, y: f32) -> Option<NodeId> {
        let adj_x = x - self.scaled_margin.left;
        let adj_y = y - self.scaled_margin.top;
        for (&node_id, item) in &self.inner {
            let [left, top, width, height] = item.layout_rect;
            if adj_x >= left && adj_x < left + width && adj_y >= top && adj_y < top + height {
                return Some(node_id);
            }
        }
        None
    }

    pub fn find_border_at_position(&self, x: f32, y: f32) -> Option<PanelBorder> {
        if self.inner.len() <= 1 {
            return None;
        }
        let adj_x = x - self.scaled_margin.left;
        let adj_y = y - self.scaled_margin.top;
        let hit_half = (self.border_config.width / 2.0 + 3.0) * self.scale;

        self.walk_separators(|sep| {
            let hit = match sep.direction {
                BorderDirection::Vertical => {
                    (adj_x - sep.center).abs() < hit_half
                        && adj_y >= sep.span[0]
                        && adj_y <= sep.span[1]
                }
                BorderDirection::Horizontal => {
                    (adj_y - sep.center).abs() < hit_half
                        && adj_x >= sep.span[0]
                        && adj_x <= sep.span[1]
                }
            };
            hit.then_some(PanelBorder {
                direction: sep.direction,
                left_or_top: sep.first,
                right_or_bottom: sep.second,
            })
        })
    }

    pub fn get_panel_size(&self, node: NodeId, direction: BorderDirection) -> f32 {
        let Ok(layout) = self.tree.layout(node) else {
            return 0.0;
        };
        match direction {
            BorderDirection::Vertical => layout.size.width,
            BorderDirection::Horizontal => layout.size.height,
        }
    }

    pub fn resize_border(
        &mut self,
        border: &PanelBorder,
        original_sizes: (f32, f32),
        delta: f32,
    ) {
        let (a, b) = (border.left_or_top, border.right_or_bottom);
        let row = border.direction == BorderDirection::Vertical;
        let floor_a = self.get_panel_size(a, border.direction) - self.shrink_room(a, row);
        let floor_b = self.get_panel_size(b, border.direction) - self.shrink_room(b, row);
        let lowest = floor_a - original_sizes.0;
        let highest = original_sizes.1 - floor_b;
        let delta = if lowest <= highest { delta.clamp(lowest, highest) } else { 0.0 };

        let (new_a, new_b) = (original_sizes.0 + delta, original_sizes.1 - delta);
        match border.direction {
            BorderDirection::Vertical => {
                let _ = self.set_panel_size(a, Some(new_a), None);
                let _ = self.set_panel_size(b, Some(new_b), None);
            }
            BorderDirection::Horizontal => {
                let _ = self.set_panel_size(a, None, Some(new_a));
                let _ = self.set_panel_size(b, None, Some(new_b));
            }
        }
        self.apply_taffy_layout(true);
    }

    pub fn get_panel_borders(&self) -> Vec<Rect> {
        if !self.should_draw_borders() {
            return vec![];
        }
        let mut separators = Vec::new();
        let w = self.border_config.width;
        let color = self.border_config.color;

        self.walk_separators(|sep| -> Option<()> {
            let rect = match sep.direction {
                BorderDirection::Vertical => {
                    Rect::new(sep.center - w / 2.0, sep.span[0], w, sep.span[1] - sep.span[0], color)
                }
                BorderDirection::Horizontal => {
                    Rect::new(sep.span[0], sep.center - w / 2.0, sep.span[1] - sep.span[0], w, color)
                }
            };
            separators.push(rect);
            None
        });
        separators
    }

    fn walk_separators<R>(&self, mut visitor: impl FnMut(SeparatorInfo) -> Option<R>) -> Option<R> {
        let mut stack: Vec<(NodeId, f32, f32)> = vec![(self.root_node, 0.0, 0.0)];

        while let Some((node, parent_x, parent_y)) = stack.pop() {
            let (Ok(children), Ok(layout)) = (self.tree.children(node), self.tree.layout(node))
            else {
                continue;
            };
            let abs = [parent_x + layout.location.x, parent_y + layout.location.y];
            for &child in &children {
                stack.push((child, abs[0], abs[1]));
            }
            if let Some(found) = self.visit_children_separators(node, &children, abs, &mut visitor)
            {
                return Some(found);
            }
        }
        None
    }

    fn visit_children_separators<R>(
        &self,
        node: NodeId,
        children: &[NodeId],
        abs: [f32; 2],
        visitor: &mut impl FnMut(SeparatorInfo) -> Option<R>,
    ) -> Option<R> {
        if children.len() < 2 {
            return None;
        }
        let is_row = is_row_direction(self.tree.style(node).ok()?.flex_direction);
        for pair in children.windows(2) {
            let (Ok(la), Ok(lb)) = (self.tree.layout(pair[0]), self.tree.layout(pair[1])) else {
                continue;
            };
            let info = separator_between(is_row, abs, (la, pair[0]), (lb, pair[1]));
            if let Some(found) = visitor(info) {
                return Some(found);
            }
        }
        None
    }
}
