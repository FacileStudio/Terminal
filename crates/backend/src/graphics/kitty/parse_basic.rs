use super::helpers::{make_term, TestHandler};
use crate::ansi::kitty_graphics_protocol::{self, KittyGraphicsState};
use crate::performer::handler::Handler;

const RED_PNG_B64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8/5+hHgAHggJ/PchI7wAAAABJRU5ErkJggg==";

#[test]
fn test_direct_parse_transmit() {
    let mut handler = TestHandler::default();
    let mut state = KittyGraphicsState::default();
    let params = vec![
        b"G".as_ref(),
        b"a=t,f=32,s=1,v=1,i=1".as_ref(),
        b"/wAA/w==".as_ref(),
    ];

    if let Some(resp) = kitty_graphics_protocol::parse(&params, &mut state) {
        if let Some(data) = resp.graphic_data {
            handler.insert_graphic(data, None, Some(0));
        }
    }

    assert_eq!(handler.graphics.len(), 1);
    let g = &handler.graphics[0];
    assert_eq!((g.width, g.height, g.pixels.len(), g.id.get()), (1, 1, 4, 1));
}

#[test]
fn test_parse_png_format() {
    let mut handler = TestHandler::default();
    let mut state = KittyGraphicsState::default();
    let params = vec![
        b"G".as_ref(),
        b"a=t,f=100,i=2".as_ref(),
        RED_PNG_B64.as_bytes(),
    ];

    if let Some(resp) = kitty_graphics_protocol::parse(&params, &mut state) {
        if let Some(data) = resp.graphic_data {
            handler.insert_graphic(data, None, Some(0));
        }
    }

    assert_eq!(handler.graphics.len(), 1);
    let g = &handler.graphics[0];
    assert_eq!((g.width, g.height, g.id.get()), (1, 1, 2));
    assert!(g.pixels.len() >= 4);
}

#[test]
fn test_png_transmit_and_display() {
    let mut term = make_term(80, 24);
    let params = vec![
        b"G".as_ref(),
        b"a=T,f=100,r=1,C=0,i=10".as_ref(),
        RED_PNG_B64.as_bytes(),
    ];
    let mut state = KittyGraphicsState::default();
    let resp = kitty_graphics_protocol::parse(&params, &mut state).unwrap();
    let data = resp.graphic_data.unwrap();
    if let Some(placement) = resp.placement_request {
        term.store_graphic(data);
        term.place_graphic(placement);
    } else {
        term.insert_graphic(data, None, Some(0));
    }
    assert_eq!(term.grid.cursor.pos.row.0, 0);
}

#[test]
fn test_png_format_support() {
    let mut handler = TestHandler::default();
    let mut state = KittyGraphicsState::default();
    let params = vec![
        b"G".as_ref(),
        b"a=t,f=100,i=100".as_ref(),
        RED_PNG_B64.as_bytes(),
    ];

    let resp = kitty_graphics_protocol::parse(&params, &mut state).expect("PNG parsed");
    let data = resp.graphic_data.expect("PNG decoded");
    handler.insert_graphic(data, None, Some(0));
    let g = &handler.graphics[0];
    assert_eq!((g.width, g.height, g.id.get()), (1, 1, 100));
}

#[test]
fn test_placement_request() {
    let mut handler = TestHandler::default();
    let mut state = KittyGraphicsState::default();
    let params = vec![b"G".as_ref(), b"a=p,i=1,x=5,y=10,c=3,r=2".as_ref()];

    if let Some(resp) = kitty_graphics_protocol::parse(&params, &mut state) {
        if let Some(placement) = resp.placement_request {
            handler.place_graphic(placement);
        }
    }

    assert_eq!(handler.placements.len(), 1);
    let p = &handler.placements[0];
    assert_eq!((p.image_id, p.x, p.y, p.columns, p.rows), (1, 5, 10, 3, 2));
}

#[test]
fn test_delete_request() {
    let mut handler = TestHandler::default();
    let mut state = KittyGraphicsState::default();
    let params = vec![b"G".as_ref(), b"a=d,d=a".as_ref()];

    if let Some(resp) = kitty_graphics_protocol::parse(&params, &mut state) {
        if let Some(delete) = resp.delete_request {
            handler.delete_graphics(delete);
        }
    }

    assert_eq!(handler.deletions.len(), 1);
    assert_eq!(handler.deletions[0].action, b'a');
}

#[test]
fn test_query_response() {
    let mut handler = TestHandler::default();
    let mut state = KittyGraphicsState::default();

    let ok_params = vec![
        b"G".as_ref(),
        b"a=q,i=1,f=32,s=1,v=1".as_ref(),
        b"AAAAAA==".as_ref(),
    ];
    if let Some(resp) = kitty_graphics_protocol::parse(&ok_params, &mut state) {
        if let Some(s) = resp.response {
            handler.kitty_graphics_response(s);
        }
    }
    assert_eq!(handler.responses.len(), 1);
    assert!(handler.responses[0].contains("Gi=1;OK"));

    let bad_params = vec![b"G".as_ref(), b"a=q,i=1".as_ref()];
    if let Some(resp) = kitty_graphics_protocol::parse(&bad_params, &mut state) {
        if let Some(s) = resp.response {
            handler.kitty_graphics_response(s);
        }
    }
    assert_eq!(handler.responses.len(), 2);
    assert!(!handler.responses[1].contains(";OK"));
}

#[test]
fn test_chunked_transfer() {
    let mut handler = TestHandler::default();
    let mut state = KittyGraphicsState::default();

    let params1 = vec![
        b"G".as_ref(),
        b"a=t,f=32,s=1,v=1,m=1,i=100".as_ref(),
        b"/wAA".as_ref(),
    ];
    let r1 = kitty_graphics_protocol::parse(&params1, &mut state).unwrap();
    assert!(r1.incomplete);
    assert!(r1.graphic_data.is_none());

    let params2 = vec![
        b"G".as_ref(),
        b"a=t,f=32,s=1,v=1,m=0,i=100".as_ref(),
        b"/w==".as_ref(),
    ];
    if let Some(resp) = kitty_graphics_protocol::parse(&params2, &mut state) {
        if let Some(data) = resp.graphic_data {
            handler.insert_graphic(data, None, Some(0));
        }
    }

    assert_eq!(handler.graphics.len(), 1);
    let g = &handler.graphics[0];
    assert_eq!((g.id.get(), g.width, g.height), (100, 1, 1));
}
