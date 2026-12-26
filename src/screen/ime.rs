use crate::context::renderable::RenderableContent;
use crate::crosswords::{grid::Scroll, Mode};
use terminal_window::event::{ElementState, Modifiers};

use super::Screen;

fn ime_anchor_cells(
    ime: &crate::ime::Ime,
    content: &RenderableContent,
) -> (usize, usize, usize) {
    let cursor_pos = content.cursor.pos;
    let default = (cursor_pos.row.0.max(0) as usize, cursor_pos.col.0, 1);
    let can_compose =
        content.display_offset == 0 && content.columns > 0 && content.screen_lines > 0;
    let Some(preedit) = ime.preedit().filter(|_| can_compose) else {
        return default;
    };
    let row = (cursor_pos.row.0.max(0) as usize).min(content.screen_lines - 1);
    let Some(line) = terminal_grid::preedit::PreeditLine::new(
        &preedit.text,
        preedit.cursor,
        row,
        cursor_pos.col.0,
        content.columns,
    ) else {
        return default;
    };
    let col = line.popup_anchor_col().min(content.columns - 1);
    let cells = line.end_col().min(content.columns).max(col + 1) - col;
    (line.row, col, cells)
}

impl Screen<'_> {
    pub fn set_ime_preedit(&mut self, preedit: Option<crate::ime::Preedit>) -> bool {
        let composing = preedit.is_some();
        let changed = self.ime.preedit() != preedit.as_ref();
        if changed {
            self.ime.set_preedit(preedit);
        }
        let mut needs_render = changed;
        if composing {
            let snapped_offset = {
                let mut terminal = self.ctx_mut().current_mut().terminal.lock();
                let offset = terminal.display_offset();
                if offset != 0 {
                    terminal.scroll_display(Scroll::Bottom);
                    needs_render = true;
                }
                offset
            };
            if snapped_offset != 0 && self.search_active() {
                self.search_state.display_offset_delta += snapped_offset as i32;
            }
            if changed {
                self.clear_selection_for_ime();
            }
        }
        if changed {
            self.mark_dirty();
        }
        needs_render
    }

    fn clear_selection_for_ime(&mut self) {
        if !self.search_active() {
            self.clear_selection();
        } else if !self.get_mode().contains(Mode::VI) {
            self.context_manager.current_mut().set_selection(None);
        }
    }

    #[inline]
    pub fn set_modifiers(&mut self, modifiers: Modifiers) {
        self.modifiers = modifiers;
    }

    #[inline]
    pub fn on_focus_change(&mut self, is_focused: bool) {
        self.renderer.is_window_focused = is_focused;
        if is_focused {
            self.mark_dirty();
        } else {
            let rc = &mut self.context_manager.current_mut().renderable_content;
            rc.is_blinking_cursor_visible = true;
            rc.last_blink_toggle = None;
            rc.pending_update
                .set_terminal_damage(terminal_backend::event::TerminalDamage::CursorOnly);
            if let Some(ref mut island) = self.renderer.island {
                if island.is_dragging() {
                    island.cancel_drag();
                    self.mark_dirty();
                }
            }
            self.mouse.left_button_state = ElementState::Released;
        }
        self.context_manager.set_window_focus(is_focused);
    }

    pub fn update_ime_cursor_position_if_needed(
        &mut self,
        window: &terminal_window::window::Window,
    ) {
        if !self.context_manager.config.keyboard.ime_cursor_positioning {
            return;
        }
        let Some((pixel_x, pixel_y, area_width, cell_height)) = self.compute_ime_cursor_rect()
        else {
            return;
        };
        if let Some((lx, ly, lw)) = self.last_ime_cursor_pos {
            if (pixel_x - lx).abs() < 1.0
                && (pixel_y - ly).abs() < 1.0
                && (area_width - lw).abs() < 1.0
            {
                return;
            }
        }
        self.last_ime_cursor_pos = Some((pixel_x, pixel_y, area_width));
        window.set_ime_cursor_area(
            terminal_window::dpi::PhysicalPosition::new(pixel_x as f64, pixel_y as f64),
            terminal_window::dpi::PhysicalSize::new(area_width as f64, cell_height as f64),
        );
    }

    fn compute_ime_cursor_rect(&self) -> Option<(f32, f32, f32, f32)> {
        let grid = self.context_manager.current_grid();
        let scaled_margin = grid.get_scaled_margin();
        let item = grid.current_item()?;
        let cell_width = item.val.dimension.cell.cell_width as f32;
        let cell_height = item.val.dimension.cell.cell_height as f32;
        if cell_width <= 0.0 || cell_height <= 0.0 {
            log::warn!(
                "Invalid cell dimensions for IME cursor positioning: {}x{}",
                cell_width,
                cell_height
            );
            return None;
        }
        let (row, col, cells) = ime_anchor_cells(&self.ime, &item.val.renderable_content);
        let origin_x = item.layout_rect[0] + scaled_margin.left;
        let origin_y = item.layout_rect[1] + scaled_margin.top;
        let pixel_x = origin_x + (col as f32 * cell_width) + (cell_width * 0.5);
        let pixel_y = origin_y + (row as f32 * cell_height);
        if pixel_x.is_nan() || pixel_y.is_nan() || pixel_x < 0.0 || pixel_y < 0.0 {
            log::warn!("Invalid IME cursor coordinates: ({}, {})", pixel_x, pixel_y);
            return None;
        }
        Some((pixel_x, pixel_y, cells as f32 * cell_width, cell_height))
    }
}
