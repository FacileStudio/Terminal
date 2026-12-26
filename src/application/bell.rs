use terminal_window::notification::Notification;

use super::Application;

pub(super) fn format_duration(duration: std::time::Duration) -> String {
    use std::fmt::Write as _;

    const MS_PER_DAY: u128 = 24 * 60 * 60 * 1000;
    const UNITS: [(&str, u128); 7] = [
        ("y", 365 * MS_PER_DAY),
        ("w", 7 * MS_PER_DAY),
        ("d", MS_PER_DAY),
        ("h", 60 * 60 * 1000),
        ("m", 60 * 1000),
        ("s", 1000),
        ("ms", 1),
    ];

    let mut left = (duration.as_nanos() + 500_000) / 1_000_000;
    let mut out = String::new();
    for (name, factor) in UNITS {
        if left >= factor {
            if !out.is_empty() {
                out.push(' ');
            }
            let _ = write!(out, "{}{name}", left / factor);
            left %= factor;
        }
    }
    if out.is_empty() {
        out.push_str("0ms");
    }
    out
}

impl Application<'_> {
    pub(super) fn handle_audio_bell(&mut self) {
        #[cfg(target_os = "macos")]
        unsafe {
            #[link(name = "AppKit", kind = "framework")]
            extern "C" {
                fn NSBeep();
            }
            NSBeep();
        }

        #[cfg(target_os = "windows")]
        unsafe {
            windows_sys::Win32::System::Diagnostics::Debug::MessageBeep(0x00000000);
        }

        #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
        super::audio::play_unix_bell();
    }

    pub(super) fn handle_desktop_notification(&self, title: &str, body: &str) {
        let title = if title.is_empty() { "Terminal" } else { title };
        Notification::new(title)
            .with_body(body)
            .with_app_name("Terminal")
            .with_icon("terminal")
            .show();
    }

    pub(super) fn ring_bell(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        route_id: usize,
    ) {
        if self.config.bell.audio {
            self.handle_audio_bell();
        }
        if self.config.bell.tab_indicator {
            if let Some(route) = self.router.routes.get_mut(&window_id) {
                if route.window.screen.context_manager.ring_bell(route_id) {
                    route.request_overlay_redraw();
                }
            }
        }
    }

    pub(super) fn handle_command_finished(
        &mut self,
        window_id: terminal_backend::event::WindowId,
        route_id: usize,
        exit_status: Option<i32>,
        duration: std::time::Duration,
    ) {
        use terminal_backend::config::command_finished::NotifyWhen;

        let config = self.config.notify_on_command_finish;
        let too_short = duration <= std::time::Duration::from_millis(config.after);
        if config.when == NotifyWhen::Never || too_short {
            return;
        }
        let Some(route) = self.router.routes.get_mut(&window_id) else {
            return;
        };
        let manager = &mut route.window.screen.context_manager;
        let focused = route.window.is_focused && manager.current_route() == route_id;
        let skip = manager.tab_index_for_route(route_id).is_none()
            || (config.when == NotifyWhen::Unfocused && focused);
        if skip {
            return;
        }
        if config.bell {
            self.ring_bell(window_id, route_id);
        }
        if config.notify {
            let (title, body) = format_command_finished(exit_status, duration);
            self.handle_desktop_notification(title, &body);
        }
    }
}

fn format_command_finished(
    exit_status: Option<i32>,
    duration: std::time::Duration,
) -> (&'static str, String) {
    let took = format_duration(duration);
    match exit_status {
        None => ("Command Finished", format!("Command took {took}.")),
        Some(0) => (
            "Command Succeeded",
            format!("Command took {took} and exited with code 0."),
        ),
        Some(code) => (
            "Command Failed",
            format!("Command took {took} and exited with code {code}."),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::format_duration;
    use std::time::Duration;

    #[test]
    fn durations_list_their_non_zero_units() {
        assert_eq!(format_duration(Duration::from_millis(3_240)), "3s 240ms");
        assert_eq!(format_duration(Duration::from_secs(59)), "59s");
        assert_eq!(format_duration(Duration::from_millis(59_970)), "59s 970ms");
        assert_eq!(format_duration(Duration::from_secs(123)), "2m 3s");
        assert_eq!(format_duration(Duration::from_secs(7_323)), "2h 2m 3s");
        assert_eq!(
            format_duration(Duration::from_millis(7_323_417)),
            "2h 2m 3s 417ms"
        );
        assert_eq!(format_duration(Duration::from_secs(3_603)), "1h 3s");
        assert_eq!(format_duration(Duration::from_secs(2 * 86_400)), "2d");
        assert_eq!(format_duration(Duration::from_micros(1_000_500)), "1s 1ms");
        assert_eq!(format_duration(Duration::from_micros(400)), "0ms");
    }
}
