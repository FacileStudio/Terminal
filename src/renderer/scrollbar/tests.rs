use super::draw::{FADE_OUT_DELAY_MS, FADE_OUT_DURATION_MS, SCROLLBAR_MIN_THUMB_HEIGHT};
use super::*;
use std::time::{Duration, Instant};

fn last_scroll_for(bar: &Scrollbar, rich_text_id: usize) -> Option<Instant> {
    bar.last_scroll_times
        .iter()
        .find(|(id, _)| *id == rich_text_id)
        .map(|(_, t)| *t)
}

#[test]
fn opacity_envelope_handles_idle_drag_and_fade() {
    assert_eq!(opacity_from_last_scroll(None, false), 0.0);
    assert_eq!(opacity_from_last_scroll(None, true), 1.0);
    let old = Instant::now() - Duration::from_secs(10);
    assert_eq!(opacity_from_last_scroll(Some(old), true), 1.0);
    assert_eq!(opacity_from_last_scroll(Some(Instant::now()), false), 1.0);
    let deep_past = Instant::now()
        - Duration::from_millis((FADE_OUT_DELAY_MS + FADE_OUT_DURATION_MS + 50) as u64);
    assert_eq!(opacity_from_last_scroll(Some(deep_past), false), 0.0);
}

#[test]
fn compute_thumb_hidden_when_list_fits_or_track_empty() {
    assert!(compute_thumb(8, 8, 0.0, 256.0, 0.0).is_none());
    assert!(compute_thumb(8, 7, 0.0, 256.0, 0.0).is_none());
    assert!(compute_thumb(8, 100, 0.0, 0.0, 0.0).is_none());
}

#[test]
fn compute_thumb_top_and_bottom_bounds() {
    let track_top = 42.0;
    let (thumb_y, thumb_h) = compute_thumb(8, 100, track_top, 200.0, 0.0).unwrap();
    assert_eq!(thumb_y, track_top);
    assert!(thumb_h >= SCROLLBAR_MIN_THUMB_HEIGHT);
    assert!(thumb_h <= 200.0);

    let (bottom_y, bottom_h) = compute_thumb(8, 100, 0.0, 200.0, 1.0).unwrap();
    assert!((bottom_y + bottom_h - 200.0).abs() < 0.001);
}

#[test]
fn compute_thumb_clamps_offset_and_min_height() {
    let (thumb_y, thumb_h) = compute_thumb(8, 20, 0.0, 200.0, 3.5).unwrap();
    assert!((thumb_y + thumb_h - 200.0).abs() < 0.001);
    let (top_y, _) = compute_thumb(8, 20, 0.0, 200.0, -0.7).unwrap();
    assert_eq!(top_y, 0.0);
    let (_, min_h) = compute_thumb(8, 10_000, 0.0, 200.0, 0.0).unwrap();
    assert!(min_h >= SCROLLBAR_MIN_THUMB_HEIGHT);
}

#[test]
fn notify_scroll_tracks_panels_when_enabled() {
    let mut bar = Scrollbar::new(true);
    assert!(last_scroll_for(&bar, 7).is_none());
    bar.notify_scroll(7);
    assert!(last_scroll_for(&bar, 7).is_some());
    assert!(last_scroll_for(&bar, 99).is_none());

    let mut disabled = Scrollbar::new(false);
    disabled.notify_scroll(1);
    assert!(last_scroll_for(&disabled, 1).is_none());
}
