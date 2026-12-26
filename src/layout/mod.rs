mod dimension;
mod dimension_font;
mod dimension_traits;
mod grid;
mod grid_borders;
mod grid_current;
mod grid_divider;
mod grid_nav;
mod grid_remove;
mod grid_resize;
mod grid_siblings;
mod grid_split;
mod grid_taffy;
mod item;

#[cfg(test)]
mod tests;

pub use dimension::ContextDimension;
pub use grid::ContextGrid;
pub use item::ContextGridItem;

use taffy::NodeId;
use terminal_backend::sugarloaf::{layout::TextDimensions, Sugarloaf};

/// Direction of a draggable panel border.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderDirection {
    Vertical,
    Horizontal,
}

/// Describes a draggable border between two panels.
#[derive(Debug, Clone, Copy)]
pub struct PanelBorder {
    pub direction: BorderDirection,
    pub left_or_top: NodeId,
    pub right_or_bottom: NodeId,
}

/// Per-panel image overlay and route-image cleanup hooks for sugarloaf.
pub trait PanelImages {
    fn clear_image_overlays_for(&mut self, rich_text_id: usize);
    fn remove_route_images(&mut self, route_id: usize);
}

impl PanelImages for Sugarloaf<'_> {
    fn clear_image_overlays_for(&mut self, rich_text_id: usize) {
        Sugarloaf::clear_image_overlays_for(self, rich_text_id);
    }

    fn remove_route_images(&mut self, route_id: usize) {
        Sugarloaf::remove_route_images(self, route_id);
    }
}

/// Cell metrics provider for a font size, line height, and scale factor.
pub trait CellMetricsSource {
    fn cell_metrics(
        &self,
        font_size: f32,
        line_height: f32,
        scale: f32,
    ) -> (TextDimensions, terminal_backend::sugarloaf::layout::CellMetrics);
}

impl CellMetricsSource for Sugarloaf<'_> {
    fn cell_metrics(
        &self,
        font_size: f32,
        line_height: f32,
        scale: f32,
    ) -> (TextDimensions, terminal_backend::sugarloaf::layout::CellMetrics) {
        self.compute_cell_metrics(font_size, line_height, scale)
    }
}

/// Sugarloaf resources owned by a removed panel, to be released by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemovedPanel {
    pub rich_text_id: usize,
    pub route_id: usize,
}

impl RemovedPanel {
    /// Drop the image overlays and route images the panel owned.
    pub fn release(self, images: &mut impl PanelImages) {
        images.clear_image_overlays_for(self.rich_text_id);
        images.remove_route_images(self.route_id);
    }
}

/// Stable identifier for a grid, derived from its initial pane's route id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GridId(pub usize);

/// Active resize drag state.
#[derive(Debug, Clone, Copy)]
pub struct ResizeState {
    pub border: PanelBorder,
    pub start_pos: f32,
    pub original_sizes: (f32, f32),
}

/// Separator configuration for split panels.
#[derive(Debug, Clone, Copy)]
pub struct BorderConfig {
    pub width: f32,
    pub color: [f32; 4],
}

impl Default for BorderConfig {
    fn default() -> Self {
        Self {
            width: 2.0,
            color: [0.8, 0.8, 0.8, 1.0],
        }
    }
}

impl ContextDimension {
    pub fn build(
        width: f32,
        height: f32,
        dimension: TextDimensions,
        cell: terminal_backend::sugarloaf::layout::CellMetrics,
        line_height: f32,
        font_size: f32,
        margin: terminal_backend::config::layout::Margin,
    ) -> Self {
        let (columns, lines) = dimension::compute(width, height, cell, margin, dimension.scale);
        Self {
            width,
            height,
            columns,
            lines,
            dimension,
            margin,
            line_height,
            font_size,
            original_font_size: font_size,
            scaled_font_size: font_size * dimension.scale,
            cell,
        }
    }
}
