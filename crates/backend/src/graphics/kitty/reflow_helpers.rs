use super::fixtures::store_red_pixel;
use super::helpers::{place_req, TestEventListener};
use crate::ansi::kitty_graphics_protocol::PlacementRequest;
use crate::crosswords::grid::Dimensions;
use crate::crosswords::Crosswords;
use crate::performer::handler::Handler;

#[derive(Debug, Clone, Copy)]
pub(super) struct ReflowDim {
    pub columns: usize,
    pub lines: usize,
}

impl Dimensions for ReflowDim {
    fn columns(&self) -> usize {
        self.columns
    }
    fn screen_lines(&self) -> usize {
        self.lines
    }
    fn total_lines(&self) -> usize {
        self.lines
    }
    fn square_width(&self) -> f32 {
        10.0
    }
    fn square_height(&self) -> f32 {
        20.0
    }
}

pub(super) fn type_text(term: &mut Crosswords<TestEventListener>, text: &str) {
    for c in text.chars() {
        term.input(c);
    }
}

pub(super) fn place_kitty_rows(
    term: &mut Crosswords<TestEventListener>,
    rows: u32,
    cursor_movement: u8,
) -> i64 {
    store_red_pixel(term, 1);
    term.place_graphic(PlacementRequest {
        columns: 1,
        rows,
        cursor_movement,
        ..place_req(1)
    });
    first_kitty_dest_row(term)
}

pub(super) fn first_kitty_dest_row(term: &Crosswords<TestEventListener>) -> i64 {
    term.graphics
        .kitty_placements
        .values()
        .next()
        .expect("placement must exist")
        .dest_row
}
