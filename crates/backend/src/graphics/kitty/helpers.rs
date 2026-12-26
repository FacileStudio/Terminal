use crate::ansi::kitty_graphics_protocol::{DeleteRequest, PlacementRequest};
use crate::crosswords::Crosswords;
use crate::event::{EventListener, WindowId};
use crate::performer::handler::Handler;
use terminal_graphics::{ColorType, GraphicData, GraphicId};

#[derive(Default)]
pub(super) struct TestHandler {
    pub graphics: Vec<GraphicData>,
    pub placements: Vec<PlacementRequest>,
    pub deletions: Vec<DeleteRequest>,
    pub responses: Vec<String>,
}

impl Handler for TestHandler {
    fn insert_graphic(
        &mut self,
        data: GraphicData,
        _palette: Option<Vec<crate::config::colors::ColorRgb>>,
        _cursor_movement: Option<u8>,
    ) {
        self.graphics.push(data);
    }

    fn place_graphic(&mut self, placement: PlacementRequest) -> bool {
        self.placements.push(placement);
        true
    }

    fn delete_graphics(&mut self, delete: DeleteRequest) {
        self.deletions.push(delete);
    }

    fn kitty_graphics_response(&mut self, response: String) {
        self.responses.push(response);
    }
}

#[derive(Clone)]
pub(super) struct TestEventListener;

impl EventListener for TestEventListener {}

pub(super) fn make_term(cols: usize, lines: usize) -> Crosswords<TestEventListener> {
    make_term_cap(cols, lines, 10_000)
}

pub(super) fn make_term_cap(
    cols: usize,
    lines: usize,
    history: usize,
) -> Crosswords<TestEventListener> {
    let mut term = Crosswords::new(
        crate::crosswords::CrosswordsSize::new(cols, lines),
        crate::ansi::CursorShape::Block,
        TestEventListener,
        WindowId::from(0),
        0,
        history,
    );
    term.graphics.cell_width = 10.0;
    term.graphics.cell_height = 20.0;
    term
}

pub(super) fn rgba_graphic(id: u64, width: usize, height: usize) -> GraphicData {
    GraphicData {
        id: GraphicId::new(id),
        width,
        height,
        color_type: ColorType::Rgba,
        pixels: vec![255u8; width * height * 4],
        is_opaque: true,
        resize: None,
        display_width: None,
        display_height: None,
        transmit_time: std::time::Instant::now(),
    }
}

pub(super) fn place_req(image_id: u32) -> PlacementRequest {
    PlacementRequest {
        image_id,
        placement_id: 0,
        x: 0,
        y: 0,
        width: 0,
        height: 0,
        columns: 0,
        rows: 0,
        z_index: 0,
        virtual_placement: false,
        unicode_placeholder: 0,
        cursor_movement: 1,
        cell_x_offset: 0,
        cell_y_offset: 0,
    }
}
