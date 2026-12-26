use crate::context::renderable::RenderableContent;
use terminal_backend::ansi::graphics::{
    atlas_overlay_geometry, clip_overlay_to_rect, kitty_overlay_geometry, OverlayViewport,
};
use terminal_backend::ansi::kitty_virtual::{
    compute_run_geometry, resolve_virtual_placement, IncompletePlacement, PlaceholderRun,
    PLACEHOLDER,
};
use terminal_backend::sugarloaf::{
    kitty_image_key, route_image_key, GraphicOverlay, Sugarloaf,
};

struct OverlayFrame {
    route_id: usize,
    origin: (f32, f32),
    cell: (f32, f32),
    clip: (f32, f32, f32, f32),
}

fn push_clipped(overlays: &mut Vec<GraphicOverlay>, mut overlay: GraphicOverlay, clip: (f32, f32, f32, f32)) {
    if clip_overlay_to_rect(&mut overlay, clip.0, clip.1, clip.2, clip.3) {
        overlays.push(overlay);
    }
}

fn push_atlas_overlays(
    overlays: &mut Vec<GraphicOverlay>,
    rc: &RenderableContent,
    frame: &OverlayFrame,
    viewport: &OverlayViewport,
) {
    for p in &rc.atlas_placements {
        let Some(geometry) = atlas_overlay_geometry(p, viewport) else {
            continue;
        };
        let overlay = GraphicOverlay {
            image_id: route_image_key(frame.route_id, p.image_key),
            x: geometry.x,
            y: geometry.y,
            width: geometry.width,
            height: geometry.height,
            z_index: -1,
            source_rect: geometry.source_rect,
        };
        push_clipped(overlays, overlay, frame.clip);
    }
}

fn push_kitty_overlays(
    overlays: &mut Vec<GraphicOverlay>,
    rc: &RenderableContent,
    frame: &OverlayFrame,
    viewport: &OverlayViewport,
) {
    for p in &rc.kitty_placements {
        let (img_w, img_h) = rc
            .kitty_images
            .get(&p.image_id)
            .map(|s| (s.data.width, s.data.height))
            .unwrap_or((0, 0));
        let Some(geometry) = kitty_overlay_geometry(p, img_w, img_h, viewport) else {
            continue;
        };
        let overlay = GraphicOverlay {
            image_id: route_image_key(frame.route_id, kitty_image_key(p.image_id)),
            x: geometry.x,
            y: geometry.y,
            width: geometry.width,
            height: geometry.height,
            z_index: p.z_index,
            source_rect: geometry.source_rect,
        };
        push_clipped(overlays, overlay, frame.clip);
    }
}

fn flush_placeholder_run(
    overlays: &mut Vec<GraphicOverlay>,
    rc: &RenderableContent,
    frame: &OverlayFrame,
    run: PlaceholderRun,
    screen_pos: (usize, usize),
) {
    let Some(vp) = resolve_virtual_placement(&rc.kitty_virtual_placements, run.image_id, run.placement_id) else {
        return;
    };
    let Some(img) = rc.kitty_images.get(&run.image_id) else {
        return;
    };
    let Some(geom) = compute_run_geometry(
        &run, vp.columns, vp.rows, img.data.width as u32, img.data.height as u32,
        (vp.x, vp.y, vp.width, vp.height), frame.cell.0, frame.cell.1,
        frame.origin.0, frame.origin.1, screen_pos.0, screen_pos.1,
    ) else {
        return;
    };
    let overlay = GraphicOverlay {
        image_id: route_image_key(frame.route_id, kitty_image_key(run.image_id)),
        x: geom.x, y: geom.y, width: geom.width, height: geom.height,
        z_index: -1, source_rect: geom.source_rect,
    };
    push_clipped(overlays, overlay, frame.clip);
}

fn push_placeholder_cell(
    overlays: &mut Vec<GraphicOverlay>,
    rc: &RenderableContent,
    frame: &OverlayFrame,
    run: &mut Option<(IncompletePlacement, usize)>,
    pos: (usize, usize),
) {
    let row = &rc.visible_rows[pos.0];
    let square = &row.inner[pos.1];
    if square.c() != PLACEHOLDER {
        if let Some((p, start_col)) = run.take() {
            flush_placeholder_run(overlays, rc, frame, p.complete(), (pos.0, start_col));
        }
        return;
    }
    let row_styles = rc.row_styles.get(pos.0).map(Vec::as_slice).unwrap_or(&[]);
    let style = terminal_grid::resolve_style(row_styles, pos.1);
    let combining: &[char] = if square.has_grapheme() { row.marks().get(pos.1) } else { &[] };
    let mut cell = IncompletePlacement::from_cell(style.fg, style.underline_color, combining);
    if let Some((current, _)) = run {
        if current.can_append(&cell) {
            current.append();
            return;
        }
    }
    if let Some((p, start_col)) = run.take() {
        flush_placeholder_run(overlays, rc, frame, p.complete(), (pos.0, start_col));
    }
    cell.row.get_or_insert(0);
    cell.col.get_or_insert(0);
    *run = Some((cell, pos.1));
}

fn push_virtual_overlays(
    overlays: &mut Vec<GraphicOverlay>,
    rc: &RenderableContent,
    frame: &OverlayFrame,
) {
    for (line_idx, row) in rc.visible_rows.iter().enumerate() {
        if !row.kitty_virtual_placeholder() {
            continue;
        }
        let mut run = None;
        for col_idx in 0..row.inner.len() {
            push_placeholder_cell(overlays, rc, frame, &mut run, (line_idx, col_idx));
        }
        if let Some((p, start_col)) = run {
            flush_placeholder_run(overlays, rc, frame, p.complete(), (line_idx, start_col));
        }
    }
}

fn build_overlay_frame(
    context: &crate::context::Context<terminal_backend::event::EventProxy>,
    panel_rect: [f32; 4],
    grid_margin: (f32, f32),
) -> (OverlayFrame, OverlayViewport) {
    let rc = &context.renderable_content;
    let cell_w = context.dimension.cell.cell_width as f32;
    let cell_h = context.dimension.cell.cell_height as f32;
    let ox = (panel_rect[0] + grid_margin.0).round();
    let oy = (panel_rect[1] + grid_margin.1).round();
    let frame = OverlayFrame {
        route_id: context.route_id,
        origin: (ox, oy),
        cell: (cell_w, cell_h),
        clip: (ox, oy, ox + rc.columns as f32 * cell_w, oy + rc.screen_lines as f32 * cell_h),
    };
    let viewport = OverlayViewport {
        cell_width: cell_w,
        cell_height: cell_h,
        origin_x: ox,
        origin_y: oy,
        history_size: rc.lines_evicted as i64 + rc.history_size as i64,
        display_offset: rc.display_offset as i64,
        screen_lines: rc.screen_lines as i64,
    };
    (frame, viewport)
}

pub(crate) fn sync_panel_overlays(
    sugarloaf: &mut Sugarloaf,
    context: &crate::context::Context<terminal_backend::event::EventProxy>,
    panel_rect: [f32; 4],
    grid_margin: (f32, f32),
) {
    let rc = &context.renderable_content;
    let has_any = !rc.kitty_placements.is_empty()
        || !rc.kitty_virtual_placements.is_empty()
        || !rc.atlas_placements.is_empty();
    if !has_any {
        if rc.kitty_graphics_dirty {
            sugarloaf.clear_image_overlays_for(context.rich_text_id);
        }
        return;
    }

    let (frame, viewport) = build_overlay_frame(context, panel_rect, grid_margin);
    let overlays = sugarloaf.image_overlays.entry(context.rich_text_id).or_default();
    overlays.clear();
    push_atlas_overlays(overlays, rc, &frame, &viewport);
    push_kitty_overlays(overlays, rc, &frame, &viewport);
    if !rc.kitty_virtual_placements.is_empty() {
        push_virtual_overlays(overlays, rc, &frame);
    }
}
