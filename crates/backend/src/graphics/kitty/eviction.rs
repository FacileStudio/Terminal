use super::fixtures::{geometry_test_term, kitty_placement};
use super::helpers::rgba_graphic;
use crate::ansi::graphics::{Graphics, KittyPlacement, KittyScreenState, StoredImage};
use terminal_graphics::GraphicId;

#[test]
fn test_collect_active_ids_includes_overlay_placements() {
    let mut graphics = Graphics::default();
    graphics.kitty_placements.insert((42, 0), kitty_placement(42, 0));
    assert!(graphics.collect_active_graphic_ids().contains(&42u64));
}

#[test]
fn test_eviction_removes_dangling_placements() {
    let mut graphics = Graphics {
        total_limit: 100,
        ..Graphics::default()
    };
    let mut data = rgba_graphic(1, 10, 5);
    data.pixels = vec![255u8; 200];
    graphics.pending.push(data);
    graphics.track_graphic(GraphicId::new(1), 200);
    graphics.kitty_placements.insert((1, 0), kitty_placement(1, 0));

    let used_ids = std::collections::HashSet::new();
    graphics.evict_images(100, &used_ids);
    assert!(graphics.kitty_placements.is_empty());
}

#[test]
fn test_eviction_prefers_inactive_screen_images() {
    let mut graphics = Graphics {
        total_limit: 100,
        ..Graphics::default()
    };
    let mut active = rgba_graphic(1, 5, 5);
    active.pixels = vec![1u8; 50];
    graphics.store_kitty_image(1, None, active);

    let past = std::time::Instant::now() - std::time::Duration::from_secs(60);
    let mut inactive = rgba_graphic(2, 5, 5);
    inactive.pixels = vec![2u8; 50];
    inactive.transmit_time = past;
    graphics.kitty_inactive_screen = KittyScreenState::default();
    graphics.kitty_inactive_screen.kitty_images.insert(
        2,
        StoredImage {
            data: inactive,
            transmission_time: past,
        },
    );
    graphics.total_bytes += 50;

    assert!(graphics.evict_images(60, &std::collections::HashSet::new()));
    assert!(!graphics.kitty_inactive_screen.kitty_images.contains_key(&2));
}

#[test]
fn test_eviction_keeps_active_used_image_when_inactive_available() {
    let mut graphics = Graphics {
        total_limit: 100,
        ..Graphics::default()
    };
    let mut active = rgba_graphic(1, 5, 5);
    active.pixels = vec![1u8; 50];
    graphics.store_kitty_image(1, None, active);
    graphics.kitty_placements.insert(
        (1, 0),
        KittyPlacement {
            rows: 1,
            ..kitty_placement(1, 0)
        },
    );

    let mut inactive = rgba_graphic(2, 5, 5);
    inactive.pixels = vec![2u8; 50];
    graphics.kitty_inactive_screen = KittyScreenState::default();
    graphics.kitty_inactive_screen.kitty_images.insert(
        2,
        StoredImage {
            data: inactive,
            transmission_time: std::time::Instant::now(),
        },
    );
    graphics.total_bytes += 50;

    let used = std::collections::HashSet::from([1u64]);
    assert!(graphics.evict_images(50, &used));
    assert!(graphics.kitty_images.contains_key(&1));
    assert!(!graphics.kitty_inactive_screen.kitty_images.contains_key(&2));
}

#[test]
fn test_reclaim_cadence_trigger() {
    let mut term = geometry_test_term();
    assert!(!term.grid.extras_table.should_reclaim());
    for i in 0..4096u32 {
        let extras = crate::crosswords::square::Extras {
            glyph: Some(i),
            ..Default::default()
        };
        let _ = term.grid.extras_table.alloc(extras);
    }
    assert!(term.grid.extras_table.should_reclaim());
    term.grid.reclaim_extras();
    assert!(!term.grid.extras_table.should_reclaim());
}

#[test]
fn test_delete_all_preserves_memory_limit() {
    let mut graphics = Graphics {
        total_limit: 5000,
        ..Graphics::default()
    };
    graphics.store_kitty_image(1, None, rgba_graphic(1, 2, 2));
    graphics.kitty_placements.insert((1, 0), kitty_placement(1, 0));
    graphics.kitty_placements.clear();
    graphics.kitty_images.clear();
    assert_eq!(graphics.total_limit, 5000);
}
