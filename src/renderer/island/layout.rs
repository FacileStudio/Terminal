use std::borrow::Cow;
use terminal_backend::sugarloaf::{Attributes, Sugarloaf};

pub const ISLAND_HEIGHT: f32 = 38.0;
pub(crate) const TITLE_FONT_SIZE: f32 = 12.0;
pub(crate) const TAB_PADDING_X: f32 = 27.0;
pub(crate) const TAB_GAP: f32 = 6.0;
pub(crate) const TAB_INSET_Y: f32 = 7.0;
pub(crate) const TAB_RADIUS: f32 = 6.0;
pub(crate) const TITLE_ELLIPSIS: char = '…';
pub(crate) const BELL_DOT_SIZE: f32 = 6.0;
pub(crate) const BELL_DOT_ORDER: u8 = 1;
pub(crate) const BELL_GAP: f32 = 4.0;
pub(crate) const ISLAND_MARGIN_RIGHT: f32 = 8.0;
pub(crate) const INACTIVE_CUSTOM_MUTE: f32 = 0.55;

#[cfg(target_os = "macos")]
pub(crate) const ISLAND_MARGIN_LEFT_MACOS: f32 = 76.0;

#[derive(Clone, Copy, PartialEq)]
pub struct TabStripLayout {
    pub left_margin: f32,
    pub tab_width: f32,
    pub tabs_width: f32,
}

pub(crate) struct IslandFills {
    pub inactive: [f32; 4],
    pub active: [f32; 4],
    pub outline: Option<[f32; 4]>,
    pub close_hover: [f32; 4],
}

pub(crate) fn fit_title_to_width<'a>(
    sugarloaf: &mut Sugarloaf,
    title: &'a str,
    max_width: f32,
) -> Cow<'a, str> {
    let attrs = Attributes::default();
    fit_title_with_widths(title, max_width, |c| {
        sugarloaf.char_advance(c, attrs, TITLE_FONT_SIZE)
    })
}

pub(crate) fn fit_title_with_widths<'a>(
    title: &'a str,
    max_width: f32,
    mut char_width: impl FnMut(char) -> f32,
) -> Cow<'a, str> {
    let suffix_width = char_width(TITLE_ELLIPSIS);
    let mut accumulated: f32 = 0.0;
    let mut truncate_ix: usize = 0;
    for (ix, c) in title.char_indices() {
        if accumulated + suffix_width <= max_width {
            truncate_ix = ix;
        }
        accumulated += char_width(c);
        if accumulated > max_width {
            let mut out = String::with_capacity(truncate_ix + TITLE_ELLIPSIS.len_utf8());
            out.push_str(&title[..truncate_ix]);
            out.push(TITLE_ELLIPSIS);
            return Cow::Owned(out);
        }
    }
    Cow::Borrowed(title)
}

pub fn tab_strip_layout(
    window_width: f32,
    scale_factor: f32,
    num_tabs: usize,
    max_tab_width: f32,
) -> TabStripLayout {
    #[cfg(target_os = "macos")]
    let left_margin = ISLAND_MARGIN_LEFT_MACOS;
    #[cfg(not(target_os = "macos"))]
    let left_margin = 0.0;

    let available_width = (window_width / scale_factor) - ISLAND_MARGIN_RIGHT - left_margin;
    let tab_width = (available_width / num_tabs.max(1) as f32).clamp(0.0, max_tab_width.max(0.0));
    TabStripLayout {
        left_margin,
        tab_width,
        tabs_width: tab_width * num_tabs as f32,
    }
}

pub(crate) fn island_fills(bg: [f32; 4]) -> IslandFills {
    let luminance = 0.2126 * bg[0] + 0.7152 * bg[1] + 0.0722 * bg[2];
    if luminance > 0.5 {
        IslandFills {
            inactive: [0.0, 0.0, 0.0, 0.05],
            active: [1.0, 1.0, 1.0, 0.92],
            outline: Some([0.0, 0.0, 0.0, 0.14]),
            close_hover: [0.0, 0.0, 0.0, 0.09],
        }
    } else {
        IslandFills {
            inactive: [1.0, 1.0, 1.0, 0.05],
            active: [1.0, 1.0, 1.0, 0.18],
            outline: None,
            close_hover: [1.0, 1.0, 1.0, 0.14],
        }
    }
}

#[inline]
pub(crate) fn over(dst: [f32; 4], src: [f32; 4]) -> [f32; 4] {
    let a = src[3];
    [
        src[0] * a + dst[0] * (1.0 - a),
        src[1] * a + dst[1] * (1.0 - a),
        src[2] * a + dst[2] * (1.0 - a),
        dst[3],
    ]
}

#[inline]
pub(crate) fn island_rect(slot_x: f32, tab_width: f32) -> (f32, f32, f32, f32, f32) {
    let x = slot_x + TAB_GAP / 2.0;
    let w = (tab_width - TAB_GAP).max(0.0);
    let y = TAB_INSET_Y;
    let h = ISLAND_HEIGHT - TAB_INSET_Y * 2.0;
    let radius = TAB_RADIUS.min(w / 2.0).min(h / 2.0);
    (x, y, w, h, radius)
}

#[inline]
pub(crate) fn single_title_budget(window_width: f32, scale_factor: f32, left_margin: f32) -> f32 {
    ((window_width / scale_factor) - left_margin - ISLAND_MARGIN_RIGHT - TAB_PADDING_X * 2.0)
        .max(0.0)
}

#[inline]
pub(crate) fn single_title_x(
    window_width: f32,
    scale_factor: f32,
    text_width: f32,
    left_margin: f32,
) -> f32 {
    (((window_width / scale_factor) - text_width) / 2.0).max(left_margin + TAB_PADDING_X)
}
