use super::grid_taffy::panel_style_for;
use super::{CellMetricsSource, ContextGrid};
use taffy::{geometry, style_helpers::length};
use terminal_backend::config::layout::Margin;
use terminal_backend::event::EventListener;

impl<T: EventListener> ContextGrid<T> {
    pub fn update_scaled_margin(&mut self, scaled_margin: Margin) {
        self.scaled_margin = scaled_margin;
        let _ = self.try_update_size(self.width, self.height);
    }

    pub fn update_scale(&mut self, new_scale: f32) {
        if (self.scale - new_scale).abs() < f32::EPSILON {
            return;
        }
        self.scale = new_scale;
        let gap = geometry::Size {
            width: length(self.panel_config.column_gap * new_scale),
            height: length(self.panel_config.row_gap * new_scale),
        };
        let panel_style = panel_style_for(&self.panel_config, new_scale);

        let mut stack = vec![self.root_node];
        while let Some(node) = stack.pop() {
            if let Ok(mut style) = self.tree.style(node).cloned() {
                if self.inner.contains_key(&node) {
                    style.padding = panel_style.padding;
                    style.margin = panel_style.margin;
                } else {
                    style.gap = gap;
                }
                let _ = self.tree.set_style(node, style);
            }
            if let Ok(children) = self.tree.children(node) {
                stack.extend(children);
            }
        }
    }

    pub fn update_line_height(&mut self, line_height: f32) {
        for context in self.inner.values_mut() {
            context.val.dimension.update_line_height(line_height);
        }
    }

    pub fn update_dimensions(&mut self, metrics: &impl CellMetricsSource) {
        for context in self.inner.values_mut() {
            let dim = &mut context.val.dimension;
            if dim.font_size <= 0.0 {
                continue;
            }
            let (text_dims, cell) =
                metrics.cell_metrics(dim.font_size, dim.line_height, dim.dimension.scale);
            dim.update_dimensions(text_dims, cell);
        }
        self.apply_taffy_layout(false);
    }

    pub fn resize(&mut self, new_width: f32, new_height: f32) {
        self.width = new_width;
        self.height = new_height;
        let _ = self.try_update_size(new_width, new_height);
        self.apply_taffy_layout(false);
    }

    #[inline]
    pub fn calculate_positions(&mut self) {
        if !self.inner.is_empty() {
            let _ = self.compute_layout();
        }
    }

    pub fn end_border_resize(&mut self) {
        for item in self.inner.values_mut() {
            item.flush_winsize();
        }
    }
}
