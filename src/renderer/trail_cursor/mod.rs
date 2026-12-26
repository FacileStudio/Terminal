mod draw;
mod physics;
#[cfg(test)]
mod tests_motion;
#[cfg(test)]
mod tests_visibility;

use physics::{target_rect, TickInput};
use std::time::Instant;
use terminal_backend::ansi::CursorShape;

pub(crate) const IDLE_FRAME_DT: f32 = 1.0 / 60.0;
pub(crate) const MAX_FRAME_DT: f32 = 0.1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrailSettings {
    pub color: Option<[f32; 4]>,
    pub opacity: f32,
    pub decay_fast: f32,
    pub decay_slow: f32,
    pub start_threshold: f32,
}

impl Default for TrailSettings {
    fn default() -> Self {
        Self {
            color: None,
            opacity: 1.0,
            decay_fast: 0.1,
            decay_slow: 0.4,
            start_threshold: 2.0,
        }
    }
}

impl TrailSettings {
    pub fn sanitized(mut self) -> Self {
        let defaults = TrailSettings::default();
        if !self.opacity.is_finite() {
            self.opacity = defaults.opacity;
        }
        if !self.decay_fast.is_finite() {
            self.decay_fast = defaults.decay_fast;
        }
        if !self.decay_slow.is_finite() {
            self.decay_slow = defaults.decay_slow;
        }
        if !self.start_threshold.is_finite() {
            self.start_threshold = defaults.start_threshold;
        }
        self.opacity = self.opacity.clamp(0.0, 1.0);
        self.decay_fast = self.decay_fast.clamp(0.001, 10.0);
        self.decay_slow = self.decay_slow.clamp(self.decay_fast, 10.0);
        self.start_threshold = self.start_threshold.max(0.0);
        self
    }
}

pub struct TrailCursor {
    pub(crate) corners: [[f32; 2]; 4],
    pub(crate) target: [[f32; 2]; 4],
    pub(crate) opacity: f32,
    last_tick: Instant,
    pub(crate) moving: bool,
    pub(crate) was_moving: bool,
    pub(crate) active: bool,
    pub(crate) painted: bool,
    pub(crate) route_id: Option<usize>,
    pub(crate) first_frame: bool,
    pub(crate) settings: TrailSettings,
}

impl TrailCursor {
    pub fn new(settings: TrailSettings) -> Self {
        Self {
            corners: [[0.0; 2]; 4],
            target: [[0.0; 2]; 4],
            opacity: 0.0,
            last_tick: Instant::now(),
            moving: false,
            was_moving: false,
            active: false,
            painted: false,
            route_id: None,
            first_frame: true,
            settings: settings.sanitized(),
        }
    }

    #[inline]
    pub(crate) fn frame_dt(&self, raw: f32) -> f32 {
        if self.active {
            raw.min(MAX_FRAME_DT)
        } else {
            IDLE_FRAME_DT
        }
    }

    pub fn update(
        &mut self,
        cursor: (f32, f32),
        cell: (f32, f32),
        shape: CursorShape,
        visible_route: (bool, usize),
    ) -> bool {
        let now = Instant::now();
        let dt = self.frame_dt(now.duration_since(self.last_tick).as_secs_f32());
        self.last_tick = now;
        let (visible, route_id) = visible_route;
        let visible = visible && shape != CursorShape::Hidden;

        let rect = target_rect(cursor.0, cursor.1, cell.0, cell.1, shape);
        let fresh_target = rect.is_some();
        if let Some(rect) = rect {
            self.target = rect;
        }

        self.tick(TickInput {
            dt,
            visible,
            fresh_target,
            route_id,
            cell_size: cell,
        })
    }

    #[inline]
    pub fn is_animating(&self) -> bool {
        self.active
    }

    #[inline]
    pub fn snap(&mut self) {
        self.first_frame = true;
    }
}
