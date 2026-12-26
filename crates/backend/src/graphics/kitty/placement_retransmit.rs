use super::fixtures::kitty_placement;
use super::helpers::rgba_graphic;
use crate::ansi::graphics::{Graphics, KittyPlacement};
use crate::ansi::kitty_graphics_protocol::{self, KittyGraphicsState};
use terminal_graphics::GraphicId;

#[test]
fn test_retransmit_same_image_id_updates_data() {
    let mut graphics = Graphics::default();
    let mut d1 = rgba_graphic(1, 4, 4);
    d1.pixels = vec![0u8; 64];
    d1.is_opaque = false;
    graphics.store_kitty_image(1, None, d1);
    let t1 = graphics.get_kitty_image(1).unwrap().transmission_time;
    let p1 = graphics.get_kitty_image(1).unwrap().data.pixels[0];

    let mut d2 = rgba_graphic(1, 4, 4);
    d2.pixels = vec![128u8; 64];
    graphics.store_kitty_image(1, None, d2);
    let t2 = graphics.get_kitty_image(1).unwrap().transmission_time;
    let p2 = graphics.get_kitty_image(1).unwrap().data.pixels[0];

    assert!(t2 > t1);
    assert_ne!(p1, p2);
    assert_eq!(p2, 128);
}

#[test]
fn test_image_number_mapping() {
    let mut graphics = Graphics::default();
    graphics.store_kitty_image(42, Some(7), rgba_graphic(42, 2, 2));

    let stored = graphics.get_kitty_image_by_number(7).unwrap();
    assert_eq!(stored.data.id, GraphicId::new(42));
    assert!(graphics.get_kitty_image_by_number(99).is_none());
}

#[test]
fn test_image_number_remapping_on_retransmit() {
    let mut graphics = Graphics::default();
    let mut d1 = rgba_graphic(1, 2, 2);
    d1.pixels = vec![0u8; 16];
    graphics.store_kitty_image(1, Some(100), d1);

    graphics.store_kitty_image(1, Some(100), rgba_graphic(1, 2, 2));
    let stored = graphics.get_kitty_image_by_number(100).unwrap();
    assert_eq!(stored.data.pixels[0], 255);
}

#[test]
fn test_placement_source_rect_tracking() {
    let mut graphics = Graphics::default();
    graphics.kitty_placements.insert(
        (1, 0),
        KittyPlacement {
            source_x: 10,
            source_y: 20,
            source_width: 100,
            source_height: 50,
            columns: 10,
            rows: 5,
            ..kitty_placement(1, 0)
        },
    );
    let s = graphics.kitty_placements.get(&(1, 0)).unwrap();
    assert_eq!((s.source_x, s.source_y, s.source_width, s.source_height), (10, 20, 100, 50));
}

#[test]
fn test_placement_z_ordering_sort() {
    let mut graphics = Graphics::default();
    for (id, z) in [(1, 10), (2, -1), (3, 0)] {
        graphics.kitty_placements.insert(
            (id, 0),
            KittyPlacement {
                z_index: z,
                ..kitty_placement(id, 0)
            },
        );
    }
    let mut sorted: Vec<_> = graphics.kitty_placements.values().collect();
    sorted.sort_by_key(|p| p.z_index);
    let zs: Vec<i32> = sorted.iter().map(|p| p.z_index).collect();
    assert_eq!(zs, vec![-1, 0, 10]);
}

#[test]
fn test_delete_kitty_images_cleans_number_mapping() {
    let mut graphics = Graphics::default();
    graphics.store_kitty_image(1, Some(7), rgba_graphic(1, 2, 2));
    assert!(graphics.get_kitty_image_by_number(7).is_some());

    graphics.delete_kitty_images(|id, _| *id == 1);
    assert!(graphics.get_kitty_image_by_number(7).is_none());
}

#[test]
fn test_both_columns_and_rows_no_aspect_ratio() {
    let mut state = KittyGraphicsState::default();
    let params: Vec<&[u8]> = vec![
        b"G",
        b"a=T,f=32,s=2,v=2,c=80,r=20,i=1",
        b"/////////////////////w==",
    ];
    let resize = kitty_graphics_protocol::parse(&params, &mut state)
        .unwrap()
        .graphic_data
        .unwrap()
        .resize
        .unwrap();
    assert!(!resize.preserve_aspect_ratio);
}

#[test]
fn test_only_columns_or_only_rows_preserves_aspect_ratio() {
    let mut state = KittyGraphicsState::default();
    for ctrl in [
        b"a=T,f=32,s=2,v=2,c=80,i=1".as_ref(),
        b"a=T,f=32,s=2,v=2,r=20,i=1".as_ref(),
    ] {
        let params = vec![b"G".as_ref(), ctrl, b"/////////////////////w==".as_ref()];
        let resize = kitty_graphics_protocol::parse(&params, &mut state)
            .unwrap()
            .graphic_data
            .unwrap()
            .resize
            .unwrap();
        assert!(resize.preserve_aspect_ratio);
    }
}
