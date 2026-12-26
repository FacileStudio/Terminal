use super::fixtures::{default_viewport, kitty_placement};
use crate::ansi::graphics::{kitty_overlay_geometry, KittyPlacement, OverlayViewport};
use crate::ansi::kitty_virtual::{compute_run_geometry, PlaceholderRun};

#[test]
fn test_overlay_geometry_scroll_and_pixel_position() {
    let placement = KittyPlacement {
        source_x: 50,
        source_y: 25,
        source_width: 100,
        source_height: 50,
        dest_col: 4,
        dest_row: 55,
        columns: 2,
        rows: 3,
        pixel_width: 25,
        pixel_height: 45,
        cell_x_offset: 3,
        cell_y_offset: 7,
        ..kitty_placement(1, 1)
    };
    let vp = OverlayViewport {
        origin_x: 100.0,
        origin_y: 50.0,
        ..default_viewport(80, 30)
    };
    let g = kitty_overlay_geometry(&placement, 200, 100, &vp).unwrap();
    assert_eq!((g.x, g.y, g.width, g.height), (143.0, 157.0, 100.0, 50.0));
    assert_eq!(g.source_rect, [0.25, 0.25, 0.75, 0.75]);

    let live = OverlayViewport { display_offset: 0, ..vp };
    assert!(kitty_overlay_geometry(&placement, 200, 100, &live).is_none());
    let below = KittyPlacement { dest_row: 104, ..placement };
    assert!(kitty_overlay_geometry(&below, 200, 100, &live).is_none());
}

#[test]
fn test_overlay_geometry_partial_visibility_and_full_source() {
    let placement = KittyPlacement {
        dest_row: 48,
        columns: 2,
        rows: 3,
        pixel_width: 20,
        pixel_height: 60,
        ..kitty_placement(1, 1)
    };
    let vp = default_viewport(50, 0);
    let g = kitty_overlay_geometry(&placement, 20, 60, &vp).unwrap();
    assert_eq!(g.y, -40.0);
    assert_eq!(g.source_rect, [0.0, 0.0, 1.0, 1.0]);
}

#[test]
fn test_rescale_keeps_native_size_and_tracks_cell_span() {
    let mut native = KittyPlacement {
        source_width: 25,
        source_height: 45,
        columns: 3,
        rows: 3,
        pixel_width: 25,
        pixel_height: 45,
        ..kitty_placement(1, 1)
    };
    native.rescale(25, 45, 12, 24);
    assert_eq!((native.pixel_width, native.pixel_height, native.columns, native.rows), (25, 45, 3, 2));

    let mut cell_sized = KittyPlacement {
        requested_columns: 4,
        requested_rows: 2,
        columns: 4,
        rows: 2,
        pixel_width: 40,
        pixel_height: 40,
        ..native
    };
    cell_sized.rescale(25, 45, 12, 24);
    assert_eq!((cell_sized.pixel_width, cell_sized.pixel_height, cell_sized.columns, cell_sized.rows), (48, 48, 4, 2));
}

#[test]
fn test_overlay_geometry_clamps_raw_offsets() {
    let placement = KittyPlacement {
        dest_col: 2,
        columns: 1,
        rows: 1,
        pixel_width: 8,
        pixel_height: 8,
        cell_x_offset: 999,
        cell_y_offset: 999,
        ..kitty_placement(1, 1)
    };
    let vp = default_viewport(0, 0);
    let g = kitty_overlay_geometry(&placement, 8, 8, &vp).unwrap();
    assert_eq!((g.x, g.y), (29.0, 19.0));
}

#[test]
fn test_virtual_run_geometry_honors_source_crop() {
    let run = PlaceholderRun {
        image_id: 1,
        placement_id: 1,
        row: 0,
        col: 0,
        width: 5,
    };
    let g = compute_run_geometry(&run, 5, 5, 100, 50, (50, 0, 50, 50), 10.0, 10.0, 0.0, 0.0, 0, 0)
        .unwrap();
    assert_eq!((g.width, g.height), (50.0, 10.0));
    assert_eq!(g.source_rect, [0.5, 0.0, 1.0, 0.2]);

    assert!(compute_run_geometry(&run, 5, 5, 100, 50, (0, 0, 0, 0), 10.0, 10.0, 0.0, 0.0, 0, 0).is_none());

    let second = PlaceholderRun { row: 1, ..run };
    let g2 = compute_run_geometry(&second, 5, 5, 100, 50, (0, 0, 0, 0), 10.0, 10.0, 0.0, 0.0, 1, 0)
        .unwrap();
    assert_eq!((g2.source_rect[0], g2.source_rect[1]), (0.0, 0.0));
}
