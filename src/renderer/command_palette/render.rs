use super::commands::{PaletteMode, PaletteRow};
use super::CommandPalette;
use crate::renderer::scrollbar::{self, ThumbDraw};
use terminal_backend::sugarloaf::text::DrawOpts;
use terminal_backend::sugarloaf::Sugarloaf;

pub(crate) const PALETTE_WIDTH: f32 = 480.0;
pub(crate) const PALETTE_MARGIN_TOP: f32 = 80.0;
pub(crate) const PALETTE_PADDING: f32 = 4.0;
pub(crate) const INPUT_HEIGHT: f32 = 40.0;
pub(crate) const RESULT_ITEM_HEIGHT: f32 = 32.0;
pub(crate) const MAX_VISIBLE_RESULTS: usize = 8;
pub(crate) const SEPARATOR_HEIGHT: f32 = 1.0;
pub(crate) const RESULTS_MARGIN_TOP: f32 = 2.0;

const PALETTE_CORNER_RADIUS: f32 = 8.0;
const INPUT_FONT_SIZE: f32 = 14.0;
const INPUT_PADDING_X: f32 = 14.0;
const RESULT_FONT_SIZE: f32 = 13.0;
const SHORTCUT_FONT_SIZE: f32 = 11.0;
const COPY_ICON_PAGE_W: f32 = 10.0;
const COPY_ICON_PAGE_H: f32 = 12.0;
const COPY_ICON_OFFSET: f32 = 3.0;
const COPY_ICON_STROKE: f32 = 1.0;
const COPY_ICON_RADIUS: f32 = 2.0;
const COPY_ICON_W: f32 = COPY_ICON_PAGE_W + COPY_ICON_OFFSET;
const COPY_ICON_H: f32 = COPY_ICON_PAGE_H + COPY_ICON_OFFSET;
const CARET_WIDTH: f32 = 1.5;
const CARET_BLINK_MS: u128 = 500;

const BACKDROP_COLOR: [f32; 4] = [0.0, 0.0, 0.0, 0.50];
const BG_COLOR: [f32; 4] = [0.08, 0.08, 0.08, 0.98];
const SELECTED_BG_COLOR: [f32; 4] = [0.15, 0.15, 0.15, 1.0];
const TEXT_COLOR: [f32; 4] = [0.85, 0.85, 0.85, 1.0];
const DIM_TEXT_COLOR: [f32; 4] = [0.35, 0.35, 0.35, 1.0];
const SHORTCUT_TEXT_COLOR: [f32; 4] = [0.30, 0.30, 0.32, 1.0];
const SEPARATOR_COLOR: [f32; 4] = [0.15, 0.15, 0.15, 1.0];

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

fn stroke_rounded_rect(
    sugarloaf: &mut Sugarloaf,
    rect: (f32, f32, f32, f32),
    colors: ([f32; 4], [f32; 4]),
    depth: f32,
) {
    let (x, y, width, height) = rect;
    sugarloaf.rounded_rect(None, x, y, width, height, colors.0, depth, COPY_ICON_RADIUS, ORDER);
    let inner_radius = (COPY_ICON_RADIUS - COPY_ICON_STROKE).max(0.0);
    sugarloaf.rounded_rect(
        None,
        x + COPY_ICON_STROKE,
        y + COPY_ICON_STROKE,
        (width - COPY_ICON_STROKE * 2.0).max(0.0),
        (height - COPY_ICON_STROKE * 2.0).max(0.0),
        colors.1,
        depth + 0.001,
        inner_radius,
        ORDER,
    );
}

fn draw_copy_icon(
    sugarloaf: &mut Sugarloaf,
    pos: (f32, f32),
    stroke_color: [f32; 4],
    row_fill_color: [f32; 4],
) {
    let (x, y) = pos;
    stroke_rounded_rect(
        sugarloaf,
        (x, y, COPY_ICON_PAGE_W, COPY_ICON_PAGE_H),
        (stroke_color, row_fill_color),
        DEPTH_ELEMENT,
    );
    stroke_rounded_rect(
        sugarloaf,
        (x + COPY_ICON_OFFSET, y + COPY_ICON_OFFSET, COPY_ICON_PAGE_W, COPY_ICON_PAGE_H),
        (stroke_color, row_fill_color),
        DEPTH_ELEMENT + 0.01,
    );
}

fn draw_input(
    palette: &CommandPalette,
    sugarloaf: &mut Sugarloaf,
    input_pos: (f32, f32),
) {
    let (input_x, input_y) = input_pos;
    let placeholder = match palette.mode {
        PaletteMode::Commands => "Type a command...",
        PaletteMode::Fonts(_) => "Type a font name...",
    };
    let display_text = if palette.query.is_empty() { placeholder } else { palette.query.as_str() };
    let text_color = if palette.query.is_empty() { DIM_TEXT_COLOR } else { TEXT_COLOR };
    let text_x = input_x + INPUT_PADDING_X;
    let text_y = input_y + (INPUT_HEIGHT - INPUT_FONT_SIZE) / 2.0;
    let opts = DrawOpts { font_size: INPUT_FONT_SIZE, color: color_u8(text_color), ..DrawOpts::default() };
    let rendered_width = sugarloaf.text_mut().draw(text_x, text_y, display_text, &opts);

    let elapsed_ms = palette.caret_blink_start.elapsed().as_millis();
    if (elapsed_ms / CARET_BLINK_MS).is_multiple_of(2) {
        let caret_x = text_x + if palette.query.is_empty() { 0.0 } else { rendered_width };
        let caret_h = INPUT_FONT_SIZE + 4.0;
        let caret_y = input_y + (INPUT_HEIGHT - caret_h) / 2.0 + 2.0;
        sugarloaf.rect(None, caret_x, caret_y, CARET_WIDTH, caret_h, TEXT_COLOR, DEPTH_ELEMENT, ORDER);
    }
}

fn draw_row_accessory(
    sugarloaf: &mut Sugarloaf,
    row: &PaletteRow<'_>,
    row_rect: (f32, f32, f32),
    is_selected: bool,
) {
    let (input_x, item_y, input_width) = row_rect;
    let shortcut = row.shortcut();
    if !shortcut.is_empty() {
        let shortcut_opts = DrawOpts {
            font_size: SHORTCUT_FONT_SIZE,
            color: color_u8(SHORTCUT_TEXT_COLOR),
            ..DrawOpts::default()
        };
        let ui = sugarloaf.text_mut();
        let shortcut_w = ui.measure(shortcut, &shortcut_opts);
        let shortcut_x = input_x + input_width - INPUT_PADDING_X - shortcut_w;
        ui.draw(
            shortcut_x,
            item_y + (RESULT_ITEM_HEIGHT - SHORTCUT_FONT_SIZE) / 2.0,
            shortcut,
            &shortcut_opts,
        );
        return;
    }
    if matches!(row, PaletteRow::Font { .. }) {
        let stroke = if is_selected { TEXT_COLOR } else { SHORTCUT_TEXT_COLOR };
        let fill = if is_selected { SELECTED_BG_COLOR } else { BG_COLOR };
        let icon_x = input_x + input_width - INPUT_PADDING_X - COPY_ICON_W;
        let icon_y = item_y + (RESULT_ITEM_HEIGHT - COPY_ICON_H) / 2.0;
        draw_copy_icon(sugarloaf, (icon_x, icon_y), stroke, fill);
    }
}

fn draw_result_row(
    sugarloaf: &mut Sugarloaf,
    row: &PaletteRow<'_>,
    row_rect: (f32, f32, f32),
    is_selected: bool,
) {
    let (input_x, item_y, input_width) = row_rect;
    if is_selected {
        sugarloaf.rounded_rect(
            None, input_x, item_y, input_width, RESULT_ITEM_HEIGHT,
            SELECTED_BG_COLOR, DEPTH_ELEMENT, 4.0, ORDER,
        );
    }
    let text_color = if is_selected { TEXT_COLOR } else { [0.55, 0.55, 0.55, 1.0] };
    let result_opts = DrawOpts { font_size: RESULT_FONT_SIZE, color: color_u8(text_color), ..DrawOpts::default() };
    let row_text_y = item_y + (RESULT_ITEM_HEIGHT - RESULT_FONT_SIZE) / 2.0;
    sugarloaf.text_mut().draw(input_x + INPUT_PADDING_X, row_text_y, row.title(), &result_opts);
    draw_row_accessory(sugarloaf, row, row_rect, is_selected);
}

fn draw_palette_scrollbar(
    palette: &CommandPalette,
    sugarloaf: &mut Sugarloaf,
    track: (f32, f32, f32),
    total: usize,
) {
    let (input_x, results_y, input_width) = track;
    let track_height = MAX_VISIBLE_RESULTS as f32 * RESULT_ITEM_HEIGHT;
    let normalized = if total > MAX_VISIBLE_RESULTS {
        palette.scroll_offset as f32 / (total - MAX_VISIBLE_RESULTS) as f32
    } else {
        0.0
    };
    if let Some((thumb_y, thumb_height)) =
        scrollbar::compute_thumb(MAX_VISIBLE_RESULTS, total, results_y, track_height, normalized)
    {
        let opacity = scrollbar::opacity_from_last_scroll(palette.last_scroll_time, false);
        let bar_x = input_x + input_width - scrollbar::SCROLLBAR_WIDTH - scrollbar::SCROLLBAR_MARGIN;
        scrollbar::draw_thumb(
            sugarloaf,
            ThumbDraw {
                x: bar_x,
                y: thumb_y,
                height: thumb_height,
                opacity,
                dragging: false,
                depth: DEPTH_ELEMENT + 0.05,
                order: ORDER,
            },
        );
    }
}

pub(crate) fn render_palette(
    palette: &CommandPalette,
    sugarloaf: &mut Sugarloaf,
    dimensions: (f32, f32, f32),
) {
    if !palette.enabled {
        return;
    }
    let (window_width, window_height, scale_factor) = dimensions;
    let (px, py, pw, ph) = palette.palette_rect(window_width, scale_factor);

    sugarloaf.rect(None, 0.0, 0.0, window_width / scale_factor, window_height / scale_factor, BACKDROP_COLOR, DEPTH_BACKDROP, ORDER);
    sugarloaf.rounded_rect(None, px, py, pw, ph, BG_COLOR, DEPTH_BG, PALETTE_CORNER_RADIUS, ORDER);

    let input_x = px + PALETTE_PADDING;
    let input_y = py + PALETTE_PADDING;
    let input_width = pw - PALETTE_PADDING * 2.0;
    draw_input(palette, sugarloaf, (input_x, input_y));

    let sep_y = input_y + INPUT_HEIGHT;
    sugarloaf.rect(None, input_x, sep_y, input_width, SEPARATOR_HEIGHT, SEPARATOR_COLOR, DEPTH_ELEMENT, ORDER);

    let results_y = sep_y + SEPARATOR_HEIGHT + RESULTS_MARGIN_TOP;
    let filtered = palette.filtered_rows();
    for (display_i, (_, row)) in filtered.iter().skip(palette.scroll_offset).take(MAX_VISIBLE_RESULTS).enumerate() {
        let item_y = results_y + RESULT_ITEM_HEIGHT * display_i as f32;
        let is_selected = palette.scroll_offset + display_i == palette.selected_index;
        draw_result_row(sugarloaf, row, (input_x, item_y, input_width), is_selected);
    }
    draw_palette_scrollbar(palette, sugarloaf, (input_x, results_y, input_width), filtered.len());
}
