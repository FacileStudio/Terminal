use crate::renderer::island::{self, TabStripLayout, ISLAND_HEIGHT};
use terminal_backend::event::ClickState;

use super::{ChromePress, Screen};

impl ChromePress {
    pub(super) fn validates_double_click(
        &self,
        window_origin: Option<terminal_window::dpi::PhysicalPosition<i32>>,
    ) -> bool {
        self.at.elapsed() <= crate::constants::MULTI_CLICK_THRESHOLD
            && self.window_origin == window_origin
    }
}

impl Screen<'_> {
    #[inline]
    pub(super) fn island_tab_layout(&self, num_tabs: usize) -> TabStripLayout {
        let max_tab_width = self
            .renderer
            .island
            .as_ref()
            .map(|island| island.max_tab_width)
            .unwrap_or_else(terminal_backend::config::navigation::default_max_tab_width);
        island::tab_strip_layout(
            self.sugarloaf.window_size().width,
            self.sugarloaf.scale_factor(),
            num_tabs,
            max_tab_width,
        )
    }

    pub(super) fn on_chrome_press(
        &mut self,
        window: &terminal_window::window::Window,
        prev: Option<ChromePress>,
    ) {
        let window_origin = window.outer_position().ok();
        let double = matches!(self.mouse.click_state, ClickState::DoubleClick)
            && prev.is_some_and(|p| p.validates_double_click(window_origin));
        if double {
            window.set_maximized(!window.is_maximized());
            return;
        }
        self.last_chrome_press = Some(ChromePress {
            window_origin,
            at: std::time::Instant::now(),
        });
        #[cfg(target_os = "macos")]
        if self.allow_manual_dragging {
            self.start_window_drag(window);
        }
    }

    #[inline]
    pub fn is_chromeless_single_tab(&self) -> bool {
        matches!(
            self.renderer.decorations,
            terminal_backend::config::window::Decorations::Buttonless
                | terminal_backend::config::window::Decorations::Disabled
        ) && self.renderer.navigation.hide_if_single
            && self.ctx().len() <= 1
    }

    #[inline]
    pub fn take_chrome_press(&mut self) -> Option<ChromePress> {
        self.last_chrome_press.take()
    }

    pub fn update_close_button_hover(&mut self, mouse_x: f64, mouse_y: f64) -> bool {
        let num_tabs = self.context_manager.len();
        let scale = self.sugarloaf.scale_factor();
        let hovering = num_tabs > 1
            && self.renderer.navigation.island_visible(num_tabs)
            && mouse_y <= (ISLAND_HEIGHT * scale) as f64
            && island::close_button_hit(
                &self.island_tab_layout(num_tabs),
                self.context_manager.current_index(),
                mouse_x as f32 / scale,
            );
        let changed = self
            .renderer
            .island
            .as_mut()
            .is_some_and(|island| island.set_close_hover(hovering));
        if changed {
            self.mark_dirty();
        }
        changed
    }

    #[inline]
    pub fn clear_close_button_hover(&mut self) -> bool {
        let changed = self
            .renderer
            .island
            .as_mut()
            .is_some_and(|island| island.set_close_hover(false));
        if changed {
            self.mark_dirty();
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::ChromePress;

    #[test]
    fn chrome_press_validates_double_click() {
        use terminal_window::dpi::PhysicalPosition;
        let origin = Some(PhysicalPosition::new(10, 20));
        let fresh = ChromePress {
            window_origin: origin,
            at: std::time::Instant::now(),
        };
        assert!(fresh.validates_double_click(origin));
        assert!(!fresh.validates_double_click(Some(PhysicalPosition::new(110, 20))));

        let unknown = ChromePress {
            window_origin: None,
            at: std::time::Instant::now(),
        };
        assert!(unknown.validates_double_click(None));
        assert!(!unknown.validates_double_click(origin));

        let stale = ChromePress {
            window_origin: origin,
            at: std::time::Instant::now() - crate::constants::MULTI_CLICK_THRESHOLD * 2,
        };
        assert!(!stale.validates_double_click(origin));
    }
}
