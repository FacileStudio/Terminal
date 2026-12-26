use super::fixtures::geometry_test_term;
use super::helpers::{make_term, place_req, rgba_graphic};
use crate::ansi::kitty_graphics_protocol::{self, KittyGraphicsState, PlacementRequest};
use crate::crosswords::pos::Column;
use crate::performer::handler::Handler;
use terminal_graphics::{ResizeCommand, ResizeParameter};

#[test]
fn test_cursor_movement_default() {
    let mut term = make_term(80, 24);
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
    assert_eq!(term.grid.cursor.pos.col.0, 4);
}

#[test]
fn test_cursor_movement_no_move() {
    let mut term = make_term(80, 24);
    term.grid.cursor.pos.row.0 = 5;
    term.grid.cursor.pos.col.0 = 10;

    let mut graphic = rgba_graphic(2, 100, 100);
    graphic.resize = Some(ResizeCommand {
        width: ResizeParameter::Auto,
        height: ResizeParameter::Cells(2),
        preserve_aspect_ratio: true,
    });
    term.store_graphic(graphic);
    term.place_graphic(PlacementRequest {
        rows: 2,
        cursor_movement: 1,
        ..place_req(2)
    });
}

#[test]
fn test_protocol_parses_cursor_movement() {
    let mut state = KittyGraphicsState::default();
    let cases: [(&[u8], u8); 3] = [
        (b"a=p,i=1,C=0", 0),
        (b"a=p,i=1,C=1", 1),
        (b"a=p,i=1", 0),
    ];
    for (ctrl, expected) in cases {
        let p = kitty_graphics_protocol::parse(&[b"G", ctrl, b""], &mut state)
            .unwrap()
            .placement_request
            .unwrap();
        assert_eq!(p.cursor_movement, expected);
    }
}

#[test]
fn test_cursor_movement_scrolls_at_screen_bottom() {
    let mut term = geometry_test_term();
    for _ in 0..23 {
        term.index();
    }
    assert_eq!(term.grid.cursor.pos.row.0, 23);

    term.place_graphic(PlacementRequest {
        placement_id: 13,
        cursor_movement: 0,
        ..place_req(1)
    });
    assert_eq!(term.grid.cursor.pos.row.0, 22);
    assert_eq!(term.grid.cursor.pos.col.0, 10);
    assert_eq!(term.history_size(), 5);
}

#[test]
fn test_cursor_movement_clears_pending_wrap() {
    let mut term = geometry_test_term();
    term.grid.cursor.pos.col = Column(79);
    term.grid.cursor.should_wrap = true;

    term.place_graphic(PlacementRequest {
        placement_id: 14,
        cursor_movement: 0,
        ..place_req(1)
    });
    assert!(!term.grid.cursor.should_wrap);
}

#[test]
fn test_subcell_offset_forwarded_and_clamped() {
    let mut term = make_term(80, 24);
    term.store_graphic(rgba_graphic(1, 40, 40));

    term.place_graphic(PlacementRequest {
        placement_id: 7,
        cell_x_offset: 7,
        cell_y_offset: 9,
        ..place_req(1)
    });
    let s1 = term.graphics.kitty_placements.get(&(1, 7)).unwrap();
    assert_eq!((s1.cell_x_offset, s1.cell_y_offset), (7, 9));

    term.place_graphic(PlacementRequest {
        placement_id: 8,
        cell_x_offset: 999,
        cell_y_offset: 999,
        ..place_req(1)
    });
    let s2 = term.graphics.kitty_placements.get(&(1, 8)).unwrap();
    assert_eq!((s2.cell_x_offset, s2.cell_y_offset), (999, 999));
    assert_eq!((s2.columns, s2.rows), (5, 3));
}
