use super::{assert_default_colors, create_temporary_config, tmp_dir};
use crate::config::bindings::Bindings;
use crate::config::colors::Colors;
use crate::config::command_finished::{NotifyOnCommandFinish, NotifyWhen};
use crate::config::defaults::*;
use crate::config::{renderer, Config, Developer};
use std::io::Write;
use sugarloaf::font::fonts::SugarloafFonts;

#[test]
fn test_filepath_does_not_exist_without_fallback() {
    let should_fail = Config::load_from_path_without_fallback(
        &tmp_dir().join("it-should-never-exist"),
    );
    assert!(should_fail.is_err());
}

#[test]
fn test_filepath_does_not_exist_with_fallback() {
    let config = Config::load_from_path(&tmp_dir().join("it-should-never-exist"));
    assert_eq!(config.theme, String::default());
    assert_eq!(config.cursor.shape, default_cursor());
}

#[test]
fn test_empty_config_file() {
    let result = create_temporary_config("empty", "");
    assert!(!result.renderer.disable_unfocused_render);
    assert_eq!(result.fonts, SugarloafFonts::default());
    assert_eq!(result.theme, String::default());
    assert_eq!(result.colors, Colors::default());
    assert_eq!(result.developer.log_level, default_log_level());
    assert!(!result.developer.enable_fps_counter);
}

#[test]
fn test_if_explicit_defaults_match() {
    let result = create_temporary_config("defaults", &default_config_file_content());
    assert!(result.env_vars.is_empty());
    assert_eq!(result.cursor.shape, default_cursor());
    assert_eq!(result.theme, String::default());
    assert_eq!(result.fonts, SugarloafFonts::default());
    assert_eq!(result.shell, default_shell());
    assert!(!result.renderer.disable_unfocused_render);
    assert_eq!(result.use_fork, default_use_fork());
    assert_eq!(result.line_height, default_line_height());
    assert_eq!(result.colors, Colors::default());
    assert_eq!(result.developer, Developer::default());
    assert_eq!(result.bindings, Bindings::default());
}

#[test]
fn test_invalid_config_file() {
    let toml_str = "Performance = 2\nwidth = \"big\"\nheight = \"small\"\n";
    let file_name = tmp_dir()
        .join("test-rio-invalid-config")
        .with_extension("toml");
    let mut file = std::fs::File::create(&file_name).unwrap();
    writeln!(file, "{toml_str}").unwrap();

    let result = Config::load_from_path(&file_name);
    assert_eq!(result.fonts, SugarloafFonts::default());
    assert_eq!(result.theme, String::default());
    assert_default_colors(&result);
}

#[test]
fn test_notify_on_command_finish_section() {
    let config: Config = toml::from_str("").unwrap();
    assert_eq!(
        config.notify_on_command_finish,
        NotifyOnCommandFinish {
            when: NotifyWhen::Never,
            bell: true,
            notify: false,
            after: 5000,
        }
    );

    let config: Config = toml::from_str(
        "[notify-on-command-finish]\nwhen = \"unfocused\"\nnotify = true\nafter = 250\n",
    )
    .unwrap();
    assert_eq!(
        config.notify_on_command_finish,
        NotifyOnCommandFinish {
            when: NotifyWhen::Unfocused,
            bell: true,
            notify: true,
            after: 250,
        }
    );
}

#[test]
fn test_change_config_renderer() {
    let result = create_temporary_config(
        "change-performance",
        "[renderer]\nperformance = \"Low\"\nbackend = \"Vulkan\"\n",
    );
    assert_eq!(result.renderer.backend, renderer::Backend::Vulkan);
    assert_eq!(result.fonts, SugarloafFonts::default());
    assert_eq!(result.theme, String::default());
    assert_default_colors(&result);
}

#[test]
fn test_change_config_renderer_occlusion() {
    let result = create_temporary_config(
        "change-renderer-occlusion",
        "[renderer]\ndisable-occluded-render = false\n",
    );
    assert!(!result.renderer.disable_occluded_render);
    assert_eq!(result.fonts, SugarloafFonts::default());
    assert_eq!(result.theme, String::default());
    assert_default_colors(&result);
}
