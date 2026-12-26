use super::{assert_default_colors, create_temporary_config};
use crate::ansi::CursorShape;
use crate::config::colors::defaults;
use crate::config::defaults::default_cursor;
use crate::config::{renderer, Config};
use sugarloaf::font::fonts::{parse_unicode, SugarloafFonts};

#[test]
fn test_change_config_environment_variables() {
    let result = create_temporary_config("change-env-vars", "env-vars = ['A=5', 'B=8']");
    assert_eq!(result.env_vars, [String::from("A=5"), String::from("B=8")]);
    assert_eq!(result.cursor.shape, default_cursor());
    assert_eq!(result.fonts, SugarloafFonts::default());
    assert_eq!(result.theme, String::default());
    assert_default_colors(&result);
    assert_eq!(
        result.colors.selection_background,
        defaults::selection_background()
    );
    assert_eq!(
        result.colors.selection_foreground,
        defaults::selection_foreground()
    );
}

#[test]
fn test_change_config_cursor_and_option_as_alt() {
    let cursor = create_temporary_config("change-cursor", "[cursor]\nshape = 'underline'");
    assert_eq!(cursor.cursor.shape, CursorShape::Underline);
    assert_default_colors(&cursor);

    let alt = create_temporary_config("change-option-as-alt", "option-as-alt = 'Both'");
    assert_eq!(alt.option_as_alt, "Both");
    assert_default_colors(&alt);

    let dims = create_temporary_config("change-width-height", "width = 400\nheight = 500");
    assert_eq!(dims.fonts, SugarloafFonts::default());
    assert_default_colors(&dims);
}

#[test]
fn test_change_bindings() {
    let result = create_temporary_config(
        "change-key-bindings",
        "[bindings]\nkeys = [{ key = 'Q', with = 'super', action = 'Quit' }]",
    );
    assert_eq!(result.fonts, SugarloafFonts::default());
    assert_eq!(result.theme, String::default());
    assert_eq!(result.bindings.keys[0].key, "Q");
    assert_eq!(result.bindings.keys[0].with, "super");
    assert_eq!(result.bindings.keys[0].action, "Quit");
    assert!(result.bindings.keys[0].esc.is_empty());
}

const STYLE_TOML: &str = r#"
    font-size = 14.0
    line-height = 2.0
    margin = [0]
    [renderer]
    performance = "Low"
    [window]
    opacity = 0.5
    [window.background-image]
    path = "my-image-path.png"
    [fonts]
    size = 14.0
    cursor-shaping-break = false
"#;

#[test]
fn test_change_style() {
    let result = create_temporary_config("change-style", STYLE_TOML);
    assert_eq!(result.fonts.size, 14.0);
    assert!(!result.fonts.cursor_shaping_break);
    assert!(Config::default().fonts.cursor_shaping_break);
    assert_eq!(result.line_height, 2.0);
    assert_eq!(
        (result.margin.top, result.margin.bottom, result.margin.left, result.margin.right),
        (0.0, 0.0, 0.0, 0.0)
    );
    assert_eq!(result.window.opacity, 0.5);
    assert_eq!(
        result.window.background_image,
        Some(sugarloaf::ImageProperties {
            path: String::from("my-image-path.png"),
            ..sugarloaf::ImageProperties::default()
        })
    );
    assert_default_colors(&result);
}

#[test]
fn test_use_fork() {
    let result = create_temporary_config(
        "change-use-fork",
        "use-fork = true\n[renderer]\ndisable-unfocused-render = true\nperformance = \"Low\"",
    );
    assert!(result.renderer.disable_unfocused_render);
    assert!(result.use_fork);
    assert_default_colors(&result);
}

#[test]
fn test_change_developer_and_performance() {
    let result = create_temporary_config(
        "change-developer",
        "[renderer]\nperformance = \"Low\"\nbackend = \"Webgpu\"\n[developer]\nenable-fps-counter = true\nlog-level = \"INFO\"",
    );
    assert_eq!(result.renderer.backend, renderer::Backend::Webgpu);
    assert_eq!(result.developer.log_level, "INFO");
    assert!(result.developer.enable_fps_counter);
    assert_default_colors(&result);
}

#[test]
fn test_symbol_map() {
    let result = create_temporary_config(
        "symbol-map",
        r#"
            fonts.symbol-map = [
                { start = "2297", end = "2299", font-family = "PowerlineSymbols" },
                { start = "E0C0", end = "E0C7", font-family = "Cascadia Code NF" },
            ]
        "#,
    );
    let symbol_map = result.fonts.symbol_map.unwrap();
    assert_eq!(symbol_map.len(), 2);
    assert_eq!(symbol_map[0].font_family, "PowerlineSymbols");
    assert_eq!(parse_unicode(&symbol_map[0].start), Some('\u{2297}'));
    assert_eq!(parse_unicode(&symbol_map[0].end), Some('\u{2299}'));
    assert_eq!(symbol_map[1].font_family, "Cascadia Code NF");
    assert_eq!(parse_unicode(&symbol_map[1].start), Some('\u{E0C0}'));
    assert_eq!(parse_unicode(&symbol_map[1].end), Some('\u{E0C7}'));
}
