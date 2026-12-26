use crate::crosswords::{
    grid::Scroll,
    pos::{Column, Pos},
    Mode,
};
use terminal_window::event::ElementState;

use super::Screen;

fn mouse_modifier_bits(mod_state: terminal_window::keyboard::ModifiersState) -> u8 {
    let mut mods = 0;
    if mod_state.shift_key() {
        mods += 4;
    }
    if mod_state.alt_key() {
        mods += 8;
    }
    if mod_state.control_key() {
        mods += 16;
    }
    mods
}

impl Screen<'_> {
    #[inline]
    pub fn selection_scroll_delta(&self, mouse_y: f64) -> i32 {
        let current_grid = self.context_manager.current_grid();
        let (context, margin) = current_grid.current_context_with_computed_dimension();
        let layout = context.dimension;
        let cell_height = layout.cell.cell_height as f64;
        let text_area_top = margin.top as f64;
        let text_area_bottom = text_area_top + layout.lines as f64 * cell_height;
        let window_height = self.sugarloaf.window_size().height as f64;

        if mouse_y < text_area_top {
            1
        } else if mouse_y >= window_height - cell_height && mouse_y >= text_area_bottom {
            -1
        } else {
            0
        }
    }

    pub fn selection_scroll_tick(&mut self) {
        if self.mouse.left_button_state != ElementState::Pressed {
            return;
        }
        let delta = self.selection_scroll_delta(self.mouse.raw_y);
        if delta == 0 {
            return;
        }
        self.context_manager
            .current_mut()
            .terminal
            .lock()
            .scroll_display(Scroll::Delta(delta));
        let point = self.mouse_position(self.display_offset());
        self.update_selection(point, self.mouse.square_side);
    }

    fn sgr_mouse_report(&mut self, pos: Pos, button: u8, state: ElementState) {
        let c = match state {
            ElementState::Pressed => 'M',
            ElementState::Released => 'm',
        };
        let msg = format!("\x1b[<{};{};{}{}", button, pos.col + 1, pos.row + 1, c);
        self.ctx_mut().current_mut().messenger.send_write(msg.into_bytes());
    }

    #[inline]
    pub fn has_mouse_motion_and_drag(&mut self) -> bool {
        self.get_mode()
            .intersects(Mode::MOUSE_MOTION | Mode::MOUSE_DRAG)
    }

    #[inline]
    pub fn has_mouse_motion(&mut self) -> bool {
        self.get_mode().intersects(Mode::MOUSE_MOTION)
    }

    #[inline]
    pub fn mouse_report(&mut self, button: u8, state: ElementState) {
        let (display_offset, mode) = {
            let terminal = self.ctx().current().terminal.lock();
            (terminal.display_offset(), terminal.mode())
        };
        let pos = self.mouse_position(display_offset);
        if pos.row < 0 {
            return;
        }
        let x10 = mode.contains(Mode::MOUSE_REPORT_X10);
        if x10 && (state != ElementState::Pressed || button > 2) {
            return;
        }
        let mods = (!x10)
            .then(|| mouse_modifier_bits(self.modifiers.state()))
            .unwrap_or(0);
        if mode.contains(Mode::SGR_MOUSE) {
            self.sgr_mouse_report(pos, button + mods, state);
            return;
        }
        let code = (!x10 && state == ElementState::Released)
            .then_some(3)
            .unwrap_or(button);
        self.normal_mouse_report(pos, code + mods);
    }

    #[inline]
    fn normal_mouse_report(&mut self, position: Pos, button: u8) {
        let Pos { row, col } = position;
        let utf8 = self.get_mode().contains(Mode::UTF8_MOUSE);
        let max_point = if utf8 { 2015 } else { 223 };
        if row >= max_point || col >= max_point {
            return;
        }
        let mut msg = vec![b'\x1b', b'[', b'M', 32 + button];
        let encode_utf8 = |pos: usize| -> [u8; 2] {
            let pos = 33 + pos;
            [(0xC0 + pos / 64) as u8, (0x80 + (pos & 63)) as u8]
        };
        if utf8 && col >= Column(95) {
            msg.extend_from_slice(&encode_utf8(col.0));
        } else {
            msg.push(33 + col.0 as u8);
        }
        if utf8 && row >= 95 {
            msg.extend_from_slice(&encode_utf8(row.0 as usize));
        } else {
            msg.push(33 + row.0 as u8);
        }
        self.ctx_mut().current_mut().messenger.send_write(msg);
    }
}
