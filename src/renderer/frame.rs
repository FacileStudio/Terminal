use crate::context::renderable::{BackgroundState, RenderableContent, WindowUpdate};
use crate::context::ContextManager;
use crate::renderer::hint_tooltip::draw_hint_tooltip;
use crate::renderer::overlays::sync_panel_overlays;
use crate::renderer::{scrollbar, Renderer};
use crate::screen::hint::HintMatches;
use terminal_backend::crosswords::search::RegexSearch;
use terminal_backend::event::EventProxy;
use terminal_backend::selection::SelectionRange;
use terminal_backend::sugarloaf::Sugarloaf;

fn snapshot_terminal(
    context: &mut crate::context::Context<EventProxy>,
    active_route: usize,
    force_full_damage: bool,
    search: &mut Option<Option<&mut RegexSearch>>,
) {
    let mut terminal = context.terminal.lock();
    let new_matches: Option<Option<Vec<_>>> = search
        .as_mut()
        .filter(|_| context.route_id == active_route)
        .map(|dfas| {
            dfas.as_deref_mut()
                .map(|dfas| HintMatches::visible_regex_matches(&terminal, dfas).to_vec())
        });
    if let Some(new_matches) = &new_matches {
        let old_matches = &context.renderable_content.hint_matches;
        if new_matches != old_matches {
            for regex_match in old_matches.iter().flatten().chain(new_matches.iter().flatten()) {
                terminal.damage_range_rows(&SelectionRange::new(
                    *regex_match.start(),
                    *regex_match.end(),
                    false,
                ));
            }
        }
    }
    let snapshotted = context
        .renderable_content
        .update_from_terminal(&mut terminal, force_full_damage);
    if let (true, Some(new_matches)) = (snapshotted, new_matches) {
        context.renderable_content.hint_matches = new_matches;
    }
}

fn update_blinking_cursor(rc: &mut RenderableContent, is_focused: bool, interval_ms: u64) {
    rc.has_blinking_enabled = rc.blinking_cursor;
    if !rc.blinking_cursor {
        return;
    }
    let recently_typed = rc
        .last_typing
        .is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(1));
    if rc.selection_range.is_some() || !is_focused || recently_typed {
        rc.is_blinking_cursor_visible = true;
        rc.last_blink_toggle = None;
        return;
    }
    let now = std::time::Instant::now();
    match rc.last_blink_toggle {
        Some(last_blink) if now.duration_since(last_blink).as_millis() >= interval_ms as u128 => {
            rc.is_blinking_cursor_visible = !rc.is_blinking_cursor_visible;
            rc.last_blink_toggle = Some(now);
        }
        None => {
            rc.is_blinking_cursor_visible = true;
            rc.last_blink_toggle = Some(now);
        }
        _ => {}
    }
}

fn collect_scrollbar_states(
    scrollbar: &mut scrollbar::Scrollbar,
    context_manager: &mut ContextManager<EventProxy>,
) {
    if !scrollbar.is_enabled() {
        return;
    }
    scrollbar.clear_panel_states();
    for grid_context in context_manager.current_grid_mut().contexts_mut().values() {
        let ctx = grid_context.context();
        let rc = &ctx.renderable_content;
        scrollbar.push_panel_state(scrollbar::PanelScrollState {
            rich_text_id: ctx.rich_text_id,
            panel_rect: grid_context.layout_rect,
            display_offset: rc.display_offset,
            history_size: rc.history_size,
            screen_lines: rc.screen_lines,
        });
    }
}

fn render_unfocused_split_dim(
    renderer: &Renderer,
    sugarloaf: &mut Sugarloaf,
    context_manager: &mut ContextManager<EventProxy>,
    scale_factor: f32,
) {
    if renderer.unfocused_split_opacity >= 1.0 {
        return;
    }
    let tint = renderer.unfocused_split_fill.unwrap_or(renderer.dynamic_background.0);
    let dim_color = [tint[0], tint[1], tint[2], 1.0 - renderer.unfocused_split_opacity];
    let grid = context_manager.current_grid_mut();
    let grid_margin = grid.get_scaled_margin();
    let active_key = grid.current;
    for (key, grid_context) in grid.contexts_mut().iter() {
        if &active_key == key {
            continue;
        }
        let dim = grid_context.val.dimension;
        let x = (grid_context.layout_rect[0] + grid_margin.left).round() / scale_factor;
        let y = (grid_context.layout_rect[1] + grid_margin.top).round() / scale_factor;
        let w = (dim.columns.max(1) as f32 * dim.cell.cell_width as f32) / scale_factor;
        let h = (dim.lines.max(1) as f32 * dim.cell.cell_height as f32) / scale_factor;
        sugarloaf.rect(None, x, y, w, h, dim_color, 0.0, 3);
    }
}

fn render_chrome_and_scrollbars(
    renderer: &mut Renderer,
    sugarloaf: &mut Sugarloaf,
    context_manager: &mut ContextManager<EventProxy>,
    dims: (f32, f32, f32),
) {
    let (win_w, win_h, scale) = dims;
    if let Some(island) = &mut renderer.island {
        let island_bg = renderer
            .last_window_bg
            .map(|c| [c.r as f32, c.g as f32, c.b as f32, c.a as f32])
            .unwrap_or(renderer.named_colors.background.0);
        island.render(sugarloaf, dims, context_manager, island_bg);
    }
    renderer.assistant.render(sugarloaf, dims);
    renderer.search.render(sugarloaf, dims);
    if let Some(hint) = context_manager.current().renderable_content.highlighted_hint.as_ref() {
        if renderer.hint_click_would_land() {
            draw_hint_tooltip(sugarloaf, &hint.text, (win_w, win_h), scale);
        }
    }
    renderer.command_palette.render(sugarloaf, dims);
    renderer.confirm_quit.render(sugarloaf, dims);
    renderer.confirm_paste.render(sugarloaf, dims);
    renderer.progress_bar.render(sugarloaf, win_w, scale, &renderer.named_colors);

    let margin = context_manager.get_current_grid_scaled_margin();
    for state in renderer.scrollbar.panel_states() {
        renderer.scrollbar.render(sugarloaf, state, scale, (margin.left, margin.top));
    }
    for rect in context_manager.get_panel_borders() {
        sugarloaf.rect(
            None, (rect.x + margin.left) / scale, (rect.y + margin.top) / scale,
            rect.width / scale, rect.height / scale, rect.color, 0.0, 1,
        );
    }
}

fn sync_window_background(
    renderer: &mut Renderer,
    sugarloaf: &mut Sugarloaf,
    context_manager: &mut ContextManager<EventProxy>,
) -> Option<WindowUpdate> {
    let current = context_manager.current_grid_mut().current_mut();
    let mut effective_bg = match &current.renderable_content.background {
        Some(BackgroundState::Set(color)) => *color,
        Some(BackgroundState::Reset) | None => renderer.dynamic_background.1,
    };
    effective_bg.a = renderer.window_bg_alpha as f64;
    if renderer.last_window_bg == Some(effective_bg) {
        return None;
    }
    sugarloaf.set_background_color(Some(effective_bg));
    renderer.last_window_bg = Some(effective_bg);
    Some(WindowUpdate::Background(BackgroundState::Set(effective_bg)))
}

impl Renderer {
    #[inline]
    pub(crate) fn hint_click_would_land(&self) -> bool {
        !self.assistant.is_active()
            && !self.command_palette.is_enabled()
            && !self.search.is_active()
            && !self.confirm_quit.is_active()
            && !self.confirm_paste.is_active()
    }

    #[inline]
    pub fn run(
        &mut self,
        sugarloaf: &mut Sugarloaf,
        context_manager: &mut ContextManager<EventProxy>,
        mut search: Option<Option<&mut RegexSearch>>,
    ) -> (Option<WindowUpdate>, bool) {
        let mut any_panel_dirty = false;
        let grid = context_manager.current_grid_mut();
        let active_route = grid.current().route_id;
        let margin = grid.get_scaled_margin();
        let force_full = self.last_active != Some(active_route) || self.is_game_mode_enabled;
        self.last_active = Some(active_route);

        for grid_context in grid.contexts_mut().values_mut() {
            let panel_rect = grid_context.layout_rect;
            let ctx = grid_context.context_mut();
            if !ctx.renderable_content.pending_update.is_dirty() && !force_full {
                continue;
            }
            any_panel_dirty = true;
            snapshot_terminal(ctx, active_route, force_full, &mut search);
            sync_panel_overlays(sugarloaf, ctx, panel_rect, (margin.left, margin.top));
            update_blinking_cursor(&mut ctx.renderable_content, self.is_window_focused, self.config_blinking_interval);
        }

        collect_scrollbar_states(&mut self.scrollbar, context_manager);
        let size = sugarloaf.window_size();
        let scale = sugarloaf.scale_factor();
        render_unfocused_split_dim(self, sugarloaf, context_manager, scale);
        render_chrome_and_scrollbars(self, sugarloaf, context_manager, (size.width, size.height, scale));
        (sync_window_background(self, sugarloaf, context_manager), any_panel_dirty)
    }
}
