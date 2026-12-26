#[cfg(unix)]
pub use self::unix::{Awakener, EventedFd, Events, Selector};

#[cfg(unix)]
pub use self::unix::READY_ALL;

#[cfg(unix)]
pub mod unix;
