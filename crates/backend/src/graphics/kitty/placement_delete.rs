use super::fixtures::kitty_placement;
use super::helpers::rgba_graphic;
use crate::ansi::graphics::{Graphics, KittyPlacement};

#[test]
fn test_placement_id_zero_creates_multiple() {
    let mut graphics = Graphics::default();
    graphics.kitty_placements.insert((1, 0), kitty_placement(1, 0));
    graphics.kitty_placements.insert(
        (1, 1),
        KittyPlacement {
            dest_col: 5,
            ..kitty_placement(1, 1)
        },
    );
    assert_eq!(graphics.kitty_placements.len(), 2);
}

#[test]
fn test_delete_all_placements_preserves_images() {
    let mut graphics = Graphics::default();
    graphics.store_kitty_image(1, None, rgba_graphic(1, 4, 4));
    graphics.kitty_placements.insert((1, 0), kitty_placement(1, 0));
    graphics.kitty_placements.insert((1, 1), kitty_placement(1, 1));

    graphics.kitty_placements.clear();
    assert!(graphics.kitty_placements.is_empty());
    assert!(graphics.get_kitty_image(1).is_some());
}

#[test]
fn test_delete_all_placements_and_images() {
    let mut graphics = Graphics::default();
    graphics.store_kitty_image(1, None, rgba_graphic(1, 4, 4));
    graphics.kitty_placements.insert((1, 0), kitty_placement(1, 0));

    graphics.kitty_placements.clear();
    graphics.kitty_images.clear();
    graphics.kitty_image_numbers.clear();
    assert!(graphics.kitty_placements.is_empty());
    assert!(graphics.get_kitty_image(1).is_none());
}

#[test]
fn test_delete_by_specific_placement_id() {
    let mut graphics = Graphics::default();
    graphics.kitty_placements.insert((1, 0), kitty_placement(1, 0));
    graphics.kitty_placements.insert((1, 1), kitty_placement(1, 1));
    graphics.kitty_placements.insert((2, 0), kitty_placement(2, 0));

    graphics.kitty_placements.remove(&(1, 1));
    assert_eq!(graphics.kitty_placements.len(), 2);
    assert!(graphics.kitty_placements.contains_key(&(1, 0)));
    assert!(!graphics.kitty_placements.contains_key(&(1, 1)));
    assert!(graphics.kitty_placements.contains_key(&(2, 0)));
}

#[test]
fn test_delete_by_image_id_removes_all_placements_for_image() {
    let mut graphics = Graphics::default();
    graphics.kitty_placements.insert((1, 0), kitty_placement(1, 0));
    graphics.kitty_placements.insert((1, 1), kitty_placement(1, 1));
    graphics.kitty_placements.insert((2, 0), kitty_placement(2, 0));

    graphics.kitty_placements.retain(|k, _| k.0 != 1);
    assert_eq!(graphics.kitty_placements.len(), 1);
    assert!(graphics.kitty_placements.contains_key(&(2, 0)));
}

#[test]
fn test_delete_intersecting_cursor() {
    let mut graphics = Graphics::default();
    graphics.kitty_placements.insert((1, 0), kitty_placement(1, 0));
    graphics.kitty_placements.insert(
        (2, 0),
        KittyPlacement {
            dest_col: 10,
            dest_row: 10,
            ..kitty_placement(2, 0)
        },
    );

    let (cursor_col, cursor_abs_row) = (2usize, 1i64);
    graphics.kitty_placements.retain(|_, p| {
        !(p.dest_col <= cursor_col
            && cursor_col < p.dest_col + p.columns as usize
            && p.dest_row <= cursor_abs_row
            && cursor_abs_row < p.dest_row + p.rows as i64)
    });
    assert_eq!(graphics.kitty_placements.len(), 1);
    assert!(graphics.kitty_placements.contains_key(&(2, 0)));
}

#[test]
fn test_delete_intersecting_cursor_hits_multiple() {
    let mut graphics = Graphics::default();
    graphics.kitty_placements.insert(
        (1, 0),
        KittyPlacement {
            columns: 10,
            rows: 10,
            ..kitty_placement(1, 0)
        },
    );
    graphics.kitty_placements.insert(
        (2, 0),
        KittyPlacement {
            columns: 5,
            rows: 5,
            z_index: 1,
            ..kitty_placement(2, 0)
        },
    );

    let (cursor_col, cursor_abs_row) = (2usize, 2i64);
    graphics.kitty_placements.retain(|_, p| {
        !(p.dest_col <= cursor_col
            && cursor_col < p.dest_col + p.columns as usize
            && p.dest_row <= cursor_abs_row
            && cursor_abs_row < p.dest_row + p.rows as i64)
    });
    assert!(graphics.kitty_placements.is_empty());
}

#[test]
fn test_delete_range_multiple_variants() {
    let mut graphics = Graphics::default();
    for id in 1..=3u32 {
        graphics.kitty_placements.insert(
            (id, 0),
            KittyPlacement {
                dest_row: id as i64,
                ..kitty_placement(id, 0)
            },
        );
    }

    graphics.kitty_placements.retain(|k, _| k.0 < 1 || k.0 > 2);
    assert_eq!(graphics.kitty_placements.len(), 1);
    assert!(graphics.kitty_placements.contains_key(&(3, 0)));

    graphics.kitty_placements.retain(|k, _| k.0 != 3);
    assert!(graphics.kitty_placements.is_empty());
}
