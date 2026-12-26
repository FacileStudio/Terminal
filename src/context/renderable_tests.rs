use super::renderable_test_helpers::{grid_text, new_term, Frame, COLS, ROWS};
use terminal_backend::ansi::CursorShape;
use terminal_backend::crosswords::pos::{Column, Line, Pos};
use terminal_backend::crosswords::{Crosswords, CrosswordsSize};
use terminal_backend::event::{TerminalDamage, VoidListener, WindowId};
use terminal_backend::performer::handler::Processor;
use terminal_backend::selection::SelectionRange;

#[test]
fn the_frame_after_a_full_one_rebuilds_only_what_changed() {
    let (mut term, mut frame, mut parser) = (new_term(), Frame::new(), Processor::default());
    frame.cursor_shaping_break = false;
    for i in 0..ROWS {
        parser.advance(&mut term, format!("line {i}\r\n").as_bytes());
    }
    frame.consume(&mut term, &mut None);
    assert_eq!(frame.painted, grid_text(&term));
    assert!(frame.content.visible_rows.iter().all(|row| !row.dirty()));

    parser.advance(&mut term, b"\x1b[1;1H");
    assert_eq!(term.peek_damage_event(), Some(TerminalDamage::Partial));
    frame.consume(&mut term, &mut None);
    assert_eq!(frame.copied, 0);
    assert!(frame.rebuilt.is_empty());

    let before = frame.painted.clone();
    parser.advance(&mut term, b"\x1b[3;1Hchanged");
    frame.consume(&mut term, &mut None);
    let repainted: Vec<usize> = (0..ROWS).filter(|&y| frame.painted[y] != before[y]).collect();
    assert_eq!(repainted, vec![2]);
    assert_eq!(frame.painted, grid_text(&term));
}

#[test]
fn a_cursor_move_rebuilds_two_rows_and_copies_none() {
    let (mut term, mut frame, mut parser) = (new_term(), Frame::new(), Processor::default());
    for i in 0..ROWS {
        parser.advance(&mut term, format!("line {i}\r\n").as_bytes());
    }
    parser.advance(&mut term, b"\x1b[4;2H");
    frame.consume(&mut term, &mut None);
    assert_eq!(frame.content.shaped_cursor, Some((3, 1)));

    parser.advance(&mut term, b"\x1b[1;2H");
    frame.consume(&mut term, &mut None);
    assert_eq!((frame.copied, &frame.rebuilt), (0, &vec![0, 3]));

    parser.advance(&mut term, b"\x1b[1;5H");
    frame.consume(&mut term, &mut None);
    assert_eq!((frame.copied, &frame.rebuilt), (0, &vec![0]));
    frame.consume(&mut term, &mut None);
    assert!(frame.rebuilt.is_empty());

    parser.advance(&mut term, b"\x1b[?25l");
    frame.consume(&mut term, &mut None);
    assert_eq!((frame.content.shaped_cursor, &frame.rebuilt), (None, &vec![0]));

    parser.advance(&mut term, b"\x1b[?25h");
    frame.consume(&mut term, &mut None);
    assert_eq!(frame.rebuilt, vec![0]);

    frame.cursor_shaping_break = false;
    frame.consume(&mut term, &mut None);
    assert_eq!(frame.rebuilt, vec![0]);
    parser.advance(&mut term, b"\x1b[4;2H");
    frame.consume(&mut term, &mut None);
    assert!(frame.rebuilt.is_empty());
}

#[test]
fn a_log_line_rebuilds_the_new_row_and_the_row_the_cursor_left() {
    let (mut term, mut frame, mut parser) = (new_term(), Frame::new(), Processor::default());
    for i in 0..ROWS * 2 {
        parser.advance(&mut term, format!("line {i}\r\n").as_bytes());
    }
    frame.consume(&mut term, &mut None);
    for i in 0..20 {
        parser.advance(&mut term, format!("\r\nlog {i}").as_bytes());
        assert!(matches!(term.peek_damage_event(), Some(TerminalDamage::Scroll(_))));
        frame.consume(&mut term, &mut None);
        assert_eq!((frame.copied, &frame.rebuilt), (1, &vec![ROWS - 2, ROWS - 1]));
        assert_eq!(frame.painted, grid_text(&term));
    }
    let sel = |l| SelectionRange::new(Pos::new(Line(l), Column(0)), Pos::new(Line(l), Column(3)), false);
    frame.content.selection_range = Some(sel(-(ROWS as i32) - 5));
    parser.advance(&mut term, b"\r\noff screen");
    frame.consume(&mut term, &mut None);
    assert_eq!((&frame.rebuilt, &frame.painted), (&vec![ROWS - 2, ROWS - 1], &grid_text(&term)));

    frame.content.selection_range = Some(sel(2));
    parser.advance(&mut term, b"\r\nmore");
    frame.consume(&mut term, &mut None);
    assert_eq!((frame.rebuilt.len(), &frame.painted), (ROWS, &grid_text(&term)));
}

#[test]
fn output_under_a_scrolled_viewport_rebuilds_only_what_slides_in() {
    use terminal_backend::crosswords::grid::Scroll;
    let mut term = Crosswords::new(
        CrosswordsSize::new(COLS, ROWS), CursorShape::Block, VoidListener, WindowId::from(0), 0, 30,
    );
    let (mut frame, mut parser) = (Frame::new(), Processor::default());
    for i in 0..ROWS + 5 {
        parser.advance(&mut term, format!("line {i}\r\n").as_bytes());
    }
    term.scroll_display(Scroll::Delta(3));
    frame.consume(&mut term, &mut None);
    assert_eq!(frame.painted, grid_text(&term));

    let mut i = 0;
    while term.history_size() < 30 {
        parser.advance(&mut term, format!("\r\nmore {i}").as_bytes());
        frame.consume(&mut term, &mut None);
        assert_eq!((frame.copied, frame.rebuilt.is_empty()), (0, true));
        assert_eq!(frame.painted, grid_text(&term));
        i += 1;
    }
    assert!(i > 10);
    term.scroll_display(Scroll::Top);
    frame.consume(&mut term, &mut None);
    for i in 0..10 {
        parser.advance(&mut term, format!("\r\nslide {i}").as_bytes());
        frame.consume(&mut term, &mut None);
        assert_eq!((&frame.rebuilt, &frame.painted), (&vec![ROWS - 1], &grid_text(&term)));
    }
}
