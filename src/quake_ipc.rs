use crate::event::EventProxy;
use std::io::{BufRead, BufReader, Error, ErrorKind, Result as IoResult, Write};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;
use terminal_backend::event::{RioEvent, RioEventType};

const SOCKET_NAME: &str = "terminal-quake.sock";
const TOGGLE_CMD: &[u8] = b"toggle\n";
const IO_TIMEOUT: Duration = Duration::from_secs(1);

/// Resolves the quake IPC socket path from an optional runtime directory and user ID.
pub fn socket_path_from(runtime_dir: Option<&str>, uid: u32) -> PathBuf {
    match runtime_dir {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir).join(SOCKET_NAME),
        _ => std::env::temp_dir().join(format!("terminal-quake-{uid}.sock")),
    }
}

/// Returns the quake IPC socket path for the current user session.
pub fn socket_path() -> PathBuf {
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR").ok();
    let uid = unsafe { libc::getuid() };
    socket_path_from(runtime_dir.as_deref(), uid)
}

fn try_toggle_at(path: &Path) -> bool {
    let Ok(mut stream) = UnixStream::connect(path) else {
        return false;
    };
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
    stream.write_all(TOGGLE_CMD).is_ok() && stream.flush().is_ok()
}

/// Sends a toggle request to an existing Terminal instance over the quake Unix socket.
pub fn try_toggle_existing() -> bool {
    try_toggle_at(&socket_path())
}

fn bind_private_listener(path: &Path) -> IoResult<UnixListener> {
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() || meta.uid() != unsafe { libc::getuid() } {
            return Err(Error::new(
                ErrorKind::PermissionDenied,
                "quake socket not owned by user",
            ));
        }
        if UnixStream::connect(path).is_ok() {
            return Err(Error::new(
                ErrorKind::AddrInUse,
                "quake socket already active",
            ));
        }
        let _ = std::fs::remove_file(path);
    }
    let listener = UnixListener::bind(path)?;
    if let Err(err) =
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
    {
        let _ = std::fs::remove_file(path);
        return Err(err);
    }
    Ok(listener)
}

fn spawn_listener_at<F>(path: &Path, on_toggle: F) -> IoResult<()>
where
    F: Fn() + Send + Sync + 'static,
{
    let listener = bind_private_listener(path)?;
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
            let mut line = String::new();
            if BufReader::new(stream).read_line(&mut line).is_ok()
                && line.trim() == "toggle"
            {
                on_toggle();
            }
        }
    });
    Ok(())
}

/// Binds the quake Unix socket and forwards incoming toggle requests to the event proxy.
pub fn start_listener(proxy: EventProxy) {
    let path = socket_path();
    let result = spawn_listener_at(&path, move || {
        proxy.send_event(RioEventType::Rio(RioEvent::ToggleQuake), unsafe {
            terminal_window::window::WindowId::dummy().into()
        });
    });
    if let Err(err) = result {
        log::warn!(
            "quake IPC listener unavailable at {}: {err}",
            path.display()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn socket_path_and_toggle_roundtrip() {
        assert_eq!(
            socket_path_from(Some("/run/user/1000"), 1000),
            PathBuf::from("/run/user/1000/terminal-quake.sock")
        );
        let fallback = std::env::temp_dir().join("terminal-quake-501.sock");
        assert_eq!(socket_path_from(Some(""), 501), fallback);
        assert_eq!(socket_path_from(None, 501), fallback);

        let path = std::env::temp_dir()
            .join(format!("terminal-quake-test-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);
        assert!(!try_toggle_at(&path));

        std::fs::write(&path, b"").unwrap();
        assert!(!try_toggle_at(&path));

        let (tx, rx) = mpsc::channel();
        spawn_listener_at(&path, move || {
            let _ = tx.send(());
        })
        .unwrap();

        assert!(try_toggle_at(&path));
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)), Ok(()));
        assert!(try_toggle_at(&path));
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)), Ok(()));

        let _ = std::fs::remove_file(&path);
    }
}
