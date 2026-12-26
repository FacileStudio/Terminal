use super::held::Held;
use super::text::Piece;
use terminal_backend::sugarloaf::text::{DrawOpts, Text};

pub(crate) const TEXT_COLOR: [u8; 4] = [217, 217, 217, 255];
pub(crate) const WHY_COLOR: [u8; 4] = [138, 138, 138, 255];
pub(crate) const DIM_COLOR: [u8; 4] = [90, 90, 90, 255];
pub(crate) const KEY_LABEL_COLOR: [u8; 4] = [154, 154, 154, 255];

pub(crate) const WIDTH_MIN: f32 = 320.0;
pub(crate) const WIDTH_MAX: f32 = 560.0;
pub(crate) const WINDOW_MARGIN: f32 = 16.0;
pub(crate) const PADDING_X: f32 = 14.0;
pub(crate) const PADDING_TOP: f32 = 12.0;
pub(crate) const PADDING_BOTTOM: f32 = 12.0;
pub(crate) const TITLE_SIZE: f32 = 14.0;
pub(crate) const TITLE_HEIGHT: f32 = 20.0;
pub(crate) const BODY_SIZE: f32 = 12.0;
pub(crate) const BODY_HEIGHT: f32 = 17.0;
pub(crate) const META_SIZE: f32 = 11.0;
pub(crate) const SEPARATOR_GAP: f32 = 8.0;
pub(crate) const BLOCK_MARGIN: f32 = 10.0;
pub(crate) const BLOCK_PADDING: f32 = 8.0;
pub(crate) const NUMBER_GAP: f32 = 10.0;
pub(crate) const CHIP_HEIGHT: f32 = 17.0;
pub(crate) const CHIP_PADDING_X: f32 = 5.0;
pub(crate) const CHIP_LABEL_GAP: f32 = 6.0;
pub(crate) const KEYS_GAP: f32 = 12.0;
pub(crate) const FOOTER_GAP: f32 = 16.0;
pub(crate) const KEYS: [(&str, &str, bool); 2] =
    [("enter", "Paste", true), ("esc", "Cancel", false)];

pub(crate) struct Layout {
    pub win_w: f32,
    pub win_h: f32,
    pub box_rect: (f32, f32, f32, f32),
    pub block_rect: (f32, f32, f32, f32),
    pub separator_y: f32,
    pub footer_y: f32,
    pub keys_x: f32,
    pub number_w: f32,
    pub keys_w: Vec<(f32, f32)>,
}

pub(crate) fn text_opts(font_size: f32, color: [u8; 4]) -> DrawOpts {
    DrawOpts {
        font_size,
        color,
        ..DrawOpts::default()
    }
}

fn measure_keys(ui: &mut Text) -> (Vec<(f32, f32)>, f32) {
    let key_opts = text_opts(META_SIZE, TEXT_COLOR);
    let keys_w: Vec<(f32, f32)> = KEYS
        .iter()
        .map(|&(k, l, primary)| {
            let color = if primary { TEXT_COLOR } else { KEY_LABEL_COLOR };
            (ui.measure(k, &key_opts), ui.measure(l, &text_opts(BODY_SIZE, color)))
        })
        .collect();
    let total = keys_w
        .iter()
        .map(|(kw, lw)| kw + CHIP_PADDING_X * 2.0 + CHIP_LABEL_GAP + lw)
        .sum::<f32>()
        + KEYS_GAP * (KEYS.len() - 1) as f32;
    (keys_w, total)
}

fn measure_content_width(
    ui: &mut Text,
    held: &Held,
    preview: &[(String, Vec<(String, Piece)>)],
    keys_total: f32,
) -> (f32, f32) {
    let title_opts = DrawOpts { bold: true, ..text_opts(TITLE_SIZE, TEXT_COLOR) };
    let title_w = ui.measure(&held.title(), &title_opts);
    let why_w = ui.measure(held.why(), &text_opts(BODY_SIZE, WHY_COLOR));
    let meta_w = ui.measure(&held.meta(), &text_opts(META_SIZE, DIM_COLOR));
    let number_w = ui.measure(&held.shown().end.to_string(), &text_opts(BODY_SIZE, DIM_COLOR));
    let line_opts = text_opts(BODY_SIZE, TEXT_COLOR);
    let line_w = preview.iter().fold(0.0_f32, |acc, (_, ps)| {
        let joined: String = ps.iter().map(|(t, _)| t.as_str()).collect();
        acc.max(ui.measure(&joined, &line_opts))
    });
    let preview_w = (BLOCK_MARGIN + BLOCK_PADDING) * 2.0 + number_w + NUMBER_GAP + line_w;
    let content_w = (title_w + PADDING_X * 2.0)
        .max(why_w + PADDING_X * 2.0)
        .max(meta_w + FOOTER_GAP + keys_total + PADDING_X * 2.0)
        .max(preview_w);
    (content_w, number_w)
}

pub(crate) fn measure_layout(
    ui: &mut Text,
    held: &Held,
    preview: &[(String, Vec<(String, Piece)>)],
    dimensions: (f32, f32, f32),
) -> Layout {
    let (win_w, win_h) = (dimensions.0 / dimensions.2, dimensions.1 / dimensions.2);
    let (keys_w, keys_total) = measure_keys(ui);
    let (content_w, number_w) = measure_content_width(ui, held, preview, keys_total);
    let max_w = (win_w - WINDOW_MARGIN * 2.0).clamp(0.0, WIDTH_MAX);
    let box_w = content_w.clamp(WIDTH_MIN.min(max_w), max_w);
    let preview_rows = preview.len() + usize::from(held.hidden().is_some());
    let block_h = BLOCK_PADDING * 2.0 + BODY_HEIGHT * preview_rows as f32;
    let box_h = PADDING_TOP + TITLE_HEIGHT + BODY_HEIGHT + SEPARATOR_GAP + 1.0
        + BLOCK_MARGIN + block_h + BLOCK_MARGIN + CHIP_HEIGHT + PADDING_BOTTOM;
    let (box_x, box_y) = (((win_w - box_w) / 2.0).max(0.0), ((win_h - box_h) / 2.0).max(0.0));
    let separator_y = box_y + PADDING_TOP + TITLE_HEIGHT + BODY_HEIGHT + SEPARATOR_GAP;
    let block_y = separator_y + 1.0 + BLOCK_MARGIN;
    Layout {
        win_w,
        win_h,
        box_rect: (box_x, box_y, box_w, box_h),
        block_rect: (box_x + BLOCK_MARGIN, block_y, box_w - BLOCK_MARGIN * 2.0, block_h),
        separator_y,
        footer_y: block_y + block_h + BLOCK_MARGIN,
        keys_x: box_x + box_w - PADDING_X - keys_total,
        number_w,
        keys_w,
    }
}
