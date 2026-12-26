use super::fixtures::{atlas_graphic, delete_req, geometry_test_term, kitty_placement};
use super::helpers::{make_term, place_req, rgba_graphic};
use crate::ansi::graphics::{AtlasPlacement, Graphics, KittyPlacement};
use crate::ansi::kitty_graphics_protocol::PlacementRequest;
use crate::crosswords::pos::{Column, Line, Pos};
use crate::performer::handler::Handler;

#[test]
fn test_delete_all() {
    let mut term = make_term(80, 24);
    term.delete_graphics(delete_req(b'a', false));
}

#[test]
fn test_store_graphic() {
    let mut term = make_term(80, 24);
    term.store_graphic(rgba_graphic(100, 1, 1));
    let stored = term.graphics.get_kitty_image(100).unwrap();
    assert_eq!(stored.data.width, 1);
}

#[test]
fn test_place_nonexistent_graphic() {
    let mut term = make_term(80, 24);
    term.place_graphic(PlacementRequest {
        x: 5,
        y: 3,
        columns: 2,
        rows: 2,
        cursor_movement: 0,
        ..place_req(999)
    });
}

#[test]
fn test_recount_releases_key_exactly_once() {
    let mut graphics = Graphics::default();
    let key = terminal_graphics::atlas_image_key(99);
    graphics.atlas_placements.push(AtlasPlacement {
        image_key: key,
        abs_row: 0,
        col: 0,
        columns: 2,
        rows: 1,
        src_x: 0,
        src_y: 0,
        src_width: 20,
        src_height: 20,
        total_width: 20,
        total_height: 20,
        insert_cell_w: 10,
        insert_cell_h: 20,
    });
    graphics.recount_atlas_keys();
    assert!(graphics.texture_operations.lock().is_empty());

    let p = graphics.atlas_placements.pop().unwrap();
    p.subtract_rect(0, 1, 1, 2, &mut graphics.atlas_placements).unwrap();
    graphics.recount_atlas_keys();
    assert!(graphics.texture_operations.lock().is_empty());

    graphics.atlas_placements.clear();
    graphics.recount_atlas_keys();
    assert_eq!(graphics.texture_operations.lock().as_slice(), &[key]);
    graphics.recount_atlas_keys();
    assert_eq!(graphics.texture_operations.lock().len(), 1);
}

#[test]
fn test_collect_active_ids_from_placements() {
    let mut term = geometry_test_term();
    assert!(term.graphics.collect_active_graphic_ids().is_empty());

    term.insert_graphic(atlas_graphic(), None, Some(1));
    assert!(term.graphics.collect_active_graphic_ids().contains(&1));

    term.grid.cursor.pos = Pos::new(Line(0), Column(0));
    term.insert_graphic(atlas_graphic(), None, Some(1));
    let active = term.graphics.collect_active_graphic_ids();
    assert!(!active.contains(&1));
    assert!(active.contains(&2));
}

#[test]
fn test_store_kitty_image_increments_generation() {
    let mut graphics = Graphics::default();
    graphics.store_kitty_image(1, None, rgba_graphic(1, 4, 4));
    let time1 = graphics.get_kitty_image(1).unwrap().transmission_time;

    std::thread::sleep(std::time::Duration::from_millis(1));

    graphics.store_kitty_image(1, None, rgba_graphic(1, 4, 4));
    let time2 = graphics.get_kitty_image(1).unwrap().transmission_time;
    assert!(time2 > time1);
}

#[test]
fn test_kitty_placement_insert_and_delete() {
    let mut graphics = Graphics::default();
    graphics.kitty_placements.insert(
        (1, 0),
        KittyPlacement {
            columns: 10,
            rows: 5,
            pixel_width: 100,
            pixel_height: 50,
            ..kitty_placement(1, 0)
        },
    );
    assert_eq!(graphics.kitty_placements.len(), 1);
    graphics.kitty_placements.retain(|k, _| k.0 != 1);
    assert_eq!(graphics.kitty_placements.len(), 0);
}

#[test]
fn test_kitty_placement_delete_by_z_index() {
    let mut graphics = Graphics::default();
    for (id, z) in [(1, 0), (2, -1), (3, 0)] {
        graphics.kitty_placements.insert(
            (id, 0),
            KittyPlacement {
                z_index: z,
                ..kitty_placement(id, 0)
            },
        );
    }
    assert_eq!(graphics.kitty_placements.len(), 3);
    graphics.kitty_placements.retain(|_, p| p.z_index != 0);
    assert_eq!(graphics.kitty_placements.len(), 1);
    assert!(graphics.kitty_placements.contains_key(&(2, 0)));
}
