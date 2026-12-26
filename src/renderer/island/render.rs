use super::drag::{DRAG_ANIMATION_LENGTH, DRAG_MAX_DT};
use super::draw::{
    close_button_center, color_u8, draw_close_button, draw_island, IslandStyle,
    CLOSE_HOVER_CORNER_RADIUS, CLOSE_HOVER_HALF,
};
use super::layout::{
    fit_title_to_width, island_fills, island_rect, over, single_title_budget, single_title_x,
    tab_strip_layout, IslandFills, TabStripLayout, BELL_DOT_ORDER, BELL_DOT_SIZE, BELL_GAP,
    INACTIVE_CUSTOM_MUTE, ISLAND_HEIGHT, TAB_PADDING_X, TITLE_FONT_SIZE,
};
use super::Island;
use crate::context::ContextManager;
use std::time::Instant;
use terminal_backend::event::EventProxy;
use terminal_backend::sugarloaf::text::DrawOpts;
use terminal_backend::sugarloaf::Sugarloaf;

struct RenderCtx<'a> {
    window_width: f32,
    scale_factor: f32,
    num_tabs: usize,
    current_tab_index: usize,
    layout: TabStripLayout,
    fills: IslandFills,
    bg_color: [f32; 4],
    floating_left: Option<f32>,
    context_manager: &'a ContextManager<EventProxy>,
}

fn tab_text_color(island: &Island, ctx: &RenderCtx<'_>, tab_index: usize) -> [f32; 4] {
    if ctx.num_tabs == 1 {
        return match ctx.context_manager.custom_color(tab_index) {
            Some(mut custom) => {
                custom[3] = 1.0;
                custom
            }
            None => island.active_text_color,
        };
    }
    if tab_index == ctx.current_tab_index {
        island.active_text_color
    } else {
        island.inactive_text_color
    }
}

fn draw_bell_dot(sugarloaf: &mut Sugarloaf, text_x: f32, text_y: f32, color: [f32; 4]) {
    let dot_y = text_y + TITLE_FONT_SIZE * (2.0 / 3.0) - BELL_DOT_SIZE / 2.0;
    sugarloaf.rounded_rect(
        None, text_x, dot_y, BELL_DOT_SIZE, BELL_DOT_SIZE,
        color, 0.0, BELL_DOT_SIZE / 2.0, BELL_DOT_ORDER,
    );
}

fn draw_tab_label(
    island: &Island,
    sugarloaf: &mut Sugarloaf,
    ctx: &RenderCtx<'_>,
    tab_index: usize,
    tab_x: f32,
) {
    let raw_title = island.get_title_for_tab(ctx.context_manager, tab_index);
    let hidden = ctx.floating_left.is_some_and(|fl| {
        let w = ctx.layout.tab_width;
        (tab_x + w).min(fl + w) - tab_x.max(fl) > TAB_PADDING_X
    });
    if raw_title.is_empty() || hidden {
        return;
    }
    let single = ctx.num_tabs == 1;
    let text_color = tab_text_color(island, ctx, tab_index);
    let title_opts = DrawOpts { font_size: TITLE_FONT_SIZE, color: color_u8(text_color), ..DrawOpts::default() };
    let bell = ctx.context_manager.bell(tab_index);
    let bell_w = if bell { BELL_DOT_SIZE + BELL_GAP } else { 0.0 };
    let budget = if single {
        single_title_budget(ctx.window_width, ctx.scale_factor, ctx.layout.left_margin)
    } else {
        ctx.layout.tab_width - TAB_PADDING_X * 2.0
    };
    let title = fit_title_to_width(sugarloaf, &raw_title, (budget - bell_w).max(0.0));
    let text_w = sugarloaf.text_mut().measure(&title, &title_opts) + bell_w;
    let text_x = if single {
        single_title_x(ctx.window_width, ctx.scale_factor, text_w, ctx.layout.left_margin)
    } else {
        tab_x + (ctx.layout.tab_width - text_w) / 2.0
    };
    let text_y = (ISLAND_HEIGHT / 2.0) - (TITLE_FONT_SIZE / 2.0);
    if bell {
        draw_bell_dot(sugarloaf, text_x, text_y, text_color);
    }
    sugarloaf.text_mut().draw(text_x + bell_w, text_y, &title, &title_opts);
}

fn draw_tab_card(
    island: &Island,
    sugarloaf: &mut Sugarloaf,
    ctx: &RenderCtx<'_>,
    tab_index: usize,
    tab_x: f32,
) {
    let is_active = tab_index == ctx.current_tab_index;
    let rect = island_rect(tab_x, ctx.layout.tab_width);
    let fill = match ctx.context_manager.custom_color(tab_index) {
        Some(mut custom) => {
            if !is_active {
                custom[3] *= INACTIVE_CUSTOM_MUTE;
            }
            custom
        }
        None if is_active => ctx.fills.active,
        None => ctx.fills.inactive,
    };
    let style = IslandStyle { fill, outline: ctx.fills.outline, punch: Some(ctx.bg_color) };
    draw_island(sugarloaf, rect, style, 0);

    if is_active && ctx.num_tabs > 1 {
        if let Some(cx) = close_button_center(rect.0, rect.2) {
            if island.close_hover {
                sugarloaf.rounded_rect(
                    None, cx - CLOSE_HOVER_HALF, ISLAND_HEIGHT / 2.0 - CLOSE_HOVER_HALF,
                    CLOSE_HOVER_HALF * 2.0, CLOSE_HOVER_HALF * 2.0,
                    ctx.fills.close_hover, 0.05, CLOSE_HOVER_CORNER_RADIUS, 1,
                );
            }
            draw_close_button(sugarloaf, cx, island.active_text_color, island.close_hover, 2);
        }
    }
}

fn draw_floating_tab(
    island: &Island,
    sugarloaf: &mut Sugarloaf,
    ctx: &RenderCtx<'_>,
    drag_idx: usize,
    floating_x: f32,
) {
    let (ix, iy, iw, ih, radius) = island_rect(floating_x, ctx.layout.tab_width);
    sugarloaf.rounded_rect(
        None, ix - 2.0, iy - 1.0, iw + 4.0, ih + 3.0, [0.0, 0.0, 0.0, 0.18], 0.05, radius + 2.0, 11,
    );
    let fill = match ctx.context_manager.custom_color(drag_idx) {
        Some(mut custom) => {
            custom[3] = 1.0;
            custom
        }
        None => {
            let mut base = ctx.bg_color;
            base[3] = 1.0;
            over(base, ctx.fills.active)
        }
    };
    let style = IslandStyle { fill, outline: ctx.fills.outline, punch: None };
    draw_island(sugarloaf, (ix, iy, iw, ih, radius), style, 11);
    if let Some(cx) = close_button_center(ix, iw) {
        draw_close_button(sugarloaf, cx, island.active_text_color, false, 12);
    }

    let raw_title = island.get_title_for_tab(ctx.context_manager, drag_idx);
    if !raw_title.is_empty() {
        let max_w = (ctx.layout.tab_width - TAB_PADDING_X * 2.0).max(0.0);
        let title = fit_title_to_width(sugarloaf, &raw_title, max_w);
        let opts = DrawOpts { font_size: TITLE_FONT_SIZE, color: color_u8(island.active_text_color), ..DrawOpts::default() };
        let ui = sugarloaf.text_mut();
        let text_x = floating_x + (ctx.layout.tab_width - ui.measure(&title, &opts)) / 2.0;
        ui.draw(text_x, (ISLAND_HEIGHT / 2.0) - (TITLE_FONT_SIZE / 2.0), &title, &opts);
    }
}

impl Island {
    fn sync_drag_and_springs(&mut self, num_tabs: usize, current_tab_index: usize) {
        if num_tabs == 1 {
            self.drag = None;
            self.slide_springs.clear();
        }
        if self.drag.as_ref().is_some_and(|d| d.tab_index != current_tab_index) {
            self.drag = None;
        }
        let now = Instant::now();
        let dt = now.duration_since(self.last_anim_frame).as_secs_f32().min(DRAG_MAX_DT);
        self.last_anim_frame = now;
        self.slide_springs.retain(|_, s| s.update(dt, DRAG_ANIMATION_LENGTH));
    }

    fn render_tabs_and_overlays(
        &mut self,
        sugarloaf: &mut Sugarloaf,
        ctx: &RenderCtx<'_>,
        drag_index: Option<usize>,
    ) {
        for tab_index in 0..ctx.num_tabs {
            if Some(tab_index) == drag_index {
                continue;
            }
            let slot_x = ctx.layout.left_margin + tab_index as f32 * ctx.layout.tab_width;
            let tab_x = slot_x + self.slide_springs.get(&tab_index).map_or(0.0, |s| s.position);
            draw_tab_label(self, sugarloaf, ctx, tab_index, tab_x);
            if ctx.num_tabs > 1 {
                draw_tab_card(self, sugarloaf, ctx, tab_index, tab_x);
            }
        }
        if let (Some(drag_idx), Some(floating_x)) = (drag_index, ctx.floating_left) {
            draw_floating_tab(self, sugarloaf, ctx, drag_idx, floating_x);
        }
        if let Some(picker_tab) = self.color_picker_tab.filter(|&t| t < ctx.num_tabs) {
            let picker_x = ctx.layout.left_margin + picker_tab as f32 * ctx.layout.tab_width;
            self.render_color_picker(
                sugarloaf,
                picker_x,
                ctx.layout.tab_width,
                ctx.context_manager.custom_color(picker_tab),
            );
        }
    }

    #[inline]
    pub fn render(
        &mut self,
        sugarloaf: &mut Sugarloaf,
        dimensions: (f32, f32, f32),
        context_manager: &ContextManager<EventProxy>,
        bg_color: [f32; 4],
    ) {
        let (window_width, _, scale_factor) = dimensions;
        let num_tabs = context_manager.len();
        if self.hide_if_single && num_tabs == 1 {
            self.drag = None;
            self.slide_springs.clear();
            self.render_progress_bar(sugarloaf, window_width, scale_factor, 0.0);
            return;
        }
        let current_tab_index = context_manager.current_index();
        self.sync_drag_and_springs(num_tabs, current_tab_index);
        let layout = tab_strip_layout(window_width, scale_factor, num_tabs, self.max_tab_width);
        let drag_index = self.drag_index();
        let ctx = RenderCtx {
            window_width, scale_factor, num_tabs, current_tab_index, layout,
            fills: island_fills(bg_color), bg_color,
            floating_left: self.drag_floating_left(&layout), context_manager,
        };
        self.render_tabs_and_overlays(sugarloaf, &ctx, drag_index);
        self.render_progress_bar(sugarloaf, window_width, scale_factor, ISLAND_HEIGHT);
    }
}
