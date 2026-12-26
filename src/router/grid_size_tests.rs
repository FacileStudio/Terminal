use super::*;
use terminal_backend::config::layout::{Margin, Panel};
use terminal_backend::sugarloaf::layout::{CellMetrics, TextDimensions};

fn make_dim(
    width: f32,
    height: f32,
    scale: f32,
    margin: Margin,
) -> crate::layout::ContextDimension {
    crate::layout::ContextDimension {
        dimension: TextDimensions {
            width,
            height,
            scale,
        },
        cell: CellMetrics {
            cell_width: width.round().max(1.0) as u32,
            cell_height: height.round().max(1.0) as u32,
            cell_baseline: 0,
            face_width: width as f64,
            face_height: height as f64,
            face_y: 0.0,
        },
        margin,
        ..Default::default()
    }
}

#[test]
fn applies_only_columns_override() {
    let dim = make_dim(10.0, 20.0, 2.0, Margin::all(0.0));
    let panel = Panel {
        padding: Margin::all(0.0),
        margin: Margin::all(0.0),
        ..Default::default()
    };
    assert_eq!(
        compute_window_size_from_grid(
            Some(80),
            None,
            &panel,
            &dim,
            PhysicalSize { width: 1000, height: 600 },
        ),
        (800, 600)
    );
}

#[test]
fn applies_only_rows_override() {
    let dim = make_dim(10.0, 20.0, 2.0, Margin::all(0.0));
    let panel = Panel {
        padding: Margin::all(0.0),
        margin: Margin::all(0.0),
        ..Default::default()
    };
    assert_eq!(
        compute_window_size_from_grid(
            None,
            Some(24),
            &panel,
            &dim,
            PhysicalSize { width: 1000, height: 600 },
        ),
        (1000, 480)
    );
}

#[test]
fn applies_both_overrides() {
    let dim = make_dim(10.0, 20.0, 1.0, Margin::all(0.0));
    let panel = Panel {
        padding: Margin::all(0.0),
        margin: Margin::all(0.0),
        ..Default::default()
    };
    assert_eq!(
        compute_window_size_from_grid(
            Some(100),
            Some(40),
            &panel,
            &dim,
            PhysicalSize { width: 500, height: 300 },
        ),
        (1000, 800)
    );
}

#[test]
fn ignores_zero_overrides_and_keeps_window_size() {
    let dim = make_dim(10.0, 20.0, 2.0, Margin::all(0.0));
    let panel = Panel {
        padding: Margin::all(0.0),
        margin: Margin::all(0.0),
        ..Default::default()
    };
    assert_eq!(
        compute_window_size_from_grid(
            Some(0),
            Some(0),
            &panel,
            &dim,
            PhysicalSize { width: 1000, height: 600 },
        ),
        (1000, 600)
    );
}

#[test]
fn rounds_up_on_hidpi() {
    let dim = make_dim(16.41, 33.0, 2.0, Margin::all(0.0));
    let panel = Panel {
        padding: Margin::all(0.0),
        margin: Margin::all(0.0),
        ..Default::default()
    };
    assert_eq!(
        compute_window_size_from_grid(
            Some(80),
            Some(24),
            &panel,
            &dim,
            PhysicalSize { width: 1000, height: 600 },
        ),
        (1280, 792)
    );
}

#[test]
fn includes_terminal_and_panel_margins() {
    let panel = Panel {
        padding: Margin::new(3.0, 2.0, 4.0, 1.0),
        margin: Margin::new(7.0, 6.0, 8.0, 5.0),
        ..Default::default()
    };
    let dim = make_dim(10.0, 20.0, 1.0, Margin::new(4.0, 3.0, 5.0, 2.0));
    assert_eq!(
        compute_window_size_from_grid(
            Some(10),
            Some(5),
            &panel,
            &dim,
            PhysicalSize { width: 500, height: 300 },
        ),
        (300, 200)
    );
}

#[test]
fn never_goes_under_minimum() {
    let dim = make_dim(1.0, 1.0, 1.0, Margin::all(0.0));
    let panel = Panel {
        padding: Margin::all(0.0),
        margin: Margin::all(0.0),
        ..Default::default()
    };
    assert_eq!(
        compute_window_size_from_grid(
            Some(1),
            Some(1),
            &panel,
            &dim,
            PhysicalSize { width: 50, height: 50 },
        ),
        (300, 200)
    );
}
