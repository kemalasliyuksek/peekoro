//! The apps of the computer: which ones there are, which ones have a window, and how to open one or bring
//! it to the front.
//! Another system only has to offer the same functions.

#[cfg(target_os = "linux")]
mod entries;
#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
pub use linux::{installed, launch, open, raise};

/// Whether it can be done on this system yet.
pub const SUPPORTED: bool = cfg!(target_os = "linux");

#[cfg(not(target_os = "linux"))]
mod nowhere {
    use std::io;

    use peekoro_core::apps::{App, Open};
    use peekoro_core::words::Language;

    pub fn installed(_: Language) -> Vec<App> {
        Vec::new()
    }

    pub fn open(_: &[App]) -> Option<Vec<Open>> {
        None
    }

    pub fn raise(_: &str) -> bool {
        false
    }

    pub fn launch(_: &App) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

#[cfg(not(target_os = "linux"))]
pub use nowhere::{installed, launch, open, raise};
