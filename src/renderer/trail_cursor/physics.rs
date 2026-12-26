use crate::renderer::trail_cursor::TrailCursor;
use terminal_backend::ansi::CursorShape;

pub(crate) const SETTLE_EPSILON_PX: f32 = 0.5;

pub(crate) struct TickInput {
    pub dt: f32,
    pub visible: bool,
    pub fresh_target: bool,
    pub route_id: usize,
    pub cell_size: (f32, f32),
}

pub(crate) fn target_rect(
    x: f32,
    y: f32,
    cell_width: f32,
    cell_height: f32,
    shape: CursorShape,
) -> Option<[[f32; 2]; 4]> {
    let t = terminal_grid::cursor_thickness(cell_height.max(1.0) as u32);
    let thickness = t as f32;
    let (x0, y0, w, h) = match shape {
        CursorShape::Block => (x, y, cell_width, cell_height),
        CursorShape::Beam => (x - t.div_ceil(2) as f32, y, thickness, cell_height),
        CursorShape::Underline => {
            let gap = terminal_grid::underline_gap_below(cell_height.max(1.0) as u32);
            (x, y + cell_height - thickness - gap as f32, cell_width, thickness)
        }
        CursorShape::Hidden => return None,
    };
    Some([[x0, y0], [x0 + w, y0], [x0 + w, y0 + h], [x0, y0 + h]])
}

fn compute_corner_dots(corners: &[[f32; 2]; 4], target: &[[f32; 2]; 4]) -> Option<[f32; 4]> {
    let center_x = (target[0][0] + target[2][0]) * 0.5;
    let center_y = (target[0][1] + target[2][1]) * 0.5;
    let half_diag = {
        let dx = target[0][0] - center_x;
        let dy = target[0][1] - center_y;
        (dx * dx + dy * dy).sqrt().max(1e-6)
    };

    let mut dots = [0.0f32; 4];
    let mut any_travel = false;
    for (i, corner) in corners.iter().enumerate() {
        let dx = target[i][0] - corner[0];
        let dy = target[i][1] - corner[1];
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < 1e-6 {
            continue;
        }
        any_travel = true;
        let out_x = target[i][0] - center_x;
        let out_y = target[i][1] - center_y;
        dots[i] = (dx * out_x + dy * out_y) / (dist * half_diag);
    }
    any_travel.then_some(dots)
}

impl TrailCursor {
    fn reset_to_target(&mut self, visible: bool, fresh_target: bool, route_id: usize) {
        self.route_id = Some(route_id);
        self.first_frame = !fresh_target;
        self.corners = self.target;
        self.opacity = if visible { 1.0 } else { 0.0 };
        self.moving = false;
        self.was_moving = false;
        self.active = false;
        self.painted = false;
    }

    fn update_opacity(&mut self, dt: f32, visible: bool) {
        let ramp = dt / self.settings.decay_slow;
        let in_flight = self.moving || self.was_moving;
        self.opacity = match (visible, in_flight) {
            (true, true) => (self.opacity + ramp).min(1.0),
            (true, false) => 1.0,
            (false, true) => (self.opacity - ramp).max(0.0),
            (false, false) => 0.0,
        };
    }

    fn advance_corners(&mut self, dt: f32) {
        let Some(dots) = compute_corner_dots(&self.corners, &self.target) else {
            return;
        };
        let min_dot = dots.iter().copied().fold(f32::INFINITY, f32::min);
        let max_dot = dots.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let range = max_dot - min_dot;

        for (i, corner) in self.corners.iter_mut().enumerate() {
            let alignment = if range > 1e-6 {
                (dots[i] - min_dot) / range
            } else {
                0.0
            };
            let decay = self.settings.decay_slow
                + (self.settings.decay_fast - self.settings.decay_slow) * alignment;
            let step = 1.0 - (2.0f32).powf(-10.0 * dt / decay);
            corner[0] += (self.target[i][0] - corner[0]) * step;
            corner[1] += (self.target[i][1] - corner[1]) * step;
        }
    }

    fn snap_settled_corners(&mut self) -> bool {
        let mut moving = false;
        for (i, corner) in self.corners.iter_mut().enumerate() {
            let dx = self.target[i][0] - corner[0];
            let dy = self.target[i][1] - corner[1];
            if dx.abs() > SETTLE_EPSILON_PX || dy.abs() > SETTLE_EPSILON_PX {
                moving = true;
            } else {
                *corner = self.target[i];
            }
        }
        moving
    }

    pub(crate) fn tick(&mut self, input: TickInput) -> bool {
        if self.first_frame || self.route_id != Some(input.route_id) {
            self.reset_to_target(input.visible, input.fresh_target, input.route_id);
            return false;
        }

        if !self.moving && !self.was_moving {
            let dx = (self.target[0][0] - self.corners[0][0]).abs() / input.cell_size.0.max(1.0);
            let dy = (self.target[0][1] - self.corners[0][1]).abs() / input.cell_size.1.max(1.0);
            if dx <= self.settings.start_threshold && dy <= self.settings.start_threshold {
                self.corners = self.target;
            }
        }

        self.update_opacity(input.dt, input.visible);
        if !input.visible && self.opacity <= 0.0 {
            self.corners = self.target;
            let extra_frame = self.moving || self.was_moving || self.painted;
            self.moving = false;
            self.was_moving = false;
            self.painted = false;
            self.active = extra_frame;
            return extra_frame;
        }

        self.advance_corners(input.dt);
        let moving = self.snap_settled_corners();
        let result = moving || self.was_moving || (!input.visible && self.opacity > 0.0);
        self.was_moving = moving;
        self.moving = moving;
        self.active = result;
        self.painted = result && self.opacity * self.settings.opacity > 0.0;
        result
    }
}
