use super::fixtures::{default_viewport, geometry_test_term};
use super::helpers::{place_req, rgba_graphic};
use crate::ansi::graphics::kitty_overlay_geometry;
use crate::ansi::kitty_graphics_protocol::PlacementRequest;
use crate::performer::handler::Handler;

#[test]
fn test_source_crop_keeps_placement_at_cursor() {
    let mut term = geometry_test_term();
    term.place_graphic(PlacementRequest {
        placement_id: 5,
        x: 30,
        y: 40,
        ..place_req(1)
    });

    let s = term.graphics.kitty_placements.get(&(1, 5)).unwrap();
    assert_eq!((s.dest_col, s.dest_row), (0, 0));
    assert_eq!((s.source_x, s.source_y, s.source_width, s.source_height), (30, 40, 0, 0));
    assert_eq!((s.pixel_width, s.pixel_height, s.columns, s.rows), (70, 60, 7, 3));
}

#[test]
fn test_source_crop_clamped_and_degenerate_invisible() {
    let mut term = geometry_test_term();
    let vp = default_viewport(0, 0);

    term.place_graphic(PlacementRequest {
        placement_id: 6,
        x: 90,
        width: 50,
        ..place_req(1)
    });
    let s6 = term.graphics.kitty_placements.get(&(1, 6)).unwrap();
    assert_eq!((s6.source_x, s6.source_width, s6.pixel_width, s6.pixel_height), (90, 50, 10, 100));
    let g6 = kitty_overlay_geometry(s6, 100, 100, &vp).unwrap();
    assert_eq!(g6.width, 10.0);
    assert_eq!(g6.source_rect, [0.9, 0.0, 1.0, 1.0]);

    let cursor_before = term.grid.cursor.pos;
    term.place_graphic(PlacementRequest {
        placement_id: 7,
        y: 100,
        cursor_movement: 0,
        ..place_req(1)
    });
    let s7 = term.graphics.kitty_placements.get(&(1, 7)).unwrap();
    assert_eq!((s7.columns, s7.rows), (0, 0));
    assert!(kitty_overlay_geometry(s7, 100, 100, &vp).is_none());
    assert_eq!(term.grid.cursor.pos, cursor_before);
}

#[test]
fn test_crop_scaled_to_requested_columns() {
    let mut term = geometry_test_term();
    term.place_graphic(PlacementRequest {
        placement_id: 8,
        width: 50,
        height: 25,
        columns: 10,
        ..place_req(1)
    });
    let s = term.graphics.kitty_placements.get(&(1, 8)).unwrap();
    assert_eq!((s.pixel_width, s.pixel_height, s.columns, s.rows), (100, 50, 10, 3));
}

#[test]
fn test_crop_scaled_to_requested_rows_and_both_axes() {
    let mut term = geometry_test_term();
    term.place_graphic(PlacementRequest {
        placement_id: 9,
        width: 50,
        height: 25,
        rows: 2,
        ..place_req(1)
    });
    let s9 = term.graphics.kitty_placements.get(&(1, 9)).unwrap();
    assert_eq!((s9.pixel_width, s9.pixel_height, s9.columns, s9.rows), (80, 40, 8, 2));

    term.place_graphic(PlacementRequest {
        placement_id: 10,
        width: 50,
        height: 25,
        columns: 3,
        rows: 4,
        ..place_req(1)
    });
    let s10 = term.graphics.kitty_placements.get(&(1, 10)).unwrap();
    assert_eq!((s10.pixel_width, s10.pixel_height, s10.columns, s10.rows), (30, 80, 3, 4));
}

#[test]
fn test_retransmit_reclamps_crop_and_updates_footprint() {
    let mut term = geometry_test_term();
    let vp = default_viewport(0, 0);

    term.place_graphic(PlacementRequest {
        placement_id: 11,
        y: 50,
        ..place_req(1)
    });
    let s = term.graphics.kitty_placements.get(&(1, 11)).unwrap();
    assert_eq!(s.rows, 3);
    let g = kitty_overlay_geometry(s, 100, 100, &vp).unwrap();
    assert_eq!((g.height, g.source_rect), (50.0, [0.0, 0.5, 1.0, 1.0]));

    term.graphics.kitty_graphics_dirty = false;
    term.store_graphic(rgba_graphic(1, 100, 60));

    let s = term.graphics.kitty_placements.get(&(1, 11)).unwrap();
    assert_eq!((s.pixel_height, s.rows), (10, 1));
    let g = kitty_overlay_geometry(s, 100, 60, &vp).unwrap();
    assert_eq!(g.height, 10.0);
    assert!((g.source_rect[1] - 50.0 / 60.0).abs() < 1e-6);
    assert_eq!(g.source_rect[3], 1.0);
    assert!(term.graphics.kitty_graphics_dirty);
}

#[test]
fn test_retransmit_can_make_degenerate_placement_visible() {
    let mut term = geometry_test_term();
    term.place_graphic(PlacementRequest {
        placement_id: 12,
        y: 100,
        ..place_req(1)
    });
    assert_eq!(term.graphics.kitty_placements.get(&(1, 12)).unwrap().rows, 0);

    term.store_graphic(rgba_graphic(1, 100, 200));
    let s = term.graphics.kitty_placements.get(&(1, 12)).unwrap();
    assert_eq!((s.pixel_height, s.rows), (100, 5));
}

#[test]
fn test_transmit_and_display_refreshes_sibling_placements() {
    let mut term = geometry_test_term();
    term.place_graphic(PlacementRequest {
        placement_id: 15,
        ..place_req(1)
    });
    assert_eq!(term.graphics.kitty_placements.get(&(1, 15)).unwrap().rows, 5);

    term.kitty_transmit_and_display(
        rgba_graphic(1, 100, 200),
        PlacementRequest {
            placement_id: 16,
            ..place_req(1)
        },
    );
    assert_eq!(term.graphics.kitty_placements.get(&(1, 15)).unwrap().rows, 10);
    assert_eq!(term.graphics.kitty_placements.get(&(1, 16)).unwrap().rows, 10);
}
