//! Keeps the settings in the user's configuration folder.

use std::path::PathBuf;
use std::{env, fs, io};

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
