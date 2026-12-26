use super::physics::{target_rect, TickInput, SETTLE_EPSILON_PX};
use super::{TrailCursor, TrailSettings, IDLE_FRAME_DT, MAX_FRAME_DT};
use terminal_backend::ansi::CursorShape;

pub(crate) const CELL_W: f32 = 10.0;
pub(crate) const CELL_H: f32 = 20.0;

pub(crate) fn tick_step(
    t: &mut TrailCursor,
    dt: f32,
    visible: bool,
    fresh_target: bool,
    route_id: usize,
) -> bool {
    t.tick(TickInput {
        dt,
        visible,
        fresh_target,
        route_id,
        cell_size: (CELL_W, CELL_H),
    })
}

pub(crate) fn trail(threshold: f32) -> TrailCursor {
    let mut t = TrailCursor::new(TrailSettings {
        start_threshold: threshold,
        ..TrailSettings::default()
    });
    t.target = target_rect(0.0, 0.0, CELL_W, CELL_H, CursorShape::Block).unwrap();
    tick_step(&mut t, 0.016, true, true, 1);
    t
}

pub(crate) fn retarget(t: &mut TrailCursor, col: f32, row: f32) {
    t.target = target_rect(col * CELL_W, row * CELL_H, CELL_W, CELL_H, CursorShape::Block).unwrap();
}

pub(crate) fn max_corner_error(t: &TrailCursor) -> f32 {
    t.corners
        .iter()
        .zip(t.target.iter())
        .map(|(c, d)| ((c[0] - d[0]).abs()).max((c[1] - d[1]).abs()))
        .fold(0.0, f32::max)
}

#[test]
fn frame_slicing_and_settlement() {
    let mut coarse = trail(0.0);
    let mut fine = trail(0.0);
    retarget(&mut coarse, 10.0, 5.0);
    retarget(&mut fine, 10.0, 5.0);

    tick_step(&mut coarse, 0.128, true, true, 1);
    for _ in 0..8 {
        tick_step(&mut fine, 0.016, true, true, 1);
    }
    for (a, b) in coarse.corners.iter().zip(fine.corners.iter()) {
        assert!((a[0] - b[0]).abs() < 2.5, "{a:?} vs {b:?}");
        assert!((a[1] - b[1]).abs() < 2.5, "{a:?} vs {b:?}");
    }

    let mut giant = trail(0.0);
    retarget(&mut giant, 30.0, 20.0);
    tick_step(&mut giant, 5.0, true, true, 1);
    assert!(max_corner_error(&giant) <= SETTLE_EPSILON_PX);
    tick_step(&mut giant, 0.016, true, true, 1);
    assert!(!tick_step(&mut giant, 0.016, true, true, 1));
}

#[test]
fn settles_within_decay_budget_and_leading_outruns_trailing() {
    let mut t = trail(0.0);
    retarget(&mut t, 40.0, 0.0);
    tick_step(&mut t, 0.016, true, true, 1);
    let leading_left = t.target[1][0] - t.corners[1][0];
    let trailing_left = t.target[0][0] - t.corners[0][0];
    assert!(leading_left < trailing_left);

    let mut frames = 0;
    while tick_step(&mut t, 0.016, true, true, 1) {
        frames += 1;
        assert!(frames < 100, "did not settle");
    }
    assert!(max_corner_error(&t) <= SETTLE_EPSILON_PX);
}

#[test]
fn start_threshold_and_mid_flight_retarget() {
    let mut t = trail(2.0);
    retarget(&mut t, 1.0, 0.0);
    assert!(!tick_step(&mut t, 0.016, true, true, 1));
    assert!(max_corner_error(&t) <= SETTLE_EPSILON_PX);

    retarget(&mut t, 20.0, 0.0);
    assert!(tick_step(&mut t, 0.016, true, true, 1));

    retarget(&mut t, 21.0, 0.0);
    assert!(tick_step(&mut t, 0.016, true, true, 1));
    assert!(max_corner_error(&t) > SETTLE_EPSILON_PX);
}

#[test]
fn idle_gap_and_settings_sanitize() {
    let t = trail(0.0);
    assert!(!t.is_animating());
    assert_eq!(t.frame_dt(2.0), IDLE_FRAME_DT);

    let mut t = trail(0.0);
    retarget(&mut t, 20.0, 0.0);
    assert!(tick_step(&mut t, 0.016, true, true, 1));
    assert_eq!(t.frame_dt(0.032), 0.032);
    assert_eq!(t.frame_dt(2.0), MAX_FRAME_DT);

    let s = TrailSettings {
        color: None,
        opacity: 3.0,
        decay_fast: 0.5,
        decay_slow: 0.1,
        start_threshold: -1.0,
    }
    .sanitized();
    assert_eq!(s.opacity, 1.0);
    assert!(s.decay_slow >= s.decay_fast);
    assert_eq!(s.start_threshold, 0.0);
}
