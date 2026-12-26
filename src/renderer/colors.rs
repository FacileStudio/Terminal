use crate::crosswords::style::{Style as CellStyle, StyleFlags};
use crate::renderer::Renderer;
use terminal_backend::config::colors::term::{TermColors, DIM_FACTOR};
use terminal_backend::config::colors::{AnsiColor, ColorArray, NamedColor};

impl Renderer {
    fn resolve_named_index(&self, ansi: NamedColor, dim: bool, bold: bool) -> usize {
        match (self.draw_bold_text_with_light_colors, dim, bold) {
            (_, true, true)
                if ansi == NamedColor::Foreground
                    && self.named_colors.light_foreground.is_none() =>
            {
                NamedColor::DimForeground as usize
            }
            (true, false, true) => ansi.to_light() as usize,
            (_, true, false) | (false, true, true) => ansi.to_dim() as usize,
            _ => ansi as usize,
        }
    }

    #[inline]
    pub(crate) fn compute_color(
        &self,
        color: &AnsiColor,
        flags: StyleFlags,
        term_colors: &TermColors,
    ) -> ColorArray {
        let dim = flags.contains(StyleFlags::DIM);
        let bold = flags.contains(StyleFlags::BOLD);
        match color {
            AnsiColor::Named(ansi) => {
                let idx = self.resolve_named_index(*ansi, dim, bold);
                self.color(idx, term_colors)
            }
            AnsiColor::Spec(rgb) => {
                if !dim {
                    rgb.to_arr()
                } else {
                    rgb.to_arr_with_dim()
                }
            }
            AnsiColor::Indexed(index) => {
                let idx = match (dim, index) {
                    (true, 8..=15) => *index as usize - 8,
                    (true, 0..=7) => NamedColor::DimBlack as usize + *index as usize,
                    _ => *index as usize,
                };
                self.color(idx, term_colors)
            }
        }
    }

    #[inline]
    pub(crate) fn compute_bg_color(
        &self,
        cell_style: &CellStyle,
        term_colors: &TermColors,
    ) -> ColorArray {
        let inverse = cell_style.flags.contains(StyleFlags::INVERSE);
        let dim = inverse && cell_style.flags.contains(StyleFlags::DIM);
        let bold = inverse && cell_style.flags.contains(StyleFlags::BOLD);
        match cell_style.bg {
            AnsiColor::Named(ansi) => {
                let idx = self.resolve_named_index(ansi, dim, bold);
                self.color(idx, term_colors)
            }
            AnsiColor::Spec(rgb) => {
                if dim {
                    (&(rgb * DIM_FACTOR)).into()
                } else {
                    (&rgb).into()
                }
            }
            AnsiColor::Indexed(idx) => {
                let idx = match (self.draw_bold_text_with_light_colors, dim, bold, idx) {
                    (true, false, true, 0..=7) => idx as usize + 8,
                    (false, true, false, 8..=15) => idx as usize - 8,
                    (false, true, false, 0..=7) => NamedColor::DimBlack as usize + idx as usize,
                    _ => idx as usize,
                };
                self.color(idx, term_colors)
            }
        }
    }

    #[inline]
    pub fn cursor_color(&self, term_colors: &TermColors, is_vi_mode: bool) -> ColorArray {
        if is_vi_mode {
            return self.named_colors.vi_cursor;
        }
        term_colors[NamedColor::Cursor as usize].unwrap_or(self.named_colors.cursor)
    }

    #[inline]
    pub fn color(&self, color: usize, term_colors: &TermColors) -> ColorArray {
        term_colors[color].unwrap_or(self.colors[color])
    }
}
