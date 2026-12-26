use super::draw::color_u8;
use super::layout::ISLAND_HEIGHT;
use super::Island;
use terminal_backend::sugarloaf::text::{DrawOpts, Text};
use terminal_backend::sugarloaf::Sugarloaf;

pub(crate) const PICKER_SWATCH_SIZE: f32 = 18.0;
pub(crate) const PICKER_SWATCH_GAP: f32 = 4.0;
pub(crate) const PICKER_PADDING: f32 = 6.0;
pub(crate) const PICKER_INPUT_HEIGHT: f32 = 26.0;
pub(crate) const PICKER_INPUT_FONT_SIZE: f32 = 12.0;
pub(crate) const PICKER_INPUT_MARGIN_TOP: f32 = 8.0;
pub(crate) const PICKER_TOP_PADDING: f32 = 4.0;
pub(crate) const PICKER_HEIGHT: f32 = PICKER_TOP_PADDING
    + PICKER_SWATCH_SIZE
    + PICKER_PADDING * 2.0
    + PICKER_INPUT_MARGIN_TOP
    + PICKER_INPUT_HEIGHT
    + PICKER_PADDING;

pub(crate) const PICKER_COLORS: [[f32; 4]; 6] = [
    [0.86, 0.26, 0.27, 1.0],
    [0.90, 0.57, 0.22, 1.0],
    [0.85, 0.78, 0.25, 1.0],
    [0.34, 0.70, 0.38, 1.0],
    [0.30, 0.55, 0.85, 1.0],
    [0.68, 0.40, 0.80, 1.0],
];

fn picker_inner_width() -> f32 {
    let slot_count = PICKER_COLORS.len() + 1;
    slot_count as f32 * PICKER_SWATCH_SIZE + (slot_count - 1) as f32 * PICKER_SWATCH_GAP
}

pub(crate) fn hit_picker_swatch(
    mouse: (f32, f32),
    tab_x: f32,
    tab_width: f32,
) -> Option<Option<[f32; 4]>> {
    let start_x = tab_x + (tab_width - picker_inner_width()) / 2.0;
    let swatch_y = ISLAND_HEIGHT + PICKER_PADDING + PICKER_TOP_PADDING;
    if mouse.1 < swatch_y || mouse.1 > swatch_y + PICKER_SWATCH_SIZE {
        return None;
    }
    let step = PICKER_SWATCH_SIZE + PICKER_SWATCH_GAP;
    for (i, &color) in PICKER_COLORS.iter().enumerate() {
        let sx = start_x + i as f32 * step;
        if mouse.0 >= sx && mouse.0 <= sx + PICKER_SWATCH_SIZE {
            return Some(Some(color));
        }
    }
    let reset_x = start_x + PICKER_COLORS.len() as f32 * step;
    if mouse.0 >= reset_x && mouse.0 <= reset_x + PICKER_SWATCH_SIZE {
        return Some(None);
    }
    None
}

fn draw_swatch_box(sugarloaf: &mut Sugarloaf, pos: (f32, f32), color: [f32; 4], selected: bool) {
    if selected {
        let border = 2.0;
        sugarloaf.rounded_rect(
            None,
            pos.0 - border,
            pos.1 - border,
            PICKER_SWATCH_SIZE + border * 2.0,
            PICKER_SWATCH_SIZE + border * 2.0,
            [1.0, 1.0, 1.0, 1.0],
            0.0,
            4.0,
            10,
        );
    }
    sugarloaf.rounded_rect(
        None, pos.0, pos.1, PICKER_SWATCH_SIZE, PICKER_SWATCH_SIZE, color, 0.0, 3.0, 10,
    );
}

fn draw_swatches(
    sugarloaf: &mut Sugarloaf,
    origin: (f32, f32),
    selected_color: Option<[f32; 4]>,
) {
    let step = PICKER_SWATCH_SIZE + PICKER_SWATCH_GAP;
    for (i, &color) in PICKER_COLORS.iter().enumerate() {
        draw_swatch_box(sugarloaf, (origin.0 + i as f32 * step, origin.1), color, selected_color == Some(color));
    }
    let reset_x = origin.0 + PICKER_COLORS.len() as f32 * step;
    draw_swatch_box(sugarloaf, (reset_x, origin.1), [0.22, 0.22, 0.22, 1.0], selected_color.is_none());
    let inset = 3.0;
    sugarloaf.line(
        reset_x + inset,
        origin.1 + PICKER_SWATCH_SIZE - inset,
        reset_x + PICKER_SWATCH_SIZE - inset,
        origin.1 + inset,
        1.5,
        0.0,
        [0.86, 0.26, 0.27, 1.0],
        10,
    );
}

fn fit_rename_text(ui: &mut Text, input: &str, opts: &DrawOpts, max_width: f32) -> String {
    if input.is_empty() {
        return "Tab title...".to_string();
    }
    if ui.measure(input, opts) <= max_width {
        return input.to_string();
    }
    let chars: Vec<char> = input.chars().collect();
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

fn draw_rename_input(
    island: &Island,
    sugarloaf: &mut Sugarloaf,
    rect: (f32, f32, f32),
) {
    let (input_x, input_y, input_width) = rect;
    sugarloaf.rounded_rect(
        None, input_x, input_y, input_width, PICKER_INPUT_HEIGHT, [0.10, 0.10, 0.10, 1.0], 0.0, 3.0, 10,
    );
    let text_inset = 6.0;
    let text_x = input_x + text_inset;
    let max_text_width = input_width - text_inset * 2.0;
    let text_y = input_y + (PICKER_INPUT_HEIGHT - PICKER_INPUT_FONT_SIZE) / 2.0;
    let color = if island.rename_input.is_empty() { [0.45, 0.45, 0.45, 1.0] } else { [0.93, 0.93, 0.93, 1.0] };
    let opts = DrawOpts { font_size: PICKER_INPUT_FONT_SIZE, color: color_u8(color), ..DrawOpts::default() };

    let display_text = fit_rename_text(sugarloaf.text_mut(), &island.rename_input, &opts, max_text_width);
    let drawn_w = sugarloaf.text_mut().draw(text_x, text_y, &display_text, &opts);
    let rendered_width = if island.rename_input.is_empty() { 0.0 } else { drawn_w };

    if (island.rename_caret_time.elapsed().as_millis() / 500).is_multiple_of(2) {
        let caret_x = text_x + rendered_width;
        if caret_x <= input_x + input_width {
            sugarloaf.rect(None, caret_x, input_y + 4.0, 1.5, PICKER_INPUT_HEIGHT - 8.0, [0.93, 0.93, 0.93, 1.0], 0.0, 10);
        }
    }
}

impl Island {
    pub(crate) fn render_color_picker(
        &mut self,
        sugarloaf: &mut Sugarloaf,
        tab_x: f32,
        tab_width: f32,
        selected_color: Option<[f32; 4]>,
    ) {
        let inner_width = picker_inner_width();
        let bg_width = inner_width + PICKER_PADDING * 2.0;
        let bg_x = tab_x + (tab_width - bg_width) / 2.0;
        let content_x = bg_x + PICKER_PADDING;

        sugarloaf.rounded_rect(
            None, bg_x, ISLAND_HEIGHT, bg_width, PICKER_HEIGHT, [0.15, 0.15, 0.15, 1.0], 0.0, 4.0, 10,
        );
        let swatch_y = ISLAND_HEIGHT + PICKER_PADDING + PICKER_TOP_PADDING;
        draw_swatches(sugarloaf, (content_x, swatch_y), selected_color);
        let input_y = swatch_y + PICKER_SWATCH_SIZE + PICKER_INPUT_MARGIN_TOP;
        draw_rename_input(self, sugarloaf, (content_x, input_y, inner_width));
    }
}
