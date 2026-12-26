use crate::renderer::Renderer;
use terminal_backend::crosswords::grid::row::Row;
use terminal_backend::crosswords::square::Square;
use terminal_backend::crosswords::style::Style;
use terminal_backend::sugarloaf::font::FontLibrary;
use terminal_backend::sugarloaf::grid::{CellBg, CellText, GridRenderer};

use super::render_panel::PanelFrame;

pub(super) struct RowScratch {
    pub bg: Vec<CellBg>,
    pub fg: Vec<CellText>,
    pub hints: Vec<terminal_grid::RowHint>,
    pub label_styles: (Style, Style),
    pub hint_labels: Option<Vec<terminal_grid::HintLabel>>,
}

pub(super) struct RowBuildCtx<'a> {
    pub grid: &'a mut GridRenderer,
    pub rasterizer: &'a mut terminal_grid::GridGlyphRasterizer,
    pub renderer: &'a Renderer,
    pub font_library: &'a FontLibrary,
    pub scratch: &'a mut RowScratch,
}

pub(super) fn new_row_scratch(p: &PanelFrame, renderer: &Renderer) -> RowScratch {
    let cols = p.cols as usize;
    let hint_labels = p.hint_labels.as_deref().filter(|l| !l.is_empty()).map(|labels| {
        labels
            .iter()
            .map(|l| terminal_grid::HintLabel {
                position: l.position,
                label: l.label,
                is_first: l.is_first,
            })
            .collect()
    });
    RowScratch {
        bg: Vec::with_capacity(cols),
        fg: Vec::with_capacity(cols),
        hints: Vec::new(),
        label_styles: terminal_grid::hint_label_styles(
            renderer.named_colors.hint_foreground,
            renderer.named_colors.hint_background,
        ),
        hint_labels,
    }
}

fn emit_row_cells(
    p: &PanelFrame,
    y: usize,
    row: &Row<Square>,
    row_styles: &[Style],
    ctx: &mut RowBuildCtx<'_>,
) {
    let cols = p.cols as usize;
    let row_sel = terminal_grid::row_selection_for(p.selection, y, cols, p.display_offset);
    let preedit_row = p.preedit_line.as_ref().filter(|l| l.row == y).map(|line| {
        terminal_grid::PreeditRow {
            line,
            block_bg: terminal_grid::normalized_to_u8(p.cursor.color),
        }
    });
    terminal_grid::build_row_bg(
        row, cols, row_styles, ctx.renderer, &p.term_colors, row_sel,
        &ctx.scratch.hints, preedit_row.as_ref(), &mut ctx.scratch.bg,
    );
    let cursor_col = (ctx.renderer.cursor_shaping_break
        && p.cursor.visible
        && (y as u16) == p.cursor.row
        && p.cursor.shape != terminal_backend::ansi::CursorShape::Hidden)
        .then_some(p.cursor.col);
    terminal_grid::build_row_fg(
        row, cols, y as u16, row_styles, &p.extras, ctx.renderer, &p.term_colors,
        ctx.rasterizer, ctx.grid, p.font_px, p.cell_w, p.cell_h, row_sel,
        &ctx.scratch.hints, preedit_row.as_ref(), ctx.font_library, p.route_id,
        cursor_col, &mut ctx.scratch.fg,
    );
    ctx.grid.write_row(y as u32, &ctx.scratch.bg, &ctx.scratch.fg);
}

pub(super) fn rebuild_panel_row(p: &PanelFrame, y: usize, ctx: &mut RowBuildCtx<'_>) {
    let Some(row) = p.visible_rows.get(y) else {
        return;
    };
    let row_styles = p.row_styles.get(y).map(Vec::as_slice).unwrap_or(&[]);
    terminal_grid::row_hints_for(
        p.hint_matches.as_deref(), p.focused_match.as_ref(), p.hovered_hyperlink,
        y, p.cols as usize, p.display_offset, &mut ctx.scratch.hints,
    );
    let overlay = ctx.scratch.hint_labels.as_deref().and_then(|labels| {
        terminal_grid::overlay_hint_labels(
            row, row_styles, labels, y, p.display_offset,
            ctx.scratch.label_styles, &mut ctx.scratch.hints,
        )
    });
    match overlay {
        Some((label_row, label_styles)) => emit_row_cells(p, y, &label_row, &label_styles, ctx),
        None => emit_row_cells(p, y, row, row_styles, ctx),
    }
}

pub(super) fn rebuild_all_rows(p: &mut PanelFrame, ctx: &mut RowBuildCtx<'_>, clear_dirty: bool) {
    ctx.grid.mark_full_rebuild_done();
    for y in 0..p.visible_rows.len() {
        rebuild_panel_row(p, y, ctx);
        if clear_dirty {
            p.visible_rows[y].set_dirty(false);
        }
    }
}

pub(super) fn rebuild_dirty_rows(p: &mut PanelFrame, ctx: &mut RowBuildCtx<'_>, rotated: bool) {
    for y in 0..p.visible_rows.len() {
        if !p.visible_rows[y].dirty() && rotated {
            continue;
        }
        rebuild_panel_row(p, y, ctx);
        p.visible_rows[y].set_dirty(false);
    }
}

pub(super) fn rebuild_preedit_rows(
    p: &mut PanelFrame,
    ctx: &mut RowBuildCtx<'_>,
    last_preedit_row: &mut Option<usize>,
) {
    if !p.is_active {
        return;
    }
    let current = p.preedit_line.as_ref().map(|l| l.row);
    for row in [last_preedit_row.filter(|_| *last_preedit_row != current), current]
        .into_iter()
        .flatten()
    {
        if row < p.visible_rows.len() {
            rebuild_panel_row(p, row, ctx);
            p.visible_rows[row].set_dirty(false);
        }
    }
    *last_preedit_row = current;
}
