use super::Island;
use std::time::{Duration, Instant};
use terminal_backend::event::{ProgressReport, ProgressState};

pub const PROGRESS_BAR_TIMEOUT: Duration = Duration::from_secs(15);
pub(crate) const PROGRESS_BAR_HEIGHT: f32 = 3.0;
pub(crate) const PROGRESS_BOUNCE_MS: u128 = 1200;
pub(crate) const PROGRESS_BOUNCE_LEN: f32 = 25.0;
pub(crate) const PROGRESS_EASE_SECS: f32 = 0.2;

pub(crate) fn progress_fill(state: ProgressState, value: Option<u8>) -> Option<f32> {
    match (state, value) {
        (ProgressState::Indeterminate | ProgressState::Remove, _) => None,
        (_, Some(v)) => Some(v as f32),
        (ProgressState::Pause, None) => Some(100.0),
        (_, None) => None,
    }
}

pub(crate) fn bounce_x(elapsed: Duration) -> f32 {
    let ms = elapsed.as_millis() % (2 * PROGRESS_BOUNCE_MS);
    let t = ms as f32 / PROGRESS_BOUNCE_MS as f32;
    let t = if t <= 1.0 { t } else { 2.0 - t };
    t * t * (3.0 - 2.0 * t) * (100.0 - PROGRESS_BOUNCE_LEN)
}

impl Island {
    pub fn set_progress_report(&mut self, report: ProgressReport) {
        if report.state == ProgressState::Remove {
            self.begin_progress_exit();
            return;
        }

        let now = Instant::now();
        self.wake_progress_clock(now);
        self.progress_last_seen = Some(now);
        self.progress_exiting = false;
        self.progress_state = Some(report.state);
        self.progress_value = report.progress;

        match progress_fill(report.state, report.progress) {
            Some(fill) => {
                if let Some(started_at) = self.progress_started_at.take() {
                    self.progress_x.position += bounce_x(now.saturating_duration_since(started_at));
                }
                self.retarget_progress_len(fill);
            }
            None => {
                self.progress_started_at.get_or_insert(now);
                self.retarget_progress_len(PROGRESS_BOUNCE_LEN);
            }
        }
    }

    pub(crate) fn retarget_progress_len(&mut self, target: f32) {
        let len = &mut self.progress_len;
        len.position += self.progress_len_target - target;
        if len.position * len.velocity > 0.0 {
            len.velocity = 0.0;
        }
        self.progress_len_target = target;
    }

    pub(crate) fn wake_progress_clock(&mut self, now: Instant) {
        if !self.progress_animating() {
            self.progress_last_frame = now;
        }
    }

    pub(crate) fn begin_progress_exit(&mut self) {
        if self.progress_state.is_some() && !self.progress_exiting {
            self.wake_progress_clock(Instant::now());
            self.progress_exiting = true;
            self.retarget_progress_len(0.0);
        }
    }

    pub(crate) fn clear_progress(&mut self) {
        self.progress_state = None;
        self.progress_value = None;
        self.progress_started_at = None;
        self.progress_last_seen = None;
        self.progress_exiting = false;
        self.progress_len_target = 0.0;
        self.progress_len.reset();
        self.progress_x.reset();
    }

    pub(crate) fn progress_animating(&self) -> bool {
        self.progress_started_at.is_some()
            || self.progress_exiting
            || self.progress_len.position != 0.0
            || self.progress_x.position != 0.0
    }
}
