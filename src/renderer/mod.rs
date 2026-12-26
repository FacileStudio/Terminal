pub mod assistant;
mod colors;
#[cfg(test)]
mod colors_tests;
pub mod command_palette;
pub mod confirm_paste;
pub mod confirm_quit;
pub mod custom_cursor;
mod frame;
mod grid_palette;
pub mod helpers;
mod hint_tooltip;
pub mod island;
mod overlays;
pub mod progress_bar;
pub mod scrollbar;
pub mod search;
pub mod trail_cursor;
pub mod utils;

use terminal_backend::config::colors::term::List;
use terminal_backend::config::colors::{ColorArray, Colors};
use terminal_backend::config::navigation::Navigation;
use terminal_backend::config::Config;

pub use terminal_backend::sugarloaf::{atlas_image_key, kitty_image_key};

#[inline]
pub(crate) fn is_printable_text(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| !c.is_control())
}

#[inline]
fn window_bg_alpha(config: &Config) -> f32 {
    if config.window.blur.is_glass() {
        0.0
    } else {
        config.window.opacity.clamp(0.0, 1.0)
    }
}

fn build_dynamic_background(
    config: &Config,
    target_bg_alpha: f32,
) -> ([f32; 4], terminal_backend::sugarloaf::Color, bool) {
    let mut dynamic_background = (config.colors.background.0, config.colors.background.1, false);
    if config.window.blur.is_glass() || config.window.opacity < 1. {
        dynamic_background.1.a = target_bg_alpha as f64;
        dynamic_background.2 = true;
    } else if config.window.background_image.is_some() {
        dynamic_background.1 = terminal_backend::sugarloaf::Color::TRANSPARENT;
        dynamic_background.2 = true;
    }
    dynamic_background
}

fn build_trail_cursor(config: &Config) -> trail_cursor::TrailCursor {
    trail_cursor::TrailCursor::new(trail_cursor::TrailSettings {
        color: config
            .effects
            .trail_cursor_color
            .as_deref()
            .map(terminal_backend::config::colors::hex_to_color_arr),
        opacity: config.effects.trail_cursor_opacity,
        decay_fast: config.effects.trail_cursor_decay[0] as f32 / 1000.0,
        decay_slow: config.effects.trail_cursor_decay[1] as f32 / 1000.0,
        start_threshold: config.effects.trail_cursor_start_threshold as f32,
    })
}

pub struct Renderer {
    pub(crate) is_game_mode_enabled: bool,
    pub is_window_focused: bool,
    pub(crate) draw_bold_text_with_light_colors: bool,
    use_drawable_chars: bool,
    pub named_colors: Colors,
    pub colors: List,
    pub navigation: Navigation,
    pub margin: terminal_backend::config::layout::Margin,
    pub island: Option<island::Island>,
    pub command_palette: command_palette::CommandPalette,
    pub(crate) unfocused_split_opacity: f32,
    pub(crate) unfocused_split_fill: Option<ColorArray>,
    pub(crate) last_active: Option<usize>,
    pub(crate) last_window_bg: Option<terminal_backend::sugarloaf::Color>,
    pub cursor_shaping_break: bool,
    pub config_blinking_interval: u64,
    pub(crate) ignore_selection_fg_color: bool,
    pub search: search::SearchOverlay,
    pub assistant: assistant::AssistantOverlay,
    pub confirm_quit: confirm_quit::ConfirmQuit,
    pub confirm_paste: confirm_paste::ConfirmPaste,
    pub progress_bar: progress_bar::ProgressBar,
    pub scrollbar: scrollbar::Scrollbar,
    #[allow(unused)]
    pub option_as_alt: String,
    #[allow(unused)]
    pub macos_use_unified_titlebar: bool,
    pub decorations: terminal_backend::config::window::Decorations,
    pub dynamic_background: ([f32; 4], terminal_backend::sugarloaf::Color, bool),
    pub opacity_cells: bool,
    pub cell_bg_alpha: u8,
    pub window_bg_alpha: f32,
    pub custom_mouse_cursor: bool,
    pub trail_cursor_enabled: bool,
    pub trail_cursor: trail_cursor::TrailCursor,
}

impl Renderer {
    pub fn new(config: &Config) -> Renderer {
        let target_bg_alpha = window_bg_alpha(config);
        let island = config.navigation.is_enabled().then(|| {
            island::Island::new(config.colors.tabs, config.colors.tabs_active, config.navigation.hide_if_single, config.navigation.max_tab_width)
        });
        let mut command_palette = command_palette::CommandPalette::new();
        command_palette.has_adaptive_theme = config.adaptive_colors.is_some();

        Renderer {
            unfocused_split_opacity: config.navigation.unfocused_split_opacity, unfocused_split_fill: config.navigation.unfocused_split_fill,
            last_active: None, last_window_bg: None, use_drawable_chars: config.fonts.use_drawable_chars,
            draw_bold_text_with_light_colors: config.draw_bold_text_with_light_colors,
            macos_use_unified_titlebar: config.window.macos_use_unified_titlebar, decorations: config.window.decorations,
            config_blinking_interval: config.cursor.blinking_interval.clamp(350, 1200),
            option_as_alt: config.option_as_alt.to_lowercase(), cursor_shaping_break: config.fonts.cursor_shaping_break,
            is_window_focused: true, ignore_selection_fg_color: config.ignore_selection_fg_color,
            colors: List::from(&config.colors), navigation: config.navigation.clone(),
            margin: config.margin, island, command_palette, named_colors: config.colors,
            dynamic_background: build_dynamic_background(config, target_bg_alpha),
            opacity_cells: config.window.opacity_cells,
            cell_bg_alpha: (config.window.opacity.clamp(0.0, 1.0) * 255.0).round() as u8,
            window_bg_alpha: target_bg_alpha,
            search: search::SearchOverlay::default(), assistant: assistant::AssistantOverlay::default(),
            confirm_quit: confirm_quit::ConfirmQuit::default(),
            confirm_paste: confirm_paste::ConfirmPaste::new(config.paste_protection, config.paste_bracketed_safe),
            progress_bar: progress_bar::ProgressBar::default(), scrollbar: scrollbar::Scrollbar::new(config.enable_scroll_bar),
            is_game_mode_enabled: config.renderer.strategy.is_game(), custom_mouse_cursor: config.effects.custom_mouse_cursor,
            trail_cursor_enabled: config.effects.trail_cursor, trail_cursor: build_trail_cursor(config),
        }
    }

    #[inline]
    pub fn use_drawable_chars(&self) -> bool {
        self.use_drawable_chars
    }

    #[inline]
    pub fn set_active_search(&mut self, active_search: Option<String>) {
        self.search.set_active_search(active_search);
    }

    #[inline]
    pub fn needs_redraw(&mut self) -> bool {
        if self.trail_cursor_enabled && self.trail_cursor.is_animating() {
            return true;
        }
        if self.scrollbar.needs_redraw() {
            return true;
        }
        self.island.as_ref().is_some_and(|i| i.needs_redraw())
    }
}
