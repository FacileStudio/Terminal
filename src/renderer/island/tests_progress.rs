use super::progress::{
    bounce_x, progress_fill, PROGRESS_BAR_TIMEOUT, PROGRESS_BOUNCE_LEN, PROGRESS_BOUNCE_MS,
};
use super::Island;
use std::time::{Duration, Instant};
use terminal_backend::event::{ProgressReport, ProgressState};

fn test_island() -> Island {
    Island::new([0.5, 0.5, 0.5, 1.0], [0.9, 0.9, 0.9, 1.0], false, 240.0)
}

fn step(island: &mut Island, ms: u64) -> Option<(f32, f32)> {
    let mut span = None;
    for _ in 0..ms.div_ceil(16) {
        let now = island.progress_last_frame + Duration::from_millis(16);
        span = island.progress_span(now).map(|(_, x, len)| (x, len));
    }
    span
}

fn report(island: &mut Island, state: ProgressState, progress: Option<u8>) {
    island.set_progress_report(ProgressReport { state, progress });
}

#[test]
fn progress_heartbeat_keeps_bounce_phase_stable() {
    let mut island = test_island();
    report(&mut island, ProgressState::Indeterminate, None);
    let first_started = island.progress_started_at.unwrap();
    let first_seen = island.progress_last_seen.unwrap();

    std::thread::sleep(Duration::from_millis(15));
    report(&mut island, ProgressState::Indeterminate, None);
    assert_eq!(island.progress_started_at, Some(first_started));
    assert!(island.progress_last_seen.unwrap() > first_seen);

    report(&mut island, ProgressState::Set, Some(50));
    assert!(island.progress_started_at.is_none());
    std::thread::sleep(Duration::from_millis(15));
    report(&mut island, ProgressState::Indeterminate, None);
    assert!(island.progress_started_at.unwrap() > first_started);
}

#[test]
fn progress_fill_and_bounce_math() {
    assert_eq!(progress_fill(ProgressState::Set, Some(40)), Some(40.0));
    assert_eq!(progress_fill(ProgressState::Error, Some(40)), Some(40.0));
    assert_eq!(progress_fill(ProgressState::Pause, None), Some(100.0));
    assert_eq!(progress_fill(ProgressState::Error, None), None);
    assert_eq!(progress_fill(ProgressState::Set, None), None);
    assert_eq!(progress_fill(ProgressState::Indeterminate, Some(30)), None);

    let ms = Duration::from_millis;
    let far = 100.0 - PROGRESS_BOUNCE_LEN;
    assert_eq!(bounce_x(ms(0)), 0.0);
    assert_eq!(bounce_x(ms(PROGRESS_BOUNCE_MS as u64)), far);
    assert_eq!(bounce_x(ms(2 * PROGRESS_BOUNCE_MS as u64)), 0.0);
    assert_eq!(bounce_x(ms(300)), bounce_x(ms(2100)));
    assert!(bounce_x(ms(120)) < far * 0.1);
    assert_eq!(bounce_x(Duration::from_secs(86_400) + ms(600)), bounce_x(ms(600)));
}

#[test]
fn progress_eases_values_and_state_switches() {
    let mut island = test_island();
    report(&mut island, ProgressState::Set, Some(80));
    let (_, len) = step(&mut island, 16).unwrap();
    assert!(len > 0.0 && len < 40.0);
    assert!((step(&mut island, 800).unwrap().1 - 80.0).abs() < 0.1);
    assert!(!island.needs_redraw());

    report(&mut island, ProgressState::Set, Some(20));
    assert!(step(&mut island, 16).unwrap().1 > 50.0);
    assert!((step(&mut island, 800).unwrap().1 - 20.0).abs() < 0.1);

    report(&mut island, ProgressState::Set, Some(80));
    step(&mut island, 800);
    report(&mut island, ProgressState::Error, Some(80));
    assert!((step(&mut island, 16).unwrap().1 - 80.0).abs() < 0.1);
    report(&mut island, ProgressState::Error, None);
    assert!((step(&mut island, 800).unwrap().1 - PROGRESS_BOUNCE_LEN).abs() < 0.1);
}

#[test]
fn progress_bounce_to_fill_and_dismiss_behavior() {
    let mut island = test_island();
    report(&mut island, ProgressState::Indeterminate, None);
    step(&mut island, 800);
    let ago = Duration::from_millis(600);
    island.progress_started_at = Some(Instant::now() - ago);
    let before = bounce_x(ago);

    report(&mut island, ProgressState::Set, Some(50));
    assert!(step(&mut island, 16).unwrap().0 > before / 2.0);
    let (x, len) = step(&mut island, 800).unwrap();
    assert_eq!(x, 0.0);
    assert!((len - 50.0).abs() < 0.1);

    report(&mut island, ProgressState::Remove, None);
    assert!(island.progress_exiting && island.needs_redraw());
    assert!(step(&mut island, 800).is_none());
    assert!(island.progress_state.is_none() && !island.needs_redraw());
}

#[test]
fn progress_mid_grow_dismiss_mid_exit_resume_and_timeout() {
    let mut island = test_island();
    report(&mut island, ProgressState::Set, Some(100));
    let (_, mut prev) = step(&mut island, 48).unwrap();
    report(&mut island, ProgressState::Remove, None);
    while let Some((_, len)) = step(&mut island, 16) {
        assert!(len <= prev + 0.5);
        prev = len;
    }

    report(&mut island, ProgressState::Set, Some(80));
    step(&mut island, 800);
    report(&mut island, ProgressState::Remove, None);
    let (_, shrinking) = step(&mut island, 64).unwrap();
    report(&mut island, ProgressState::Set, Some(80));
    assert!(!island.progress_exiting);
    assert!(step(&mut island, 16).unwrap().1 > shrinking / 2.0);
    step(&mut island, 800);

    island.progress_last_seen = Some(Instant::now() - PROGRESS_BAR_TIMEOUT - Duration::from_millis(1));
    step(&mut island, 16);
    assert!(island.progress_exiting);
    step(&mut island, 800);
    assert!(island.progress_state.is_none());
}
