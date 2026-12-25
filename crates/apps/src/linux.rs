//! Asks KWin for windows. Other desktops do not tell, but systemd knows what they have started.

use std::collections::HashMap;
use std::ffi::OsString;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};
use std::{env, fs, io, thread};

use peekoro_core::apps::{App, Open};
use peekoro_core::words::Language;
use zbus::blocking::{Connection, connection::Builder};
use zbus::zvariant::OwnedValue;

use crate::entries::{Entry, belongs, read_all, read_every};

const PATIENCE: Duration = Duration::from_secs(2);
/// After that long, the desktop is showing something of its own about it.
const START: Duration = Duration::from_secs(8);
const PEEKORO: &str = "dev.peekoro.app";

pub fn installed(language: Language) -> Vec<App> {
    let entries = entries(language.code()).into_iter();
    entries.map(|entry| entry.app).collect()
}

/// The apps that have a window. Nothing if nobody can tell.
pub fn open(installed: &[App]) -> Option<Vec<Open>> {
    let entries = entries("");
    let running = windows().or_else(services)?;
    Some(names(&running, &entries, installed))
}

pub fn entries(language: &str) -> Vec<Entry> {
    read_all(&folders(), language, &desktops())
}

/// Everything with a name, also what the menu hides and what only starts with the desktop.
pub fn every_entry(language: &str) -> Vec<Entry> {
    let mut folders = folders();
    folders.extend(autostart_folders());
    read_every(&folders, language, &desktops())
}

fn names(running: &[Running], entries: &[Entry], installed: &[App]) -> Vec<Open> {
    let mut open: Vec<Open> = Vec::new();
    for running in running {
        let entry = running.names.iter().find_map(|name| belongs(entries, name));
        let app = entry.and_then(|entry| installed.iter().find(|app| app.id == entry.app.id));
        // A window without an entry in the menu is still a window
        let (name, icon) = match app {
            Some(app) if app.id == PEEKORO => continue,
            Some(app) => (app.name.clone(), app.icon.clone()),
            None if running.window.is_some() => (running.names[0].clone(), String::new()),
            None => continue,
        };
        if !open.iter().any(|other| other.name == name) {
            open.push(Open {
                name,
                icon,
                window: running.window.clone(),
            });
        }
    }
    open.sort_by_key(|open| open.name.to_lowercase());
    open
}

/// Something that runs, with what it may be called in the menu.
#[derive(Debug, PartialEq, Eq)]
struct Running {
    names: Vec<String>,
    window: Option<String>,
}

const KWIN: Option<&str> = Some("org.kde.KWin");
const SEARCH: Option<&str> = Some("org.kde.krunner1");

fn bus() -> Option<Connection> {
    let bus = Builder::session().ok()?.method_timeout(PATIENCE);
    bus.build().ok()
}

/// What KWin knows about a window. Empty if that is closed.
fn facts(bus: &Connection, window: &str) -> Option<HashMap<String, OwnedValue>> {
    let answer = bus.call_method(KWIN, "/KWin", KWIN, "getWindowInfo", &(window,));
    answer.ok()?.body().deserialize().ok()
}

/// Brings a window to the front that `open` has found. False if it is not there any more.
pub fn raise(window: &str) -> bool {
    let Some(bus) = bus() else { return false };
    if facts(&bus, window).is_none_or(|facts| facts.is_empty()) {
        return false;
    }
    // 0 is what KWin's search calls activating it
    let wanted = (format!("0_{window}"), "");
    let answer = bus.call_method(KWIN, "/WindowsRunner", SEARCH, "Run", &wanted);
    answer.is_ok()
}

/// A window as KWin's search describes it: number, title, icon, kind, how well it fits, and more.
type Match<Kind> = (
    String,
    String,
    String,
    Kind,
    f64,
    HashMap<String, OwnedValue>,
);

/// Only what a window belongs to is kept. Its title may be private.
fn windows() -> Option<Vec<Running>> {
    let bus = bus()?;
    // Everything fits an empty search
    let answer = bus.call_method(KWIN, "/WindowsRunner", SEARCH, "Match", &("",));
    let answer = answer.ok()?.body();
    // It announces the kind as unsigned and sends it signed
    let signed = answer.deserialize::<Vec<Match<i32>>>();
    let found: Vec<String> = match signed {
        Ok(found) => found.into_iter().map(|window| window.0).collect(),
        Err(_) => {
            let found: Vec<Match<u32>> = answer.deserialize().ok()?;
            found.into_iter().map(|window| window.0).collect()
        }
    };
    let mut ids: Vec<_> = found
        .iter()
        .filter_map(|window| Some(window.split_once('_')?.1))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    let windows = ids.into_iter().filter_map(|id| {
        let facts = facts(&bus, id)?;
        let text = |key: &str| String::try_from(facts.get(key)?.try_clone().ok()?).ok();
        let skipped = facts
            .get("skipTaskbar")
            .and_then(|v| bool::try_from(v).ok());
        let mut names: Vec<_> = [text("desktopFile"), text("resourceClass")]
            .into_iter()
            .flatten()
            .filter(|name| !name.is_empty())
            .collect();
        names.dedup();
        (skipped != Some(true) && !names.is_empty()).then_some(Running {
            names,
            window: Some(id.to_owned()),
        })
    });
    Some(windows.collect())
}

/// What the desktop has started for the user:
/// <https://systemd.io/DESKTOP_ENVIRONMENTS/>
fn services() -> Option<Vec<Running>> {
    let user = fs::metadata("/proc/self").ok()?.uid();
    let root = "/sys/fs/cgroup/user.slice";
    let folder = format!("{root}/user-{user}.slice/user@{user}.service/app.slice");
    let units = fs::read_dir(folder).ok()?.flatten();
    let units = units.filter_map(|unit| unit.file_name().into_string().ok());
    Some(units.filter_map(|unit| service(&unit)).collect())
}

fn service(unit: &str) -> Option<Running> {
    let (names, autostart) = app_names(unit)?;
    // Those are mostly something in the background
    (!autostart).then_some(Running {
        names,
        window: None,
    })
}

/// What an app may be called in the menu, and whether it started together with the desktop.
pub fn app_names(unit: &str) -> Option<(Vec<String>, bool)> {
    let name = unit.strip_prefix("app-")?;
    let mut autostart = false;
    let name = if let Some(scope) = name.strip_suffix(".scope") {
        scope.rsplit_once('-')?.0
    } else {
        let (name, instance) = name
            .strip_suffix(".service")?
            .split_once('@')
            .unwrap_or((name.strip_suffix(".service")?, ""));
        autostart = instance == "autostart";
        name
    };
    let mut names = vec![unescape(name)];
    // The one who has started it may stand in front
    names.extend(name.split_once('-').map(|(_, app)| unescape(app)));
    Some((names, autostart))
}

/// systemd writes \x2d for a hyphen inside a name.
pub fn unescape(name: &str) -> String {
    let mut parts = name.split("\\x");
    let mut bytes = parts.next().unwrap_or_default().as_bytes().to_vec();
    for part in parts {
        let code = part
            .get(..2)
            .and_then(|code| u8::from_str_radix(code, 16).ok());
        bytes.extend(code);
        bytes.extend(part.get(2..).unwrap_or_default().as_bytes());
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn escape(name: &str) -> String {
    let safe = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'.';
    name.bytes()
        .map(|b| {
            if safe(b) {
                (b as char).to_string()
            } else {
                format!("\\x{b:02x}")
            }
        })
        .collect()
}

/// Opens it the way the menu does. Blocks until it has started or failed. Only what is in the menu
/// gets here, and nothing is handed over to it.
pub fn launch(app: &App) -> io::Result<()> {
    let entries = entries("");
    let entry = entries.iter().find(|entry| entry.app.id == app.id);
    let entry = entry.ok_or(io::ErrorKind::NotFound)?;
    let plasma = desktops().iter().any(|desktop| desktop == "KDE");
    let mut result = Err(io::ErrorKind::NotFound.into());
    for command in ways(entry, plasma) {
        result = start(command);
        if result.is_ok() {
            break;
        }
    }
    result
}

fn start(mut command: Command) -> io::Result<()> {
    command.stdin(Stdio::null()).stdout(Stdio::null());
    // Meant for Peekoro's own windows (newApplication in window.h)
    command.env_remove("QSG_SOFTWARE_RENDERER_FORCE_PARTIAL_UPDATES");
    let mut child = command.spawn()?;
    let begun = Instant::now();
    while begun.elapsed() < START {
        match child.try_wait()? {
            Some(status) if status.success() => return Ok(()),
            Some(status) => return Err(io::Error::other(status.to_string())),
            None => thread::sleep(Duration::from_millis(50)),
        }
    }
    thread::spawn(move || child.wait());
    Ok(())
}

/// The next one is for when the one before does not work here.
fn ways(entry: &Entry, plasma: bool) -> Vec<Command> {
    if plasma && is_program("kstart") {
        let mut command = Command::new("kstart");
        command.arg("--application").arg(&entry.app.id);
        return vec![command];
    }
    // Without a scope of its own it would count as a part of Peekoro
    let now = SystemTime::UNIX_EPOCH
        .elapsed()
        .unwrap_or_default()
        .as_millis();
    let unit = format!("app-peekoro-{}-{now}.scope", escape(&entry.app.id));
    let mut scoped = Command::new("systemd-run");
    scoped.args(["--user", "--scope", "--collect", "--quiet"]);
    scoped.args(["--slice=app.slice", &format!("--unit={unit}"), "--", "gio"]);
    let mut ways = vec![scoped, Command::new("gio")];
    for way in &mut ways {
        way.arg("launch").arg(&entry.path);
    }
    ways
}

fn is_program(name: &str) -> bool {
    let path = env::var_os("PATH").unwrap_or_default();
    env::split_paths(&path).any(|folder| folder.join(name).is_file())
}

fn desktops() -> Vec<String> {
    let desktops = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    desktops.split(':').map(str::to_owned).collect()
}

fn set(name: &str) -> Option<OsString> {
    env::var_os(name).filter(|value| !value.is_empty())
}

/// What starts together with the desktop, the user's own first:
/// <https://specifications.freedesktop.org/autostart-spec/latest/>
fn autostart_folders() -> Vec<PathBuf> {
    let own = set("XDG_CONFIG_HOME").map(PathBuf::from);
    let own = own.or_else(|| Some(Path::new(&set("HOME")?).join(".config")));
    let shared = set("XDG_CONFIG_DIRS").unwrap_or("/etc/xdg".into());
    let all = own.into_iter().chain(env::split_paths(&shared));
    all.map(|folder| folder.join("autostart")).collect()
}

/// Where the menu comes from, the user's own first.
fn folders() -> Vec<PathBuf> {
    let own = set("XDG_DATA_HOME").map(PathBuf::from);
    let own = own.or_else(|| Some(Path::new(&set("HOME")?).join(".local/share")));
    let shared = set("XDG_DATA_DIRS").unwrap_or("/usr/local/share:/usr/share".into());
    let all = own.into_iter().chain(env::split_paths(&shared));
    all.map(|folder| folder.join("applications")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, name: &str) -> Entry {
        Entry {
            app: App {
                id: id.into(),
                name: name.into(),
                also: vec![id.rsplit('.').next().unwrap().into()],
                kinds: Vec::new(),
                icon: String::new(),
            },
            path: "/menu/x.desktop".into(),
            class: None,
            shown: true,
        }
    }

    #[test]
    fn reads_what_systemd_calls_an_app() {
        let names = |unit: &str| service(unit).map(|running| running.names);
        let firefox = "app-org.mozilla.firefox@577627ea7aee444db3562ac2a7e5585b.service";
        assert_eq!(names(firefox).unwrap(), ["org.mozilla.firefox"]);
        assert_eq!(names("app-org.x.Term.service").unwrap(), ["org.x.Term"]);
        let gnome = names("app-gnome-org.gnome.Text\\x2dEditor-3272.scope").unwrap();
        assert_eq!(gnome[1], "org.gnome.Text-Editor");
        for other in [
            "app-org.kde.kdeconnect.daemon@autostart.service",
            "dconf.service",
            "app-x",
            "cgroup.procs",
        ] {
            assert_eq!(names(other), None, "{other}");
        }
        assert_eq!(unescape(&escape("a-b c@ş")), "a-b c@ş");
        assert_eq!(unescape("a\\x"), "a");
    }

    #[test]
    fn names_what_is_open_once_and_never_itself() {
        let entries = [
            entry("org.mozilla.firefox", "Firefox"),
            entry(PEEKORO, "Peekoro"),
        ];
        let installed: Vec<_> = entries.iter().map(|entry| entry.app.clone()).collect();
        let running = |name: &str, window: &str| Running {
            names: vec![name.into()],
            window: Some(window.to_owned()).filter(|window| !window.is_empty()),
        };
        let all = [
            running("own-tool", "{own-tool}"),
            running("org.mozilla.firefox", "{org.mozilla.firefox}"),
            running("firefox", "{firefox}"),
            running(PEEKORO, "{0}"),
            running("some-daemon", ""),
        ];
        let open = names(&all, &entries, &installed);
        let open: Vec<_> = open
            .iter()
            .map(|o| (&*o.name, o.window.as_deref()))
            .collect();
        let firefox = ("Firefox", Some("{org.mozilla.firefox}"));
        assert_eq!(open, [firefox, ("own-tool", Some("{own-tool}"))]);
    }

    #[test]
    fn hands_over_nothing_but_the_entry() {
        let entry = entry("org.mozilla.firefox", "Firefox");
        for plasma in [false, true] {
            for command in ways(&entry, plasma) {
                let last = command.get_args().last().unwrap();
                assert!(last == "org.mozilla.firefox" || last == "/menu/x.desktop");
            }
        }
    }

    #[test]
    #[ignore = "asks the desktop"]
    fn the_desktop_still_answers_like_this() {
        let installed = installed(Language::English);
        assert!(!installed.is_empty());
        assert!(open(&installed).is_some());
        if desktops().iter().any(|desktop| desktop == "KDE") {
            let windows = windows().expect("KWin tells its windows");
            assert!(!raise("{00000000-0000-0000-0000-000000000000}"));
            println!("{} apps, {} windows", installed.len(), windows.len());
        }
    }
}
