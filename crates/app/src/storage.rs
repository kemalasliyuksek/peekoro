//! Keeps the settings in the user's configuration folder, and what Peeko remembers in another one.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

use peekoro_core::alarms::Alarms;
use peekoro_core::budget::Purse;
use peekoro_core::dials::Dials;
use peekoro_core::memory::Notes;
use peekoro_core::plant::Plant;
use peekoro_core::rates::{Date, date, written_day};
use peekoro_core::settings::Settings;
use peekoro_core::shells::Shells;
use peekoro_core::timers::Timers;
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

/// For the conversation in which Antigravity is asked. Nothing else may be in there: it could read
/// what lies around it.
pub fn antigravity() -> Option<PathBuf> {
    Some(memory()?.join("antigravity"))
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

const DISK_SHORT: &str = "disk-short";

/// Whether Peeko has told that there is little room on the disk.
pub fn load_disk_short() -> bool {
    memory().is_some_and(|folder| folder.join(DISK_SHORT).exists())
}

pub fn save_disk_short(short: bool) -> io::Result<()> {
    let folder = memory().ok_or(io::ErrorKind::NotFound)?;
    if !short {
        return fs::remove_file(folder.join(DISK_SHORT));
    }
    fs::create_dir_all(&folder)?;
    fs::write(folder.join(DISK_SHORT), "")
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

const PLANT: &str = "plant";

/// Peeko's plant grows from one day to the next.
pub fn load_plant() -> Plant {
    let text = memory().and_then(|folder| fs::read_to_string(folder.join(PLANT)).ok());
    Plant::parse(&text.unwrap_or_default())
}

pub fn save_plant(plant: &Plant) -> io::Result<()> {
    save_private(PLANT, &plant.to_text())
}

const SHELLS: &str = "shells";

/// The shells Peeko has collected and what was bought with them. After an error nothing may be
/// saved, or it would replace what is still there.
pub fn load_shells() -> io::Result<Shells> {
    read_shells(&memory().ok_or(io::ErrorKind::NotFound)?)
}

pub fn save_shells(shells: &Shells) -> io::Result<()> {
    save_private(SHELLS, &shells.to_text())
}

/// A file that makes no sense is put aside under another name, and the shells begin anew.
fn read_shells(folder: &Path) -> io::Result<Shells> {
    let file = folder.join(SHELLS);
    let text = match fs::read(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Shells::default()),
        Err(error) => return Err(error),
    };
    if let Some(shells) = Shells::parse(&String::from_utf8_lossy(&text)) {
        return Ok(shells);
    }
    let mut names = (1..).map(|n| folder.join(format!("{SHELLS}.broken-{n}")));
    let aside = names.find(|name| !name.exists()).unwrap_or_default();
    fs::rename(&file, &aside)?;
    eprintln!(
        "peekoro: shells could not be read, kept as {}",
        aside.display()
    );
    Ok(Shells::default())
}

const NOTES: &str = "notes";

pub fn load_notes() -> Notes {
    let text = memory().and_then(|folder| fs::read(folder.join(NOTES)).ok());
    Notes::parse(&String::from_utf8_lossy(&text.unwrap_or_default()))
}

pub fn save_notes(notes: &Notes) -> io::Result<()> {
    save_private(NOTES, &notes.to_text())
}

const TIMERS: &str = "timers";

/// Countdowns, alarms and stopwatches go on while Peekoro is closed.
pub fn load_timers() -> Timers {
    let text = memory().and_then(|folder| fs::read(folder.join(TIMERS)).ok());
    Timers::parse(&String::from_utf8_lossy(&text.unwrap_or_default()))
}

pub fn save_timers(timers: &Timers) -> io::Result<()> {
    save_private(TIMERS, &timers.to_text())
}

const ALARMS: &str = "alarms";

/// The alarms that ring again and again.
pub fn load_alarms() -> Alarms {
    let text = memory().and_then(|folder| fs::read(folder.join(ALARMS)).ok());
    Alarms::parse(&String::from_utf8_lossy(&text.unwrap_or_default()))
}

pub fn save_alarms(alarms: &Alarms) -> io::Result<()> {
    save_private(ALARMS, &alarms.to_text())
}

const DIALS: &str = "dials";

/// How long the last focus and countdown were, and when the last alarm rang.
pub fn load_dials() -> Dials {
    let text = memory().and_then(|folder| fs::read_to_string(folder.join(DIALS)).ok());
    Dials::parse(&text.unwrap_or_default())
}

pub fn save_dials(dials: Dials) -> io::Result<()> {
    save_private(DIALS, &dials.to_text())
}

const SPENT: &str = "spent";

pub fn load_purse() -> Purse {
    let text = memory().and_then(|folder| fs::read_to_string(folder.join(SPENT)).ok());
    Purse::parse(&text.unwrap_or_default())
}

pub fn save_purse(purse: &Purse) -> io::Result<()> {
    save_private(SPENT, &purse.to_text())
}

/// Written anew at every start. Returns where it is.
#[cfg(not(windows))]
pub fn save_sound(file: &[u8]) -> io::Result<PathBuf> {
    let folder = memory().ok_or(io::ErrorKind::NotFound)?;
    fs::create_dir_all(&folder)?;
    let path = folder.join("chime.wav");
    fs::write(&path, file)?;
    Ok(path)
}

/// Nobody else may read it. Without anything in it there is no file.
fn save_private(name: &str, text: &str) -> io::Result<()> {
    write_private(&memory().ok_or(io::ErrorKind::NotFound)?, name, text)
}

fn write_private(folder: &Path, name: &str, text: &str) -> io::Result<()> {
    let remove = |file: &PathBuf| match fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    };
    let (file, draft) = (folder.join(name), folder.join(format!("{name}.new")));
    // One that was left behind would keep its permissions
    remove(&draft)?;
    if text.is_empty() {
        return remove(&file);
    }
    fs::create_dir_all(folder)?;
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(&draft)?.write_all(text.as_bytes())?;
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own for each test, gone afterwards
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let folder = env::temp_dir().join(format!("peekoro-{}-{name}", std::process::id()));
            fs::create_dir_all(&folder).unwrap();
            Self(folder)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn shells_come_back_and_nobody_else_reads_them() {
        let folder = Folder::new("shells-back");
        assert_eq!(read_shells(&folder.0).unwrap(), Shells::default());
        let mut shells = Shells::default();
        shells.bring((2026, 12, 27));
        write_private(&folder.0, SHELLS, &shells.to_text()).unwrap();
        assert_eq!(read_shells(&folder.0).unwrap(), shells);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(folder.0.join(SHELLS)).unwrap().permissions();
            assert_eq!(mode.mode() & 0o777, 0o600);
        }
    }

    #[test]
    fn damaged_shells_are_kept_each_time() {
        let folder = Folder::new("shells-damaged");
        for (n, text) in ["shells 5\nbought", ""].into_iter().enumerate() {
            fs::write(folder.0.join(SHELLS), text).unwrap();
            assert_eq!(read_shells(&folder.0).unwrap(), Shells::default());
            let aside = folder.0.join(format!("shells.broken-{}", n + 1));
            assert_eq!(fs::read_to_string(aside).unwrap(), text);
            assert!(!folder.0.join(SHELLS).exists());
        }
    }

    #[test]
    fn shells_that_cannot_be_opened_are_an_error() {
        let folder = Folder::new("shells-closed");
        // A folder in its place cannot be read as a file
        fs::create_dir(folder.0.join(SHELLS)).unwrap();
        assert!(read_shells(&folder.0).is_err());
        assert!(folder.0.join(SHELLS).exists());
    }
}
