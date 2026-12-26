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
        #[cfg(not(any(target_os = "macos", windows)))]
        self.exec("xdg-open", [target]);

        #[cfg(target_os = "macos")]
        self.exec("open", [target]);

        #[cfg(windows)]
        shell_execute_open(target);
    }

    pub fn exec<I, S>(&self, program: &str, args: I)
    where
        I: IntoIterator<Item = S> + Debug + Copy,
        S: AsRef<OsStr>,
    {
        #[cfg(unix)]
        let res = {
            let main_fd = *self.ctx().current().main_fd;
            let shell_pid = &self.ctx().current().shell_pid;
            teletypewriter::spawn_daemon(program, args, main_fd, *shell_pid)
        };
        #[cfg(windows)]
        let res = teletypewriter::spawn_daemon(program, args);

        match res {
            Ok(_) => log::debug!("Launched {} with args {:?}", program, args),
            Err(_) => log::warn!("Unable to launch {} with args {:?}", program, args),
        }
    }
}

#[cfg(windows)]
pub(super) fn shell_execute_open(target: &str) {
    use std::os::windows::ffi::OsStrExt;
    let wide_target: Vec<u16> = OsStr::new(target)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let operation: Vec<u16> = "open\0".encode_utf16().collect();
    let result = unsafe {
        windows_sys::Win32::UI::Shell::ShellExecuteW(
            std::ptr::null_mut(),
            operation.as_ptr(),
            wide_target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL,
        )
    };
    let code = result as isize;
    if code <= 32 {
        log::warn!("ShellExecuteW could not open {target}: code {code}");
    }
}
