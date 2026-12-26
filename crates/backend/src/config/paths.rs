use crate::config::defaults::default_config_file_content;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

#[cfg(target_os = "macos")]
#[inline]
pub fn config_dir_path() -> PathBuf {
    std::env::var("TERMINAL_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or(dirs::home_dir().unwrap().join(".config").join("terminal"))
}

#[cfg(not(target_os = "macos"))]
#[inline]
pub fn config_dir_path() -> PathBuf {
    std::env::var("TERMINAL_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or(
            std::env::var("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .unwrap_or(dirs::home_dir().unwrap().join(".config"))
                .join("terminal"),
        )
}

#[inline]
pub fn config_file_path() -> PathBuf {
    config_dir_path().join("config.toml")
}

#[inline]
pub fn config_file_content() -> String {
    default_config_file_content()
}

fn ensure_default_config_dir() {
    let default_dir_path = config_dir_path();
    match std::fs::create_dir_all(&default_dir_path) {
        Ok(_) => log::info!("configuration path created {}", default_dir_path.display()),
        Err(err) => log::error!("could not create config directory: {err}"),
    }
}

#[inline]
pub fn create_config_file(path: Option<PathBuf>) {
    let target = path.clone().unwrap_or_else(config_file_path);
    if target.exists() {
        log::info!("configuration file already exists at {}", target.display());
        return;
    }

    if path.is_none() {
        ensure_default_config_dir();
    }

    match File::create(&target) {
        Err(err) => {
            log::error!("could not create config file {}: {err}", target.display());
        }
        Ok(mut created_file) => {
            log::info!("configuration file created {}", target.display());
            if let Err(err) = writeln!(created_file, "{}", config_file_content()) {
                log::error!("could not update config file with defaults: {err}");
            }
        }
    }
}
