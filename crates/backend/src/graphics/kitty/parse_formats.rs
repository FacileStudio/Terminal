use super::helpers::rgba_graphic;
use crate::ansi::kitty_graphics_protocol::{self, KittyGraphicsState};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine as _;
use terminal_graphics::{ResizeCommand, ResizeParameter};

#[test]
fn test_response_encoding_with_image_id() {
    let mut state = KittyGraphicsState::default();
    let params: Vec<&[u8]> = vec![b"G", b"a=T,f=32,s=1,v=1,i=4", b"/////w=="];
    let resp = kitty_graphics_protocol::parse(&params, &mut state).unwrap();
    let s = resp.response.unwrap();
    assert!(s.contains("i=4"));
    assert!(s.contains("OK"));
}

#[test]
fn test_response_encoding_with_image_number() {
    let mut state = KittyGraphicsState::default();
    let params: Vec<&[u8]> = vec![b"G", b"a=t,f=32,s=1,v=1,I=4", b"/////w=="];
    let resp = kitty_graphics_protocol::parse(&params, &mut state).unwrap();
    assert!(resp.response.unwrap().contains("I=4"));
}

#[test]
fn test_chunked_quiet_flag_inheritance() {
    let mut state = KittyGraphicsState::default();
    let encoded = B64.encode(vec![0xFFu8; 16]);
    assert_eq!(encoded.len() % 4, 0);
    let (first, second) = encoded.split_at(encoded.len() / 2);

    let p1: Vec<&[u8]> = vec![b"G", b"a=t,f=32,s=2,v=2,i=1,m=1,q=1", first.as_bytes()];
    assert!(kitty_graphics_protocol::parse(&p1, &mut state).unwrap().incomplete);

    let p2: Vec<&[u8]> = vec![b"G", b"m=0,i=1", second.as_bytes()];
    let r2 = kitty_graphics_protocol::parse(&p2, &mut state).unwrap();
    assert!(r2.graphic_data.is_some());
    assert!(r2.response.is_none());
}

#[test]
fn test_aspect_ratio_with_only_columns() {
    let mut data = rgba_graphic(1, 160, 90);
    data.pixels.clear();
    data.resize = Some(ResizeCommand {
        width: ResizeParameter::Cells(10),
        height: ResizeParameter::Auto,
        preserve_aspect_ratio: true,
    });
    let (w, h) = data.compute_display_dimensions(10, 20, 800, 600);
    assert_eq!(w, 100);
    assert!(h > 50 && h < 60);
}

#[test]
fn test_aspect_ratio_with_only_rows() {
    let mut data = rgba_graphic(1, 160, 90);
    data.pixels.clear();
    data.resize = Some(ResizeCommand {
        width: ResizeParameter::Auto,
        height: ResizeParameter::Cells(5),
        preserve_aspect_ratio: true,
    });
    let (w, h) = data.compute_display_dimensions(10, 20, 800, 600);
    assert_eq!(h, 100);
    assert!(w > 170 && w < 185);
}

#[test]
fn test_grayscale_format_conversion() {
    let mut state = KittyGraphicsState::default();
    let params: Vec<&[u8]> = vec![b"G", b"a=t,f=8,s=2,v=1,i=1", b"gP8="];
    let data = kitty_graphics_protocol::parse(&params, &mut state)
        .unwrap()
        .graphic_data
        .unwrap();
    assert_eq!(data.pixels, vec![128, 128, 128, 255, 255, 255, 255, 255]);
}

#[test]
fn test_gray_alpha_format_conversion() {
    let mut state = KittyGraphicsState::default();
    let params: Vec<&[u8]> = vec![b"G", b"a=t,f=16,s=1,v=1,i=1", b"gMg="];
    let data = kitty_graphics_protocol::parse(&params, &mut state)
        .unwrap()
        .graphic_data
        .unwrap();
    assert_eq!(data.pixels, vec![128, 128, 128, 200]);
    assert!(!data.is_opaque);
}

#[test]
fn test_animation_action_surfaces_unsupported_response() {
    let mut state = KittyGraphicsState::default();
    let params = vec![
        b"G".as_ref(),
        b"a=f,i=1,r=2,s=1,v=1,f=32".as_ref(),
        b"AAAA".as_ref(),
    ];
    let body = kitty_graphics_protocol::parse(&params, &mut state)
        .unwrap()
        .response
        .unwrap();
    assert!(body.contains("EINVAL:unsupported action"));
    assert!(body.contains("i=1"));
}
