use super::helpers::TestHandler;
use crate::ansi::kitty_graphics_protocol::{self, KittyGraphicsState};
use crate::performer::handler::Handler;

#[test]
fn test_multiple_graphics_in_sequence() {
    let mut handler = TestHandler::default();
    let mut state = KittyGraphicsState::default();
    let controls: [&[u8]; 3] = [
        b"a=t,f=32,s=1,v=1,i=1",
        b"a=t,f=32,s=1,v=1,i=2",
        b"a=t,f=32,s=1,v=1,i=3",
    ];

    for ctrl in controls {
        let params = vec![b"G".as_ref(), ctrl, b"/wAA/w==".as_ref()];
        if let Some(resp) = kitty_graphics_protocol::parse(&params, &mut state) {
            if let Some(data) = resp.graphic_data {
                handler.insert_graphic(data, None, Some(0));
            }
        }
    }

    let ids: Vec<u64> = handler.graphics.iter().map(|g| g.id.get()).collect();
    assert_eq!(ids, vec![1, 2, 3]);
}

#[test]
fn test_implicit_id_no_response() {
    let mut state = KittyGraphicsState::default();
    let params: Vec<&[u8]> = vec![b"G", b"a=t,f=32,s=1,v=1", b"/w=="];

    if let Some(resp) = kitty_graphics_protocol::parse(&params, &mut state) {
        assert!(resp.response.is_none() || resp.response.as_deref() == Some(""));
    }
}

#[test]
fn test_parse_transmission_with_format_and_dimensions() {
    let mut state = KittyGraphicsState::default();
    let params: Vec<&[u8]> = vec![b"G", b"f=24,s=1,v=1,i=1", b"AAAA"];
    let resp = kitty_graphics_protocol::parse(&params, &mut state).unwrap();
    assert!(resp.graphic_data.is_some());
}

#[test]
fn test_parse_display_command_with_columns_rows() {
    let mut state = KittyGraphicsState::default();
    let params: Vec<&[u8]> = vec![b"G", b"a=p,c=80,r=120,i=31", b""];
    let p = kitty_graphics_protocol::parse(&params, &mut state)
        .unwrap()
        .placement_request
        .unwrap();
    assert_eq!((p.columns, p.rows, p.image_id), (80, 120, 31));
}

#[test]
fn test_parse_delete_command_with_position() {
    let mut state = KittyGraphicsState::default();
    let params: Vec<&[u8]> = vec![b"G", b"a=d,d=p,x=3,y=4", b""];
    let d = kitty_graphics_protocol::parse(&params, &mut state)
        .unwrap()
        .delete_request
        .unwrap();
    assert_eq!((d.action, d.x, d.y), (b'p', 3, 4));
}

#[test]
fn test_parse_ignores_unknown_keys() {
    let mut state = KittyGraphicsState::default();
    let params: Vec<&[u8]> = vec![b"G", b"f=24,s=1,v=1,hello=world,i=1", b"AAAA"];
    assert!(kitty_graphics_protocol::parse(&params, &mut state).is_some());
}

#[test]
fn test_parse_large_negative_z_index() {
    let mut state = KittyGraphicsState::default();
    let params: Vec<&[u8]> = vec![b"G", b"a=p,z=-2000000000,i=1", b""];
    let placement = kitty_graphics_protocol::parse(&params, &mut state)
        .unwrap()
        .placement_request
        .unwrap();
    assert_eq!(placement.z_index, -2000000000);
}

#[test]
fn test_default_format_is_rgba() {
    let mut state = KittyGraphicsState::default();
    let params: Vec<&[u8]> = vec![b"G", b"a=t,s=1,v=1,i=1", b"/////w=="];
    let resp = kitty_graphics_protocol::parse(&params, &mut state).unwrap();
    assert!(resp.graphic_data.is_some());
}
