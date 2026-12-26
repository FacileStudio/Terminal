use super::helpers::cell_for;
use crate::layout::dimension::{compute, MIN_COLS, MIN_LINES};
use terminal_backend::config::layout::Margin;
use terminal_backend::sugarloaf::layout::TextDimensions;

#[test]
fn test_compute_returns_min_for_zero_dimensions() {
    let dims = TextDimensions { width: 16.0, height: 32.0, scale: 2.0 };
    assert_eq!(compute(0.0, 0.0, cell_for(dims), Margin::all(0.0), 2.0), (MIN_COLS, MIN_LINES));
}

#[test]
fn test_compute_returns_min_for_negative_dimensions() {
    let dims = TextDimensions { width: 16.0, height: 32.0, scale: 2.0 };
    assert_eq!(
        compute(-100.0, -100.0, cell_for(dims), Margin::all(0.0), 2.0),
        (MIN_COLS, MIN_LINES)
    );
}

#[test]
fn test_compute_returns_min_for_zero_scale() {
    let dims = TextDimensions { width: 16.0, height: 32.0, scale: 0.0 };
    assert_eq!(
        compute(1600.0, 900.0, cell_for(dims), Margin::all(0.0), 0.0),
        (MIN_COLS, MIN_LINES)
    );
}

#[test]
fn test_compute_basic_grid() {
    let dims = TextDimensions { width: 16.0, height: 33.0, scale: 2.0 };
    assert_eq!(compute(1600.0, 825.0, cell_for(dims), Margin::all(0.0), 2.0), (100, 25));
}

#[test]
fn test_compute_floors_fractional_rows() {
    let dims = TextDimensions { width: 16.0, height: 33.0, scale: 1.0 };
    assert_eq!(compute(1600.0, 840.0, cell_for(dims), Margin::all(0.0), 1.0).1, 25);
}

#[test]
fn test_compute_respects_margins() {
    let dims = TextDimensions { width: 16.0, height: 32.0, scale: 2.0 };
    let margin = Margin::new(0.0, 10.0, 0.0, 10.0);
    assert_eq!(compute(1600.0, 800.0, cell_for(dims), margin, 2.0).0, 97);
}

#[test]
fn test_compute_margin_exceeds_size() {
    let dims = TextDimensions { width: 16.0, height: 32.0, scale: 2.0 };
    let margin = Margin::new(0.0, 0.0, 0.0, 1000.0);
    assert_eq!(compute(100.0, 800.0, cell_for(dims), margin, 2.0), (MIN_COLS, MIN_LINES));
}
