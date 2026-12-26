use super::create_temporary_config;
use crate::config::window;

#[test]
fn test_window_colorspace() {
    let result = create_temporary_config(
        "window-colorspace",
        "[window]\ncolorspace = \"display-p3\"",
    );
    assert_eq!(result.window.colorspace, window::Colorspace::DisplayP3);
}

#[test]
fn test_window_colorspace_default() {
    let result = create_temporary_config(
        "window-colorspace-default",
        "[window]\nwidth = 800\nheight = 600",
    );
    assert_eq!(result.window.colorspace, window::Colorspace::Srgb);
}

#[test]
fn test_scrollback_compression() {
    let on = create_temporary_config("compression-default", "");
    assert!(on.scrollback_compression);
    let off = create_temporary_config("compression-off", "scrollback-compression = false");
    assert!(!off.scrollback_compression);
}

#[test]
fn test_scrollback_history_limit() {
    let default = create_temporary_config("scrollback-default", "[window]\nwidth = 800");
    assert_eq!(default.scrollback_history_limit, 10_000);

    let custom =
        create_temporary_config("scrollback-custom", "scrollback-history-limit = 50000");
    assert_eq!(custom.scrollback_history_limit, 50_000);

    let zero = create_temporary_config("scrollback-zero", "scrollback-history-limit = 0");
    assert_eq!(zero.scrollback_history_limit, 0);
}

#[test]
fn test_window_quake_config() {
    let custom = create_temporary_config(
        "window-quake",
        "[window]\nquake-width-percentage = 0.8\nquake-height-percentage = 0.5",
    );
    assert_eq!(custom.window.quake_width_percentage, 0.8);
    assert_eq!(custom.window.quake_height_percentage, 0.5);

    let defaults =
        create_temporary_config("window-quake-defaults", "[window]\nwidth = 800");
    assert_eq!(defaults.window.quake_width_percentage, 1.0);
    assert_eq!(defaults.window.quake_height_percentage, 0.4);
}
