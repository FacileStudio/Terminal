use super::physics::{target_rect, SETTLE_EPSILON_PX};
use super::tests_motion::{max_corner_error, retarget, tick_step, trail, CELL_H, CELL_W};
use terminal_backend::ansi::CursorShape;

#[test]
fn hidden_cursor_fades_out_and_stops() {
    let mut t = trail(0.0);
    retarget(&mut t, 20.0, 0.0);
    tick_step(&mut t, 0.016, true, true, 1);

    assert!(tick_step(&mut t, 0.016, false, true, 1));
    assert!(t.opacity < 1.0);

    tick_step(&mut t, 1.0, false, true, 1);
    tick_step(&mut t, 0.016, false, true, 1);
    assert_eq!(t.opacity, 0.0);
    assert!(!tick_step(&mut t, 0.016, false, true, 1));
    assert!(max_corner_error(&t) <= SETTLE_EPSILON_PX);
}

#[test]
fn hide_from_rest_and_reappearing_restores_opacity() {
    let mut t = trail(0.0);
    assert!(!tick_step(&mut t, 0.016, true, true, 1));
    assert!(!tick_step(&mut t, 0.016, false, true, 1));
    assert_eq!(t.opacity, 0.0);

    for _ in 0..5 {
        tick_step(&mut t, 0.016, false, true, 1);
        tick_step(&mut t, 0.016, true, true, 1);
    }
    assert_eq!(t.opacity, 1.0);
}

#[test]
fn fade_end_and_settle_during_fade_clear_once() {
    let mut t = trail(0.0);
    retarget(&mut t, 20.0, 0.0);
    assert!(tick_step(&mut t, 0.016, true, true, 1));
    assert!(tick_step(&mut t, 1.0, false, true, 1));
    assert_eq!(t.opacity, 0.0);
    assert!(!tick_step(&mut t, 0.016, false, true, 1));

    let mut t2 = trail(0.0);
    retarget(&mut t2, 20.0, 0.0);
    tick_step(&mut t2, 0.016, true, true, 1);
    assert!(tick_step(&mut t2, 0.36, false, true, 1));
    assert!(!t2.moving);
    assert!(t2.opacity > 0.0);
    assert!(tick_step(&mut t2, 0.05, false, true, 1));
    assert!(!tick_step(&mut t2, 0.016, false, true, 1));
}

#[test]
fn route_change_and_snap_teleport() {
    let mut t = trail(0.0);
    retarget(&mut t, 50.0, 30.0);
    assert!(!tick_step(&mut t, 0.016, true, true, 2));
    assert!(max_corner_error(&t) <= SETTLE_EPSILON_PX);

    let mut hidden = trail(0.0);
    retarget(&mut hidden, 50.0, 30.0);
    tick_step(&mut hidden, 0.016, true, true, 1);
    assert!(!tick_step(&mut hidden, 0.016, false, false, 2));
    retarget(&mut hidden, 0.0, 0.0);
    assert!(!tick_step(&mut hidden, 0.016, true, true, 2));
    assert!(max_corner_error(&hidden) <= SETTLE_EPSILON_PX);

    let mut snapped = trail(0.0);
    retarget(&mut snapped, 40.0, 20.0);
    snapped.snap();
    assert!(!tick_step(&mut snapped, 0.016, true, true, 1));
    assert!(max_corner_error(&snapped) <= SETTLE_EPSILON_PX);
}

#[test]
fn thin_shapes_match_drawn_cursor_geometry() {
    let t = terminal_grid::cursor_thickness(CELL_H as u32) as f32;
    let gap = terminal_grid::underline_gap_below(CELL_H as u32) as f32;

    let beam = target_rect(50.0, 40.0, CELL_W, CELL_H, CursorShape::Beam).unwrap();
    assert_eq!(beam[0][0], 50.0 - (t as u32).div_ceil(2) as f32);
    assert_eq!(beam[1][0] - beam[0][0], t);
    assert_eq!(beam[3][1] - beam[0][1], CELL_H);

    let under = target_rect(50.0, 40.0, CELL_W, CELL_H, CursorShape::Underline).unwrap();
    assert_eq!(under[0][1], 40.0 + CELL_H - t - gap);
    assert_eq!(under[3][1] - under[0][1], t);
    assert_eq!(under[1][0] - under[0][0], CELL_W);
}
