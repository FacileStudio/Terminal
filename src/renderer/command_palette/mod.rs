mod commands;
mod navigation;
mod render;
#[cfg(test)]
mod tests;

pub use commands::PaletteAction;

use commands::PaletteMode;
use std::time::Instant;
use terminal_backend::sugarloaf::Sugarloaf;

pub struct CommandPalette {
    pub(crate) enabled: bool,
    pub query: String,
    pub selected_index: usize,
    pub(crate) scroll_offset: usize,
    pub has_adaptive_theme: bool,
    pub(crate) mode: PaletteMode,
    pub(crate) caret_blink_start: Instant,
    pub(crate) last_scroll_time: Option<Instant>,
}

impl Default for CommandPalette {
    fn default() -> Self {
        Self {
            enabled: false,
            query: String::new(),
            selected_index: 0,
            scroll_offset: 0,
            has_adaptive_theme: false,
            mode: PaletteMode::Commands,
            caret_blink_start: Instant::now(),
            last_scroll_time: None,
        }
    }
}

impl CommandPalette {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if enabled {
            self.query.clear();
            self.selected_index = 0;
            self.scroll_offset = 0;
            self.caret_blink_start = Instant::now();
            self.last_scroll_time = None;
            self.mode = PaletteMode::Commands;
        }
    }

    pub fn enter_fonts_mode(&mut self, fonts: Vec<String>) {
        self.mode = PaletteMode::Fonts(fonts);
        self.query.clear();
        self.selected_index = 0;
        self.scroll_offset = 0;
        self.caret_blink_start = Instant::now();
        self.last_scroll_time = None;
    }

    pub fn append_query(&mut self, text: &str) -> bool {
        if !crate::renderer::is_printable_text(text) {
            return false;
        }
        let query = format!("{}{}", self.query, text);
        self.set_query(query);
        true
    }

    pub fn set_query(&mut self, query: String) {
        self.query = query;
        self.selected_index = 0;
        self.scroll_offset = 0;
        self.caret_blink_start = Instant::now();
        self.last_scroll_time = None;
    }

    pub fn render(&mut self, sugarloaf: &mut Sugarloaf, dimensions: (f32, f32, f32)) {
        render::render_palette(self, sugarloaf, dimensions);
    }
}
