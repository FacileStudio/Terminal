use crate::renderer::trail_cursor::TrailCursor;
use terminal_backend::sugarloaf::Sugarloaf;

const DEPTH: f32 = 0.0;

impl TrailCursor {
    pub fn draw(&self, sugarloaf: &mut Sugarloaf, scale_factor: f32, cursor_color: [f32; 4]) {
        if !self.active || (!self.moving && self.opacity >= 1.0) {
            return;
        }
        let alpha = self.opacity * self.settings.opacity;
        if alpha <= 0.0 {
            return;
        }

        let base = self.settings.color.unwrap_or(cursor_color);
        let color = [base[0], base[1], base[2], base[3] * alpha];
        let inv = 1.0 / scale_factor;
        let pts: [(f32, f32); 4] = [
            (self.corners[0][0] * inv, self.corners[0][1] * inv),
            (self.corners[1][0] * inv, self.corners[1][1] * inv),
            (self.corners[2][0] * inv, self.corners[2][1] * inv),
            (self.corners[3][0] * inv, self.corners[3][1] * inv),
        ];

        sugarloaf.triangle(
            pts[0].0, pts[0].1, pts[1].0, pts[1].1, pts[2].0, pts[2].1, DEPTH, color,
        );
        sugarloaf.triangle(
            pts[0].0, pts[0].1, pts[2].0, pts[2].1, pts[3].0, pts[3].1, DEPTH, color,
        );
    }
}
