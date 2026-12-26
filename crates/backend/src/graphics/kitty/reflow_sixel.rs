use super::fixtures::atlas_graphic;
use super::helpers::make_term;
use super::reflow_helpers::{first_kitty_dest_row, place_kitty_rows, type_text, ReflowDim};
use crate::performer::handler::Handler;

const SIXEL_CMD: &str = "$ convert image.png sixel:- 1234";

#[test]
fn test_resize_narrow_with_prompt_after_image() {
    let mut term = make_term(50, 10);
    type_text(&mut term, "$ kitten icat /path/to/image.png");
    term.index();
    term.carriage_return();

    let placement_row = term.grid.cursor.pos.row.0;
    let initial = place_kitty_rows(&mut term, 1, 0);
    term.index();
    term.carriage_return();
    type_text(&mut term, "$ ");
    assert!(term.grid.cursor.pos.row.0 > placement_row);

    term.resize(ReflowDim {
        columns: 20,
        lines: 10,
    });
    assert_eq!(first_kitty_dest_row(&term) - initial, 1);
}

#[test]
fn test_resize_widen_unwraps_sixel_follows() {
    let mut term = make_term(20, 10);
    type_text(&mut term, SIXEL_CMD);
    term.index();
    term.carriage_return();

    term.insert_graphic(atlas_graphic(), None, None);
    let initial = term.graphics.atlas_placements[0].abs_row;
    term.graphics.kitty_graphics_dirty = false;

    term.resize(ReflowDim {
        columns: 50,
        lines: 10,
    });
    assert_eq!(term.graphics.atlas_placements[0].abs_row, initial - 1);
    assert!(term.graphics.kitty_graphics_dirty);
}

#[test]
fn test_resize_narrow_wraps_sixel_follows() {
    let mut term = make_term(50, 10);
    type_text(&mut term, SIXEL_CMD);
    term.index();
    term.carriage_return();

    term.insert_graphic(atlas_graphic(), None, None);
    let initial = term.graphics.atlas_placements[0].abs_row;
    term.graphics.kitty_graphics_dirty = false;

    term.resize(ReflowDim {
        columns: 20,
        lines: 10,
    });
    assert_eq!(term.graphics.atlas_placements[0].abs_row, initial + 1);
    assert!(term.graphics.kitty_graphics_dirty);
}

#[test]
fn test_resize_widen_sixel_above_wrap_change_stays_put() {
    let mut term = make_term(20, 10);
    type_text(&mut term, "img");
    term.index();
    term.carriage_return();
    term.insert_graphic(atlas_graphic(), None, None);
    term.index();
    term.carriage_return();
    type_text(&mut term, SIXEL_CMD);
    term.index();
    term.carriage_return();

    let initial = term.graphics.atlas_placements[0].abs_row;
    let cursor_before = term.grid.cursor.pos.row.0;

    term.resize(ReflowDim {
        columns: 50,
        lines: 10,
    });
    assert_eq!(term.grid.cursor.pos.row.0, cursor_before - 1);
    assert_eq!(term.graphics.atlas_placements[0].abs_row, initial);
}

#[test]
fn test_resize_widen_kitty_above_wrap_change_stays_put() {
    let mut term = make_term(20, 10);
    type_text(&mut term, "img");
    term.index();
    term.carriage_return();
    let initial = place_kitty_rows(&mut term, 1, 1);
    term.index();
    term.carriage_return();
    type_text(&mut term, SIXEL_CMD);
    term.index();
    term.carriage_return();

    term.resize(ReflowDim {
        columns: 50,
        lines: 10,
    });
    assert_eq!(first_kitty_dest_row(&term), initial);
}
