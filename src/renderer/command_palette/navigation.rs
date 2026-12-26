use super::commands::{fuzzy_score, PaletteAction, PaletteMode, PaletteRow, COMMANDS};
use super::render::{
    INPUT_HEIGHT, MAX_VISIBLE_RESULTS, PALETTE_MARGIN_TOP, PALETTE_PADDING, PALETTE_WIDTH,
    RESULTS_MARGIN_TOP, RESULT_ITEM_HEIGHT, SEPARATOR_HEIGHT,
};
use super::CommandPalette;
use std::time::Instant;

impl CommandPalette {
    pub fn move_selection_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
            if self.selected_index < self.scroll_offset {
                self.scroll_offset = self.selected_index;
                self.last_scroll_time = Some(Instant::now());
            }
        }
    }

    pub fn move_selection_down(&mut self) {
        let count = self.filtered_rows().len();
        if self.selected_index < count.saturating_sub(1) {
            self.selected_index += 1;
            if self.selected_index >= self.scroll_offset + MAX_VISIBLE_RESULTS {
                self.scroll_offset = self.selected_index - MAX_VISIBLE_RESULTS + 1;
                self.last_scroll_time = Some(Instant::now());
            }
        }
    }

    pub fn get_selected_action(&self) -> Option<PaletteAction> {
        self.filtered_rows()
            .get(self.selected_index)
            .and_then(|(_, row)| row.action())
    }

    pub fn get_selected_font(&self) -> Option<String> {
        self.filtered_rows()
            .get(self.selected_index)
            .and_then(|(_, row)| match row {
                PaletteRow::Font { family } => Some((*family).to_owned()),
                PaletteRow::Command { .. } => None,
            })
    }

    pub(crate) fn filtered_rows(&self) -> Vec<(i32, PaletteRow<'_>)> {
        let mut results: Vec<(i32, PaletteRow<'_>)> = match &self.mode {
            PaletteMode::Commands => COMMANDS
                .iter()
                .filter(|c| c.action != PaletteAction::ToggleAppearanceTheme || self.has_adaptive_theme)
                .filter_map(|cmd| {
                    let score = fuzzy_score(&self.query, cmd.title)?;
                    let row = PaletteRow::Command {
                        title: cmd.title,
                        shortcut: cmd.shortcut,
                        action: cmd.action,
                    };
                    Some((score, row))
                })
                .collect(),
            PaletteMode::Fonts(fonts) => fonts
                .iter()
                .filter_map(|family| {
                    Some((fuzzy_score(&self.query, family)?, PaletteRow::Font { family }))
                })
                .collect(),
        };
        results.sort_by_key(|r| std::cmp::Reverse(r.0));
        results
    }

    pub(crate) fn palette_rect(&self, window_width: f32, scale_factor: f32) -> (f32, f32, f32, f32) {
        let px = (window_width / scale_factor - PALETTE_WIDTH) / 2.0;
        let py = PALETTE_MARGIN_TOP;
        let h = PALETTE_PADDING
            + INPUT_HEIGHT
            + SEPARATOR_HEIGHT
            + RESULTS_MARGIN_TOP
            + RESULT_ITEM_HEIGHT * MAX_VISIBLE_RESULTS as f32
            + PALETTE_PADDING;
        (px, py, PALETTE_WIDTH, h)
    }

    pub fn hit_test(
        &self,
        mouse_x: f32,
        mouse_y: f32,
        window_width: f32,
        scale_factor: f32,
    ) -> Result<Option<usize>, ()> {
        let (px, py, pw, ph) = self.palette_rect(window_width, scale_factor);
        if mouse_x < px || mouse_x > px + pw || mouse_y < py || mouse_y > py + ph {
            return Err(());
        }
        let results_y = py + PALETTE_PADDING + INPUT_HEIGHT + SEPARATOR_HEIGHT + RESULTS_MARGIN_TOP;
        if mouse_y < results_y {
            return Ok(None);
        }
        let row = ((mouse_y - results_y) / RESULT_ITEM_HEIGHT) as usize;
        let actual_index = self.scroll_offset + row;
        Ok((actual_index < self.filtered_rows().len()).then_some(actual_index))
    }

    pub fn hover(
        &mut self,
        mouse_x: f32,
        mouse_y: f32,
        window_width: f32,
        scale_factor: f32,
    ) -> bool {
        if let Ok(Some(index)) = self.hit_test(mouse_x, mouse_y, window_width, scale_factor) {
            if self.selected_index != index {
                self.selected_index = index;
                return true;
            }
        }
        false
    }
}
