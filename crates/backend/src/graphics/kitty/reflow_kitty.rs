use super::helpers::make_term;
use super::reflow_helpers::{first_kitty_dest_row, place_kitty_rows, type_text, ReflowDim};
use crate::performer::handler::Handler;

const ICAT_CMD: &str = "$ kitten icat /path/to/image.png";

#[test]
fn test_resize_widen_unwraps_command_image_follows() {
    let mut term = make_term(20, 10);
    type_text(&mut term, ICAT_CMD);
    term.index();
    term.carriage_return();

    let cursor_before = term.grid.cursor.pos.row.0;
    let initial = place_kitty_rows(&mut term, 1, 1);
    assert_eq!(initial, term.history_size() as i64 + cursor_before as i64);

    term.resize(ReflowDim {
        columns: 50,
        lines: 10,
    });
    assert_eq!(first_kitty_dest_row(&term), initial - 1);
}

#[test]
fn test_resize_narrow_wraps_command_image_follows() {
    let mut term = make_term(50, 10);
    type_text(&mut term, ICAT_CMD);
    term.index();
    term.carriage_return();

    let cursor_before = term.grid.cursor.pos.row.0;
    let initial = place_kitty_rows(&mut term, 1, 1);
    assert_eq!(initial, term.history_size() as i64 + cursor_before as i64);

    term.resize(ReflowDim {
        columns: 20,
        lines: 10,
    });
    assert_eq!(first_kitty_dest_row(&term), initial + 1);
}

#[test]
fn test_debug_widen_visible_layout() {
    let mut term = make_term(20, 24);
    for _ in 0..18 {
        term.index();
    }
    term.carriage_return();
    type_text(&mut term, ICAT_CMD);
    term.index();
    term.carriage_return();
    place_kitty_rows(&mut term, 1, 0);
    term.index();
    term.carriage_return();
    type_text(&mut term, "$ ");

    term.resize(ReflowDim {
        columns: 50,
        lines: 24,
    });
}

#[test]
fn test_debug_narrow_visible_layout() {
    let mut term = make_term(50, 24);
    for _ in 0..20 {
        term.index();
    }
    term.carriage_return();
    type_text(&mut term, ICAT_CMD);
    term.index();
    term.carriage_return();
    place_kitty_rows(&mut term, 1, 0);
    term.index();
    term.carriage_return();
    type_text(&mut term, "$ ");

    term.resize(ReflowDim {
        columns: 20,
        lines: 24,
    });
}

#[test]
fn test_resize_narrow_combined_col_and_row_change() {
    let mut term = make_term(50, 24);
    for _ in 0..10 {
        term.index();
    }
    term.carriage_return();
    type_text(&mut term, ICAT_CMD);
    term.index();
    term.carriage_return();
    let _initial = place_kitty_rows(&mut term, 1, 0);
    term.index();
    term.carriage_return();
    type_text(&mut term, "$ ");

    term.resize(ReflowDim {
        columns: 20,
        lines: 20,
    });
    let _final_row = first_kitty_dest_row(&term);
}

#[test]
fn test_resize_narrow_with_multi_row_image() {
    let mut term = make_term(50, 24);
    for _ in 0..10 {
        term.index();
    }
    term.carriage_return();
    type_text(&mut term, ICAT_CMD);
    term.index();
    term.carriage_return();

    let placement_row = term.grid.cursor.pos.row.0;
    let initial = place_kitty_rows(&mut term, 8, 0);
    assert!(term.grid.cursor.pos.row.0 > placement_row);

    term.index();
    term.carriage_return();
    type_text(&mut term, "$ ");

    term.resize(ReflowDim {
        columns: 20,
        lines: 24,
    });
    assert_eq!(first_kitty_dest_row(&term) - initial, 1);
}

#[test]
fn test_resize_narrow_with_cursor_at_bottom_of_screen() {
    let mut term = make_term(50, 24);
    for _ in 0..20 {
        term.index();
    }
    term.carriage_return();
    type_text(&mut term, ICAT_CMD);
    term.index();
    term.carriage_return();

    let initial = place_kitty_rows(&mut term, 1, 0);
    term.index();
    term.carriage_return();
    type_text(&mut term, "$ ");

    term.resize(ReflowDim {
        columns: 20,
        lines: 24,
    });
    assert_eq!(first_kitty_dest_row(&term) - initial, 1);
}
