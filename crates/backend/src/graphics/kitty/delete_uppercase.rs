use super::fixtures::{delete_req, store_red_pixel};
use super::helpers::{make_term, rgba_graphic};
use crate::ansi::kitty_graphics_protocol::{self, DeleteRequest, KittyGraphicsState};
use crate::performer::handler::Handler;

#[test]
fn test_delete_uppercase_i_actually_frees_image_data() {
    let mut term = make_term(80, 24);
    store_red_pixel(&mut term, 7);
    assert!(term.graphics.get_kitty_image(7).is_some());

    let mut state = KittyGraphicsState::default();
    let params = vec![b"G".as_ref(), b"a=d,d=I,i=7"];
    let delete = kitty_graphics_protocol::parse(&params, &mut state)
        .unwrap()
        .delete_request
        .unwrap();
    assert_eq!(delete.action, b'i');
    assert!(delete.delete_data);

    term.delete_graphics(delete);
    assert!(term.graphics.get_kitty_image(7).is_none());
}

#[test]
fn test_delete_uppercase_a_clears_all_image_data() {
    let mut term = make_term(80, 24);
    for id in 1..=3 {
        store_red_pixel(&mut term, id);
    }
    assert_eq!(term.graphics.kitty_images.len(), 3);

    term.delete_graphics(delete_req(b'a', true));
    assert!(term.graphics.kitty_images.is_empty());
    assert!(term.graphics.kitty_image_numbers.is_empty());
}

#[test]
fn test_delete_lowercase_a_keeps_image_data() {
    let mut term = make_term(80, 24);
    store_red_pixel(&mut term, 1);

    term.delete_graphics(delete_req(b'a', false));
    assert!(term.graphics.get_kitty_image(1).is_some());
}

#[test]
fn test_delete_uppercase_n_frees_image_via_number() {
    let mut term = make_term(80, 24);
    term.graphics
        .store_kitty_image(42, Some(9), rgba_graphic(42, 1, 1));
    assert!(term.graphics.get_kitty_image(42).is_some());
    assert!(term.graphics.get_kitty_image_by_number(9).is_some());

    term.delete_graphics(DeleteRequest {
        image_number: 9,
        ..delete_req(b'n', true)
    });
    assert!(term.graphics.get_kitty_image(42).is_none());
}

#[test]
fn test_delete_uppercase_r_frees_image_range() {
    let mut term = make_term(80, 24);
    for id in [1, 5, 10] {
        store_red_pixel(&mut term, id);
    }
    term.delete_graphics(DeleteRequest {
        x: 1,
        y: 5,
        ..delete_req(b'r', true)
    });
    assert!(term.graphics.get_kitty_image(1).is_none());
    assert!(term.graphics.get_kitty_image(5).is_none());
    assert!(term.graphics.get_kitty_image(10).is_some());
}
