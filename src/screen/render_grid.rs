use crate::renderer::Renderer;
use rustc_hash::FxHashMap;
use terminal_backend::config::layout::Margin;
use terminal_backend::event::{ScrollDamage, TerminalDamage};
use terminal_backend::sugarloaf::font::FontLibrary;
use terminal_backend::sugarloaf::grid::{GridRenderer, GridUniforms};
use terminal_backend::sugarloaf::SugarloafWindowSize;

use super::render_grid_row::{
    new_row_scratch, rebuild_all_rows, rebuild_dirty_rows, rebuild_preedit_rows, RowBuildCtx,
};
use super::render_panel::PanelFrame;

pub(super) struct GridEmitContext<'a> {
    pub scaled_margin: Margin,
    pub window_size: SugarloafWindowSize,
    pub font_library: FontLibrary,
    pub input_colorspace: u32,
    pub renderer: &'a Renderer,
    pub rasterizer: &'a mut terminal_grid::GridGlyphRasterizer,
    pub last_preedit_row: &'a mut Option<usize>,
}

enum RowsToRebuild {
    None,
    All,
    Dirty,
    Scroll(ScrollDamage),
}

fn determine_rows_to_rebuild(
    p: &PanelFrame,
    grid: &GridRenderer,
    last_preedit_row: Option<usize>,
) -> RowsToRebuild {
    if grid.needs_full_rebuild() || matches!(p.damage, TerminalDamage::Full) {
        return RowsToRebuild::All;
    }
    match p.damage {
        TerminalDamage::Full => RowsToRebuild::All,
        TerminalDamage::Partial => RowsToRebuild::Dirty,
        TerminalDamage::Scroll(_)
            if p.preedit_line.is_some()
                || p.focused_match.is_some()
                || (p.is_active && last_preedit_row.is_some()) =>
        {
            RowsToRebuild::All
        }
        TerminalDamage::Scroll(scroll) => RowsToRebuild::Scroll(scroll),
        TerminalDamage::CursorOnly | TerminalDamage::Noop => RowsToRebuild::None,
    }
}

fn update_grid_cursor(
    p: &PanelFrame,
    grid: &mut GridRenderer,
    is_window_focused: bool,
) -> Option<terminal_grid::CursorRenderStyle> {
    let render_style = terminal_grid::cursor_render_style(terminal_grid::CursorRenderInputs {
        visible: p.cursor.visible,
        focused: p.is_active && is_window_focused,
        blink_visible: p.cursor.blink_visible,
        blinking: p.cursor.blinking,
        preedit: p.cursor.preedit,
        shape: p.cursor.shape,
    });
    let sprite = render_style.and_then(|style| {
        let cell_w = p.cell_w.round().clamp(1.0, u32::MAX as f32) as u32;
        let cell_h = p.cell_h.round().clamp(1.0, u32::MAX as f32) as u32;
        let c = p.cursor.color;
        let color = [
            (c[0].clamp(0.0, 1.0) * 255.0) as u8,
            (c[1].clamp(0.0, 1.0) * 255.0) as u8,
            (c[2].clamp(0.0, 1.0) * 255.0) as u8,
            255,
        ];
        terminal_grid::cursor_sprite_cell(
            grid, style, p.cursor.col, p.cursor.row, color, cell_w, cell_h,
        )
    });
    let block = sprite.filter(|(is_block, _)| *is_block).map(|(_, cell)| cell);
    let tail = sprite.filter(|(is_block, _)| !*is_block).map(|(_, cell)| cell);
    grid.set_cursor(block.as_slice(), tail.as_slice());
    render_style
}

fn cursor_cell_width(p: &PanelFrame) -> u32 {
    let row = p.cursor.row as usize;
    let col = p.cursor.col as usize;
    let is_wide = p
        .visible_rows
        .get(row)
        .and_then(|r| r.as_ref().cells().get(col))
        .is_some_and(|sq| sq.wide() == terminal_backend::crosswords::square::Wide::Wide);
    if is_wide {
        2
    } else {
        1
    }
}

fn build_grid_uniforms(
    p: &PanelFrame,
    ctx: &GridEmitContext<'_>,
    bg_col: [f32; 4],
    render_style: Option<terminal_grid::CursorRenderStyle>,
) -> GridUniforms {
    let panel_left = (ctx.scaled_margin.left + p.layout_rect[0]).round();
    let panel_top = (ctx.scaled_margin.top + p.layout_rect[1]).round();
    let c = p.cursor.color;
    let is_block = matches!(render_style, Some(terminal_grid::CursorRenderStyle::Block));
    let (cursor_pos, cursor_width, cursor_color, cursor_bg_color) = if is_block {
        ([p.cursor.col as u32, p.cursor.row as u32], cursor_cell_width(p), bg_col, [c[0], c[1], c[2], 1.0])
    } else {
        ([u32::MAX; 2], 0, [0.0; 4], [0.0; 4])
    };
    GridUniforms {
        projection: terminal_backend::sugarloaf::components::core::orthographic_projection(
            ctx.window_size.width, ctx.window_size.height,
        ),
        grid_padding: [panel_top, 0.0, 0.0, panel_left],
        cursor_color, cursor_bg_color, cell_size: [p.cell_w, p.cell_h],
        grid_size: [p.cols, p.rows], cursor_pos, cursor_width, _pad_cursor: 0,
        min_contrast: 0.0, flags: 0, padding_extend: 0, input_colorspace: ctx.input_colorspace,
    }
}

fn rebuild_panel_rows(
    p: &mut PanelFrame,
    grid: &mut GridRenderer,
    ctx: &mut GridEmitContext<'_>,
) {
    let mode = determine_rows_to_rebuild(p, grid, *ctx.last_preedit_row);
    let mut scratch = new_row_scratch(p, ctx.renderer);
    let mut row_ctx = RowBuildCtx {
        grid,
        rasterizer: ctx.rasterizer,
        renderer: ctx.renderer,
        font_library: &ctx.font_library,
        scratch: &mut scratch,
    };
    match mode {
        RowsToRebuild::None => {}
        RowsToRebuild::All => rebuild_all_rows(p, &mut row_ctx, true),
        RowsToRebuild::Dirty => rebuild_dirty_rows(p, &mut row_ctx, true),
        RowsToRebuild::Scroll(s) => {
            let rotated = row_ctx.grid.scroll_rows(s.start as u32, s.end as u32, s.delta);
            rebuild_dirty_rows(p, &mut row_ctx, rotated);
        }
    }
    rebuild_preedit_rows(p, &mut row_ctx, ctx.last_preedit_row);
    if row_ctx.grid.needs_full_rebuild() {
        rebuild_all_rows(p, &mut row_ctx, false);
    }
}

pub(super) fn emit_panel_grids<'a>(
    grids: &'a mut FxHashMap<usize, GridRenderer>,
    panels: &mut [PanelFrame],
    ctx: &mut GridEmitContext<'_>,
) -> Vec<(&'a mut GridRenderer, GridUniforms)> {
    let bg_col = ctx.renderer.named_colors.background.0;
    let is_window_focused = ctx.renderer.is_window_focused;
    let mut frame_grids = Vec::with_capacity(panels.len());
    for (route_id, grid) in grids.iter_mut() {
        let Some(p) = panels.iter_mut().find(|p| p.route_id == *route_id) else {
            continue;
        };
        rebuild_panel_rows(p, grid, ctx);
        let style = update_grid_cursor(p, grid, is_window_focused);
        let uniforms = build_grid_uniforms(p, ctx, bg_col, style);
        frame_grids.push((grid, uniforms));
    }
    frame_grids
}
