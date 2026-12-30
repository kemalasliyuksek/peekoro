//! Starting together with the computer. The system keeps whether it does, so what the user changes
//! there counts too.

use std::io;

#[cfg(windows)]
mod system {
    use super::io;
    use crate::view::ffi::{set_starts_with_windows, starts_with_windows};
    use cxx_qt_lib::QString;
    use peekoro_core::startup::QUIET;

    pub fn is_on() -> bool {
        starts_with_windows()
    }

    pub fn set(on: bool) -> io::Result<()> {
        let command = if on {
            format!("\"{}\" {QUIET}", std::env::current_exe()?.display())
        } else {
            String::new()
        };
        if set_starts_with_windows(&QString::from(&command)) {
            Ok(())
        } else {
            Err(io::ErrorKind::PermissionDenied.into())
        }
    }
}

#[cfg(not(windows))]
mod system {
    use super::io;
    use std::path::PathBuf;
    use std::{env, fs};

    use peekoro_core::startup::{ID, desktop_entry, is_active, launch_agent};

    const MAC: bool = cfg!(target_os = "macos");

    fn file() -> Option<PathBuf> {
        let from = |name| {
            let path = env::var_os(name).map(PathBuf::from);
            path.filter(|path| path.is_absolute())
        };
        if MAC {
            return Some(from("HOME")?.join(format!("Library/LaunchAgents/{ID}.plist")));
        }
        let base = from("XDG_CONFIG_HOME").or_else(|| Some(from("HOME")?.join(".config")))?;
        Some(base.join(format!("autostart/{ID}.desktop")))
    }

    pub fn is_on() -> bool {
        let entry = file().and_then(|file| fs::read_to_string(file).ok());
        entry.is_some_and(|entry| MAC || is_active(&entry))
    }

    pub fn set(on: bool) -> io::Result<()> {
        let file = file().ok_or(io::ErrorKind::NotFound)?;
        if !on {
            return match fs::remove_file(file) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            };
        }
        // An AppImage is unpacked somewhere else at every start. Its AppRun says where it is
        let image = env::var_os("PEEKORO_APPIMAGE").map(PathBuf::from);
        let image = image.filter(|image| image.is_absolute());
        let program = image.map_or_else(env::current_exe, Ok)?;
        let program = program.to_str().ok_or(io::ErrorKind::InvalidData)?;
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        let write = if MAC { launch_agent } else { desktop_entry };
        fs::write(file, write(program))
    }
}

pub use system::{is_on, set};
