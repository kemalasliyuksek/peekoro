//! Keeps the settings in the user's configuration folder.

use std::path::PathBuf;
use std::{env, fs, io};

use peekoro_core::rates::{Date, date, written_day};
use peekoro_core::settings::Settings;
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
