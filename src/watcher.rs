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
        watch_if_exists(&mut watcher, path.as_ref());
        watch_if_exists(&mut watcher, Path::new("/etc/flux/terminal/themes"));
        if let Some(home) = dirs::home_dir() {
            watch_if_exists(&mut watcher, &home.join(".config").join("palette"));
            watch_if_exists(&mut watcher, &home.join(".palette.yml"));
        }

        for res in rx {
            match res {
                Ok(event) => match event.kind {
                    EventKind::Any
                    | EventKind::Create(_)
                    | EventKind::Modify(_)
                    | EventKind::Other => {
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
    });

    Ok(())
}
