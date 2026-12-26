use terminal_backend::config::layout::Margin;
use terminal_backend::sugarloaf::layout::{CellMetrics, TextDimensions};

pub(super) const MIN_COLS: usize = 2;
pub(super) const MIN_LINES: usize = 1;

pub(super) fn compute(
    width: f32,
    height: f32,
    cell: CellMetrics,
    margin: Margin,
    scale: f32,
) -> (usize, usize) {
    if width <= 0.0
        || height <= 0.0
        || scale <= 0.0
        || cell.cell_width == 0
        || cell.cell_height == 0
    {
        return (MIN_COLS, MIN_LINES);
    }

    let available_width = width - (margin.left * scale) - (margin.right * scale);
    let available_height = height - (margin.top * scale) - (margin.bottom * scale);
    if available_width <= 0.0 || available_height <= 0.0 {
        return (MIN_COLS, MIN_LINES);
    }

    let visible_columns = std::cmp::max(
        (available_width / cell.cell_width as f32) as usize,
        MIN_COLS,
    );
    let visible_lines = std::cmp::max(
        (available_height / cell.cell_height as f32).floor() as usize,
        MIN_LINES,
    );
    (visible_columns, visible_lines)
}

#[derive(Copy, Clone, Debug)]
pub struct ContextDimension {
    pub width: f32,
    pub height: f32,
    pub columns: usize,
    pub lines: usize,
    pub dimension: TextDimensions,
    pub margin: Margin,
    pub line_height: f32,
    pub font_size: f32,
    pub original_font_size: f32,
    pub scaled_font_size: f32,
    pub cell: CellMetrics,
}

impl Default for ContextDimension {
    fn default() -> ContextDimension {
        ContextDimension {
            width: 0.,
            height: 0.,
            columns: MIN_COLS,
            lines: MIN_LINES,
            line_height: 1.,
            font_size: 0.,
            original_font_size: 0.,
            scaled_font_size: 0.,
            dimension: TextDimensions::default(),
            margin: Margin::default(),
            cell: CellMetrics::default(),
        }
    }
}

impl ContextDimension {
    pub fn build(
        size: (f32, f32),
        metrics: (TextDimensions, CellMetrics),
        line_height: f32,
        font_size: f32,
        margin: Margin,
    ) -> Self {
        let (width, height) = size;
        let (dimension, cell) = metrics;
        let (columns, lines) = compute(width, height, cell, margin, dimension.scale);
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

    #[inline]
    pub fn update_width(&mut self, width: f32) {
        self.width = width;
        self.update();
    }

    #[inline]
    pub fn update_height(&mut self, height: f32) {
        self.height = height;
        self.update();
    }

    #[inline]
    pub fn update_line_height(&mut self, line_height: f32) {
        self.line_height = line_height;
        self.update();
    }

    #[inline]
    pub fn update_dimensions(&mut self, dimensions: TextDimensions, cell: CellMetrics) {
        self.dimension = dimensions;
        self.cell = cell;
        self.scaled_font_size = self.font_size * dimensions.scale;
        self.update();
    }

    #[inline]
    fn update(&mut self) {
        let (columns, lines) = compute(
            self.width,
            self.height,
            self.cell,
            self.margin,
            self.dimension.scale,
        );
        self.columns = columns;
        self.lines = lines;
    }
}
