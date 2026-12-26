use super::helpers::{cell_for, grid, split};
use crate::layout::CellMetricsSource;
use taffy::NodeId;
use terminal_backend::crosswords::grid::Dimensions;
use terminal_backend::sugarloaf::layout::{CellMetrics, TextDimensions};

struct Cells(f32);

impl CellMetricsSource for Cells {
    fn cell_metrics(
        &self,
        _font_size: f32,
        _line_height: f32,
        scale: f32,
    ) -> (TextDimensions, CellMetrics) {
        let text = TextDimensions { scale, width: 18., height: self.0 };
        (text, cell_for(text))
    }
}

#[test]
fn new_cell_metrics_reflow_every_pane() {
    let mut grid = grid(1.0);
    split(&mut grid, true);
    let nodes: Vec<NodeId> = grid.inner.keys().copied().collect();
    let lines_before = grid.inner[&nodes[0]].val.dimension.lines;

    grid.update_dimensions(&Cells(18.0));
    for node in &nodes {
        let dim = grid.inner[node].val.dimension;
        assert_eq!(dim.cell.cell_height, 18);
        assert!(dim.lines < lines_before);
        assert_eq!(grid.inner[node].val.terminal.lock().grid.screen_lines(), dim.lines);
    }
}

#[test]
fn a_pane_without_a_font_size_keeps_its_grid() {
    let mut grid = grid(1.0);
    split(&mut grid, true);
    let nodes: Vec<NodeId> = grid.inner.keys().copied().collect();
    grid.inner.get_mut(&nodes[0]).unwrap().val.dimension.font_size = 0.0;
    let lines = grid.inner[&nodes[0]].val.dimension.lines;

    grid.update_dimensions(&Cells(18.0));
    assert_eq!(grid.inner[&nodes[0]].val.dimension.lines, lines);
    assert!(grid.inner[&nodes[1]].val.dimension.lines < lines);
}
