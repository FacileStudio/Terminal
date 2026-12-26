use crate::context::{create_mock_context, Context};
use crate::layout::{ContextDimension, ContextGrid};
use taffy::NodeId;
use terminal_backend::config::layout::{Margin, Panel};
use terminal_backend::event::{VoidListener, WindowId};
use terminal_backend::sugarloaf::layout::{CellMetrics, TextDimensions};

pub(super) type Grid = ContextGrid<VoidListener>;

pub(super) const WIDTH: f32 = 1200.0;
pub(super) const HEIGHT: f32 = 800.0;
pub(super) const MARGIN: f32 = 2.0;

pub(super) fn cell_for(dims: TextDimensions) -> CellMetrics {
    CellMetrics {
        cell_width: dims.width.round().max(1.0) as u32,
        cell_height: dims.height.round().max(1.0) as u32,
        cell_baseline: 0,
        face_width: dims.width as f64,
        face_height: dims.height as f64,
        face_y: 0.0,
    }
}

pub(super) fn dimension(scale: f32) -> ContextDimension {
    let text = TextDimensions {
        scale,
        width: 18.,
        height: 9.,
    };
    ContextDimension::build(
        (WIDTH, HEIGHT),
        (text, cell_for(text)),
        1.0,
        14.0,
        Margin::default(),
    )
}

pub(super) fn context(scale: f32, id: usize) -> Context<VoidListener> {
    create_mock_context(VoidListener {}, WindowId::from(0), id, dimension(scale))
}

pub(super) fn grid(scale: f32) -> Grid {
    let mut grid = ContextGrid::new(
        context(scale, 0),
        Margin::default(),
        [0.; 4],
        [0.; 4],
        Panel::default(),
    );
    grid.compute_layout().unwrap();
    grid
}

pub(super) fn split(grid: &mut Grid, right: bool) -> NodeId {
    let id = grid.inner.len();
    let ctx = context(grid.scale, id);
    if right {
        grid.split_right(ctx);
    } else {
        grid.split_down(ctx);
    }
    grid.current
}

pub(super) fn rect(grid: &Grid, node: NodeId) -> [f32; 4] {
    grid.inner[&node].layout_rect
}

pub(super) fn width(grid: &Grid, node: NodeId) -> f32 {
    rect(grid, node)[2]
}

#[track_caller]
pub(super) fn assert_px(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 1.0,
        "expected {expected}px, got {actual}px"
    );
}
