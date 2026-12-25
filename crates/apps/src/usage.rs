//! Adds up what apps and services use. systemd keeps each of them in a group of its own, and the
//! kernel counts for every group: <https://docs.kernel.org/admin-guide/cgroup-v2.html>

use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::Path;
use std::thread::available_parallelism;
use std::time::{Duration, Instant};

use peekoro_core::usage::{Usage, User};
use peekoro_core::words::{Language, Text, Words};

use crate::entries::{Entry, belongs};
use crate::linux::{app_names, entries, every_entry, unescape};

const ROOT: &str = "/sys/fs/cgroup";
/// The load is an average over this long, so that the order does not jump about.
const WINDOW: Duration = Duration::from_secs(5);
/// What parts of the system are for. Most people have never heard their names. Also counts for names
/// that go on after a hyphen.
const PARTS: [(&str, &[&str]); 16] = [
    ("use-firewall", &["firewalld", "ufw"]),
    ("use-profiles", &["tuned", "power-profiles-daemon"]),
    (
        "use-permissions",
        &[
            "xdg-desktop-portal",
            "xdg-document-portal",
            "xdg-permission-store",
        ],
    ),
    ("use-authorization", &["polkit", "polkitd"]),
    (
        "use-sound",
        &[
            "pipewire",
            "wireplumber",
            "pulseaudio",
            "alsa-state",
            "alsa-restore",
            "rtkit",
        ],
    ),
    ("use-messages", &["dbus"]),
    ("use-network", &["NetworkManager", "wpa_supplicant", "iwd"]),
    ("use-power", &["upower"]),
    ("use-nvidia", &["nvidia-powerd"]),
    ("use-asus", &["asusd", "asus-shutdown"]),
    ("use-printers", &["cups"]),
    ("use-colors", &["colord"]),
    ("use-disks", &["udisks2", "smartd", "smartmontools"]),
    ("use-cards", &["pcscd"]),
    (
        "use-accessibility",
        &["at-spi-dbus-bus", "org.a11y.atspi.Registry"],
    ),
    ("use-push", &["kunifiedpush-distributor"]),
];
/// Slices in slices.
const DEEPEST: usize = 8;

/// Whether this system keeps such groups.
pub fn measures() -> bool {
    Path::new(ROOT).join("cgroup.controllers").exists() && Path::new("/run/systemd/system").exists()
}

#[derive(Debug, Clone, Copy, Default)]
struct Count {
    /// Microseconds of work since it started.
    cpu: u64,
    ram: u64,
}

type Counts = HashMap<String, Count>;

pub struct Meter {
    language: Language,
    names: Names,
    /// What each group is called, so that it is looked for only once.
    known: HashMap<String, (String, String)>,
    looks: VecDeque<(Instant, Counts)>,
}

impl Meter {
    pub fn new(language: Language) -> Self {
        Self {
            language,
            names: Names {
                menu: entries(language.code()),
                every: every_entry(language.code()),
                words: Words::new(language),
            },
            known: HashMap::new(),
            looks: VecDeque::new(),
        }
    }

    /// For which language it finds the names.
    pub fn language(&self) -> Language {
        self.language
    }

    /// Nothing the first time, because the load is a difference between two looks.
    pub fn look(&mut self) -> Option<Usage> {
        let mut counts = Counts::new();
        collect(Path::new(ROOT), DEEPEST, &mut counts);
        self.add(Instant::now(), counts)
    }

    fn add(&mut self, now: Instant, counts: Counts) -> Option<Usage> {
        // The oldest one that is left has to reach back over the whole window
        while self
            .looks
            .get(1)
            .is_some_and(|(at, _)| now.duration_since(*at) >= WINDOW)
        {
            self.looks.pop_front();
        }
        let usage = self.looks.front().map(|(since, before)| {
            let over = now.duration_since(*since);
            let cores = available_parallelism().map_or(1, usize::from);
            let whole = (over.as_micros() as f32 * cores as f32).max(1.0);
            let mut users: Vec<User> = Vec::new();
            for (group, count) in &counts {
                // One that is new has started to count at zero
                let earlier = before.get(group).map_or(0, |count| count.cpu);
                let cpu = count.cpu.saturating_sub(earlier) as f32 / whole * 100.0;
                let unit = group.rsplit('/').next().unwrap_or(group);
                let known = self.known.entry(group.clone());
                let (name, icon) = known.or_insert_with(|| {
                    if unit.starts_with("run-") {
                        // Started by hand and without a name of its own
                        let program = program(Path::new(group));
                        return self.names.of(&program.unwrap_or(unit.to_owned()));
                    }
                    self.names.of(unit)
                });
                if let Some(user) = users.iter_mut().find(|user| user.name == *name) {
                    user.cpu += cpu;
                    user.ram += count.ram;
                    if user.icon.is_empty() {
                        user.icon.clone_from(icon);
                    }
                } else {
                    users.push(User {
                        name: name.clone(),
                        icon: icon.clone(),
                        cpu,
                        ram: count.ram,
                    });
                }
            }
            Usage { users, over }
        });
        self.known.retain(|group, _| counts.contains_key(group));
        self.looks.push_back((now, counts));
        usage
    }
}

/// The numbers of every app and service. What is inside of one belongs to it.
fn collect(folder: &Path, deep: usize, all: &mut Counts) {
    for inner in fs::read_dir(folder).into_iter().flatten().flatten() {
        if !inner.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let (path, name) = (inner.path(), inner.file_name());
        let Some(name) = name.to_str() else { continue };
        let single = name.ends_with(".service") || name.ends_with(".scope");
        // The one of a user holds everything that user runs
        if single && !name.starts_with("user@") {
            if let Some(count) = count(&path) {
                all.insert(path.display().to_string(), count);
            }
        } else if deep > 0 {
            collect(&path, deep - 1, all);
        }
    }
}

fn count(group: &Path) -> Option<Count> {
    let read = |file: &str| fs::read_to_string(group.join(file)).ok();
    let field = |text: &str, name: &str| {
        let mut lines = text.lines().filter_map(|line| line.split_once(' '));
        lines.find(|(key, _)| *key == name)?.1.parse::<u64>().ok()
    };
    let memory = read("memory.stat");
    let memory = |name| memory.as_ref().and_then(|text| field(text, name));
    Some(Count {
        cpu: field(&read("cpu.stat")?, "usage_usec")?,
        // Files that are only kept in case somebody needs them again are not taken from anybody
        ram: memory("anon").unwrap_or(0) + memory("shmem").unwrap_or(0),
    })
}

/// The first program in a group.
fn program(group: &Path) -> Option<String> {
    let first = fs::read_to_string(group.join("cgroup.procs")).ok()?;
    let name = fs::read_to_string(format!("/proc/{}/comm", first.lines().next()?)).ok()?;
    Some(name.trim().to_owned()).filter(|name| !name.is_empty())
}

/// Where the names of the units come from.
struct Names {
    menu: Vec<Entry>,
    /// Also what the menu leaves out.
    every: Vec<Entry>,
    words: Words,
}

impl Names {
    /// The name and the icon of a unit, as the menu shows them if it is an app.
    fn of(&self, unit: &str) -> (String, String) {
        let Some((names, _)) = app_names(unit) else {
            return self.of_service(unit);
        };
        let app = |name: &str| {
            let by_name = || {
                let mut entries = self.menu.iter();
                entries.find(|entry| entry.app.name.eq_ignore_ascii_case(name))
            };
            belongs(&self.menu, name).or_else(by_name).map(shown)
        };
        // Some start their parts under names that only begin with their own
        let first = names
            .first()
            .and_then(|name| name.split('-').next())
            .filter(|_| names.len() > 1);
        let mut all = names.iter().map(String::as_str).chain(first);
        let found = all.find_map(app);
        let hidden = || names.iter().find_map(|name| by_id(&self.every, name));
        found.or_else(hidden).unwrap_or_else(|| {
            let name = names.first().map_or(unit, String::as_str);
            (service_name(name), String::new())
        })
    }

    fn of_service(&self, unit: &str) -> (String, String) {
        let name = unit.trim_end_matches(".service").trim_end_matches(".scope");
        let name = unescape(name.split('@').next().unwrap_or(name));
        let dbus = over_dbus(&name);
        let name = dbus.unwrap_or(&name);
        let is = |part: &&str| {
            let rest = name.strip_prefix(*part);
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
        };
        if let Some((id, _)) = PARTS.iter().find(|(_, parts)| parts.iter().any(is)) {
            return (self.words.say(&Text::new(id)), String::new());
        }
        // Such as kwalletd6, which is only kwalletd in its file
        let plain = name.trim_end_matches(|c: char| c.is_ascii_digit());
        let app = by_id(&self.menu, name);
        let hidden = || {
            dbus?;
            // KDE Connect leaves out the end of its own
            let daemon = format!("{name}.daemon");
            let mut ids = [name, plain, &daemon].into_iter();
            ids.find_map(|id| by_id(&self.every, id))
        };
        let found = app.or_else(hidden);
        found.unwrap_or_else(|| (service_name(unit), String::new()))
    }
}

fn by_id(entries: &[Entry], id: &str) -> Option<(String, String)> {
    let mut entries = entries.iter();
    let entry = entries.find(|entry| entry.app.id.eq_ignore_ascii_case(id));
    entry.map(shown)
}

fn shown(entry: &Entry) -> (String, String) {
    (entry.app.name.clone(), entry.app.icon.clone())
}

/// The name of what was started over D-Bus: dbus-:1.2-org.example.Name
fn over_dbus(name: &str) -> Option<&str> {
    let rest = name.strip_prefix("dbus-:")?;
    Some(rest.split_once('-').map_or(rest, |(_, name)| name))
}

/// What people call it, without what only systemd needs.
fn service_name(unit: &str) -> String {
    let name = unit.trim_end_matches(".service").trim_end_matches(".scope");
    let name = unescape(name.split('@').next().unwrap_or(name));
    if name.starts_with("session-") {
        return String::new();
    }
    let name = over_dbus(&name).unwrap_or(&name);
    let families = [
        ("plasma", "Plasma"),
        ("systemd", "systemd"),
        ("init", "systemd"),
        ("docker", "Docker"),
        ("containerd", "Docker"),
        ("libpod", "Podman"),
        ("tailscale", "Tailscale"),
        ("bluetooth", "Bluetooth"),
        ("obex", "Bluetooth"),
    ];
    if let Some((_, family)) = families.iter().find(|(start, _)| name.starts_with(start)) {
        return (*family).to_owned();
    }
    let name = name
        .trim_end_matches("daemon")
        .trim_end_matches(['-', '.', '_']);
    let is_id = name.split('.').count() > 2;
    let name = name.trim_end_matches(".app").trim_end_matches(".desktop");
    let name = name.rsplit('.').next().filter(|_| is_id).unwrap_or(name);
    if name.is_empty() {
        return unit.to_owned();
    }
    if name.contains(char::is_uppercase) {
        return name.to_owned();
    }
    let name = name.replace('-', " ");
    let mut letters = name.chars();
    let first = letters.next().map(|c| c.to_uppercase().to_string());
    first.unwrap_or_default() + letters.as_str()
}

#[cfg(test)]
mod tests {
    use peekoro_core::apps::App;

    use super::*;

    fn entry(id: &str, name: &str) -> Entry {
        Entry {
            app: App {
                id: id.into(),
                name: name.into(),
                also: vec![id.rsplit('.').next().unwrap().into()],
                icon: "icon".into(),
                ..App::default()
            },
            path: "/menu/x.desktop".into(),
            class: None,
            shown: true,
        }
    }

    fn menu() -> Vec<Entry> {
        vec![
            entry("org.mozilla.firefox", "Firefox"),
            entry("org.mozilla.thunderbird", "Thunderbird"),
            entry("com.mitchellh.ghostty", "Ghostty"),
            entry("rustdesk", "RustDesk"),
            // Its name is not kept a second time
            Entry {
                app: App {
                    also: Vec::new(),
                    ..entry("org.example.Files", "Files").app
                },
                ..entry("", "")
            },
        ]
    }

    fn names(language: Language) -> Names {
        let hidden = |id, name| Entry {
            shown: false,
            ..entry(id, name)
        };
        Names {
            menu: menu(),
            every: vec![
                hidden("org.kde.kwalletd", "KDE Wallet Service"),
                hidden("org.kde.kdeconnect.daemon", "KDE Connect"),
                hidden("sealertauto", "SELinux Troubleshooter"),
                hidden("getty", "Not over D-Bus"),
            ],
            words: Words::new(language),
        }
    }

    #[test]
    fn calls_everything_what_people_call_it() {
        let names = names(Language::English);
        for (unit, name) in [
            ("app-org.mozilla.firefox@fa45.service", "Firefox"),
            ("app-org.mozilla.firefox-3272.scope", "Firefox"),
            ("app-thunderbird@autostart.service", "Thunderbird"),
            ("app-ghostty-surface-transient-91.scope", "Ghostty"),
            (
                "app-Proton\\x20Mail\\x20Bridge@autostart.service",
                "Proton Mail Bridge",
            ),
            (
                "app-org.kde.kdeconnect.daemon@autostart.service",
                "KDE Connect",
            ),
            (
                "app-sealertauto@autostart.service",
                "SELinux Troubleshooter",
            ),
            ("rustdesk.service", "RustDesk"),
            ("rustdesk-helper.service", "Rustdesk helper"),
            ("app-dev.example.app@1f.service", "Example"),
            ("docker.service", "Docker"),
            ("containerd.service", "Docker"),
            ("docker-5f2b9c.scope", "Docker"),
            ("tailscaled.service", "Tailscale"),
            ("plasma-kwin_wayland.service", "Plasma"),
            ("systemd-journald.service", "systemd"),
            ("init.scope", "systemd"),
            ("NetworkManager.service", "Network"),
            ("tuned-ppd.service", "Power profiles"),
            ("tunedo.service", "Tunedo"),
            ("dbus-broker.service", "Messages between apps"),
            (
                "dbus-:1.31-org.a11y.atspi.Registry@0.service",
                "Accessibility",
            ),
            ("obex.service", "Bluetooth"),
            ("dbus-:1.1-org.kde.kdeconnect@0.service", "KDE Connect"),
            ("accounts-daemon.service", "Accounts"),
            ("ssh-agent.service", "Ssh agent"),
            (
                "dbus-:1.1-org.kde.kwalletd6@0.service",
                "KDE Wallet Service",
            ),
            ("getty@tty1.service", "Getty"),
            ("session-2.scope", ""),
        ] {
            let (found, icon) = names.of(unit);
            assert_eq!(found, name, "{unit}");
            let mut apps = names.menu.iter().chain(&names.every);
            let is_app = apps.any(|entry| entry.app.name == name);
            assert_eq!(!icon.is_empty(), is_app, "{unit}");
        }
    }

    #[test]
    fn names_the_parts_of_the_system_in_every_language() {
        for language in Language::ALL {
            let names = names(language);
            let mut all: Vec<_> = PARTS
                .iter()
                .map(|(_, parts)| {
                    let mut parts = parts.iter().map(|p| names.of(&format!("{p}.service")).0);
                    let first = parts.next().unwrap();
                    assert!(parts.all(|other| other == first), "{first}");
                    first
                })
                .collect();
            all.sort();
            all.dedup();
            assert_eq!(all.len(), PARTS.len(), "two parts share a name: {all:?}");
        }
        assert_eq!(
            names(Language::Turkish).of("ufw.service").0,
            "Güvenlik duvarı"
        );
    }

    #[test]
    fn adds_up_what_belongs_together() {
        let cores = available_parallelism().map_or(1, usize::from) as u64;
        let mut meter = Meter {
            language: Language::English,
            names: names(Language::English),
            known: HashMap::new(),
            looks: VecDeque::new(),
        };
        // Percent of the whole CPU since the start, for a tenth of a second each
        let counts = |all: &[(&str, u64, u64)]| -> Counts {
            let all = all.iter().map(|&(group, cpu, ram)| {
                let cpu = cpu * cores * 1000;
                (format!("/x/{group}"), Count { cpu, ram })
            });
            all.collect()
        };
        let start = Instant::now();
        let at = |tenths: u64| start + Duration::from_millis(tenths * 100);
        let (one, two) = (
            "app-org.mozilla.firefox@a.service",
            "app-org.mozilla.firefox-7.scope",
        );
        assert_eq!(meter.add(at(0), counts(&[(one, 500, 10)])), None);
        let usage = meter.add(at(1), counts(&[(one, 520, 10), (two, 5, 3)]));
        let users = usage.unwrap().users;
        assert_eq!(users.len(), 1);
        assert_eq!((users[0].name.as_str(), users[0].ram), ("Firefox", 13));
        assert!((users[0].cpu - 25.0).abs() < 0.1, "{users:?}");

        // Later on only the last seconds count, and what has ended is gone
        meter.add(at(30), counts(&[(two, 5, 3)]));
        meter.add(at(60), counts(&[(two, 5, 3)]));
        let usage = meter.add(at(90), counts(&[(two, 5, 3)])).unwrap();
        assert_eq!(usage.over, Duration::from_secs(6));
        assert!(usage.users[0].cpu < 0.1);
        assert_eq!((meter.looks.len(), meter.known.len()), (3, 1));
    }

    #[test]
    #[ignore = "asks the system"]
    fn the_system_still_counts_like_this() {
        assert!(measures());
        let mut meter = Meter::new(Language::Turkish);
        assert_eq!(meter.look(), None);
        std::thread::sleep(Duration::from_millis(400));
        let begun = Instant::now();
        let mut usage = meter.look().unwrap();
        println!("{} in {:?}", usage.users.len(), begun.elapsed());
        usage.users.sort_by_key(|user| std::cmp::Reverse(user.ram));
        for user in &usage.users {
            println!(
                "{:5.1}% {:5} MB {} [{}]",
                user.cpu,
                user.ram >> 20,
                user.name,
                user.icon
            );
        }
        assert!(usage.users.iter().any(|user| user.ram > 0));
    }
}
