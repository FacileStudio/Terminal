mod application;
mod bindings;
mod cli;
mod constants;
mod context;
mod editor_open;
mod global_hotkey;
mod hints;
mod ime;
mod layout;
mod logger;
mod messenger;
mod mouse;
mod platform;
#[cfg(unix)]
mod quake_ipc;
mod renderer;
mod router;
mod scheduler;
mod screen;
mod shell_integration;
mod watcher;

use clap::Parser;
use log::LevelFilter;
use std::path::PathBuf;
use std::str::FromStr;
use terminal_backend::config::{config_dir_path, Config, ConfigError};
use terminal_backend::event::EventPayload;
use terminal_backend::{ansi, crosswords, event, performer, selection};

const LOG_LEVEL_ENV: &str = "TERMINAL_LOG_LEVEL";

pub fn setup_environment_variables(config: &Config) {
    #[cfg(unix)]
    {
        let terminfo = if teletypewriter::terminfo_exists("xterm-terminal") {
            "xterm-terminal"
        } else {
            "xterm-256color"
        };

        log::info!("terminfo: {terminfo}");
        std::env::set_var("TERM", terminfo);
    }

    std::env::set_var("TERM_PROGRAM", "terminal");
    std::env::set_var("TERM_PROGRAM_VERSION", env!("CARGO_PKG_VERSION"));

    std::env::set_var("COLORTERM", "truecolor");
    std::env::remove_var("DESKTOP_STARTUP_ID");
    std::env::remove_var("XDG_ACTIVATION_TOKEN");
    #[cfg(target_os = "macos")]
    {
        platform::macos::set_locale_environment();
        if std::env::current_dir().is_ok_and(|dir| dir == std::path::Path::new("/")) {
            if let Some(home) = dirs::home_dir() {
                let _ = std::env::set_current_dir(home);
            }
        }
    }

    apply_config_env_vars(&config.env_vars);
}

fn apply_config_env_vars(env_vars: &[String]) {
    for env_config in env_vars {
        let Some((key, val)) = env_config.split_once('=') else {
            continue;
        };
        if !key.is_empty() && !key.contains('\0') && !val.contains('\0') {
            std::env::set_var(key, val);
        }
    }
}

fn parse_level(value: &str) -> Option<LevelFilter> {
    match value.trim() {
        "0" => Some(LevelFilter::Off),
        "1" => Some(LevelFilter::Error),
        "2" => Some(LevelFilter::Warn),
        "3" => Some(LevelFilter::Info),
        "4" => Some(LevelFilter::Debug),
        "5" => Some(LevelFilter::Trace),
        value => LevelFilter::from_str(value).ok(),
    }
}

fn setup_logs_by_filter_level(
    log_level: &str,
    log_file: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut filter_level = parse_level(log_level).unwrap_or(LevelFilter::Off);

    if let Ok(data) = std::env::var(LOG_LEVEL_ENV) {
        if !data.is_empty() {
            filter_level = parse_level(&data).unwrap_or(filter_level);
        }
    }

    let mut log_file_path = PathBuf::new();
    let mut file = None;
    if log_file {
        let log_dir_path = config_dir_path().join("log");
        log_file_path = log_dir_path.join("terminal.log");
        std::fs::create_dir_all(&log_dir_path)?;
        file = Some(std::fs::File::create(&log_file_path)?);
    }
    logger::init(filter_level, file)?;
    if log_file {
        logger::log_panics();
    }

    log::info!("logging level: {filter_level}");
    if log_file {
        log::info!("logging to a file: {}", log_file_path.display());
    }
    Ok(())
}

fn load_config_and_logging(log_to_file: bool) -> (Config, Option<ConfigError>) {
    let (config, config_error) = match Config::try_load() {
        Ok(config) => (config, None),
        Err(err) => (Config::default(), Some(err)),
    };
    if let Err(e) = setup_logs_by_filter_level(
        &config.developer.log_level,
        log_to_file || config.developer.enable_log_file,
    ) {
        eprintln!("unable to configure the logger: {e:?}");
    }
    (config, config_error)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = cli::Cli::parse();
    let term_opts = args.window_options.terminal_options;

    if let Some(config_path) = term_opts.write_config {
        let _ = setup_logs_by_filter_level("TRACE", false);
        terminal_backend::config::create_config_file(config_path);
        return Ok(());
    }

    #[cfg(unix)]
    if term_opts.quake && quake_ipc::try_toggle_existing() {
        return Ok(());
    }

    let (mut config, config_error) = load_config_and_logging(term_opts.enable_log_file);
    let overrides = term_opts.overrides();
    overrides.apply(&mut config);
    setup_environment_variables(&config);

    let window_event_loop =
        terminal_window::event_loop::EventLoop::<EventPayload>::with_user_event()
            .build()?;

    let mut application = crate::application::Application::new(
        config,
        config_error,
        &window_event_loop,
        term_opts.app_id,
        overrides,
    );
    application.start_quake = term_opts.quake;
    let _ = application.run(window_event_loop);

    Ok(())
}
