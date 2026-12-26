use crate::config::paths::{config_dir_path, config_file_path};
use crate::config::theme::{AdaptiveColors, AdaptiveTheme, Theme};
use crate::config::{palette, Config, ConfigError};
use log::warn;
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;

fn load_theme(path: &Path) -> Result<Theme, String> {
    if !path.exists() {
        return Err(String::from("filepath does not exist"));
    }
    let content = std::fs::read_to_string(path)
        .map_err(|err| format!("error reading: {err}"))?;
    toml::from_str::<Theme>(&content).map_err(|err| format!("error parsing: {err:?}"))
}

fn load_theme_by_name(theme_dir: &Path, name: &str) -> Result<Theme, String> {
    let path = theme_dir.join(name).with_extension("toml");
    if path.exists() {
        return load_theme(&path);
    }
    let system_path = Path::new("/etc/flux/terminal/themes")
        .join(name)
        .with_extension("toml");
    if system_path.exists() {
        return load_theme(&system_path);
    }
    if name == "palette" {
        return palette::load_palette_theme();
    }
    Err(String::from("filepath does not exist"))
}

fn load_adaptive_colors(
    adaptive: &AdaptiveTheme,
    theme_dir: &Path,
    use_system_lookup: bool,
) -> Result<AdaptiveColors, String> {
    let resolve = |name: &str, label: &str| {
        let res = if use_system_lookup {
            load_theme_by_name(theme_dir, name)
        } else {
            load_theme(&theme_dir.join(name).with_extension("toml"))
        };
        res.inspect_err(|_| warn!("failed to load {label} theme: {name}"))
            .map(|theme| theme.colors)
    };

    let light = resolve(&adaptive.light, "light")?;
    let dark = resolve(&adaptive.dark, "dark")?;
    Ok(AdaptiveColors {
        light: Some(light),
        dark: Some(dark),
    })
}

fn apply_themes(decoded: &mut Config, theme_dir: &Path, use_system_lookup: bool) {
    if !decoded.theme.is_empty() {
        let res = if use_system_lookup {
            load_theme_by_name(theme_dir, &decoded.theme)
        } else {
            load_theme(&theme_dir.join(&decoded.theme).with_extension("toml"))
        };
        match res {
            Ok(loaded) => decoded.colors = loaded.colors,
            Err(err) => warn!("failed to load theme {}: {err}", decoded.theme),
        }
    }

    if let Some(adaptive) = &decoded.adaptive_theme {
        match load_adaptive_colors(adaptive, theme_dir, use_system_lookup) {
            Ok(colors) => decoded.adaptive_colors = Some(colors),
            Err(err) => warn!("failed to load adaptive theme: {err}"),
        }
    }
}

impl Config {
    #[cfg(test)]
    pub(crate) fn load_from_path(path: &PathBuf) -> Self {
        if !path.exists() {
            return Config::default();
        }
        let content = std::fs::read_to_string(path).unwrap();
        toml::from_str(&content).unwrap_or_else(|_| Config::default())
    }

    #[cfg(test)]
    pub(crate) fn load_from_path_without_fallback(
        path: &PathBuf,
    ) -> Result<Self, String> {
        if !path.exists() {
            return Err(String::from("filepath does not exist"));
        }
        let content = std::fs::read_to_string(path).unwrap();
        let mut decoded = toml::from_str::<Config>(&content)
            .map_err(|err| format!("error parsing: {err:?}"))?;
        apply_themes(&mut decoded, &std::env::temp_dir(), false);
        Ok(decoded)
    }

    pub fn load() -> Self {
        let path = config_file_path();
        if !path.exists() {
            return Config::default();
        }
        let content = std::fs::read_to_string(path).unwrap();
        let mut decoded = match toml::from_str::<Config>(&content) {
            Ok(decoded) => decoded,
            Err(err) => {
                warn!("failure to parse config file, falling back to default...\n{err:?}");
                return Config::default();
            }
        };
        apply_themes(&mut decoded, &config_dir_path().join("themes"), true);
        decoded
    }

    pub fn try_load() -> Result<Self, ConfigError> {
        let path = config_file_path();
        if !path.exists() {
            return Err(ConfigError::PathNotFound);
        }
        let content = std::fs::read_to_string(path)
            .map_err(|err| ConfigError::ErrLoadingConfig(err.to_string()))?;
        let mut decoded = toml::from_str::<Config>(&content)
            .map_err(|err| ConfigError::ErrLoadingConfig(err.to_string()))?;
        apply_themes(&mut decoded, &config_dir_path().join("themes"), true);
        Ok(decoded)
    }
}
