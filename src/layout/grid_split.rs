use super::grid_taffy::{basis_plus, is_row_direction, panel_style_for};
use super::{ContextGrid, ContextGridItem};
use crate::context::Context;
use taffy::{geometry, style_helpers::length, Display, FlexDirection, NodeId, Style, TaffyError};
use terminal_backend::event::EventListener;

impl<T: EventListener> ContextGrid<T> {
    pub fn split_right(&mut self, context: Context<T>) {
        self.split_in_direction(FlexDirection::Row, context);
    }

    pub fn split_down(&mut self, context: Context<T>) {
        self.split_in_direction(FlexDirection::Column, context);
    }

    fn split_in_direction(&mut self, direction: FlexDirection, context: Context<T>) {
        if !self.inner.contains_key(&self.current) {
            return;
        }
        if let Ok(new_node) = self.split_panel(direction) {
            self.inner.insert(new_node, ContextGridItem::new(context));
            self.shape += 1;
            self.apply_taffy_layout(false);
            self.current = new_node;
        }
    }

    fn split_panel(&mut self, direction: FlexDirection) -> Result<NodeId, TaffyError> {
        let current_node = self.current;
        if !self.inner.contains_key(&current_node) {
            return Err(TaffyError::InvalidInputNode(self.root_node));
        }
        let parent_node = self.tree.parent(current_node).unwrap_or(self.root_node);
        let current_style = self.tree.style(current_node)?.clone();
        let container_node = self.build_split_container(direction, &current_style, parent_node)?;

        let mut reset_style = current_style;
        reset_style.flex_basis = taffy::Dimension::auto();
        reset_style.flex_grow = 1.0;
        reset_style.flex_shrink = 1.0;
        self.tree.set_style(current_node, reset_style)?;

        let new_node = self.tree.new_leaf(panel_style_for(&self.panel_config, self.scale))?;
        let current_index =
            self.tree.children(parent_node)?.iter().position(|&n| n == current_node);

        self.tree.remove_child(parent_node, current_node)?;
        self.tree.add_child(container_node, current_node)?;
        self.tree.add_child(container_node, new_node)?;
        match current_index {
            Some(idx) => self.tree.insert_child_at_index(parent_node, idx, container_node)?,
            None => self.tree.add_child(parent_node, container_node)?,
        }
        Ok(new_node)
    }

    fn build_split_container(
        &mut self,
        direction: FlexDirection,
        current_style: &Style,
        parent_node: NodeId,
    ) -> Result<NodeId, TaffyError> {
        let margin = self.margin_along(self.current, parent_node);
        let container_style = Style {
            display: Display::Flex,
            flex_direction: direction,
            flex_basis: basis_plus(current_style.flex_basis, margin),
            flex_grow: current_style.flex_grow,
            flex_shrink: 1.0,
            gap: geometry::Size {
                width: length(self.panel_config.column_gap * self.scale),
                height: length(self.panel_config.row_gap * self.scale),
            },
            ..Default::default()
        };
        self.tree.new_leaf(container_style)
    }

    pub(super) fn set_panel_size(
        &mut self,
        node: NodeId,
        width: Option<f32>,
        height: Option<f32>,
    ) -> Result<(), TaffyError> {
        let mut style = self.tree.style(node)?.clone();
        if let Some(size) = width.or(height) {
            style.flex_basis = length(size);
            let (grow, shrink) = self.flex_weights(node, style.flex_basis, width.is_some());
            style.flex_grow = grow;
            style.flex_shrink = shrink;
        }
        self.tree.set_style(node, style)
    }

    pub(super) fn flex_weights(
        &self,
        node: NodeId,
        basis: taffy::Dimension,
        row: bool,
    ) -> (f32, f32) {
        let Some(size) = basis.into_option() else {
            return (1.0, 1.0);
        };
        let Ok(layout) = self.tree.layout(node) else {
            return (size, 1.0);
        };
        let (margins, edges) = if row {
            (
                layout.margin.left + layout.margin.right,
                layout.padding.left + layout.padding.right + layout.border.left + layout.border.right,
            )
        } else {
            (
                layout.margin.top + layout.margin.bottom,
                layout.padding.top + layout.padding.bottom + layout.border.top + layout.border.bottom,
            )
        };
        let visible = size + margins;
        let inner = size - edges;
        let shrink = if inner > 0.0 { visible / inner } else { 1.0 };
        (visible, shrink)
    }

    pub(super) fn margin_along(&self, node: NodeId, parent: NodeId) -> f32 {
        let Ok(layout) = self.tree.layout(node) else {
            return 0.0;
        };
        let row = self
            .tree
            .style(parent)
            .map(|style| is_row_direction(style.flex_direction))
            .unwrap_or(true);
        if row {
            layout.margin.left + layout.margin.right
        } else {
            layout.margin.top + layout.margin.bottom
        }
    }
}
