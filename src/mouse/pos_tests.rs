use super::*;

fn mk_mouse(x: f64, y: f64) -> Mouse {
    Mouse {
        x,
        y,
        ..Default::default()
    }
}

#[test]
fn pos_calc_basic_no_margin() {
    let cell = (9u32, 18u32);
    let cases = [
        (8.0, Column(0)),
        (8.99, Column(0)),
        (9.0, Column(1)),
        (17.5, Column(1)),
        (18.0, Column(2)),
    ];
    for (x, expected) in cases {
        let pos =
            calculate_mouse_position(&mk_mouse(x, 0.0), 0, (10, 5), (0.0, 0.0), cell);
        assert_eq!(pos.col, expected);
    }
}

#[test]
fn pos_calc_with_prescaled_margin() {
    let cell = (9u32, 18u32);
    let margin_x = 10.0_f32;
    let cases = [
        (5.0, Column(0)),
        (10.0, Column(0)),
        (18.99, Column(0)),
        (19.0, Column(1)),
    ];
    for (x, expected) in cases {
        let pos = calculate_mouse_position(
            &mk_mouse(x, 0.0),
            0,
            (10, 5),
            (margin_x, 0.0),
            cell,
        );
        assert_eq!(pos.col, expected);
    }
}

#[test]
fn pos_calc_no_drift_at_high_column_index() {
    let cell = (16u32, 33u32);
    let pos = calculate_mouse_position(
        &mk_mouse(1608.0, 100.0),
        0,
        (200, 50),
        (0.0, 0.0),
        cell,
    );
    assert_eq!(pos.col, Column(100));

    let pos = calculate_mouse_position(
        &mk_mouse(2400.0, 100.0),
        0,
        (200, 50),
        (0.0, 0.0),
        cell,
    );
    assert_eq!(pos.col, Column(150));
}

#[test]
fn pos_calc_subpixel_precision_preserved() {
    let cell = (16u32, 33u32);
    let pos = calculate_mouse_position(
        &mk_mouse(1599.9, 100.0),
        0,
        (200, 50),
        (0.0, 0.0),
        cell,
    );
    assert_eq!(pos.col, Column(99));

    let pos = calculate_mouse_position(
        &mk_mouse(1600.1, 100.0),
        0,
        (200, 50),
        (0.0, 0.0),
        cell,
    );
    assert_eq!(pos.col, Column(100));
}

#[test]
fn pos_calc_row_with_prescaled_margin() {
    let cell = (16u32, 33u32);
    let pos =
        calculate_mouse_position(&mk_mouse(100.0, 280.0), 0, (96, 27), (0.0, 72.0), cell);
    assert_eq!(pos.row, Line(6));

    let pos =
        calculate_mouse_position(&mk_mouse(100.0, 820.0), 0, (96, 27), (0.0, 72.0), cell);
    assert_eq!(pos.row, Line(22));
}

#[test]
fn pos_calc_display_offset_shifts_row() {
    let cell = (16u32, 33u32);
    let y = 5.0 * 33.0 + 1.0;
    let pos =
        calculate_mouse_position(&mk_mouse(100.0, y), 10, (96, 27), (0.0, 0.0), cell);
    assert_eq!(pos.row, Line(-5));
}
