use terminal_backend::clipboard::Clipboard;

use super::Screen;

impl Screen<'_> {
    #[inline]
    pub fn handle_palette_click(&mut self, clipboard: &mut Clipboard) -> bool {
        if !self.renderer.command_palette.is_enabled() {
            return false;
        }
        let scale = self.sugarloaf.scale_factor();
        let win_w = self.sugarloaf.window_size().width;
        let (mx, my) = (self.mouse.x as f32 / scale, self.mouse.y as f32 / scale);

        match self.renderer.command_palette.hit_test(mx, my, win_w, scale) {
            Ok(Some(index)) => {
                self.renderer.command_palette.selected_index = index;
                if let Some(action) = self.renderer.command_palette.get_selected_action() {
                    self.renderer.command_palette.set_enabled(false);
                    self.execute_palette_action(action, clipboard);
                }
                self.mark_dirty();
            }
            Ok(None) => {}
            Err(()) => {
                self.renderer.command_palette.set_enabled(false);
                self.mark_dirty();
            }
        }
        true
    }

    #[inline]
    pub fn handle_search_click(&mut self, clipboard: &mut Clipboard) -> bool {
        if !self.renderer.search.is_active() {
            return false;
        }
        let scale = self.sugarloaf.scale_factor();
        let win_w = self.sugarloaf.window_size().width;
        let (mx, my) = (self.mouse.x as f32 / scale, self.mouse.y as f32 / scale);

        match self.renderer.search.hit_test(mx, my, win_w, scale) {
            Ok(Some(action)) => {
                use crate::renderer::search::SearchOverlayAction;
                match action {
                    SearchOverlayAction::Next => {
                        self.advance_search_origin(self.search_state.direction);
                    }
                    SearchOverlayAction::Previous => {
                        self.advance_search_origin(self.search_state.direction.opposite());
                    }
                    SearchOverlayAction::Close => {
                        self.cancel_search(clipboard);
                        self.resize_top_or_bottom_line(self.ctx().len());
                    }
                }
                self.mark_dirty();
                true
            }
            Ok(None) => true,
            Err(()) => false,
        }
    }

    #[inline]
    pub fn handle_assistant_click(&mut self) -> bool {
        if !self.renderer.assistant.is_active() {
            return false;
        }
        let scale = self.sugarloaf.scale_factor();
        let win_w = self.sugarloaf.window_size().width;
        let (mx, my) = (self.mouse.x as f32 / scale, self.mouse.y as f32 / scale);

        match self.renderer.assistant.hit_test(mx, my, win_w, scale) {
            Ok(Some(action)) => {
                use crate::renderer::assistant::AssistantOverlayAction;
                match action {
                    AssistantOverlayAction::Close => self.renderer.assistant.clear(),
                    AssistantOverlayAction::OpenDocs => Self::open_docs_url(),
                }
                self.mark_dirty();
            }
            Ok(None) => {}
            Err(()) => {
                self.renderer.assistant.clear();
                self.mark_dirty();
            }
        }
        true
    }

    fn open_docs_url() {
        let url = "https://terminal.com/docs/config";
        #[cfg(target_os = "macos")]
        let _ = std::process::Command::new("open").arg(url).spawn();
        #[cfg(not(any(target_os = "macos", windows)))]
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
        #[cfg(windows)]
        super::hint_exec::shell_execute_open(url);
    }
}
