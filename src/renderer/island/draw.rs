use super::layout::{island_rect, TabStripLayout, ISLAND_HEIGHT};
use terminal_backend::sugarloaf::Sugarloaf;

pub(crate) const CLOSE_MARGIN_RIGHT: f32 = 14.0;
pub(crate) const CLOSE_GLYPH_HALF: f32 = 3.5;
pub(crate) const CLOSE_MIN_ISLAND_WIDTH: f32 = 64.0;
pub(crate) const CLOSE_HOVER_HALF: f32 = 10.0;
pub(crate) const CLOSE_HOVER_CORNER_RADIUS: f32 = 5.0;
pub(crate) const CLOSE_HIT_HALF_WIDTH: f32 = 10.0;
const CLOSE_ALPHA_IDLE: f32 = 0.55;
const CLOSE_ALPHA_HOVER: f32 = 0.95;
const CLOSE_STROKE_WIDTH: f32 = 1.2;

pub(crate) struct IslandStyle {
    pub fill: [f32; 4],
    pub outline: Option<[f32; 4]>,
    pub punch: Option<[f32; 4]>,
}

#[inline]
pub(crate) fn color_u8(c: [f32; 4]) -> [u8; 4] {
    [
        (c[0].clamp(0.0, 1.0) * 255.0) as u8,
        (c[1].clamp(0.0, 1.0) * 255.0) as u8,
        (c[2].clamp(0.0, 1.0) * 255.0) as u8,
        (c[3].clamp(0.0, 1.0) * 255.0) as u8,
    ]
}

pub(crate) fn draw_island(
    sugarloaf: &mut Sugarloaf,
    rect: (f32, f32, f32, f32, f32),
    style: IslandStyle,
    order: u8,
) {
    let (x, y, w, h, radius) = rect;
    match style.outline {
        Some(ring) => {
            sugarloaf.rounded_rect(None, x, y, w, h, ring, 0.05, radius, order);
            let fw = (w - 2.0).max(0.0);
            let fh = (h - 2.0).max(0.0);
            let fr = (radius - 1.0).clamp(0.0, fw.min(fh) / 2.0);
            if let Some(bg) = style.punch {
                sugarloaf.rounded_rect(None, x + 1.0, y + 1.0, fw, fh, bg, 0.05, fr, order);
            }
            sugarloaf.rounded_rect(None, x + 1.0, y + 1.0, fw, fh, style.fill, 0.05, fr, order);
        }
        None => sugarloaf.rounded_rect(None, x, y, w, h, style.fill, 0.05, radius, order),
    }
}

#[inline]
pub(crate) fn close_button_center(island_x: f32, island_w: f32) -> Option<f32> {
    (island_w >= CLOSE_MIN_ISLAND_WIDTH).then_some(island_x + island_w - CLOSE_MARGIN_RIGHT)
}

#[inline]
pub(crate) fn close_button_center_x(layout: &TabStripLayout, tab_index: usize) -> Option<f32> {
    let slot_x = layout.left_margin + tab_index as f32 * layout.tab_width;
    let (ix, _, iw, _, _) = island_rect(slot_x, layout.tab_width);
    close_button_center(ix, iw)
}

#[inline]
pub fn close_button_hit(layout: &TabStripLayout, tab_index: usize, x_unscaled: f32) -> bool {
    close_button_center_x(layout, tab_index)
        .is_some_and(|cx| (x_unscaled - cx).abs() <= CLOSE_HIT_HALF_WIDTH)
}

pub(crate) fn draw_close_button(
    sugarloaf: &mut Sugarloaf,
    cx: f32,
    color: [f32; 4],
    hover: bool,
    order: u8,
) {
    let cy = ISLAND_HEIGHT / 2.0;
    let r = CLOSE_GLYPH_HALF;
    let alpha = if hover { CLOSE_ALPHA_HOVER } else { CLOSE_ALPHA_IDLE };
    let c = [color[0], color[1], color[2], color[3] * alpha];
    sugarloaf.line(cx - r, cy - r, cx + r, cy + r, CLOSE_STROKE_WIDTH, 0.0, c, order);
    sugarloaf.line(cx - r, cy + r, cx + r, cy - r, CLOSE_STROKE_WIDTH, 0.0, c, order);
}
