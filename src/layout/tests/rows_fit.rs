use super::helpers::cell_for;
use crate::layout::dimension::compute;
use terminal_backend::config::layout::Margin;
use terminal_backend::sugarloaf::layout::TextDimensions;

struct RowsFitCase {
    panel_width: f32,
    panel_height: f32,
    sugar_width: f32,
    scale: f32,
    line_height_mod: f32,
    ascent: f32,
    descent: f32,
    leading: f32,
}

fn assert_rows_fit(c: RowsFitCase) {
    let sum = c.ascent + c.descent + c.leading;
    let sh = (sum * c.line_height_mod * c.scale).ceil();
    let dims = TextDimensions { width: c.sugar_width, height: sh, scale: c.scale };
    let (cols, rows) =
        compute(c.panel_width, c.panel_height, cell_for(dims), Margin::all(0.0), c.scale);
    let actual_line_height = (sum * c.scale).ceil() * c.line_height_mod;
    let rendered_height = rows as f32 * actual_line_height;
    assert!(
        rendered_height <= c.panel_height,
        "Rows overflow: {rows} * {actual_line_height:.2} = {rendered_height:.2} > {:.2} (cols={cols})",
        c.panel_height
    );
}

#[test]
fn test_user_cases_and_various_sizes() {
    for (w, h) in [(1834.0, 1436.0), (3766.0, 1996.0), (5104.0, 2736.0)] {
        assert_rows_fit(RowsFitCase {
            panel_width: w, panel_height: h, sugar_width: 16.41, scale: 2.0,
            line_height_mod: 1.0, ascent: 13.0, descent: 3.5, leading: 0.0,
        });
    }
    for height in (500..=3000).step_by(50) {
        for width in [800.0, 1600.0, 2400.0, 3200.0] {
            assert_rows_fit(RowsFitCase {
                panel_width: width, panel_height: height as f32, sugar_width: 16.41, scale: 2.0,
                line_height_mod: 1.0, ascent: 13.0, descent: 3.5, leading: 0.0,
            });
        }
    }
}

#[test]
fn test_rows_fit_with_nonzero_leading() {
    let cases = [(12.0, 3.0, 0.5), (12.0, 3.0, 1.0), (14.0, 4.0, 0.25), (10.0, 3.0, 2.0)];
    for (ascent, descent, leading) in cases {
        for height in (500..=2000).step_by(100) {
            assert_rows_fit(RowsFitCase {
                panel_width: 1600.0, panel_height: height as f32, sugar_width: 16.0, scale: 2.0,
                line_height_mod: 1.0, ascent, descent, leading,
            });
        }
    }
}

#[test]
fn test_rows_fit_with_line_height_modifier() {
    for line_height_mod in [1.1, 1.2, 1.5, 2.0] {
        for height in (500..=2000).step_by(100) {
            assert_rows_fit(RowsFitCase {
                panel_width: 1600.0, panel_height: height as f32, sugar_width: 16.0, scale: 2.0,
                line_height_mod, ascent: 12.0, descent: 3.0, leading: 0.5,
            });
        }
    }
}

#[test]
fn test_rows_fit_scale_1() {
    for height in (300..=1200).step_by(50) {
        assert_rows_fit(RowsFitCase {
            panel_width: 800.0, panel_height: height as f32, sugar_width: 8.0, scale: 1.0,
            line_height_mod: 1.0, ascent: 13.0, descent: 3.5, leading: 0.0,
        });
    }
}

#[test]
fn test_rows_fit_zero_leading() {
    for height in (500..=2000).step_by(100) {
        assert_rows_fit(RowsFitCase {
            panel_width: 1600.0, panel_height: height as f32, sugar_width: 16.0, scale: 2.0,
            line_height_mod: 1.0, ascent: 12.77, descent: 3.50, leading: 0.0,
        });
    }
}

#[test]
fn test_rows_fit_fractional_metrics() {
    for (scale, ascent, descent, leading) in [
        (2.0, 12.3, 3.4, 0.1),
        (2.0, 11.9, 4.6, 0.3),
        (1.5, 12.0, 3.0, 0.5),
    ] {
        assert_rows_fit(RowsFitCase {
            panel_width: 1600.0, panel_height: 1000.0, sugar_width: 16.0, scale,
            line_height_mod: 1.0, ascent, descent, leading,
        });
    }
}
