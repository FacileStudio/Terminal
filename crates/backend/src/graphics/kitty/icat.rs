use super::helpers::{make_term, TestEventListener};
use crate::ansi::kitty_graphics_protocol::{self, KittyGraphicsState};
use crate::crosswords::Crosswords;
use crate::performer::handler::Handler;

fn icat_invocation(
    term: &mut Crosswords<TestEventListener>,
    payload: &[u8],
    explicit_id: Option<u32>,
) {
    let control = match explicit_id {
        Some(id) => format!("a=T,f=32,s=1,v=1,i={id}"),
        None => "a=T,f=32,s=1,v=1".to_string(),
    };
    let params = vec![b"G".as_ref(), control.as_bytes(), payload];
    let mut state = std::mem::take(&mut term.graphics.kitty_chunking_state);
    let resp = kitty_graphics_protocol::parse(&params, &mut state);
    term.graphics.kitty_chunking_state = state;
    let resp = resp.expect("transmit+display must produce a response");

    if let Some(graphic_data) = resp.graphic_data {
        if let Some(placement) = resp.placement_request {
            term.kitty_transmit_and_display(graphic_data, placement);
        } else {
            term.insert_graphic(graphic_data, None, Some(0));
        }
    }
}

#[test]
fn test_kitten_icat_two_invocations_without_explicit_id_keep_both_images() {
    let mut term = make_term(80, 24);
    icat_invocation(&mut term, b"/wAA/w==", None);
    icat_invocation(&mut term, b"AP8A/w==", None);
    assert_eq!(term.graphics.kitty_images.len(), 2);
    assert_eq!(term.graphics.kitty_placements.len(), 2);
}

#[test]
fn test_kitten_icat_two_invocations_with_same_explicit_id_each_get_unique_placement() {
    let mut term = make_term(80, 24);
    icat_invocation(&mut term, b"/wAA/w==", Some(1));
    icat_invocation(&mut term, b"/wAA/w==", Some(1));
    assert_eq!(term.graphics.kitty_images.len(), 1);
    assert_eq!(term.graphics.kitty_placements.len(), 2);
}

#[test]
fn test_implicit_image_ids_are_distinct() {
    let mut state = KittyGraphicsState::default();
    let p1 = vec![b"G".as_ref(), b"a=t,f=32,s=1,v=1".as_ref(), b"/wAA/w==".as_ref()];
    let id1 = kitty_graphics_protocol::parse(&p1, &mut state)
        .unwrap()
        .graphic_data
        .unwrap()
        .id
        .get();

    let p2 = vec![b"G".as_ref(), b"a=t,f=32,s=1,v=1".as_ref(), b"AP8A/w==".as_ref()];
    let id2 = kitty_graphics_protocol::parse(&p2, &mut state)
        .unwrap()
        .graphic_data
        .unwrap()
        .id
        .get();

    assert_ne!(id1, id2);
    assert!(id1 > 0 && id2 > 0);
}

#[test]
fn test_implicit_image_id_still_suppresses_response() {
    let mut state = KittyGraphicsState::default();
    let params = vec![b"G".as_ref(), b"a=t,f=32,s=1,v=1".as_ref(), b"/wAA/w==".as_ref()];
    let resp = kitty_graphics_protocol::parse(&params, &mut state).unwrap();
    assert!(resp.response.is_none() || resp.response.as_deref() == Some(""));
}

#[test]
fn test_explicit_image_id_still_responds() {
    let mut state = KittyGraphicsState::default();
    let params = vec![
        b"G".as_ref(),
        b"a=t,f=32,s=1,v=1,i=42".as_ref(),
        b"/wAA/w==".as_ref(),
    ];
    let body = kitty_graphics_protocol::parse(&params, &mut state)
        .unwrap()
        .response
        .unwrap();
    assert!(body.contains("i=42"));
    assert!(body.contains("OK"));
}
