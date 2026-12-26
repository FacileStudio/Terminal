mod colors;
mod loading;
mod options;
mod platform;
mod shell_scroll;
mod window_scrollback;

use crate::config::colors::defaults;
use crate::config::Config;
use std::io::Write;
use std::path::PathBuf;

pub(super) fn tmp_dir() -> PathBuf {
    std::env::temp_dir()
}

pub(super) fn create_temporary_config(prefix: &str, toml_str: &str) -> Config {
    let file_name = tmp_dir().join(format!("test-rio-{prefix}-config.toml"));
    let mut file = std::fs::File::create(&file_name).unwrap();
    writeln!(file, "{toml_str}").unwrap();

    match Config::load_from_path_without_fallback(&file_name) {
        Ok(config) => config,
        Err(e) => panic!("{e}"),
    }
}

pub(super) fn create_temporary_theme(theme: &str, toml_str: &str) {
    let file_name = tmp_dir().join(theme).with_extension("toml");
    let mut file = std::fs::File::create(file_name).unwrap();
    writeln!(file, "{toml_str}").unwrap();
}

pub(super) fn assert_default_colors(config: &Config) {
    assert_eq!(config.colors.background, defaults::background());
    assert_eq!(config.colors.foreground, defaults::foreground());
    assert_eq!(config.colors.tabs_active, defaults::tabs_active());
    assert_eq!(config.colors.cursor, defaults::cursor());
}
