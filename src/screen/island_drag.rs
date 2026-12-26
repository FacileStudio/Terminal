#[cfg(target_os = "macos")]
use terminal_window::event::ElementState;

use super::Screen;

impl Screen<'_> {
    #[cfg(target_os = "macos")]
    pub fn start_window_drag(&mut self, window: &terminal_window::window::Window) {
        self.mouse.left_button_state = ElementState::Released;
        let _ = window.drag_window();
    }

    fn cancel_island_drag(&mut self) {
        if let Some(island) = &mut self.renderer.island {
            island.cancel_drag();
        }
    }

    pub fn handle_tab_drag_move(&mut self, x_unscaled: f32) {
        let num_tabs = self.context_manager.len();
        if num_tabs < 2 {
            self.cancel_island_drag();
            return;
        }
        let layout = self.island_tab_layout(num_tabs);
        let Some((drag_idx, center)) = self.renderer.island.as_mut().and_then(|island| {
            island
                .update_drag(x_unscaled)
                .then(|| island.drag_index().zip(island.drag_center(&layout)))
                .flatten()
        }) else {
            return;
        };
        let old_index = self.context_manager.current_index();
        if drag_idx != old_index {
            self.cancel_island_drag();
            self.mark_dirty();
            return;
        }
        let target = (((center - layout.left_margin) / layout.tab_width) as usize)
            .min(num_tabs - 1);
        if target != old_index {
            let (_, new_index) = self.switch_tab_with(|cm| cm.move_current_tab_to(target));
            if let Some(ref mut island) = self.renderer.island {
                island.remap_tab_move(old_index, new_index, layout.tab_width);
            }
        }
        self.mark_dirty();
    }

    pub fn handle_tab_drag_release(&mut self) -> bool {
        let layout = self.island_tab_layout(self.context_manager.len());
        let Some(ref mut island) = self.renderer.island else {
            return false;
        };
        let started = island.drag_index().is_some();
        island.end_drag(&layout);
        if started {
            self.mark_dirty();
        }
        started
    }
}
