use super::Renderer;
use crate::crosswords::style::{Style as CellStyle, StyleFlags};
use terminal_backend::config::colors::term::{TermColors, DIM_FACTOR};
use terminal_backend::config::colors::{AnsiColor, ColorArray, ColorRgb, Colors, NamedColor};
use terminal_backend::config::Config;
use terminal_backend::crosswords::square::Square;

fn renderer(draw_bold_text_with_light_colors: bool) -> Renderer {
    Renderer::new(&Config {
        draw_bold_text_with_light_colors,
        ..Config::default()
    })
}

fn style(bg: AnsiColor, flags: StyleFlags) -> CellStyle {
    CellStyle {
        bg,
        flags,
        ..CellStyle::default()
    }
}

#[test]
fn dim_leaves_explicit_backgrounds_alone() {
    let r = renderer(false);
    let colors = TermColors::default();
    let bg = ColorRgb { r: 0x28, g: 0x2c, b: 0x34 };
    let plain = r.compute_bg_color(&style(AnsiColor::Spec(bg), StyleFlags::empty()), &colors);
    let dimmed = r.compute_bg_color(&style(AnsiColor::Spec(bg), StyleFlags::DIM), &colors);
    assert_eq!(plain, bg.to_arr());
    assert_eq!(dimmed, plain);

    for idx in [1u8, 9] {
        let dimmed_idx = r.compute_bg_color(&style(AnsiColor::Indexed(idx), StyleFlags::DIM), &colors);
        assert_eq!(dimmed_idx, r.colors[idx as usize]);
    }
}

#[test]
fn inverse_preserves_dim_and_bold_on_swapped_foreground() {
    let r = renderer(false);
    let colors = TermColors::default();
    let fg = ColorRgb { r: 0xab, g: 0xb2, b: 0xbf };
    let spec = r.compute_bg_color(&style(AnsiColor::Spec(fg), StyleFlags::DIM | StyleFlags::INVERSE), &colors);
    assert_eq!(spec, (fg * DIM_FACTOR).to_arr());

    let indexed = r.compute_bg_color(&style(AnsiColor::Indexed(1), StyleFlags::DIM | StyleFlags::INVERSE), &colors);
    assert_eq!(indexed, r.colors[NamedColor::DimBlack as usize + 1]);

    let named_plain = r.compute_bg_color(&style(AnsiColor::Named(NamedColor::Foreground), StyleFlags::DIM), &colors);
    assert_eq!(named_plain, r.colors[NamedColor::Foreground as usize]);
    let named_inv = r.compute_bg_color(
        &style(AnsiColor::Named(NamedColor::Foreground), StyleFlags::DIM | StyleFlags::INVERSE),
        &colors,
    );
    assert_eq!(named_inv, r.colors[NamedColor::DimForeground as usize]);

    let r_bold = renderer(true);
    assert_eq!(r_bold.compute_bg_color(&style(AnsiColor::Indexed(1), StyleFlags::BOLD), &colors), r_bold.colors[1]);
    assert_eq!(
        r_bold.compute_bg_color(&style(AnsiColor::Indexed(1), StyleFlags::BOLD | StyleFlags::INVERSE), &colors),
        r_bold.colors[9]
    );
}

#[test]
fn cursor_shaping_break_and_grid_cell_bg() {
    assert!(Renderer::new(&Config::default()).cursor_shaping_break);
    let mut config = Config::default();
    config.fonts.cursor_shaping_break = false;
    assert!(!Renderer::new(&config).cursor_shaping_break);

    let r = Renderer::new(&Config::default());
    let colors = TermColors::default();
    let sq = Square::from_char('x');
    let bg = ColorRgb { r: 0x28, g: 0x2c, b: 0x34 };
    let st = CellStyle { bg: AnsiColor::Spec(bg), ..CellStyle::default() };
    assert_eq!(terminal_grid::cell_bg(sq, st, &r, &colors), [0x28, 0x2c, 0x34, 255]);
    assert_eq!(
        terminal_grid::cell_bg(sq, CellStyle { flags: StyleFlags::DIM, ..st }, &r, &colors),
        [0x28, 0x2c, 0x34, 255]
    );
    assert_eq!(
        terminal_grid::cell_bg(sq, CellStyle { flags: StyleFlags::DIM, ..CellStyle::default() }, &r, &colors),
        [0, 0, 0, 0]
    );
}

#[test]
fn cursor_color_respects_vi_mode_and_osc_12() {
    const CURSOR: ColorArray = [1.0, 0.4, 0.0, 1.0];
    const VI_CURSOR: ColorArray = [1.0, 1.0, 0.0, 1.0];
    const OSC_12: ColorArray = [0.0, 0.5, 1.0, 1.0];
    let r = Renderer::new(&Config {
        colors: Colors { cursor: CURSOR, vi_cursor: VI_CURSOR, ..Colors::default() },
        ..Config::default()
    });
    let mut colors = TermColors::default();
    assert_eq!(r.cursor_color(&colors, false), CURSOR);
    assert_eq!(r.cursor_color(&colors, true), VI_CURSOR);

    colors[NamedColor::Cursor as usize] = Some(OSC_12);
    assert_eq!(r.cursor_color(&colors, false), OSC_12);
    assert_eq!(r.cursor_color(&colors, true), VI_CURSOR);
}
