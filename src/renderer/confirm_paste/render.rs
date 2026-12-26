use super::held::Held;
use super::layout::{
    measure_layout, text_opts, Layout, BLOCK_PADDING, BODY_HEIGHT, BODY_SIZE, CHIP_HEIGHT,
    CHIP_LABEL_GAP, CHIP_PADDING_X, DIM_COLOR, FOOTER_GAP, KEYS, KEYS_GAP, KEY_LABEL_COLOR,
    META_SIZE, NUMBER_GAP, PADDING_TOP, PADDING_X, TEXT_COLOR, TITLE_HEIGHT, TITLE_SIZE,
    WHY_COLOR,
};
use super::text::{pieces, Piece};
use terminal_backend::sugarloaf::text::{DrawOpts, Text};
use terminal_backend::sugarloaf::Sugarloaf;

const BACKDROP_COLOR: [f32; 4] = [0.0, 0.0, 0.0, 0.50];
const BG_COLOR: [f32; 4] = [0.08, 0.08, 0.08, 0.98];
const STROKE_COLOR: [f32; 4] = [0.16, 0.16, 0.16, 1.0];
const BLOCK_COLOR: [f32; 4] = [0.15, 0.15, 0.15, 1.0];
const SEPARATOR_COLOR: [f32; 4] = [0.15, 0.15, 0.15, 1.0];
const CHIP_COLOR: [f32; 4] = [0.11, 0.11, 0.11, 1.0];
const CHIP_STROKE_COLOR: [f32; 4] = [0.23, 0.23, 0.23, 1.0];

const DEPTH_BACKDROP: f32 = 0.0;
const DEPTH_BG: f32 = 0.1;
const DEPTH_ELEMENT: f32 = 0.2;
const ORDER: u8 = 20;
const RADIUS: f32 = 8.0;
const BLOCK_RADIUS: f32 = 4.0;
const CHIP_RADIUS: f32 = 4.0;

fn draw_shapes(sugarloaf: &mut Sugarloaf, layout: &Layout) -> Vec<(f32, f32)> {
    sugarloaf.rect(None, 0.0, 0.0, layout.win_w, layout.win_h, BACKDROP_COLOR, DEPTH_BACKDROP, ORDER);
    stroke_rounded_rect(sugarloaf, layout.box_rect, RADIUS, (STROKE_COLOR, BG_COLOR), DEPTH_BG);
    sugarloaf.rect(
        None, layout.box_rect.0, layout.separator_y, layout.box_rect.2, 1.0,
        SEPARATOR_COLOR, DEPTH_ELEMENT, ORDER,
    );
    let (bx, by, bw, bh) = layout.block_rect;
    sugarloaf.rounded_rect(None, bx, by, bw, bh, BLOCK_COLOR, DEPTH_ELEMENT, BLOCK_RADIUS, ORDER);
    let mut chips = Vec::with_capacity(KEYS.len());
    let mut chip_x = layout.keys_x;
    for (key_w, label_w) in &layout.keys_w {
        let chip_w = key_w + CHIP_PADDING_X * 2.0;
        stroke_rounded_rect(
            sugarloaf, (chip_x, layout.footer_y, chip_w, CHIP_HEIGHT),
            CHIP_RADIUS, (CHIP_STROKE_COLOR, CHIP_COLOR), DEPTH_ELEMENT,
        );
        chips.push((chip_x, chip_w));
        chip_x += chip_w + CHIP_LABEL_GAP + label_w + KEYS_GAP;
    }
    chips
}

fn draw_preview_rows(
    ui: &mut Text,
    held: &Held,
    preview: &[(String, Vec<(String, Piece)>)],
    layout: &Layout,
) {
    let number_opts = text_opts(BODY_SIZE, DIM_COLOR);
    let number_x = layout.block_rect.0 + BLOCK_PADDING;
    let text_x = number_x + layout.number_w + NUMBER_GAP;
    let text_end = layout.block_rect.0 + layout.block_rect.2 - BLOCK_PADDING;
    let mut row_y = layout.block_rect.1 + BLOCK_PADDING;
    for (number, line_pieces) in preview {
        let right = ui.measure(number, &number_opts);
        ui.draw(number_x + layout.number_w - right, row_y, number, &number_opts);
        let mut x = text_x;
        for (text, kind) in line_pieces {
            let color = match kind {
                Piece::Text => TEXT_COLOR,
                Piece::Replaced => held.accent(),
                Piece::Control => DIM_COLOR,
            };
            x += draw_clipped(ui, (x, row_y), text, &text_opts(BODY_SIZE, color), text_end - x);
            if x >= text_end - 0.5 {
                break;
            }
        }
        row_y += BODY_HEIGHT;
    }
    if let Some(hidden) = held.hidden() {
        draw_clipped(ui, (text_x, row_y), &hidden, &number_opts, text_end - text_x);
    }
}

fn draw_footer(ui: &mut Text, meta: &str, layout: &Layout, chips: &[(f32, f32)]) {
    let inner_x = layout.box_rect.0 + PADDING_X;
    let meta_room = layout.keys_x - inner_x - FOOTER_GAP;
    draw_clipped(ui, (inner_x, layout.footer_y + 2.0), meta, &text_opts(META_SIZE, DIM_COLOR), meta_room);
    let key_opts = text_opts(META_SIZE, TEXT_COLOR);
    for (((key, label, primary), (chip_x, chip_w)), (key_w, _)) in
        KEYS.iter().zip(chips).zip(&layout.keys_w)
    {
        ui.draw(chip_x + (chip_w - key_w) / 2.0, layout.footer_y + 2.0, key, &key_opts);
        let color = if *primary { TEXT_COLOR } else { KEY_LABEL_COLOR };
        ui.draw(chip_x + chip_w + CHIP_LABEL_GAP, layout.footer_y + 1.0, label, &text_opts(BODY_SIZE, color));
    }
}

pub(crate) fn render_held(held: &Held, sugarloaf: &mut Sugarloaf, dimensions: (f32, f32, f32)) {
    let preview: Vec<(String, Vec<(String, Piece)>)> = held
        .shown()
        .zip(&held.preview)
        .map(|(index, line)| ((index + 1).to_string(), pieces(line)))
        .collect();
    let layout = measure_layout(sugarloaf.text_mut(), held, &preview, dimensions);
    let chips = draw_shapes(sugarloaf, &layout);

    let ui = sugarloaf.text_mut();
    let inner_x = layout.box_rect.0 + PADDING_X;
    let inner_w = layout.box_rect.2 - PADDING_X * 2.0;
    let title_y = layout.box_rect.1 + PADDING_TOP;
    let title_opts = DrawOpts { bold: true, ..text_opts(TITLE_SIZE, TEXT_COLOR) };
    draw_clipped(ui, (inner_x, title_y), &held.title(), &title_opts, inner_w);
    draw_clipped(ui, (inner_x, title_y + TITLE_HEIGHT), held.why(), &text_opts(BODY_SIZE, WHY_COLOR), inner_w);
    draw_preview_rows(ui, held, &preview, &layout);
    draw_footer(ui, &held.meta(), &layout, &chips);
}

pub(crate) fn draw_clipped(
    ui: &mut Text,
    pos: (f32, f32),
    text: &str,
    opts: &DrawOpts,
    max_w: f32,
) -> f32 {
    if max_w <= 0.0 {
        return 0.0;
    }
    if ui.measure(text, opts) <= max_w {
        return ui.draw(pos.0, pos.1, text, opts);
    }
    let ends: Vec<usize> = text.char_indices().map(|(at, _)| at).skip(1).collect();
    let (mut lo, mut hi) = (0, ends.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let mut cut = text[..ends[mid - 1]].to_owned();
        cut.push('…');
        if ui.measure(&cut, opts) <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let end = if lo == 0 { 0 } else { ends[lo - 1] };
    let mut cut = text[..end].to_owned();
    cut.push('…');
    ui.draw(pos.0, pos.1, &cut, opts)
}

fn stroke_rounded_rect(
    sugarloaf: &mut Sugarloaf,
    (x, y, width, height): (f32, f32, f32, f32),
    radius: f32,
    (stroke_color, fill_color): ([f32; 4], [f32; 4]),
    depth: f32,
) {
    sugarloaf.rounded_rect(None, x, y, width, height, stroke_color, depth, radius, ORDER);
    sugarloaf.rounded_rect(
        None,
        x + 1.0,
        y + 1.0,
        (width - 2.0).max(0.0),
        (height - 2.0).max(0.0),
        fill_color,
        depth + 0.001,
        (radius - 1.0).max(0.0),
        ORDER,
    );
}
