use super::fixtures::{atlas_graphic, default_viewport, geometry_test_term};
use super::helpers::{make_term_cap, place_req, rgba_graphic};
use crate::ansi::graphics::{
    atlas_overlay_geometry, kitty_overlay_geometry, AtlasPlacement, OverlayViewport,
};
use crate::ansi::kitty_graphics_protocol::PlacementRequest;
use crate::crosswords::pos::Column;
use crate::crosswords::CrosswordsSize;
use crate::performer::handler::Handler;

#[test]
fn test_kitty_placement_glued_across_ring_saturation_and_expiry() {
    let mut term = make_term_cap(80, 4, 3);
    term.store_graphic(rgba_graphic(1, 30, 40));
    term.place_graphic(PlacementRequest {
        placement_id: 20,
        ..place_req(1)
    });
    assert_eq!(term.graphics.kitty_placements.get(&(1, 20)).unwrap().dest_row, 0);

    for _ in 0..6 {
        term.index();
    }
    assert_eq!((term.history_size(), term.lines_evicted()), (3, 0));

    term.index();
    assert_eq!(term.lines_evicted(), 1);
    let stored = term.graphics.kitty_placements.get(&(1, 20)).unwrap();
    let vp = OverlayViewport {
        screen_lines: 4,
        ..default_viewport(
            (term.lines_evicted() + term.history_size() as u64) as i64,
            term.history_size() as i64,
        )
    };
    assert_eq!(kitty_overlay_geometry(stored, 30, 40, &vp).unwrap().y, -20.0);

    term.index();
    assert_eq!(term.lines_evicted(), 2);
    assert!(!term.graphics.kitty_placements.contains_key(&(1, 20)));
}

#[test]
fn test_atlas_placement_created_on_insert() {
    let mut term = geometry_test_term();
    term.grid.cursor.pos.col = Column(5);
    term.insert_graphic(atlas_graphic(), None, Some(1));

    assert_eq!(term.graphics.atlas_placements.len(), 1);
    let p = &term.graphics.atlas_placements[0];
    assert_eq!(p.image_key, terminal_graphics::atlas_image_key(1));
    assert_eq!((p.abs_row, p.col, p.columns, p.rows), (0, 5, 3, 2));
    assert_eq!((p.src_x, p.src_y, p.src_width, p.src_height), (0, 0, 30, 40));
    assert_eq!((p.insert_cell_w, p.insert_cell_h), (10, 20));
    assert_eq!(term.graphics.atlas_key_refs.get(&p.image_key), Some(&1));
}

#[test]
fn test_atlas_overlay_geometry_scaling_and_scroll() {
    let placement = AtlasPlacement {
        image_key: 7,
        abs_row: 55,
        col: 4,
        columns: 3,
        rows: 2,
        src_x: 0,
        src_y: 20,
        src_width: 30,
        src_height: 20,
        total_width: 30,
        total_height: 40,
        insert_cell_w: 10,
        insert_cell_h: 20,
    };
    let vp = OverlayViewport {
        cell_width: 12.0,
        cell_height: 24.0,
        origin_x: 100.0,
        origin_y: 50.0,
        ..default_viewport(80, 30)
    };
    let g = atlas_overlay_geometry(&placement, &vp).unwrap();
    assert_eq!((g.x, g.y, g.width, g.height), (148.0, 170.0, 36.0, 24.0));
    assert_eq!(g.source_rect, [0.0, 0.5, 1.0, 1.0]);
    assert!(atlas_overlay_geometry(&placement, &OverlayViewport { display_offset: 0, ..vp }).is_none());
}

#[test]
fn test_atlas_placement_expires_off_the_ring() {
    let mut term = make_term_cap(80, 4, 2);
    term.insert_graphic(atlas_graphic(), None, Some(1));
    assert_eq!(term.graphics.atlas_placements.len(), 1);

    for _ in 0..10 {
        term.index();
    }
    assert!(term.graphics.atlas_placements.is_empty());
    assert!(term.graphics.atlas_key_refs.is_empty());
}

#[test]
fn test_height_grow_keeps_absolute_base_stable() {
    let mut term = make_term_cap(80, 4, 10);
    term.insert_graphic(atlas_graphic(), None, Some(1));
    let anchor = term.graphics.atlas_placements[0].abs_row;

    for _ in 0..5 {
        term.index();
    }
    assert_eq!((term.history_size(), term.lines_evicted()), (2, 0));
    term.resize(CrosswordsSize::new_with_dimensions(80, 6, 800, 120, 10, 20));
    assert_eq!(term.lines_evicted(), 0);
    assert_eq!(term.graphics.atlas_placements[0].abs_row, anchor);
}
