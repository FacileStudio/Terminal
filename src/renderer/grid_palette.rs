use crate::crosswords::style::{Style as CellStyle, StyleFlags};
use crate::renderer::Renderer;
use terminal_backend::config::colors::term::TermColors;
use terminal_backend::config::colors::{AnsiColor, ColorArray, Colors};

impl terminal_grid::GridPalette for Renderer {
    #[inline]
    fn named_colors(&self) -> &Colors {
        &self.named_colors
    }

    #[inline]
    fn compute_color(
        &self,
        color: &AnsiColor,
        flags: StyleFlags,
        term_colors: &TermColors,
    ) -> ColorArray {
        Renderer::compute_color(self, color, flags, term_colors)
    }

    #[inline]
    fn compute_bg_color(
        &self,
        cell_style: &CellStyle,
        term_colors: &TermColors,
    ) -> ColorArray {
        Renderer::compute_bg_color(self, cell_style, term_colors)
    }

    #[inline]
    fn color(&self, idx: usize, term_colors: &TermColors) -> ColorArray {
        Renderer::color(self, idx, term_colors)
    }

    #[inline]
    fn use_drawable_chars(&self) -> bool {
        Renderer::use_drawable_chars(self)
    }

    #[inline]
    fn opacity_cells(&self) -> bool {
        self.opacity_cells
    }

    #[inline]
    fn cell_bg_alpha(&self) -> u8 {
        self.cell_bg_alpha
    }

    #[inline]
    fn ignore_selection_fg_color(&self) -> bool {
        self.ignore_selection_fg_color
    }
}
