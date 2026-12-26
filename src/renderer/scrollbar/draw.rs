use crate::renderer::scrollbar::{PanelScrollState, ThumbGeometry};
use std::time::Instant;
use terminal_backend::sugarloaf::Sugarloaf;

pub const SCROLLBAR_WIDTH: f32 = 6.0;
pub const SCROLLBAR_MARGIN: f32 = 2.0;
pub const SCROLLBAR_MIN_THUMB_HEIGHT: f32 = 20.0;

pub const FADE_OUT_DELAY_MS: u128 = 2000;
pub const FADE_OUT_DURATION_MS: u128 = 300;

pub const SCROLLBAR_COLOR: [f32; 4] = [0.6, 0.6, 0.6, 0.5];
pub const SCROLLBAR_DRAG_COLOR: [f32; 4] = [0.7, 0.7, 0.7, 0.7];

pub const TERMINAL_DEPTH: f32 = 0.0;
pub const TERMINAL_ORDER: u8 = 5;

pub struct ThumbDraw {
    pub x: f32,
    pub y: f32,
    pub height: f32,
    pub opacity: f32,
    pub dragging: bool,
    pub depth: f32,
    pub order: u8,
}

pub fn opacity_from_last_scroll(last_scroll: Option<Instant>, dragging: bool) -> f32 {
    if dragging {
        return 1.0;
    }
    let Some(last_scroll) = last_scroll else {
        return 0.0;
    };
    let elapsed = last_scroll.elapsed().as_millis();
    if elapsed < FADE_OUT_DELAY_MS {
        return 1.0;
    }
    let fade_elapsed = elapsed - FADE_OUT_DELAY_MS;
    if fade_elapsed >= FADE_OUT_DURATION_MS {
        0.0
    } else {
        1.0 - (fade_elapsed as f32 / FADE_OUT_DURATION_MS as f32)
    }
}

pub fn compute_thumb(
    visible: usize,
    total: usize,
    track_top: f32,
    track_height: f32,
    normalized_offset: f32,
) -> Option<(f32, f32)> {
    if total <= visible || track_height <= 0.0 {
        return None;
    }
    let ratio = visible as f32 / total as f32;
    let thumb_height = (track_height * ratio)
        .clamp(SCROLLBAR_MIN_THUMB_HEIGHT.min(track_height), track_height);
    let scrollable = (track_height - thumb_height).max(0.0);
    let progress = normalized_offset.clamp(0.0, 1.0);
    Some((track_top + scrollable * progress, thumb_height))
}

pub fn draw_thumb(sugarloaf: &mut Sugarloaf, spec: ThumbDraw) {
    if spec.opacity <= 0.0 {
        return;
    }
    let base = if spec.dragging {
        SCROLLBAR_DRAG_COLOR
    } else {
        SCROLLBAR_COLOR
    };
    let color = [base[0], base[1], base[2], base[3] * spec.opacity];
    sugarloaf.rect(
        None,
        spec.x,
        spec.y,
        SCROLLBAR_WIDTH,
        spec.height,
        color,
        spec.depth,
        spec.order,
    );
}

pub(crate) fn compute_panel_thumb(
    state: &PanelScrollState,
    scale_factor: f32,
    grid_margin: (f32, f32),
) -> ThumbGeometry {
    let total_lines = state.history_size + state.screen_lines;
    let panel_x = (state.panel_rect[0] + grid_margin.0) / scale_factor;
    let panel_y = (state.panel_rect[1] + grid_margin.1) / scale_factor;
    let panel_width = state.panel_rect[2] / scale_factor;
    let panel_height = state.panel_rect[3] / scale_factor;

    let bar_x = panel_x + panel_width - SCROLLBAR_WIDTH - SCROLLBAR_MARGIN;
    let bar_y = panel_y + SCROLLBAR_MARGIN;
    let track_height = panel_height - SCROLLBAR_MARGIN * 2.0;

    let thumb_ratio = state.screen_lines as f32 / total_lines as f32;
    let thumb_height = (track_height * thumb_ratio).max(SCROLLBAR_MIN_THUMB_HEIGHT);
    let scroll_ratio = if state.history_size > 0 {
        state.display_offset as f32 / state.history_size as f32
    } else {
        0.0
    };
    let thumb_y = bar_y + (1.0 - scroll_ratio) * (track_height - thumb_height);

    ThumbGeometry {
        bar_x,
        bar_y,
        track_height,
        thumb_y,
        thumb_height,
    }
}
