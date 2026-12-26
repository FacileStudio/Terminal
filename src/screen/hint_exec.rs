use core::fmt::Debug;
use std::ffi::OsStr;
use terminal_backend::clipboard::Clipboard;
use terminal_window::window::CursorIcon;

use super::Screen;

impl Screen<'_> {
    #[inline]
    pub fn has_highlighted_hint(&self) -> bool {
        self.highlighted_hint().is_some()
    }

    pub fn highlighted_hint(&self) -> Option<&crate::hints::HintMatch> {
        self.context_manager
            .current()
            .renderable_content
            .highlighted_hint
            .as_ref()
    }

    #[inline]
    pub fn mouse_cursor_icon(&self) -> CursorIcon {
        if self.has_highlighted_hint() {
            CursorIcon::Pointer
        } else if !self.modifiers.state().shift_key() && self.mouse_mode() {
            CursorIcon::Default
        } else {
            CursorIcon::Text
        }
    }

    #[inline]
    pub fn open_latched_hint(
        &mut self,
        latched: crate::hints::HintMatch,
        clipboard: &mut Clipboard,
    ) {
        self.clear_highlighted_hint();
        self.execute_hint_action(&latched, clipboard);
    }

    pub(super) fn open_with_default_handler(&self, target: &str) {
        #[cfg(not(target_os = "macos"))]
        self.exec("xdg-open", [target]);

        #[cfg(target_os = "macos")]
        self.exec("open", [target]);
    }

    pub fn exec<I, S>(&self, program: &str, args: I)
    where
        I: IntoIterator<Item = S> + Debug + Copy,
        S: AsRef<OsStr>,
    {
        let main_fd = *self.ctx().current().main_fd;
        let shell_pid = &self.ctx().current().shell_pid;
        let res = teletypewriter::spawn_daemon(program, args, main_fd, *shell_pid);

        match res {
            Ok(_) => log::debug!("Launched {} with args {:?}", program, args),
            Err(_) => log::warn!("Unable to launch {} with args {:?}", program, args),
        }
    }
}
