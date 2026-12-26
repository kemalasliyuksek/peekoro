//! The apps of the computer: which ones there are, which ones have a window, how to open one or bring
//! it to the front, and how much they and the services use.
//! Another system only has to offer the same functions.

#[cfg(target_os = "linux")]
mod entries;
#[cfg(target_os = "linux")]
mod graphics;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod usage;

#[cfg(target_os = "linux")]
pub use linux::{installed, launch, open, raise};
#[cfg(target_os = "linux")]
pub use usage::{Meter, measures};

/// Whether it can be done on this system yet.
pub const SUPPORTED: bool = cfg!(target_os = "linux");

#[cfg(not(target_os = "linux"))]
mod nowhere {
    use std::io;

    use peekoro_core::apps::{App, Open};
    use peekoro_core::usage::{Graphics, Part, Usage};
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

    pub fn measures() -> bool {
        false
    }

    pub struct Meter(Language);

    impl Meter {
        pub fn new(language: Language) -> Self {
            Self(language)
        }

        pub fn language(&self) -> Language {
            self.0
        }

        pub fn look(&mut self, _: Option<(Part, Graphics)>) -> Usage {
            Usage::default()
        }
    }

    pub fn launch(_: &App) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

#[cfg(not(target_os = "linux"))]
pub use nowhere::{Meter, installed, launch, measures, open, raise};
