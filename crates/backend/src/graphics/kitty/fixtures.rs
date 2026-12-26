use super::helpers::{make_term, rgba_graphic, TestEventListener};
use crate::ansi::graphics::{AtlasPlacement, KittyPlacement, OverlayViewport};
use crate::ansi::kitty_graphics_protocol::DeleteRequest;
use crate::crosswords::Crosswords;
use crate::performer::handler::Handler;
use terminal_graphics::GraphicData;

pub(super) fn kitty_placement(image_id: u32, placement_id: u32) -> KittyPlacement {
    KittyPlacement {
        image_id,
        placement_id,
        source_x: 0,
        source_y: 0,
        source_width: 0,
        source_height: 0,
        dest_col: 0,
        dest_row: 0,
        columns: 5,
        rows: 3,
        requested_columns: 0,
        requested_rows: 0,
        pixel_width: 50,
        pixel_height: 60,
        cell_x_offset: 0,
        cell_y_offset: 0,
        z_index: 0,
        transmit_time: std::time::Instant::now(),
    }
}

pub(super) fn delete_req(action: u8, delete_data: bool) -> DeleteRequest {
    DeleteRequest {
        action,
        image_id: 0,
        image_number: 0,
        placement_id: 0,
        x: 0,
        y: 0,
        z_index: 0,
        delete_data,
    }
}

pub(super) fn atlas_graphic() -> GraphicData {
    rgba_graphic(0, 30, 40)
}

pub(super) fn store_red_pixel(term: &mut Crosswords<TestEventListener>, image_id: u32) {
    let mut graphic = rgba_graphic(image_id as u64, 1, 1);
    graphic.pixels = vec![255, 0, 0, 255];
    term.store_graphic(graphic);
}

pub(super) fn geometry_test_term() -> Crosswords<TestEventListener> {
    let mut term = make_term(80, 24);
    term.store_graphic(rgba_graphic(1, 100, 100));
    term
}

pub(super) fn default_viewport(history_size: i64, display_offset: i64) -> OverlayViewport {
    OverlayViewport {
        cell_width: 10.0,
        cell_height: 20.0,
        origin_x: 0.0,
        origin_y: 0.0,
        history_size,
        display_offset,
        screen_lines: 24,
    }
}

pub(super) fn test_atlas_placement() -> AtlasPlacement {
    AtlasPlacement {
        image_key: 9,
        abs_row: 10,
        col: 2,
        columns: 4,
        rows: 3,
        src_x: 0,
        src_y: 0,
        src_width: 38,
        src_height: 55,
        total_width: 38,
        total_height: 55,
        insert_cell_w: 10,
        insert_cell_h: 20,
    }
}
