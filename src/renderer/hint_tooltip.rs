use terminal_backend::sugarloaf::text::DrawOpts;
use terminal_backend::sugarloaf::Sugarloaf;

const TOOLTIP_FONT_SIZE: f32 = 12.0;
const TOOLTIP_PADDING_X: f32 = 9.0;
const TOOLTIP_PADDING_Y: f32 = 5.0;
const TOOLTIP_MARGIN: f32 = 6.0;
const TOOLTIP_CORNER_RADIUS: f32 = 5.0;
const TOOLTIP_MAX_WIDTH_RATIO: f32 = 0.6;
const TOOLTIP_BG_COLOR: [f32; 4] = [0.12, 0.12, 0.12, 0.96];
const TOOLTIP_TEXT_COLOR: [u8; 4] = [237, 237, 237, 255];
const TOOLTIP_DEPTH_BG: f32 = 0.1;
const TOOLTIP_ORDER: u8 = 20;

fn elide_tail(text: &str, max_width: f32, mut measure: impl FnMut(&str) -> f32) -> String {
    if measure(text) <= max_width {
        return text.to_string();
    }

    let chars: Vec<char> = text.chars().collect();
    let ellipsis = |n: usize| chars[..n].iter().collect::<String>() + "\u{2026}";
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if measure(&ellipsis(mid)) <= max_width {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    ellipsis(lo)
}

pub(crate) fn draw_hint_tooltip(
    sugarloaf: &mut Sugarloaf,
    text: &str,
    window_size: (f32, f32),
    scale_factor: f32,
) {
    let logical_width = window_size.0 / scale_factor;
    let logical_height = window_size.1 / scale_factor;
    let opts = DrawOpts {
        font_size: TOOLTIP_FONT_SIZE,
        color: TOOLTIP_TEXT_COLOR,
        ..DrawOpts::default()
    };
    let max_text_width =
        (logical_width * TOOLTIP_MAX_WIDTH_RATIO - TOOLTIP_PADDING_X * 2.0).max(0.0);

    let ui = sugarloaf.text_mut();
    let label = elide_tail(text, max_text_width, |s| ui.measure(s, &opts));
    let width = ui.measure(&label, &opts) + TOOLTIP_PADDING_X * 2.0;
    let height = TOOLTIP_FONT_SIZE + TOOLTIP_PADDING_Y * 2.0;
    let y = (logical_height - height - TOOLTIP_MARGIN).max(0.0);

    sugarloaf.rounded_rect(
        None,
        TOOLTIP_MARGIN,
        y,
        width,
        height,
        TOOLTIP_BG_COLOR,
        TOOLTIP_DEPTH_BG,
        TOOLTIP_CORNER_RADIUS,
        TOOLTIP_ORDER,
    );
    sugarloaf
        .text_mut()
        .draw(TOOLTIP_MARGIN + TOOLTIP_PADDING_X, y + TOOLTIP_PADDING_Y, &label, &opts);
}

#[cfg(test)]
mod tests {
    use super::elide_tail;

    fn measure(s: &str) -> f32 {
        s.chars().count() as f32 * 10.0
    }

    #[test]
    fn text_that_fits_is_returned_untouched() {
        assert_eq!(
            elide_tail("https://example.com", 1000.0, measure),
            "https://example.com",
        );
    }

    #[test]
    fn long_text_keeps_head_and_fits_budget() {
        let out = elide_tail("https://example.com/a/very/long/path", 100.0, measure);
        assert_eq!(out, "https://e\u{2026}");
        assert!(measure(&out) <= 100.0);
    }

    #[test]
    fn truncation_takes_longest_fitting_prefix() {
        let text = "https://example.com/path";
        for budget in 1..40usize {
            let out = elide_tail(text, budget as f32 * 10.0, measure);
            assert_eq!(out.chars().count(), budget.min(text.chars().count()));
        }
    }

    #[test]
    fn zero_budget_and_multibyte_boundaries() {
        assert_eq!(elide_tail("abc", 0.0, measure), "\u{2026}");
        assert_eq!(elide_tail("héllo wörld", 40.0, measure), "hél\u{2026}");
    }
}
