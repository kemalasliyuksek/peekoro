//! Keeps the settings in the user's configuration folder, and what Peeko remembers in another one.

use std::io::Write;
use std::path::PathBuf;
use std::{env, fs, io};

use peekoro_core::memory::Notes;
use peekoro_core::rates::{Date, date, written_day};
use peekoro_core::settings::Settings;
use peekoro_core::tips::Tipster;
use peekoro_core::weather::Place;

fn folder() -> Option<PathBuf> {
    let from = |name| env::var_os(name).map(PathBuf::from);
    let absolute = |path: &PathBuf| path.is_absolute();
    let base = if cfg!(windows) {
        from("APPDATA")
    } else if cfg!(target_os = "macos") {
        from("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        from("XDG_CONFIG_HOME")
            .filter(absolute)
            .or_else(|| from("HOME").map(|home| home.join(".config")))
    };
    Some(base.filter(absolute)?.join("peekoro"))
}

/// For what Peeko remembers by itself, apart from what the user has chosen.
fn memory() -> Option<PathBuf> {
    if cfg!(any(windows, target_os = "macos")) {
        return folder();
    }
    let from = |name| env::var_os(name).map(PathBuf::from);
    let base = from("XDG_STATE_HOME")
        .filter(|path| path.is_absolute())
        .or_else(|| from("HOME").map(|home| home.join(".local/state")));
    Some(base.filter(|path| path.is_absolute())?.join("peekoro"))
}

const RATE_DAY: &str = "rate-day";

/// The last day whose exchange rates were news.
pub fn load_rate_day() -> Option<Date> {
    date(fs::read_to_string(memory()?.join(RATE_DAY)).ok()?.trim())
}

pub fn save_rate_day(day: Date) -> io::Result<()> {
    let folder = memory().ok_or(io::ErrorKind::NotFound)?;
    fs::create_dir_all(&folder)?;
    fs::write(folder.join(RATE_DAY), written_day(day))
}

const TIPS: &str = "tips";

/// Which tips were told, and on which days the computer had trouble.
pub fn load_tips() -> Tipster {
    let text = memory().and_then(|folder| fs::read(folder.join(TIPS)).ok());
    Tipster::parse(&String::from_utf8_lossy(&text.unwrap_or_default()))
}

pub fn save_tips(tips: &Tipster) -> io::Result<()> {
    let folder = memory().ok_or(io::ErrorKind::NotFound)?;
    fs::create_dir_all(&folder)?;
    fs::write(folder.join(TIPS), tips.to_text())
}

const NOTES: &str = "notes";

pub fn load_notes() -> Notes {
    let text = memory().and_then(|folder| fs::read(folder.join(NOTES)).ok());
    Notes::parse(&String::from_utf8_lossy(&text.unwrap_or_default()))
}

/// Nobody else may read them. Without notes there is no file.
pub fn save_notes(notes: &Notes) -> io::Result<()> {
    let folder = memory().ok_or(io::ErrorKind::NotFound)?;
    let remove = |file: &PathBuf| match fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    };
    let (file, draft) = (folder.join(NOTES), folder.join("notes.new"));
    // One that was left behind would keep its permissions
    remove(&draft)?;
    if notes.list().is_empty() {
        return remove(&file);
    }
    fs::create_dir_all(&folder)?;
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
        .open(&draft)?
        .write_all(notes.to_text().as_bytes())?;
    fs::rename(draft, file)
}

pub fn load() -> (Settings, Option<Place>) {
    let text = folder().and_then(|folder| fs::read(folder.join("settings.toml")).ok());
    let text = text.unwrap_or_default();
    let text = String::from_utf8_lossy(&text);
    (Settings::parse(&text), Place::parse(&text))
}

pub fn save(settings: &Settings, place: Option<&Place>) -> io::Result<()> {
    let folder = folder().ok_or(io::ErrorKind::NotFound)?;
    fs::create_dir_all(&folder)?;
    // Renaming replaces the file in one go, so a crash never leaves half of it
    let draft = folder.join("settings.toml.new");
    let place = place.map(Place::to_text).unwrap_or_default();
    fs::write(&draft, settings.to_text() + &place)?;
    fs::rename(draft, folder.join("settings.toml"))
}
