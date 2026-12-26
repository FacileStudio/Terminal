use crate::monitor::{
    MonitorHandle as RootMonitorHandle, VideoModeHandle as RootVideoModeHandle,
};
use crate::window::Fullscreen as RootFullscreen;

// Shared by every backend — "sustain presenting after high-rate
// input" gate. See module docs for the rationale.
pub(crate) mod input_rate;

#[cfg(any(x11_platform, wayland_platform))]
#[path = "linux/mod.rs"]
mod platform;
#[cfg(macos_platform)]
#[path = "macos/mod.rs"]
mod platform;

pub use self::platform::*;

#[cfg(any(x11_platform, wayland_platform))]
#[path = "linux/common/notification.rs"]
pub(crate) mod notification;
#[cfg(macos_platform)]
#[path = "macos/notification.rs"]
pub(crate) mod notification;

/// Helper for converting between platform-specific and generic
/// [`VideoModeHandle`]/[`MonitorHandle`]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Fullscreen {
    Exclusive(VideoModeHandle),
    Borderless(Option<MonitorHandle>),
}

impl From<RootFullscreen> for Fullscreen {
    fn from(f: RootFullscreen) -> Self {
        match f {
            RootFullscreen::Exclusive(mode) => Self::Exclusive(mode.video_mode),
            RootFullscreen::Borderless(Some(handle)) => {
                Self::Borderless(Some(handle.inner))
            }
            RootFullscreen::Borderless(None) => Self::Borderless(None),
        }
    }
}

impl From<Fullscreen> for RootFullscreen {
    fn from(f: Fullscreen) -> Self {
        match f {
            Fullscreen::Exclusive(video_mode) => {
                Self::Exclusive(RootVideoModeHandle { video_mode })
            }
            Fullscreen::Borderless(Some(inner)) => {
                Self::Borderless(Some(RootMonitorHandle { inner }))
            }
            Fullscreen::Borderless(None) => Self::Borderless(None),
        }
    }
}

#[cfg(all(not(macos_platform), not(x11_platform), not(wayland_platform),))]
compile_error!("Only macOS and Linux (Wayland/X11) platforms are supported");
