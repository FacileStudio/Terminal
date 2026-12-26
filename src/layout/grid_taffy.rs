use super::ContextGrid;
use taffy::{geometry, style_helpers::length, AvailableSpace, Display, NodeId, Style, TaffyError};
use terminal_backend::config::layout::{Margin, Panel};
use terminal_backend::event::EventListener;

pub(super) fn is_row_direction(direction: taffy::FlexDirection) -> bool {
    matches!(direction, taffy::FlexDirection::Row | taffy::FlexDirection::RowReverse)
}

pub(super) fn basis_plus(basis: taffy::Dimension, delta: f32) -> taffy::Dimension {
    match basis.into_option() {
        Some(value) => length(value + delta),
        None => basis,
    }
}

pub(super) fn root_style_for(panel: &Panel, scale: f32, width: f32, height: f32) -> Style {
    Style {
        display: Display::Flex,
        gap: geometry::Size {
            width: length(panel.column_gap * scale),
            height: length(panel.row_gap * scale),
        },
        size: geometry::Size { width: length(width), height: length(height) },
        ..Default::default()
    }
}

pub(super) fn panel_style_for(panel: &Panel, scale: f32) -> Style {
    Style {
        display: Display::Flex,
        flex_grow: 1.0,
        flex_shrink: 1.0,
        padding: geometry::Rect {
            left: length(panel.padding.left * scale),
            right: length(panel.padding.right * scale),
            top: length(panel.padding.top * scale),
            bottom: length(panel.padding.bottom * scale),
        },
        margin: geometry::Rect {
            left: length(panel.margin.left * scale),
            right: length(panel.margin.right * scale),
            top: length(panel.margin.top * scale),
            bottom: length(panel.margin.bottom * scale),
        },
        ..Default::default()
    }
}

impl<T: EventListener> ContextGrid<T> {
    pub(super) fn try_update_size(&mut self, width: f32, height: f32) -> Result<(), TaffyError> {
        let available_width = width - self.scaled_margin.left - self.scaled_margin.right;
        let available_height = height - self.scaled_margin.top - self.scaled_margin.bottom;

        let mut style = self.tree.style(self.root_node)?.clone();
        style.size = geometry::Size {
            width: length(available_width),
            height: length(available_height),
        };
        self.tree.set_style(self.root_node, style)
    }

    pub(super) fn compute_layout(&mut self) -> Result<(), TaffyError> {
        let available = geometry::Size {
            width: AvailableSpace::MaxContent,
            height: AvailableSpace::MaxContent,
        };
        self.tree.compute_layout(self.root_node, available)?;
        self.update_layout_rects();
        Ok(())
    }

    fn update_layout_rects(&mut self) {
        let mut stack: Vec<(NodeId, f32, f32)> = vec![(self.root_node, 0.0, 0.0)];

        while let Some((node, parent_x, parent_y)) = stack.pop() {
            let Ok(layout) = self.tree.layout(node) else {
                continue;
            };
            let abs_x = parent_x + layout.location.x;
            let abs_y = parent_y + layout.location.y;
            if let Some(item) = self.inner.get_mut(&node) {
                item.layout_rect = [abs_x, abs_y, layout.size.width, layout.size.height];
            }
            if let Ok(children) = self.tree.children(node) {
                for child in children {
                    stack.push((child, abs_x, abs_y));
                }
            }
        }
    }

    pub(super) fn apply_taffy_layout(&mut self, mid_drag: bool) -> bool {
        if self.compute_layout().is_err() {
            return false;
        }
        for item in self.inner.values_mut() {
            let [_, _, width, height] = item.layout_rect;
            item.val.dimension.margin = Margin::all(0.0);
            item.val.dimension.update_width(width);
            item.val.dimension.update_height(height);
            item.push_layout(mid_drag);
        }
        true
    }
}
