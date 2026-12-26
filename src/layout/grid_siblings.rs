use super::grid_taffy::is_row_direction;
use super::ContextGrid;
use taffy::{FlexDirection, Layout, NodeId};
use terminal_backend::event::EventListener;

pub(super) fn layout_extent(layout: &Layout, row: bool) -> f32 {
    if row { layout.size.width } else { layout.size.height }
}

fn pick_sibling_pair(
    children: &[NodeId],
    child: NodeId,
    toward_start: bool,
) -> (Option<(NodeId, NodeId)>, Option<(NodeId, NodeId)>) {
    let Some(index) = children.iter().position(|&c| c == child) else {
        return (None, None);
    };
    let before = (index > 0).then(|| (children[index - 1], child));
    let after = children.get(index + 1).map(|&next| (child, next));
    if toward_start { (before, after) } else { (after, before) }
}

impl<T: EventListener> ContextGrid<T> {
    pub(super) fn children_along(&self, node: NodeId, row: bool) -> Option<Vec<NodeId>> {
        let direction = self.tree.style(node).ok()?.flex_direction;
        if is_row_direction(direction) != row {
            return None;
        }
        let mut children = self.tree.children(node).ok()?;
        if matches!(direction, FlexDirection::RowReverse | FlexDirection::ColumnReverse) {
            children.reverse();
        }
        Some(children)
    }

    pub(super) fn divider_siblings(
        &self,
        node: NodeId,
        row: bool,
        toward_start: bool,
    ) -> Option<(NodeId, NodeId)> {
        if !self.inner.contains_key(&node) {
            return None;
        }
        let mut other_side = None;
        let mut child = node;
        while let Some(parent) = self.tree.parent(child) {
            if let Some(children) = self.children_along(parent, row).filter(|c| c.len() >= 2) {
                let (named, other) = pick_sibling_pair(&children, child, toward_start);
                if named.is_some() {
                    return named;
                }
                other_side = other_side.or(other);
            }
            child = parent;
        }
        other_side
    }
}
