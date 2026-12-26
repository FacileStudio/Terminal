use super::draw::{
    close_button_center_x, CLOSE_HIT_HALF_WIDTH, CLOSE_HOVER_HALF, CLOSE_MARGIN_RIGHT,
    CLOSE_MIN_ISLAND_WIDTH,
};
use super::layout::{
    fit_title_with_widths, island_fills, island_rect, over, single_title_budget,
    single_title_x, tab_strip_layout, TabStripLayout, ISLAND_HEIGHT, ISLAND_MARGIN_RIGHT,
    TAB_GAP, TAB_INSET_Y, TAB_PADDING_X, TAB_RADIUS,
};
use super::Island;
use std::borrow::Cow;

#[test]
fn geometry_invariants_and_initialization() {
    const {
        assert!(TAB_INSET_Y * 2.0 < ISLAND_HEIGHT);
        assert!(CLOSE_MARGIN_RIGHT + CLOSE_HIT_HALF_WIDTH < CLOSE_MIN_ISLAND_WIDTH);
        assert!(CLOSE_HOVER_HALF * 2.0 <= ISLAND_HEIGHT - TAB_INSET_Y * 2.0);
    }
    let inactive = [0.5, 0.5, 0.5, 1.0];
    let active = [0.9, 0.9, 0.9, 1.0];
    let island = Island::new(inactive, active, true, 240.0);
    assert_eq!(island.inactive_text_color, inactive);
    assert_eq!(island.active_text_color, active);
    assert!(island.hide_if_single);
}

#[test]
fn single_title_centering_and_budget() {
    assert_eq!(single_title_x(1600.0, 2.0, 100.0, 0.0), 350.0);
    assert_eq!(single_title_x(800.0, 1.0, 100.0, 0.0), 350.0);
    assert_eq!(
        single_title_x(1600.0, 2.0, 900.0, 76.0),
        76.0 + TAB_PADDING_X
    );

    assert_eq!(
        single_title_budget(1600.0, 2.0, 0.0),
        800.0 - ISLAND_MARGIN_RIGHT - TAB_PADDING_X * 2.0
    );
    assert_eq!(
        single_title_budget(1600.0, 2.0, 76.0),
        800.0 - 76.0 - ISLAND_MARGIN_RIGHT - TAB_PADDING_X * 2.0
    );
    assert_eq!(single_title_budget(100.0, 2.0, 76.0), 0.0);

    let slot = tab_strip_layout(1600.0, 2.0, 1, 240.0).tab_width;
    assert!(
        single_title_budget(1600.0, 2.0, 0.0) > (slot - TAB_PADDING_X * 2.0).max(0.0)
    );
}

#[test]
fn island_rect_fills_and_over() {
    let (x, y, w, h, r) = island_rect(100.0, 180.0);
    assert_eq!(
        (x, y, w, h, r),
        (
            100.0 + TAB_GAP / 2.0,
            TAB_INSET_Y,
            180.0 - TAB_GAP,
            ISLAND_HEIGHT - TAB_INSET_Y * 2.0,
            TAB_RADIUS
        )
    );
    let (_, _, w, h, r) = island_rect(0.0, 4.0);
    assert_eq!((w, r), (0.0, 0.0));
    assert!(r <= h / 2.0);

    let dark = island_fills([0.06, 0.05, 0.06, 1.0]);
    let light = island_fills([0.98, 0.98, 0.97, 1.0]);
    assert_eq!((dark.inactive[0], light.inactive[0]), (1.0, 0.0));
    assert!(dark.active[3] >= dark.inactive[3] + 0.1);
    assert!(light.active[0] == 1.0 && light.active[3] >= 0.8);
    assert!(light.outline.is_some() && dark.outline.is_none());

    let dst = [0.2, 0.4, 0.6, 1.0];
    let out = over(dst, [1.0, 1.0, 1.0, 0.25]);
    assert!(
        (out[0] - 0.4).abs() < 1e-6
            && (out[1] - 0.55).abs() < 1e-6
            && (out[2] - 0.7).abs() < 1e-6
    );
    assert_eq!(over(dst, [0.9, 0.1, 0.3, 0.0]), dst);
    assert_eq!(over(dst, [0.9, 0.1, 0.3, 1.0]), [0.9, 0.1, 0.3, 1.0]);
}

#[test]
fn title_truncation_handles_fit_overflow_wide_and_utf8() {
    let unit = |_: char| 1.0;
    let fit = fit_title_with_widths("ok", 10.0, unit);
    assert!(matches!(fit, Cow::Borrowed("ok")));
    assert_eq!(fit_title_with_widths("abcd", 4.0, unit), "abcd");
    assert_eq!(fit_title_with_widths("", 10.0, unit), "");
    assert_eq!(fit_title_with_widths("abc", 0.0, unit), "…");
    assert_eq!(fit_title_with_widths("abc", 0.5, unit), "…");
    assert_eq!(fit_title_with_widths("hello world", 5.0, unit), "hell…");

    let widths = |c: char| if c == 'W' { 2.0 } else { 1.0 };
    assert_eq!(fit_title_with_widths("WxWxW", 4.0, widths), "Wx…");
    let wide = |_: char| 2.0;
    assert_eq!(fit_title_with_widths("🎟🎟🎟", 4.0, wide), "🎟…");
}

#[test]
fn tab_strip_layout_widths() {
    let layout = tab_strip_layout(1000.0, 2.0, 4, 240.0);
    #[cfg(target_os = "macos")]
    assert_eq!(layout.tab_width, (500.0 - 8.0 - 76.0) / 4.0);
    #[cfg(not(target_os = "macos"))]
    assert_eq!(layout.tab_width, 123.0);
    assert!(tab_strip_layout(1000.0, 2.0, 0, 240.0)
        .tab_width
        .is_finite());

    let capped = tab_strip_layout(3000.0, 2.0, 2, 240.0);
    assert_eq!((capped.tab_width, capped.tabs_width), (240.0, 480.0));
    let narrow_win = tab_strip_layout(10.0, 2.0, 4, 240.0);
    assert_eq!((narrow_win.tab_width, narrow_win.tabs_width), (0.0, 0.0));
}

#[test]
fn close_button_geometry_bounds() {
    let strip = TabStripLayout {
        left_margin: 0.0,
        tab_width: 180.0,
        tabs_width: 360.0,
    };
    let cx1 = close_button_center_x(&strip, 1).unwrap();
    assert_eq!(
        cx1,
        180.0 + TAB_GAP / 2.0 + (180.0 - TAB_GAP) - CLOSE_MARGIN_RIGHT
    );
    assert!(cx1 + CLOSE_HIT_HALF_WIDTH <= 360.0 - TAB_GAP / 2.0);
    let cx0 = close_button_center_x(&strip, 0).unwrap();
    assert!(cx0 - CLOSE_HIT_HALF_WIDTH >= strip.tab_width - TAB_PADDING_X);
    let tight = TabStripLayout {
        left_margin: 0.0,
        tab_width: 60.0,
        tabs_width: 600.0,
    };
    assert_eq!(close_button_center_x(&tight, 3), None);
}
