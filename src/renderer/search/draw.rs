use super::{
    SearchOverlay, SearchOverlayAction, BUTTONS_AREA_WIDTH, OVERLAY_PADDING_X,
};
use std::time::Instant;
use terminal_backend::sugarloaf::text::DrawOpts;
use terminal_backend::sugarloaf::Sugarloaf;

const OVERLAY_CORNER_RADIUS: f32 = 8.0;
const INPUT_FONT_SIZE: f32 = 13.0;
const BUTTON_FONT_SIZE: f32 = 14.0;
const BUTTON_CORNER_RADIUS: f32 = 4.0;
const CARET_WIDTH: f32 = 1.5;
const CARET_BLINK_MS: u128 = 500;

const BG_COLOR: [f32; 4] = [0.12, 0.12, 0.12, 0.98];
const INPUT_BG_COLOR: [f32; 4] = [0.16, 0.16, 0.16, 1.0];
const TEXT_COLOR: [f32; 4] = [0.93, 0.93, 0.93, 1.0];
const DIM_TEXT_COLOR: [f32; 4] = [0.50, 0.50, 0.50, 1.0];
const BUTTON_TEXT_COLOR: [f32; 4] = [0.70, 0.70, 0.70, 1.0];
const BUTTON_HOVER_BG: [f32; 4] = [0.25, 0.25, 0.28, 1.0];

const DEPTH_BG: f32 = 0.1;
const DEPTH_ELEMENT: f32 = 0.2;
const ORDER: u8 = 20;

const ACTIONS: [SearchOverlayAction; 3] = [
    SearchOverlayAction::Previous,
    SearchOverlayAction::Next,
    SearchOverlayAction::Close,
];

#[inline]
fn color_u8(c: [f32; 4]) -> [u8; 4] {
    [
        (c[0].clamp(0.0, 1.0) * 255.0) as u8,
        (c[1].clamp(0.0, 1.0) * 255.0) as u8,
        (c[2].clamp(0.0, 1.0) * 255.0) as u8,
        (c[3].clamp(0.0, 1.0) * 255.0) as u8,
    ]
}

pub(super) fn point_in_rect(pos: (f32, f32), rect: (f32, f32, f32, f32)) -> bool {
    let (mx, my) = pos;
    let (rx, ry, rw, rh) = rect;
    mx >= rx && mx <= rx + rw && my >= ry && my <= ry + rh
}

pub(super) fn button_at(
    pos: (f32, f32),
    buttons: &[(f32, f32, f32, f32); 3],
) -> Option<SearchOverlayAction> {
    buttons
        .iter()
        .enumerate()
        .find(|(_, &rect)| point_in_rect(pos, rect))
        .map(|(i, _)| ACTIONS[i])
}

fn trim_to_width(
    sugarloaf: &mut Sugarloaf,
    text: &str,
    opts: &DrawOpts,
    max_width: f32,
) -> String {
    let ui = sugarloaf.text_mut();
    if ui.measure(text, opts) <= max_width {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let (mut lo, mut hi) = (0, chars.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        let substr: String = chars[mid..].iter().collect();
        if ui.measure(&substr, opts) > max_width {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    chars[lo..].iter().collect()
}

fn draw_caret(sugarloaf: &mut Sugarloaf, start: Instant, x: f32, y: f32) {
    let elapsed_ms = start.elapsed().as_millis();
    if !(elapsed_ms / CARET_BLINK_MS).is_multiple_of(2) {
        return;
    }
    sugarloaf.rect(
        None,
        x,
        y,
        CARET_WIDTH,
        INPUT_FONT_SIZE,
        TEXT_COLOR,
        DEPTH_ELEMENT,
        ORDER,
    );
}

fn draw_input(
    sugarloaf: &mut Sugarloaf,
    overlay: &SearchOverlay,
    rect: (f32, f32, f32, f32),
) {
    let (ox, oy, ow, oh) = rect;
    let input_x = ox + OVERLAY_PADDING_X;
    let input_width = ow - OVERLAY_PADDING_X * 2.0 - BUTTONS_AREA_WIDTH - 8.0;
    let input_y = oy + 6.0;
    let input_height = oh - 12.0;

    sugarloaf.rounded_rect(
        None,
        input_x,
        input_y,
        input_width,
        input_height,
        INPUT_BG_COLOR,
        DEPTH_ELEMENT,
        4.0,
        ORDER,
    );

    let query = overlay.active_search.as_deref().unwrap_or("");
    let text_x = input_x + 6.0;
    let text_y = input_y + (input_height - INPUT_FONT_SIZE) / 2.0;
    let color = if query.is_empty() { DIM_TEXT_COLOR } else { TEXT_COLOR };
    let opts = DrawOpts { font_size: INPUT_FONT_SIZE, color: color_u8(color), ..DrawOpts::default() };

    let display = if query.is_empty() {
        "Search...".to_string()
    } else {
        trim_to_width(sugarloaf, query, &opts, input_width - 12.0)
    };
    let rendered_width = sugarloaf.text_mut().draw(text_x, text_y, &display, &opts);
    let caret_x = if query.is_empty() { text_x } else { text_x + rendered_width };
    draw_caret(sugarloaf, overlay.caret_blink_start, caret_x, text_y + 1.0);
}

fn draw_buttons(
    sugarloaf: &mut Sugarloaf,
    buttons: &[(f32, f32, f32, f32); 3],
    hovered: Option<SearchOverlayAction>,
) {
    let labels = ["\u{2191}", "\u{2193}", "\u{2022}"];
    let opts = DrawOpts {
        font_size: BUTTON_FONT_SIZE,
        color: color_u8(BUTTON_TEXT_COLOR),
        ..DrawOpts::default()
    };

    for (i, &(bx, by, bw, bh)) in buttons.iter().enumerate() {
        if hovered == Some(ACTIONS[i]) {
            sugarloaf.rounded_rect(
                None,
                bx,
                by,
                bw,
                bh,
                BUTTON_HOVER_BG,
                DEPTH_ELEMENT,
                BUTTON_CORNER_RADIUS,
                ORDER,
            );
        }
        let ui = sugarloaf.text_mut();
        let label_w = ui.measure(labels[i], &opts);
        ui.draw(
            bx + (bw - label_w) / 2.0,
            by + (bh - BUTTON_FONT_SIZE) / 2.0,
            labels[i],
            &opts,
        );
    }
}

pub(super) fn draw_overlay(
    sugarloaf: &mut Sugarloaf,
    overlay: &SearchOverlay,
    dimensions: (f32, f32, f32),
) {
    let (window_width, _window_height, scale_factor) = dimensions;
    let rect = overlay.overlay_rect(window_width, scale_factor);
    let (ox, oy, ow, oh) = rect;

    sugarloaf.rounded_rect(
        None,
        ox,
        oy,
        ow,
        oh,
        BG_COLOR,
        DEPTH_BG,
        OVERLAY_CORNER_RADIUS,
        ORDER,
    );

    draw_input(sugarloaf, overlay, rect);
    let buttons = overlay.button_rects(rect);
    draw_buttons(sugarloaf, &buttons, overlay.hovered_button);
}
