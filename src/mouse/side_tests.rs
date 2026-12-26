use super::*;

#[test]
fn side_by_pos_60_percent_threshold() {
    let cell = 16u32;
    let grid_w = 16.0 * 200.0;
    assert_eq!(calculate_side_by_pos(9.59, 0.0, cell, grid_w), Side::Left);
    assert_eq!(calculate_side_by_pos(9.61, 0.0, cell, grid_w), Side::Right);
}

#[test]
fn side_by_pos_no_drift_at_high_columns() {
    let cell = 16u32;
    let grid_w = 16.0 * 200.0;
    assert_eq!(calculate_side_by_pos(1600.0, 0.0, cell, grid_w), Side::Left);
    assert_eq!(calculate_side_by_pos(1609.5, 0.0, cell, grid_w), Side::Left);
    assert_eq!(calculate_side_by_pos(1609.61, 0.0, cell, grid_w), Side::Right);
}

#[test]
fn side_by_pos_prescaled_margin() {
    let cell = 16u32;
    let margin_x = 40.0_f32;
    let grid_w = 40.0 + 80.0 * 16.0;
    assert_eq!(calculate_side_by_pos(30.0, margin_x, cell, grid_w), Side::Left);
    assert_eq!(calculate_side_by_pos(49.0, margin_x, cell, grid_w), Side::Left);
    assert_eq!(calculate_side_by_pos(49.61, margin_x, cell, grid_w), Side::Right);
}
