use super::drag::DRAG_MAX_DT;
use super::progress::{
    bounce_x, PROGRESS_BAR_HEIGHT, PROGRESS_BAR_TIMEOUT, PROGRESS_EASE_SECS,
};
use super::Island;
use std::time::Instant;
use terminal_backend::event::ProgressState;
use terminal_backend::sugarloaf::Sugarloaf;

impl Island {
    fn check_progress_timeout(&mut self) {
        if let Some(last_seen) = self.progress_last_seen {
            if last_seen.elapsed() >= PROGRESS_BAR_TIMEOUT {
                self.begin_progress_exit();
            }
        }
    }

    pub(crate) fn progress_span(&mut self, now: Instant) -> Option<(ProgressState, f32, f32)> {
        self.check_progress_timeout();

        let dt = now
            .saturating_duration_since(self.progress_last_frame)
            .as_secs_f32()
            .min(DRAG_MAX_DT);
        self.progress_last_frame = now;
        self.progress_len.update(dt, PROGRESS_EASE_SECS);
        self.progress_x.update(dt, PROGRESS_EASE_SECS);
        if self.progress_exiting && self.progress_len.position == 0.0 {
            self.clear_progress();
        }
        let state = self.progress_state?;

        let x = self
            .progress_started_at
            .map_or(0.0, |t| bounce_x(now.saturating_duration_since(t)))
            + self.progress_x.position;
        let len = self.progress_len_target + self.progress_len.position;
        let left = x.max(0.0);
        let right = (x + len).min(100.0);
        Some((state, left, (right - left).max(0.0)))
    }

    pub(crate) fn render_progress_bar(
        &mut self,
        sugarloaf: &mut Sugarloaf,
        window_width: f32,
        scale_factor: f32,
        y_position: f32,
    ) {
        let Some((state, left, len)) = self.progress_span(Instant::now()) else {
            return;
        };
        if len <= 0.0 {
            return;
        }
        let width = window_width / scale_factor;
        let color = match state {
            ProgressState::Error => self.progress_bar_error_color,
            _ => self.progress_bar_color,
        };
        sugarloaf.rect(
            None,
            width * left / 100.0,
            y_position,
            width * len / 100.0,
            PROGRESS_BAR_HEIGHT,
            color,
            0.0,
            0,
        );
    }
}
