use crate::crosswords::{grid::Scroll, Mode};
use terminal_window::event::ElementState;

use super::Screen;

const MOUSE_WHEEL_UP: u8 = 64;
const MOUSE_WHEEL_DOWN: u8 = 65;
const MOUSE_WHEEL_LEFT: u8 = 66;
const MOUSE_WHEEL_RIGHT: u8 = 67;

impl Screen<'_> {
    #[inline]
    pub fn scroll(&mut self, new_scroll_x_px: f64, new_scroll_y_px: f64) {
        self.last_hint_probe = None;
        let dim = self.context_manager.current().dimension.dimension;
        let (width, height) = (dim.width as f64, dim.height as f64);
        if !(width > 0.0 && height > 0.0) {
            return;
        }
        let mode = self.get_mode();
        if mode.intersects(Mode::MOUSE_MODE) && !mode.contains(Mode::VI) {
            self.scroll_mouse_mode(new_scroll_x_px, new_scroll_y_px, width, height);
        } else if mode.contains(Mode::ALT_SCREEN | Mode::ALTERNATE_SCROLL)
            && !self.modifiers.state().shift_key()
        {
            self.scroll_alt_screen(new_scroll_x_px, new_scroll_y_px, width, height);
        } else {
            self.scroll_history(new_scroll_y_px, height);
        }
        self.mouse.accumulated_scroll.x %= width;
        self.mouse.accumulated_scroll.y %= height;
    }

    fn scroll_mouse_mode(&mut self, dx: f64, dy: f64, width: f64, height: f64) {
        self.mouse.accumulated_scroll.x += dx;
        self.mouse.accumulated_scroll.y += dy;
        let y_code = if dy > 0. { MOUSE_WHEEL_UP } else { MOUSE_WHEEL_DOWN };
        let lines = (self.mouse.accumulated_scroll.y / height).abs() as usize;
        for _ in 0..lines {
            self.mouse_report(y_code, ElementState::Pressed);
        }
        let x_code = if dx > 0. { MOUSE_WHEEL_LEFT } else { MOUSE_WHEEL_RIGHT };
        let cols = (self.mouse.accumulated_scroll.x / width).abs() as usize;
        for _ in 0..cols {
            self.mouse_report(x_code, ElementState::Pressed);
        }
    }

    fn scroll_alt_screen(&mut self, dx: f64, dy: f64, width: f64, height: f64) {
        let factor = self.mouse.multiplier / self.mouse.divider;
        self.mouse.accumulated_scroll.x += dx * factor;
        self.mouse.accumulated_scroll.y += dy * factor;

        let line_cmd = if dy > 0. { b'A' } else { b'B' };
        let col_cmd = if dx > 0. { b'D' } else { b'C' };
        let lines = (self.mouse.accumulated_scroll.y / height).abs() as usize;
        let cols = (self.mouse.accumulated_scroll.x / width).abs() as usize;

        let mut content = Vec::with_capacity(3 * (lines + cols));
        for _ in 0..lines {
            content.extend_from_slice(&[0x1b, b'O', line_cmd]);
        }
        for _ in 0..cols {
            content.extend_from_slice(&[0x1b, b'O', col_cmd]);
        }
        if !content.is_empty() {
            self.ctx_mut().current_mut().messenger.send_write(content);
        }
    }

    fn scroll_history(&mut self, dy: f64, height: f64) {
        self.mouse.accumulated_scroll.y += (dy * self.mouse.multiplier) / self.mouse.divider;
        let lines = (self.mouse.accumulated_scroll.y / height) as i32;
        if lines != 0 {
            let current = self.context_manager.current_mut();
            let rich_text_id = current.rich_text_id;
            current.terminal.lock().scroll_display(Scroll::Delta(lines));
            self.renderer.scrollbar.notify_scroll(rich_text_id);
        }
    }
}
