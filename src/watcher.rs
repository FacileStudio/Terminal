use crate::event::{EventListener, RioEvent};
use notify::{Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::time::Duration;

const POLLING_TIMEOUT: Duration = Duration::from_secs(2);

fn watch_if_exists(watcher: &mut RecommendedWatcher, target: &Path) {
    if !target.exists() {
        return;
    }
    if let Err(err_message) = watcher.watch(target, RecursiveMode::NonRecursive) {
        log::warn!("unable to watch {}: {err_message:?}", target.display());
    }
}

fn watch_paths(watcher: &mut RecommendedWatcher, path: &Path) {
    watch_if_exists(watcher, path);
    watch_if_exists(watcher, Path::new("/etc/flux/terminal/themes"));
    if let Some(home) = dirs::home_dir() {
        watch_if_exists(watcher, &home.join(".config").join("palette"));
        watch_if_exists(watcher, &home.join(".palette.yml"));
    }
}

fn handle_event<T: EventListener>(res: notify::Result<notify::Event>, event_proxy: &T) {
    match res {
        Ok(event) => match event.kind {
            EventKind::Any | EventKind::Create(_) | EventKind::Modify(_) | EventKind::Other => {
                log::info!("config directory has dispatched an event {event:?}");
                event_proxy.send_event(
                    RioEvent::PrepareUpdateConfig,
                    terminal_backend::event::WindowId::from(0),
                );
            }
            _ => (),
        },
        Err(err_message) => {
            log::error!("unable to watch config directory: {err_message:?}")
        }
    }
}

pub fn configuration_file_updates<
    P: AsRef<Path> + std::marker::Send + 'static,
    T: EventListener + std::marker::Send + 'static,
>(
    path: P,
    event_proxy: T,
) -> notify::Result<()> {
    let (tx, rx) = std::sync::mpsc::channel();

    let mut watcher = RecommendedWatcher::new(
        tx,
        Config::default().with_poll_interval(POLLING_TIMEOUT),
    )?;

    std::thread::spawn(move || {
        watch_paths(&mut watcher, path.as_ref());
        for res in rx {
            handle_event(res, &event_proxy);
        }
    });

    Ok(())
}
