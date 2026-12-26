use crate::renderer::island::{self, TabStripLayout, ISLAND_HEIGHT};
use terminal_backend::clipboard::Clipboard;

use super::{ChromePress, Screen};

impl Screen<'_> {
    pub fn handle_island_click(
        &mut self,
        window: &terminal_window::window::Window,
        clipboard: &mut Clipboard,
        is_right_click: bool,
        chrome_press: Option<ChromePress>,
    ) -> bool {
        if !self.renderer.navigation.is_enabled() {
            return false;
        }
        let scale = self.sugarloaf.scale_factor();
        let num_tabs = self.context_manager.len();
        if self.try_handle_color_picker_click(scale, num_tabs) {
            return true;
        }
        if self.mouse.y > (ISLAND_HEIGHT * scale) as f64 {
            self.dismiss_open_color_picker();
            return false;
        }
        let mouse_x_unscaled = self.mouse.x as f32 / scale;
        if !self.renderer.navigation.island_visible(num_tabs) {
            return self.handle_hidden_island_band_click(
                window,
                is_right_click,
                chrome_press,
                mouse_x_unscaled,
            );
        }
        self.handle_visible_island_click(
            window,
            clipboard,
            is_right_click,
            chrome_press,
        )
    }

    fn try_handle_color_picker_click(&mut self, scale: f32, num_tabs: usize) -> bool {
        let win_w = self.sugarloaf.window_size().width;
        let consumed = self.renderer.island.as_mut().is_some_and(|island| {
            island.is_color_picker_open()
                && island.handle_color_picker_click(
                    (self.mouse.x as f32, self.mouse.y as f32),
                    (scale, win_w, num_tabs),
                    &mut self.context_manager,
                )
        });
        if consumed {
            self.mark_dirty();
        }
        consumed
    }

    fn dismiss_open_color_picker(&mut self) {
        if let Some(ref mut island) = self.renderer.island {
            if island.is_color_picker_open() {
                island.close_color_picker(&mut self.context_manager);
                self.mark_dirty();
            }
        }
    }

    fn handle_hidden_island_band_click(
        &mut self,
        window: &terminal_window::window::Window,
        is_right_click: bool,
        chrome_press: Option<ChromePress>,
        mouse_x_unscaled: f32,
    ) -> bool {
        if self.is_close_press_tail(mouse_x_unscaled) {
            return true;
        }
        let num_tabs = self.context_manager.len();
        if !self.is_chromeless_single_tab()
            && self.renderer.navigation.chrome_band_reserved(num_tabs)
        {
            if !is_right_click {
                self.on_chrome_press(window, chrome_press);
            }
            return true;
        }
        false
    }

    fn handle_visible_island_click(
        &mut self,
        window: &terminal_window::window::Window,
        clipboard: &mut Clipboard,
        is_right_click: bool,
        chrome_press: Option<ChromePress>,
    ) -> bool {
        let num_tabs = self.context_manager.len();
        let mouse_x = self.mouse.x as f32 / self.sugarloaf.scale_factor();
        let layout = self.island_tab_layout(num_tabs);
        let x_in_tabs = mouse_x - layout.left_margin;
        let current = self.context_manager.current_index();
        let tail_ignore = !is_right_click
            && self.is_close_press_tail(mouse_x)
            && !island::close_button_hit(&layout, current, mouse_x);
        if tail_ignore {
            return true;
        }
        let outside_tabs = x_in_tabs < 0.0 || (num_tabs > 1 && x_in_tabs >= layout.tabs_width);
        if outside_tabs {
            if !is_right_click {
                self.on_chrome_press(window, chrome_press);
            }
            return true;
        }
        let clicked_tab = ((x_in_tabs / layout.tab_width) as usize).min(num_tabs - 1);
        self.handle_clicked_tab_action(
            window,
            clipboard,
            (is_right_click, chrome_press),
            (clicked_tab, &layout, mouse_x),
        );
        true
    }

    fn handle_clicked_tab_action(
        &mut self,
        window: &terminal_window::window::Window,
        clipboard: &mut Clipboard,
        click: (bool, Option<ChromePress>),
        hit: (usize, &TabStripLayout, f32),
    ) {
        let (is_right_click, chrome_press) = click;
        let (clicked_tab, layout, mouse_x) = hit;
        #[cfg(target_os = "macos")]
        if !is_right_click && self.modifiers.state().super_key() {
            if self.allow_manual_dragging {
                self.start_window_drag(window);
            }
            return;
        }
        if is_right_click || self.modifiers.state().control_key() {
            let title = self.context_manager.displayed_title_for_tab(clicked_tab);
            if let Some(ref mut island) = self.renderer.island {
                island.toggle_color_picker(clicked_tab, &title, &mut self.context_manager);
                self.mark_dirty();
            }
            return;
        }
        if self.context_manager.len() == 1 {
            self.on_chrome_press(window, chrome_press);
        } else {
            self.activate_or_close_clicked_tab(clicked_tab, layout, mouse_x, clipboard);
        }
    }

    fn activate_or_close_clicked_tab(
        &mut self,
        clicked_tab: usize,
        layout: &TabStripLayout,
        mouse_x_unscaled: f32,
        clipboard: &mut Clipboard,
    ) {
        if clicked_tab == self.context_manager.current_index()
            && island::close_button_hit(layout, clicked_tab, mouse_x_unscaled)
        {
            self.stop_hint_mode_if_active();
            self.last_close_press = Some((std::time::Instant::now(), mouse_x_unscaled));
            self.close_tab(clipboard);
            return;
        }
        if clicked_tab != self.context_manager.current_index() {
            self.stop_hint_mode_if_active();
            self.cancel_search(clipboard);
            self.clear_selection();
            self.switch_tab_with(|cm| cm.set_current(clicked_tab));
            self.mark_dirty();
        }
        self.dismiss_open_color_picker();
        #[cfg(target_os = "macos")]
        let can_reorder = self.allow_manual_dragging;
        #[cfg(not(target_os = "macos"))]
        let can_reorder = true;
        if self.context_manager.len() > 1 && can_reorder {
            if let Some(ref mut island) = self.renderer.island {
                let tab_left = layout.left_margin + clicked_tab as f32 * layout.tab_width;
                island.start_drag(clicked_tab, mouse_x_unscaled - tab_left, mouse_x_unscaled);
            }
        }
    }
}
