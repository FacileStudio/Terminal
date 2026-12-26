use super::fixtures::kitty_placement;
use super::helpers::rgba_graphic;
use crate::ansi::graphics::{Graphics, KittyPlacement};

#[test]
fn test_delete_by_column() {
    let mut graphics = Graphics::default();
    graphics.kitty_placements.insert((1, 0), kitty_placement(1, 0));
    graphics.kitty_placements.insert(
        (2, 0),
        KittyPlacement {
            dest_col: 10,
            ..kitty_placement(2, 0)
        },
    );
    graphics.kitty_placements.insert(
        (3, 0),
        KittyPlacement {
            dest_col: 3,
            dest_row: 5,
            columns: 2,
            rows: 1,
            ..kitty_placement(3, 0)
        },
    );

    let col = 3usize;
    graphics
        .kitty_placements
        .retain(|_, p| !(p.dest_col <= col && col < p.dest_col + p.columns as usize));
    assert_eq!(graphics.kitty_placements.len(), 1);
    assert!(graphics.kitty_placements.contains_key(&(2, 0)));
}

#[test]
fn test_delete_by_row() {
    let mut graphics = Graphics::default();
    graphics.kitty_placements.insert((1, 0), kitty_placement(1, 0));
    graphics.kitty_placements.insert(
        (2, 0),
        KittyPlacement {
            dest_row: 10,
            rows: 2,
            ..kitty_placement(2, 0)
        },
    );

    let abs_row = 1i64;
    graphics
        .kitty_placements
        .retain(|_, p| !(p.dest_row <= abs_row && abs_row < p.dest_row + p.rows as i64));
    assert_eq!(graphics.kitty_placements.len(), 1);
    assert!(graphics.kitty_placements.contains_key(&(2, 0)));
}

#[test]
fn test_delete_by_column_1x1() {
    let mut graphics = Graphics::default();
    for (id, col) in [(1, 0), (2, 1), (3, 2)] {
        graphics.kitty_placements.insert(
            (id, 0),
            KittyPlacement {
                dest_col: col,
                columns: 1,
                rows: 1,
                ..kitty_placement(id, 0)
            },
        );
    }

    let col = 1usize;
    graphics
        .kitty_placements
        .retain(|_, p| !(p.dest_col <= col && col < p.dest_col + p.columns as usize));
    assert_eq!(graphics.kitty_placements.len(), 2);
    assert!(graphics.kitty_placements.contains_key(&(1, 0)));
    assert!(!graphics.kitty_placements.contains_key(&(2, 0)));
    assert!(graphics.kitty_placements.contains_key(&(3, 0)));
}

#[test]
fn test_delete_by_row_1x1() {
    let mut graphics = Graphics::default();
    for (id, row) in [(1, 0), (2, 1), (3, 2)] {
        graphics.kitty_placements.insert(
            (id, 0),
            KittyPlacement {
                dest_row: row,
                columns: 1,
                rows: 1,
                ..kitty_placement(id, 0)
            },
        );
    }

    let abs_row = 1i64;
    graphics
        .kitty_placements
        .retain(|_, p| !(p.dest_row <= abs_row && abs_row < p.dest_row + p.rows as i64));
    assert_eq!(graphics.kitty_placements.len(), 2);
    assert!(graphics.kitty_placements.contains_key(&(1, 0)));
    assert!(!graphics.kitty_placements.contains_key(&(2, 0)));
    assert!(graphics.kitty_placements.contains_key(&(3, 0)));
}

#[test]
fn test_delete_by_image_number() {
    let mut graphics = Graphics::default();
    graphics.store_kitty_image(42, Some(7), rgba_graphic(42, 2, 2));
    graphics.kitty_placements.insert((42, 0), kitty_placement(42, 0));

    assert!(graphics.get_kitty_image_by_number(7).is_some());
    if let Some(&image_id) = graphics.kitty_image_numbers.get(&7) {
        graphics.kitty_placements.retain(|k, _| k.0 != image_id);
    }
    assert!(graphics.kitty_placements.is_empty());
    assert!(graphics.get_kitty_image(42).is_some());
}

#[test]
fn test_delete_at_cell_with_z_filter() {
    let mut graphics = Graphics::default();
    graphics.kitty_placements.insert((1, 0), kitty_placement(1, 0));
    graphics.kitty_placements.insert(
        (2, 0),
        KittyPlacement {
            z_index: -1,
            ..kitty_placement(2, 0)
        },
    );

    let (col, abs_row, z) = (2usize, 1i64, 0i32);
    graphics.kitty_placements.retain(|_, p| {
        !(p.z_index == z
            && p.dest_col <= col
            && col < p.dest_col + p.columns as usize
            && p.dest_row <= abs_row
            && abs_row < p.dest_row + p.rows as i64)
    });
    assert_eq!(graphics.kitty_placements.len(), 1);
    assert!(graphics.kitty_placements.contains_key(&(2, 0)));
}

#[test]
fn test_delete_by_image_range() {
    let mut graphics = Graphics::default();
    graphics.kitty_placements.insert((1, 0), kitty_placement(1, 0));
    graphics.kitty_placements.insert((5, 0), kitty_placement(5, 0));
    graphics.kitty_placements.insert((10, 0), kitty_placement(10, 0));

    graphics.kitty_placements.retain(|k, _| k.0 < 1 || k.0 > 5);
    assert_eq!(graphics.kitty_placements.len(), 1);
    assert!(graphics.kitty_placements.contains_key(&(10, 0)));
}
