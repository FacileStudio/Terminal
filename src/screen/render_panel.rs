use crate::layout::ContextGridItem;
use crate::context::ContextManager;
use crate::renderer::Renderer;
use terminal_backend::config::layout::Margin;
use terminal_backend::crosswords::grid::row::Row;
use terminal_backend::crosswords::pos::Pos;
use terminal_backend::crosswords::search::Match;
use terminal_backend::crosswords::square::{Extras, Square};
use terminal_backend::crosswords::style::Style;
use terminal_backend::event::{EventProxy, TerminalDamage};

use super::Screen;

pub(super) struct PanelCursor {
    pub col: u16,
    pub row: u16,
    pub visible: bool,
    pub shape: terminal_backend::ansi::CursorShape,
    pub blinking: bool,
    pub blink_visible: bool,
    pub preedit: bool,
    pub color: terminal_backend::config::colors::ColorArray,
}

pub(super) struct PanelFrame {
    pub route_id: usize,
    pub layout_rect: [f32; 4],
    pub cols: u32,
    pub rows: u32,
    pub cell_w: f32,
    pub cell_h: f32,
    pub font_px: f32,
    pub visible_rows: Vec<Row<Square>>,
    pub row_styles: Vec<Vec<Style>>,
    pub extras: rustc_hash::FxHashMap<u16, Extras>,
    pub term_colors: terminal_backend::config::colors::term::TermColors,
    pub cursor: PanelCursor,
    pub is_active: bool,
    pub damage: TerminalDamage,
    pub selection: Option<terminal_backend::selection::SelectionRange>,
    pub display_offset: i32,
    pub hint_matches: Option<Vec<Match>>,
    pub focused_match: Option<Match>,
    pub hovered_hyperlink: Option<(Pos, Pos)>,
    pub hint_labels: Option<Vec<crate::context::renderable::HintLabel>>,
    pub preedit_line: Option<terminal_grid::preedit::PreeditLine>,
}

struct PanelCollectInput<'a> {
    renderer: &'a Renderer,
    ime: &'a crate::ime::Ime,
    default_font_px: f32,
    search_focused_match: Option<&'a Match>,
    is_active: bool,
}

fn build_panel_cursor(
    rc: &crate::context::renderable::RenderableContent,
    renderer: &Renderer,
    has_preedit: bool,
) -> PanelCursor {
    let blinking = rc.has_blinking_enabled;
    PanelCursor {
        col: rc.cursor.pos.col.0 as u16,
        row: rc.cursor.pos.row.0 as u16,
        visible: rc.cursor.is_visible(),
        shape: rc.cursor.content,
        blinking,
        blink_visible: !blinking || rc.is_blinking_cursor_visible,
        preedit: has_preedit,
        color: renderer.cursor_color(&rc.term_colors, rc.is_vi_mode),
    }
}

fn build_panel_frame(
    item: &mut ContextGridItem<EventProxy>,
    input: &PanelCollectInput<'_>,
) -> PanelFrame {
    let ctx = &mut item.val;
    let dim = ctx.dimension;
    let font_px = if dim.scaled_font_size > 0.0 { dim.scaled_font_size } else { input.default_font_px };
    let c = &ctx.renderable_content.cursor;
    let shaped = (input.renderer.cursor_shaping_break && c.is_visible()
        && c.content != terminal_backend::ansi::CursorShape::Hidden)
        .then_some((c.pos.row.0 as u16, c.pos.col.0 as u16));
    let marked = ctx.renderable_content.mark_cursor_rows(shaped);
    let raw_damage = std::mem::replace(&mut ctx.renderable_content.frame_damage, TerminalDamage::Noop);
    let damage = resolve_panel_damage(raw_damage, marked);
    let display_offset = ctx.renderable_content.display_offset as i32;
    let preedit_line = build_panel_preedit(ctx, input.ime, input.is_active, display_offset);
    let rc = &mut ctx.renderable_content;
    let cursor = build_panel_cursor(rc, input.renderer, preedit_line.is_some());
    PanelFrame {
        route_id: ctx.route_id, layout_rect: item.layout_rect,
        cols: rc.columns.max(1) as u32, rows: rc.screen_lines.max(1) as u32,
        cell_w: dim.cell.cell_width as f32, cell_h: dim.cell.cell_height as f32, font_px,
        visible_rows: std::mem::take(&mut rc.visible_rows),
        row_styles: std::mem::take(&mut rc.row_styles),
        extras: std::mem::take(&mut rc.extras), term_colors: rc.term_colors,
        cursor, is_active: input.is_active, damage, selection: rc.selection_range, display_offset,
        hint_matches: rc.hint_matches.clone(),
        focused_match: input.is_active.then(|| input.search_focused_match.cloned()).flatten(),
        hovered_hyperlink: input.is_active.then(|| rc.highlighted_hint.as_ref().map(|h| (h.start, h.end))).flatten(),
        hint_labels: input.is_active.then(|| std::mem::take(&mut rc.hint_labels)).flatten(),
        preedit_line,
    }
}

fn resolve_panel_damage(damage: TerminalDamage, cursor_rows_marked: bool) -> TerminalDamage {
    if cursor_rows_marked
        && matches!(damage, TerminalDamage::Noop | TerminalDamage::CursorOnly)
    {
        TerminalDamage::Partial
    } else {
        damage
    }
}

fn build_panel_preedit(
    ctx: &crate::context::Context<EventProxy>,
    ime: &crate::ime::Ime,
    is_active: bool,
    display_offset: i32,
) -> Option<terminal_grid::preedit::PreeditLine> {
    if !is_active || display_offset != 0 {
        return None;
    }
    let preedit = ime.preedit()?;
    let rc = &ctx.renderable_content;
    let row = (rc.cursor.pos.row.0.max(0) as usize).min(rc.screen_lines.max(1) - 1);
    terminal_grid::preedit::PreeditLine::new(
        &preedit.text,
        preedit.cursor,
        row,
        rc.cursor.pos.col.0,
        rc.columns.max(1),
    )
}

pub(super) fn collect_panel_frames(screen: &mut Screen<'_>) -> (Margin, Vec<PanelFrame>) {
    let (active_key, scaled_margin) = {
        let grid = screen.context_manager.current_grid();
        (grid.current, grid.scaled_margin)
    };
    let s = screen.sugarloaf.style();
    let default_font_px = s.font_size * s.scale_factor;
    let search_focused_match = screen.search_state.focused_match.clone();
    let mut panels = Vec::new();
    for (key, item) in screen
        .context_manager
        .current_grid_mut()
        .contexts_mut()
        .iter_mut()
    {
        let input = PanelCollectInput {
            renderer: &screen.renderer,
            ime: &screen.ime,
            default_font_px,
            search_focused_match: search_focused_match.as_ref(),
            is_active: *key == active_key,
        };
        panels.push(build_panel_frame(item, &input));
    }
    (scaled_margin, panels)
}

pub(super) fn return_panel_buffers(
    context_manager: &mut ContextManager<EventProxy>,
    panels: &mut Vec<PanelFrame>,
) {
    for item in context_manager.current_grid_mut().contexts_mut().values_mut() {
        let route_id = item.val.route_id;
        if let Some(idx) = panels.iter().position(|p| p.route_id == route_id) {
            let p = panels.swap_remove(idx);
            item.val.renderable_content.visible_rows = p.visible_rows;
            item.val.renderable_content.row_styles = p.row_styles;
            item.val.renderable_content.extras = p.extras;
            item.val.renderable_content.hint_labels = p.hint_labels;
        }
    }
    panels.clear();
}
