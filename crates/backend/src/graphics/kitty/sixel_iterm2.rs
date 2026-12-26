use super::fixtures::{atlas_graphic, geometry_test_term};
use crate::ansi::iterm2_image_protocol::{self, CURSOR_DO_NOT_MOVE, CURSOR_RIGHT_OF_IMAGE};
use crate::ansi::mode::PrivateMode;
use crate::crosswords::pos::Column;
use crate::performer::handler::Handler;
use terminal_graphics::{atlas_image_key, kitty_image_key};

const ITERM2_PNG_B64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGP4z8DwHwAFAAH/iZk9HQAAAABJRU5ErkJggg==";

#[test]
fn test_image_key_namespaces_are_disjoint() {
    assert_eq!(kitty_image_key(u32::MAX), u32::MAX as u64);
    assert_eq!(kitty_image_key(0x8000_0001), 0x8000_0001);
    assert!(atlas_image_key(0) > u32::MAX as u64);
    assert_eq!(atlas_image_key(7), (1u64 << 32) + 7);
}

#[test]
fn test_sixel_cursor_lands_on_last_row_start_column() {
    let mut term = geometry_test_term();
    term.grid.cursor.pos.col = Column(5);
    term.insert_graphic(atlas_graphic(), None, None);

    assert_eq!(term.grid.cursor.pos.row.0, 1);
    assert_eq!(term.grid.cursor.pos.col.0, 5);
    assert!(!term.grid.cursor.should_wrap);
}

#[test]
fn test_sixel_mode_8452_cursor_right_of_image() {
    let mut term = geometry_test_term();
    term.set_private_mode(PrivateMode::Unknown(8452));
    term.grid.cursor.pos.col = Column(5);
    term.insert_graphic(atlas_graphic(), None, None);

    assert_eq!(term.grid.cursor.pos.row.0, 1);
    assert_eq!(term.grid.cursor.pos.col.0, 8);
}

#[test]
fn test_sixel_display_mode_leaves_cursor_untouched() {
    let mut term = geometry_test_term();
    term.set_private_mode(PrivateMode::Unknown(80));
    term.grid.cursor.pos.col = Column(5);
    term.insert_graphic(atlas_graphic(), None, None);

    assert_eq!(term.grid.cursor.pos.row.0, 0);
    assert_eq!(term.grid.cursor.pos.col.0, 5);
}

#[test]
fn test_iterm2_cursor_right_of_image_and_do_not_move() {
    let mut term = geometry_test_term();
    term.grid.cursor.pos.col = Column(2);
    term.insert_graphic(atlas_graphic(), None, Some(CURSOR_RIGHT_OF_IMAGE));
    assert_eq!((term.grid.cursor.pos.row.0, term.grid.cursor.pos.col.0), (1, 5));

    let mut term = geometry_test_term();
    term.grid.cursor.pos.col = Column(2);
    term.insert_graphic(atlas_graphic(), None, Some(CURSOR_DO_NOT_MOVE));
    assert_eq!((term.grid.cursor.pos.row.0, term.grid.cursor.pos.col.0), (0, 2));
}

#[test]
fn test_iterm2_parse_cursor_movement_params() {
    let default_params = format!("File=inline=1:{ITERM2_PNG_B64}");
    let p1: Vec<&[u8]> = vec![b"1337", default_params.as_bytes()];
    assert_eq!(iterm2_image_protocol::parse(&p1).unwrap().1, CURSOR_RIGHT_OF_IMAGE);

    let no_move = format!("doNotMoveCursor=1:{ITERM2_PNG_B64}");
    let p2: Vec<&[u8]> = vec![b"1337", b"File=inline=1", no_move.as_bytes()];
    assert_eq!(iterm2_image_protocol::parse(&p2).unwrap().1, CURSOR_DO_NOT_MOVE);
}
