use super::{AssistantOverlay, AssistantOverlayAction};
use terminal_backend::error::{RioError, RioErrorLevel};
use terminal_backend::sugarloaf::text::DrawOpts;
use terminal_backend::sugarloaf::Sugarloaf;

const OVERLAY_WIDTH: f32 = 480.0;
const OVERLAY_CORNER_RADIUS: f32 = 10.0;
const OVERLAY_MARGIN_TOP: f32 = 8.0;
const OVERLAY_MARGIN_RIGHT: f32 = 8.0;
const OVERLAY_PADDING: f32 = 16.0;

const HEADING_FONT_SIZE: f32 = 16.0;
const BODY_FONT_SIZE: f32 = 12.0;
const BUTTON_FONT_SIZE: f32 = 14.0;
const LINK_FONT_SIZE: f32 = 12.0;

const BUTTON_SIZE: f32 = 24.0;
const BUTTON_CORNER_RADIUS: f32 = 4.0;

const LINE_HEIGHT: f32 = 18.0;
const HEADING_HEIGHT: f32 = 28.0;
const LINK_ROW_HEIGHT: f32 = 24.0;
const MAX_VISIBLE_LINES: usize = 16;

const DOCS_URL: &str = "terminal.com/docs/config";

const BACKDROP_COLOR: [f32; 4] = [0.0, 0.0, 0.0, 0.35];
const BG_COLOR: [f32; 4] = [0.12, 0.12, 0.12, 0.98];
const HEADING_COLOR_ERROR: [f32; 4] = [1.0, 0.07, 0.38, 1.0];
const HEADING_COLOR_WARNING: [f32; 4] = [0.99, 0.73, 0.16, 1.0];
const TEXT_COLOR: [f32; 4] = [0.85, 0.85, 0.85, 1.0];
const LINK_COLOR: [f32; 4] = [0.40, 0.60, 1.0, 1.0];
const BUTTON_TEXT_COLOR: [f32; 4] = [0.70, 0.70, 0.70, 1.0];
const BUTTON_HOVER_BG: [f32; 4] = [0.25, 0.25, 0.28, 1.0];

const DEPTH_BACKDROP: f32 = 0.0;
const DEPTH_BG: f32 = 0.1;
const DEPTH_ELEMENT: f32 = 0.2;
const ORDER: u8 = 20;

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

fn body_line_count(overlay: &AssistantOverlay) -> usize {
    overlay
        .error
        .as_ref()
        .map_or(0, |error| error.report.to_string().lines().count().max(1))
}

pub(super) fn overlay_rect(
    overlay: &AssistantOverlay,
    window_width: f32,
    scale_factor: f32,
) -> (f32, f32, f32, f32) {
    let logical_width = window_width / scale_factor;
    let x = logical_width - OVERLAY_WIDTH - OVERLAY_MARGIN_RIGHT;
    let line_count = body_line_count(overlay).min(MAX_VISIBLE_LINES);
    let h = OVERLAY_PADDING
        + HEADING_HEIGHT
        + (line_count as f32 * LINE_HEIGHT)
        + LINK_ROW_HEIGHT
        + OVERLAY_PADDING;
    (x, OVERLAY_MARGIN_TOP, OVERLAY_WIDTH, h)
}

pub(super) fn button_rects(
    overlay: &AssistantOverlay,
    rect: (f32, f32, f32, f32),
) -> ((f32, f32, f32, f32), (f32, f32, f32, f32)) {
    let (ox, oy, ow, _) = rect;
    let close = (
        ox + ow - OVERLAY_PADDING - BUTTON_SIZE,
        oy + OVERLAY_PADDING / 2.0,
        BUTTON_SIZE,
        BUTTON_SIZE,
    );
    let line_count = body_line_count(overlay).min(MAX_VISIBLE_LINES);
    let docs = (
        ox + OVERLAY_PADDING - 4.0,
        oy + OVERLAY_PADDING + HEADING_HEIGHT + (line_count as f32 * LINE_HEIGHT),
        overlay.link_button_width + 8.0,
        LINK_ROW_HEIGHT,
    );
    (close, docs)
}

fn draw_body(sugarloaf: &mut Sugarloaf, error: &RioError, origin: (f32, f32)) -> usize {
    let (text_x, heading_y) = origin;
    let is_error = error.level == RioErrorLevel::Error;
    let heading_color = if is_error { HEADING_COLOR_ERROR } else { HEADING_COLOR_WARNING };
    let heading_text = if is_error { "Error" } else { "Warning" };
    let heading_opts = DrawOpts {
        font_size: HEADING_FONT_SIZE,
        color: color_u8(heading_color),
        ..DrawOpts::default()
    };
    sugarloaf.text_mut().draw(text_x, heading_y, heading_text, &heading_opts);

    let body_y_start = heading_y + HEADING_HEIGHT;
    let report_text = error.report.to_string();
    let lines: Vec<&str> = report_text.lines().collect();
    let visible_count = lines.len().min(MAX_VISIBLE_LINES);
    let body_opts = DrawOpts {
        font_size: BODY_FONT_SIZE,
        color: color_u8(TEXT_COLOR),
        ..DrawOpts::default()
    };
    for (i, line_text) in lines.iter().take(visible_count).enumerate() {
        let line_y = body_y_start + (i as f32 * LINE_HEIGHT);
        sugarloaf.text_mut().draw(text_x, line_y, line_text, &body_opts);
    }
    visible_count
}

fn draw_buttons(
    sugarloaf: &mut Sugarloaf,
    overlay: &mut AssistantOverlay,
    rect: (f32, f32, f32, f32),
    line_count: usize,
) {
    let (ox, oy, _, _) = rect;
    let link_y = oy
        + OVERLAY_PADDING
        + HEADING_HEIGHT
        + (line_count as f32 * LINE_HEIGHT)
        + (LINK_ROW_HEIGHT - LINK_FONT_SIZE) / 2.0;
    let link_opts = DrawOpts {
        font_size: LINK_FONT_SIZE,
        color: color_u8(LINK_COLOR),
        ..DrawOpts::default()
    };
    overlay.link_button_width = sugarloaf
        .text_mut()
        .draw(ox + OVERLAY_PADDING, link_y, DOCS_URL, &link_opts);

    let ((bx, by, bw, bh), (dbx, dby, dbw, dbh)) = button_rects(overlay, rect);
    if overlay.hovered_button == Some(AssistantOverlayAction::OpenDocs) {
        sugarloaf.rounded_rect(None, dbx, dby, dbw, dbh, BUTTON_HOVER_BG, DEPTH_ELEMENT, BUTTON_CORNER_RADIUS, ORDER);
    }
    if overlay.hovered_button == Some(AssistantOverlayAction::Close) {
        sugarloaf.rounded_rect(None, bx, by, bw, bh, BUTTON_HOVER_BG, DEPTH_ELEMENT, BUTTON_CORNER_RADIUS, ORDER);
    }
    let close_opts = DrawOpts {
        font_size: BUTTON_FONT_SIZE,
        color: color_u8(BUTTON_TEXT_COLOR),
        ..DrawOpts::default()
    };
    let ui = sugarloaf.text_mut();
    let label_w = ui.measure("\u{2022}", &close_opts);
    ui.draw(bx + (bw - label_w) / 2.0, by + (bh - BUTTON_FONT_SIZE) / 2.0, "\u{2022}", &close_opts);
}

pub(super) fn draw_overlay(
    sugarloaf: &mut Sugarloaf,
    overlay: &mut AssistantOverlay,
    dimensions: (f32, f32, f32),
) {
    let (window_width, window_height, scale_factor) = dimensions;
    let rect = overlay_rect(overlay, window_width, scale_factor);
    let (ox, oy, ow, oh) = rect;

    sugarloaf.rect(
        None,
        0.0,
        0.0,
        window_width / scale_factor,
        window_height / scale_factor,
        BACKDROP_COLOR,
        DEPTH_BACKDROP,
        ORDER,
    );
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

    let Some(error) = overlay.error.clone() else {
        return;
    };
    let line_count = draw_body(sugarloaf, &error, (ox + OVERLAY_PADDING, oy + OVERLAY_PADDING));
    draw_buttons(sugarloaf, overlay, rect, line_count);
}
