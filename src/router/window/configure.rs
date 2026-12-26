use terminal_backend::config::Config;
use terminal_window::window::{CursorIcon, ImePurpose, Window};

#[cfg(target_os = "macos")]
fn configure_macos_ime_and_alt(winit_window: &Window, config: &Config) {
    use terminal_window::keyboard::ModifiersState;
    use terminal_window::platform::macos::{OptionAsAlt, WindowExtMacOS};

    match config.option_as_alt.to_lowercase().as_str() {
        "both" => winit_window.set_option_as_alt(OptionAsAlt::Both),
        "left" => winit_window.set_option_as_alt(OptionAsAlt::OnlyLeft),
        "right" => winit_window.set_option_as_alt(OptionAsAlt::OnlyRight),
        _ => {}
    }

    let mut mask = ModifiersState::empty();
    for name in &config.keyboard.forward_to_ime_modifier_mask {
        match name.to_lowercase().as_str() {
            "shift" => mask |= ModifiersState::SHIFT,
            "ctrl" | "control" => mask |= ModifiersState::CONTROL,
            "alt" | "option" => mask |= ModifiersState::ALT,
            "super" | "cmd" | "command" => mask |= ModifiersState::SUPER,
            other => {
                log::warn!("ignoring unknown forward-to-ime-modifier-mask value: {other:?}")
            }
        }
    }
    winit_window.set_forward_to_ime_modifier_mask(mask);
}

#[cfg(target_os = "macos")]
fn configure_macos_appearance(winit_window: &Window, config: &Config) {
    use terminal_window::platform::macos::WindowExtMacOS;

    let bg_color = config.colors.background.1;
    winit_window.set_background_color(
        bg_color.r,
        bg_color.g,
        bg_color.b,
        config.window.opacity as f64,
    );

    if !config.window.macos_use_shadow {
        winit_window.set_has_shadow(false);
    }
}

#[cfg(target_os = "windows")]
fn configure_windows_corners(winit_window: &Window, config: &Config) {
    use terminal_backend::config::window::WindowsCornerPreference;
    use terminal_window::platform::windows::{CornerPreference, WindowExtWindows};

    if let Some(pref) = &config.window.windows_corner_preference {
        let preference = match pref {
            WindowsCornerPreference::Default => CornerPreference::Default,
            WindowsCornerPreference::DoNotRound => CornerPreference::DoNotRound,
            WindowsCornerPreference::Round => CornerPreference::Round,
            WindowsCornerPreference::RoundSmall => CornerPreference::RoundSmall,
        };
        winit_window.set_corner_preference(preference);
    }
}

pub fn configure_window(winit_window: &Window, config: &Config) {
    if config.effects.custom_mouse_cursor {
        winit_window.set_cursor_visible(false);
    } else {
        winit_window.set_cursor_visible(true);
        winit_window.set_cursor(CursorIcon::Text);
    }

    winit_window.set_ime_purpose(ImePurpose::Terminal);
    winit_window.set_ime_allowed(true);

    #[cfg(target_os = "macos")]
    configure_macos_ime_and_alt(winit_window, config);

    winit_window.set_transparent(config.window.opacity < 1.);

    #[cfg(target_os = "macos")]
    configure_macos_appearance(winit_window, config);

    #[cfg(target_os = "windows")]
    configure_windows_corners(winit_window, config);

    if let Some(title) = &config.title.placeholder {
        winit_window.set_title(title);
    }

    #[cfg(target_os = "macos")]
    {
        use terminal_window::platform::macos::WindowExtMacOS;
        winit_window.set_glass_opacity(config.window.opacity as f64);
    }

    winit_window.set_blur(config.window.blur.into());
}
