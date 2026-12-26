// Copyright (c) 2023-present, Raphael Amorim.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

use terminal_backend::sugarloaf::text::DrawOpts;
use terminal_backend::sugarloaf::Sugarloaf;

const HEADING: &str = "want to quit?";
const CONFIRM: &str = "yes (y)";
const DISMISS: &str = "no (n)";

#[derive(Default)]
pub struct ConfirmQuit {
    active: bool,
}

impl ConfirmQuit {
    #[inline]
    pub fn is_active(&self) -> bool {
        self.active
    }

    #[inline]
    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    /// `dimensions` is `(window_width, window_height, scale_factor)`,
    /// matching the other overlays' `render` signature.
    pub fn render(&self, sugarloaf: &mut Sugarloaf, dimensions: (f32, f32, f32)) {
        if !self.active {
            return;
        }

        let (box_x, box_y, box_w, box_h) = Self::box_rect(dimensions);
        sugarloaf.rect(None, box_x, box_y, box_w, box_h, [0.0, 0.0, 0.0, 1.0], 0.0, 20);
        Self::draw_labels(sugarloaf, box_x + 12.0, box_y + 8.0);
    }

    fn box_rect(dimensions: (f32, f32, f32)) -> (f32, f32, f32, f32) {
        let (width, height, scale) = dimensions;
        let full_text = format!("{}  {}  /  {}", HEADING, CONFIRM, DISMISS);
        let box_w = full_text.len() as f32 * 7.5 + 24.0;
        let box_h = 28.0;
        let box_x = (width / scale - box_w) / 2.0;
        let box_y = (height / scale - box_h) / 2.0;
        (box_x, box_y, box_w, box_h)
    }

    fn draw_labels(sugarloaf: &mut Sugarloaf, text_x: f32, text_y: f32) {
        let heading_opts = DrawOpts {
            font_size: 13.0,
            color: [255, 255, 255, 255],
            ..DrawOpts::default()
        };
        let gray_opts = DrawOpts {
            font_size: 13.0,
            color: [166, 166, 166, 255],
            ..DrawOpts::default()
        };
        let ui = sugarloaf.text_mut();
        let heading_w = ui.draw(text_x, text_y, HEADING, &heading_opts);
        ui.draw(
            text_x + heading_w,
            text_y,
            &format!("  {}  /  {}", CONFIRM, DISMISS),
            &gray_opts,
        );
    }
}
