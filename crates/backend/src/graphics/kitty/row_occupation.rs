use super::helpers::{make_term, place_req, rgba_graphic};
use crate::ansi::kitty_graphics_protocol::PlacementRequest;
use crate::performer::handler::Handler;
use terminal_graphics::{ResizeCommand, ResizeParameter};

#[test]
fn test_image_row_occupation_exact_fit() {
    let mut term = make_term(80, 24);
    assert_eq!(term.grid.cursor.pos.row.0, 0);

    let mut graphic = rgba_graphic(1, 100, 100);
    graphic.resize = Some(ResizeCommand {
        width: ResizeParameter::Auto,
        height: ResizeParameter::Cells(2),
        preserve_aspect_ratio: true,
    });
    term.store_graphic(graphic);
    term.place_graphic(PlacementRequest {
        rows: 2,
        cursor_movement: 0,
        ..place_req(1)
    });
    assert_eq!(term.grid.cursor.pos.row.0, 1);
}

#[test]
fn test_subcell_offset_extends_row_occupation() {
    let mut term = make_term(80, 24);
    term.store_graphic(rgba_graphic(1, 40, 40));

    term.place_graphic(PlacementRequest {
        placement_id: 7,
        cursor_movement: 0,
        cell_y_offset: 15,
        ..place_req(1)
    });
    let stored = term.graphics.kitty_placements.get(&(1, 7)).unwrap();
    assert_eq!((stored.rows, stored.columns), (3, 4));
    assert_eq!(term.grid.cursor.pos.row.0, 2);
}

#[test]
fn test_image_row_occupation_single_row() {
    let mut term = make_term(80, 24);
    let mut graphic = rgba_graphic(2, 50, 20);
    graphic.resize = Some(ResizeCommand {
        width: ResizeParameter::Auto,
        height: ResizeParameter::Cells(1),
        preserve_aspect_ratio: true,
    });
    term.store_graphic(graphic);
    term.place_graphic(PlacementRequest {
        rows: 1,
        cursor_movement: 0,
        ..place_req(2)
    });
    assert_eq!(term.grid.cursor.pos.row.0, 0);
}

#[test]
fn test_image_row_occupation_three_rows() {
    let mut term = make_term(80, 24);
    let mut graphic = rgba_graphic(3, 100, 150);
    graphic.resize = Some(ResizeCommand {
        width: ResizeParameter::Auto,
        height: ResizeParameter::Cells(3),
        preserve_aspect_ratio: true,
    });
    term.store_graphic(graphic);
    term.place_graphic(PlacementRequest {
        rows: 3,
        cursor_movement: 0,
        ..place_req(3)
    });
    assert_eq!(term.grid.cursor.pos.row.0, 2);
}

#[test]
fn test_image_row_occupation_from_middle() {
    let mut term = make_term(80, 24);
    term.grid.cursor.pos.row.0 = 5;

    let mut graphic = rgba_graphic(4, 100, 100);
    graphic.resize = Some(ResizeCommand {
        width: ResizeParameter::Auto,
        height: ResizeParameter::Cells(2),
        preserve_aspect_ratio: true,
    });
    term.store_graphic(graphic);
    term.place_graphic(PlacementRequest {
        rows: 2,
        cursor_movement: 0,
        ..place_req(4)
    });
    assert_eq!(term.grid.cursor.pos.row.0, 6);
}
