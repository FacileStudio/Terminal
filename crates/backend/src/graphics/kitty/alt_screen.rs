use super::fixtures::{atlas_graphic, geometry_test_term, store_red_pixel};
use super::helpers::{make_term, place_req, rgba_graphic};
use crate::ansi::kitty_graphics_protocol::PlacementRequest;
use crate::performer::handler::Handler;

#[test]
fn test_swap_alt_isolates_kitty_images() {
    let mut term = make_term(80, 24);
    store_red_pixel(&mut term, 1);
    store_red_pixel(&mut term, 2);

    term.swap_alt();
    assert!(term.graphics.get_kitty_image(1).is_none());
    assert!(term.graphics.get_kitty_image(2).is_none());

    store_red_pixel(&mut term, 3);
    assert!(term.graphics.get_kitty_image(3).is_some());
    assert!(term.graphics.get_kitty_image(1).is_none());

    term.swap_alt();
    assert!(term.graphics.get_kitty_image(1).is_some());
    assert!(term.graphics.get_kitty_image(2).is_some());
    assert!(term.graphics.get_kitty_image(3).is_none());

    term.swap_alt();
    assert!(term.graphics.get_kitty_image(3).is_some());
}

#[test]
fn test_swap_alt_isolates_placements() {
    let mut term = make_term(80, 24);
    store_red_pixel(&mut term, 1);
    term.place_graphic(PlacementRequest {
        rows: 1,
        ..place_req(1)
    });
    assert!(!term.graphics.kitty_placements.is_empty());

    term.swap_alt();
    assert!(term.graphics.kitty_placements.is_empty());

    term.swap_alt();
    assert!(!term.graphics.kitty_placements.is_empty());
}

#[test]
fn test_swap_alt_isolates_image_numbers() {
    let mut term = make_term(80, 24);
    term.graphics
        .store_kitty_image(1, Some(50), rgba_graphic(1, 1, 1));
    assert!(term.graphics.get_kitty_image_by_number(50).is_some());

    term.swap_alt();
    assert!(term.graphics.get_kitty_image_by_number(50).is_none());

    term.swap_alt();
    assert!(term.graphics.get_kitty_image_by_number(50).is_some());
}

#[test]
fn test_swap_alt_marks_kitty_dirty() {
    let mut term = make_term(80, 24);
    term.graphics.kitty_graphics_dirty = false;
    term.swap_alt();
    assert!(term.graphics.kitty_graphics_dirty);
}

#[test]
fn test_full_reset_clears_both_screens() {
    let mut term = make_term(80, 24);
    store_red_pixel(&mut term, 1);
    term.swap_alt();
    store_red_pixel(&mut term, 2);

    term.reset_state();
    assert!(term.graphics.get_kitty_image(1).is_none());
    assert!(term.graphics.get_kitty_image(2).is_none());
    assert!(term.graphics.kitty_inactive_screen.kitty_images.is_empty());
}

#[test]
fn test_alt_screen_reentry_drops_stale_placements() {
    let mut term = geometry_test_term();
    term.swap_alt();
    term.insert_graphic(atlas_graphic(), None, Some(1));
    assert_eq!(term.graphics.atlas_placements.len(), 1);

    term.swap_alt();
    assert!(term.graphics.atlas_placements.is_empty());

    term.swap_alt();
    assert!(term.graphics.atlas_placements.is_empty());
    assert!(term.graphics.atlas_key_refs.is_empty());
}
