use std::time::{Duration, Instant};
use terminal_backend::config::colors::Colors;
use terminal_backend::event::{ProgressReport, ProgressState};
use terminal_backend::sugarloaf::Sugarloaf;

const BAR_HEIGHT: f32 = 3.0;
const BAR_Z: u8 = 25;
const INDETERMINATE_PERIOD_SECS: f32 = 1.4;
const INDETERMINATE_WIDTH_FRAC: f32 = 0.28;
const TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Default)]
pub struct ProgressBar {
    report: Option<ProgressReport>,
    started_at: Option<Instant>,
    updated_at: Option<Instant>,
}

impl ProgressBar {
    pub fn set(&mut self, report: ProgressReport) {
        if report.state == ProgressState::Remove {
            self.report = None;
            self.started_at = None;
            self.updated_at = None;
            return;
        }
        let now = Instant::now();
        if self.started_at.is_none() {
            self.started_at = Some(now);
        }
        self.updated_at = Some(now);
        self.report = Some(report);
    }

    fn active_report(&self) -> Option<ProgressReport> {
        let updated = self.updated_at?;
        if updated.elapsed() >= TIMEOUT {
            return None;
        }
        self.report
    }

    fn bar_color(state: ProgressState, colors: &Colors) -> [f32; 4] {
        match state {
            ProgressState::Error => colors.red,
            ProgressState::Pause => colors.yellow,
            ProgressState::Set | ProgressState::Indeterminate => colors.cursor,
            ProgressState::Remove => [0.0, 0.0, 0.0, 0.0],
        }
    }

    fn bar_span(&self, report: ProgressReport, win_w: f32) -> (f32, f32) {
        if report.state == ProgressState::Indeterminate {
            let elapsed = self
                .started_at
                .map(|t| t.elapsed().as_secs_f32())
                .unwrap_or(0.0);
            let phase = (elapsed % INDETERMINATE_PERIOD_SECS) / INDETERMINATE_PERIOD_SECS;
            let bar_w = win_w * INDETERMINATE_WIDTH_FRAC;
            let x = -bar_w + phase * (win_w + bar_w);
            return (x.max(0.0), (x + bar_w).min(win_w) - x.max(0.0));
        }
        let pct = f32::from(report.progress.unwrap_or(100).min(100)) / 100.0;
        (0.0, win_w * pct)
    }

    pub fn render(
        &mut self,
        sugarloaf: &mut Sugarloaf,
        width: f32,
        scale: f32,
        colors: &Colors,
    ) {
        let Some(report) = self.active_report() else {
            self.report = None;
            return;
        };
        let win_w = width / scale;
        let color = Self::bar_color(report.state, colors);
        let track = [color[0], color[1], color[2], 0.18];
        sugarloaf.rect(None, 0.0, 0.0, win_w, BAR_HEIGHT, track, 0.0, BAR_Z);

        let (x, w) = self.bar_span(report, win_w);
        if w > 0.0 {
            sugarloaf.rect(None, x, 0.0, w, BAR_HEIGHT, color, 0.0, BAR_Z + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_determinate_span_and_clears_on_remove() {
        let mut bar = ProgressBar::default();
        bar.set(ProgressReport {
            state: ProgressState::Set,
            progress: Some(50),
        });
        let report = bar.active_report().expect("active");
        assert_eq!(bar.bar_span(report, 800.0), (0.0, 400.0));

        bar.set(ProgressReport {
            state: ProgressState::Remove,
            progress: None,
        });
        assert!(bar.active_report().is_none());
    }
}
