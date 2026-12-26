use super::fixtures::{
    atlas_graphic, default_viewport, geometry_test_term, test_atlas_placement,
};
use super::helpers::place_req;
use crate::ansi::graphics::{clip_overlay_to_rect, kitty_overlay_geometry};
use crate::ansi::kitty_graphics_protocol::PlacementRequest;
use crate::crosswords::pos::{Column, Line, Pos};
use crate::crosswords::CrosswordsSize;
use crate::performer::handler::Handler;
use terminal_graphics::GraphicOverlay;

#[test]
fn test_subtract_rect_center_hole_yields_four_slices() {
    let p = test_atlas_placement();
    let mut out = Vec::new();
    assert!(p.subtract_rect(11, 12, 4, 5, &mut out).is_some());
    assert_eq!(out.len(), 4);

    assert_eq!((out[0].abs_row, out[0].rows, out[0].col, out[0].columns), (10, 1, 2, 4));
    assert_eq!((out[0].src_y, out[0].src_height), (0, 20));
    assert_eq!((out[1].abs_row, out[1].rows, out[1].src_y, out[1].src_height), (12, 1, 40, 15));
    assert_eq!((out[2].abs_row, out[2].col, out[2].columns), (11, 2, 2));
    assert_eq!((out[2].src_x, out[2].src_width, out[2].src_y, out[2].src_height), (0, 20, 20, 20));
    assert_eq!((out[3].abs_row, out[3].col, out[3].columns, out[3].src_x, out[3].src_width), (11, 5, 1, 30, 8));
}

#[test]
fn test_subtract_rect_miss_and_full_cover() {
    let p = test_atlas_placement();
    let mut out = Vec::new();
    assert!(p.subtract_rect(0, 5, 0, 100, &mut out).is_none());
    assert!(out.is_empty());
    assert!(p.subtract_rect(10, 13, 2, 6, &mut out).is_some());
    assert!(out.is_empty());
}

#[test]
fn test_text_over_image_clips_exactly_that_cell() {
    let mut term = geometry_test_term();
    term.insert_graphic(atlas_graphic(), None, Some(1));
    term.grid.cursor.pos = Pos::new(Line(1), Column(1));
    term.write_at_cursor('x');

    let placements = &term.graphics.atlas_placements;
    assert!(placements.len() >= 2);
    let covers = |row: i64, col: usize| {
        placements.iter().any(|p| {
            row >= p.abs_row
                && row < p.abs_row + p.rows as i64
                && col >= p.col
                && col < p.col + p.columns
        })
    };
    assert!(!covers(1, 1));
    assert!(covers(0, 0) && covers(0, 2) && covers(1, 0) && covers(1, 2));
    assert_eq!(term.graphics.atlas_key_refs.values().sum::<u32>() as usize, placements.len());
}

#[test]
fn test_region_scroll_shifts_and_clips_atlas_placements() {
    let mut term = geometry_test_term();
    term.set_scrolling_region(3, Some(10));
    term.grid.cursor.pos = Pos::new(Line(4), Column(0));
    term.insert_graphic(atlas_graphic(), None, Some(1));
    assert_eq!(term.graphics.atlas_placements[0].abs_row, 4);

    term.scroll_up_relative(Line(2), 2);
    let after = &term.graphics.atlas_placements[0];
    assert_eq!((after.abs_row, after.rows), (2, 2));

    term.scroll_up_relative(Line(2), 1);
    let after = &term.graphics.atlas_placements[0];
    assert_eq!((after.abs_row, after.rows, after.src_y), (2, 1, 20));
}

fn overlay_rect(x: f32, y: f32, width: f32, height: f32) -> GraphicOverlay {
    GraphicOverlay {
        image_id: 1,
        x,
        y,
        width,
        height,
        z_index: -1,
        source_rect: [0.0, 0.0, 1.0, 1.0],
    }
}

#[test]
fn test_overlay_clips_to_panel_rect() {
    let mut overlay = overlay_rect(100.0, 50.0, 600.0, 200.0);
    assert!(clip_overlay_to_rect(&mut overlay, 100.0, 50.0, 400.0, 450.0));
    assert_eq!((overlay.x, overlay.width, overlay.height), (100.0, 300.0, 200.0));
    assert_eq!(overlay.source_rect, [0.0, 0.0, 0.5, 1.0]);

    let mut outside = overlay_rect(500.0, 0.0, 100.0, 100.0);
    assert!(!clip_overlay_to_rect(&mut outside, 0.0, 0.0, 400.0, 400.0));

    let mut scrolled = GraphicOverlay {
        source_rect: [0.25, 0.5, 0.75, 1.0],
        ..overlay_rect(0.0, -50.0, 100.0, 100.0)
    };
    assert!(clip_overlay_to_rect(&mut scrolled, 0.0, 0.0, 400.0, 400.0));
    assert_eq!((scrolled.y, scrolled.height), (0.0, 50.0));
    assert_eq!(scrolled.source_rect, [0.25, 0.75, 0.75, 1.0]);
}

#[test]
fn test_narrowing_terminal_keeps_image_span_and_clips_at_edge() {
    let mut term = geometry_test_term();
    term.place_graphic(PlacementRequest {
        placement_id: 30,
        columns: 50,
        rows: 2,
        ..place_req(1)
    });
    assert_eq!(term.graphics.kitty_placements.get(&(1, 30)).unwrap().pixel_width, 500);

    term.resize(CrosswordsSize::new_with_dimensions(40, 24, 400, 480, 10, 20));
    let stored = term.graphics.kitty_placements.get(&(1, 30)).unwrap();
    assert_eq!((stored.columns, stored.pixel_width), (50, 500));

    let vp = default_viewport((term.lines_evicted() + term.history_size() as u64) as i64, 0);
    let g = kitty_overlay_geometry(stored, 100, 100, &vp).unwrap();
    let mut overlay = GraphicOverlay {
        z_index: 0,
        source_rect: g.source_rect,
        ..overlay_rect(g.x, g.y, g.width, g.height)
    };
    assert!(clip_overlay_to_rect(&mut overlay, 0.0, 0.0, 400.0, 480.0));
    assert_eq!(overlay.width, 400.0);
    assert!((overlay.source_rect[2] - 0.8).abs() < 1e-6);

    term.grid.cursor.pos = Pos::new(Line(5), Column(0));
    term.insert_graphic(atlas_graphic(), None, Some(1));
    let before = term.graphics.atlas_placements[0].clone();
    term.resize(CrosswordsSize::new_with_dimensions(20, 24, 200, 480, 10, 20));
    let after = &term.graphics.atlas_placements[0];
    assert_eq!((after.columns, after.src_width), (before.columns, before.src_width));
}

#[test]
fn test_full_reset_clears_atlas_placements() {
    let mut term = geometry_test_term();
    term.insert_graphic(atlas_graphic(), None, Some(1));
    assert_eq!(term.graphics.atlas_placements.len(), 1);

    term.reset_state();
    assert!(term.graphics.atlas_placements.is_empty());
    assert!(term.graphics.atlas_key_refs.is_empty());
    term.graphics.recount_atlas_keys();
    assert!(term.graphics.texture_operations.lock().is_empty());
}
