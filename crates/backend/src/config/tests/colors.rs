use super::{assert_default_colors, create_temporary_config, create_temporary_theme};
use crate::config::colors::{defaults, hex_to_color_arr, hex_to_color_wgpu};
use sugarloaf::font::fonts::SugarloafFonts;

#[test]
fn test_change_theme() {
    let result = create_temporary_config("change-theme", "theme = \"lucario\"");
    assert_eq!(result.fonts, SugarloafFonts::default());
    assert_eq!(result.theme, "lucario");
    assert_default_colors(&result);
}

#[test]
fn test_change_theme_with_colors_overwrite() {
    create_temporary_theme(
        "lucario-with-colors",
        "[colors]\nbackground = '#2B3E50'\nforeground = '#F8F8F2'",
    );

    let result = create_temporary_config(
        "change-theme-with-colors",
        "theme = \"lucario-with-colors\"\n[colors]\nbackground = '#333333'\nforeground = '#333333'",
    );
    assert_eq!(result.colors.tabs_active, defaults::tabs_active());
    assert_eq!(result.colors.cursor, defaults::cursor());
    assert_eq!(result.colors.foreground, hex_to_color_arr("#F8F8F2"));
    assert_eq!(result.colors.background.0, hex_to_color_arr("#2B3E50"));
}

#[test]
fn test_change_one_color() {
    let result =
        create_temporary_config("change-one-color", "[colors]\nforeground = '#000000'");
    assert_eq!(result.colors.background, defaults::background());
    assert_eq!(result.colors.foreground, [0.0, 0.0, 0.0, 1.0]);
    assert_eq!(result.colors.tabs_active, defaults::tabs_active());
    assert_eq!(result.colors.cursor, defaults::cursor());
}

const FULL_COLORS_TOML: &str = r#"
[colors]
background = '#2B3E50'
tabs-active = '#E6DB74'
selection-background = '#111111'
selection-foreground = '#222222'
foreground = '#F8F8F2'
cursor = '#E6DB74'
black = '#FFFFFF'
blue = '#030303'
cyan = '#030303'
green = '#030303'
magenta = '#030303'
red = '#030303'
tabs = '#030303'
white = '#000000'
yellow = '#030303'
dim-black = '#030303'
dim-blue = '#030303'
dim-cyan = '#030303'
dim-foreground = '#030303'
dim-green = '#030303'
dim-magenta = '#030303'
dim-red = '#030303'
dim-white = '#030303'
dim-yellow = '#030303'
light-black = '#030303'
light-blue = '#030303'
light-cyan = '#030303'
light-foreground = '#030303'
light-green = '#030303'
light-magenta = '#030303'
light-red = '#030303'
light-white = '#030303'
light-yellow = '#030303'
"#;

#[test]
fn test_change_colors() {
    let c = create_temporary_config("change-colors", FULL_COLORS_TOML).colors;
    assert_eq!(c.background.0, hex_to_color_arr("#2B3E50"));
    assert_eq!(c.background.1, hex_to_color_wgpu("#2B3E50"));
    let expected = [
        (c.cursor, "#E6DB74"),
        (c.foreground, "#F8F8F2"),
        (c.tabs_active, "#E6DB74"),
        (c.black, "#FFFFFF"),
        (c.blue, "#030303"),
        (c.cyan, "#030303"),
        (c.green, "#030303"),
        (c.magenta, "#030303"),
        (c.red, "#030303"),
        (c.tabs, "#030303"),
        (c.white, "#000000"),
        (c.yellow, "#030303"),
        (c.selection_background, "#111111"),
        (c.selection_foreground, "#222222"),
    ];
    for (actual, hex) in expected {
        assert_eq!(actual, hex_to_color_arr(hex));
    }
}

#[test]
fn test_invalid_adaptive_theme_preserves_config() {
    let result = create_temporary_config(
        "invalid-adaptive-theme",
        "[renderer]\nbackend = \"Vulkan\"\n\n[adaptive-theme]\nlight = \"does-not-exist-light\"\ndark = \"does-not-exist-dark\"\n",
    );
    assert_eq!(
        result.renderer.backend,
        crate::config::renderer::Backend::Vulkan
    );
    assert!(result.adaptive_colors.is_none());
    assert_default_colors(&result);
}
