// With the default subsystem, 'console', windows creates an additional console
// window for the program.
// This is silently ignored on non-windows systems.
// See https://msdn.microsoft.com/en-us/library/4cc7ya5b.aspx for more details.
#![windows_subsystem = "windows"]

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
use terminal_backend::config::config_dir_path;
use terminal_backend::event::EventPayload;
use terminal_backend::{ansi, crosswords, event, performer, selection};

#[cfg(windows)]
use windows_sys::Win32::System::Console::{
    AttachConsole, FreeConsole, ATTACH_PARENT_PROCESS,
};

const LOG_LEVEL_ENV: &str = "TERMINAL_LOG_LEVEL";

pub fn setup_environment_variables(config: &terminal_backend::config::Config) {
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

    // https://github.com/FacileStudio/Terminal/issues/200
    std::env::set_var("TERM_PROGRAM", "terminal");
    std::env::set_var("TERM_PROGRAM_VERSION", env!("CARGO_PKG_VERSION"));

    std::env::set_var("COLORTERM", "truecolor");
    std::env::remove_var("DESKTOP_STARTUP_ID");
    std::env::remove_var("XDG_ACTIVATION_TOKEN");
    #[cfg(target_os = "macos")]
    {
        platform::macos::set_locale_environment();
        std::env::set_current_dir(dirs::home_dir().unwrap()).unwrap();
    }

    // Set env vars from config.
    for env_config in config.env_vars.iter() {
        let env_vec: Vec<&str> = env_config.split('=').collect();

        if env_vec.len() == 2 {
            std::env::set_var(env_vec[0], env_vec[1]);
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(windows)]
    panic::attach_handler();

    // When linked with the windows subsystem windows won't automatically attach
    // to the console of the parent process, so we do it explicitly. This fails
    // silently if the parent has no console.
    #[cfg(windows)]
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }

    // Load command line options.
    let args = cli::Cli::parse();

    if let Some(config_path) = args.window_options.terminal_options.write_config {
        let _ = setup_logs_by_filter_level("TRACE", false);
        terminal_backend::config::create_config_file(config_path);
        return Ok(());
    }

    #[cfg(unix)]
    if args.window_options.terminal_options.quake && quake_ipc::try_toggle_existing() {
        return Ok(());
    }

    let (mut config, config_error) = match terminal_backend::config::Config::try_load() {
        Ok(config) => (config, None),
        Err(err) => (terminal_backend::config::Config::default(), Some(err)),
    };

    let log_to_file = args.window_options.terminal_options.enable_log_file;
    if let Err(e) = setup_logs_by_filter_level(
        &config.developer.log_level,
        log_to_file || config.developer.enable_log_file,
    ) {
        eprintln!("unable to configure the logger: {e:?}");
    }

    let overrides = args.window_options.terminal_options.overrides();
    overrides.apply(&mut config);

    setup_environment_variables(&config);

    let window_event_loop =
        terminal_window::event_loop::EventLoop::<EventPayload>::with_user_event()
            .build()?;

    let mut application = crate::application::Application::new(
        config,
        config_error,
        &window_event_loop,
        args.window_options.terminal_options.app_id,
        overrides,
    );
    application.start_quake = args.window_options.terminal_options.quake;
    let _ = application.run(window_event_loop);

    #[cfg(windows)]
    unsafe {
        FreeConsole();
    }

    Ok(())
}
