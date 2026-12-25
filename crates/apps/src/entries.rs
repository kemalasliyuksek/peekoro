//! The menu of a Linux desktop: <https://specifications.freedesktop.org/desktop-entry-spec/latest/>

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use peekoro_core::apps::App;

/// Folders in folders. More than any menu has, and an end to links that go round.
const DEEPEST: usize = 4;

pub struct Entry {
    pub app: App,
    pub path: PathBuf,
    /// What its windows call themselves, if not like the entry.
    pub class: Option<String>,
    /// Whether the menu shows it. Nothing else may be opened.
    pub shown: bool,
}

/// Everything the menu shows. The first folder counts if two have the same entry, even if it only
/// hides it there.
pub fn read_all(folders: &[PathBuf], language: &str, desktops: &[String]) -> Vec<Entry> {
    let mut entries = read_every(folders, language, desktops);
    entries.retain(|entry| entry.shown);
    entries
}

/// Also what the menu leaves out, which is only good for finding out what something is called.
pub fn read_every(folders: &[PathBuf], language: &str, desktops: &[String]) -> Vec<Entry> {
    let mut files = BTreeMap::new();
    for folder in folders {
        let mut here = Vec::new();
        collect(folder, "", DEEPEST, &mut here);
        for (id, path) in here {
            files.entry(id).or_insert(path);
        }
    }
    let entries = files.into_iter().filter_map(|(id, path)| {
        let text = fs::read_to_string(&path).ok()?;
        read(id, path, &text, language, desktops)
    });
    entries.collect()
}

fn collect(folder: &Path, before: &str, deep: usize, all: &mut Vec<(String, PathBuf)>) {
    for file in fs::read_dir(folder).into_iter().flatten().flatten() {
        let (path, name) = (file.path(), file.file_name());
        let Some(name) = name.to_str() else { continue };
        if let Some(name) = name.strip_suffix(".desktop") {
            all.push((format!("{before}{name}"), path));
        } else if deep > 0 && path.is_dir() {
            collect(&path, &format!("{before}{name}-"), deep - 1, all);
        }
    }
}

fn read(
    id: String,
    path: PathBuf,
    text: &str,
    language: &str,
    desktops: &[String],
) -> Option<Entry> {
    let mut fields = HashMap::new();
    let mut ours = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            ours = line == "[Desktop Entry]";
        } else if ours
            && !line.starts_with('#')
            && let Some((key, value)) = line.split_once('=')
        {
            fields.entry(key.trim()).or_insert(value.trim());
        }
    }
    let get = |key: &str| fields.get(key).copied().filter(|value| !value.is_empty());
    let is = |key: &str| get(key) == Some("true");
    let ours = |key: &str| {
        let list = get(key)?;
        Some(list.split(';').any(|d| desktops.iter().any(|own| own == d)))
    };
    let hidden = is("NoDisplay")
        || is("Hidden")
        || ours("OnlyShowIn") == Some(false)
        || ours("NotShowIn") == Some(true)
        || get("TryExec").is_some_and(|program| !is_there(program));
    let starts = get("Exec").is_some() || is("DBusActivatable");
    let shown = !hidden && starts && get("Type") == Some("Application");
    let local = |key: &str| {
        let own = get(&format!("{key}[{language}]")).or_else(|| {
            // Such as pt_BR
            let start = format!("{key}[{language}_");
            fields
                .iter()
                .find(|(k, _)| k.starts_with(&start))
                .map(|(_, v)| *v)
        });
        own.map(plain)
    };
    let english = plain(get("Name")?);
    let name = local("Name").unwrap_or_else(|| english.clone());
    let mut also = vec![english];
    also.extend(id.rsplit('.').next().map(str::to_owned));
    also.retain(|other| *other != name);
    let mut kinds: Vec<String> = Vec::new();
    kinds.extend(local("GenericName"));
    kinds.extend(get("GenericName").map(plain));
    let words = [local("Keywords"), get("Keywords").map(plain)];
    for words in words.into_iter().flatten() {
        let words = words
            .split(';')
            .map(str::trim)
            .filter(|word| !word.is_empty());
        kinds.extend(words.map(str::to_owned));
    }
    Some(Entry {
        shown,
        class: get("StartupWMClass").map(str::to_owned),
        app: App {
            id,
            name,
            also,
            kinds,
            icon: get("Icon").unwrap_or_default().to_owned(),
        },
        path,
    })
}

fn plain(value: &str) -> String {
    value.replace("\\s", " ").replace("\\;", ",")
}

fn is_there(program: &str) -> bool {
    let program = program.trim_matches('"');
    if program.contains('/') {
        return Path::new(program).exists();
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path).any(|folder| folder.join(program).is_file())
}

/// The entry of a window or of a running service.
pub fn belongs<'a>(entries: &'a [Entry], name: &str) -> Option<&'a Entry> {
    let name = name.trim_end_matches(".desktop");
    let same = |other: &str| other.eq_ignore_ascii_case(name);
    let by_id = entries.iter().find(|entry| same(&entry.app.id));
    let by_class = || {
        entries
            .iter()
            .find(|e| e.class.as_deref().is_some_and(same))
    };
    // X11 has only the end of some names
    let by_end = || {
        let mut ends = entries
            .iter()
            .filter(|entry| entry.app.also.last().is_some_and(|end| same(end)));
        ends.next()
    };
    by_id.or_else(by_class).or_else(by_end)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: &str = "[Desktop Entry]\nType=Application\nName=Files\nName[tr]=Dosyalar\n\
        Name[de]=Dateien\nGenericName=File Manager\nKeywords=folder;disk;\nKeywords[tr]=klasör;\n\
        Exec=files %U\nIcon=folder\nStartupWMClass=Org.Files\n\n[Desktop Action new]\nName=New Window\n\
        NoDisplay=true\n";

    fn entry(text: &str) -> Option<Entry> {
        let entry = read(
            "org.example.Files".into(),
            "/x".into(),
            text,
            "tr",
            &["KDE".into()],
        );
        entry.filter(|entry| entry.shown)
    }

    #[test]
    fn reads_what_the_menu_shows() {
        let files = entry(FILES).unwrap();
        assert_eq!(files.app.name, "Dosyalar");
        assert_eq!(files.app.icon, "folder");
        assert_eq!(files.app.also, ["Files", "Files"]);
        assert_eq!(
            files.app.kinds,
            ["File Manager", "klasör", "folder", "disk"]
        );
        for name in [
            "org.example.files",
            "org.files",
            "Files",
            "org.example.Files.desktop",
        ] {
            assert!(
                belongs(std::slice::from_ref(&files), name).is_some(),
                "{name}"
            );
        }
        assert!(belongs(&[files], "file").is_none());
    }

    #[test]
    fn leaves_out_what_the_menu_hides() {
        for line in [
            "NoDisplay=true",
            "Hidden=true",
            "OnlyShowIn=GNOME;",
            "NotShowIn=XFCE;KDE;",
            "TryExec=there-is-no-such-program",
            "TryExec=/there/is/no/such/program",
        ] {
            let text = FILES.replacen("Exec=files %U", &format!("Exec=files %U\n{line}"), 1);
            assert!(entry(&text).is_none(), "{line}");
        }
        assert!(entry(&FILES.replace("Type=Application", "Type=Link")).is_none());
        assert!(entry(&FILES.replace("Exec=files %U\n", "")).is_none());
        assert!(entry(&FILES.replacen("Exec=", "OnlyShowIn=GNOME;KDE;\nExec=", 1)).is_some());
        assert!(entry("garbage").is_none());
    }

    #[test]
    fn the_first_folder_counts() {
        let root = std::env::temp_dir().join(format!("peekoro-apps-{}", std::process::id()));
        let (own, system) = (root.join("own"), root.join("system"));
        fs::create_dir_all(own.join("kde")).unwrap();
        fs::create_dir_all(&system).unwrap();
        fs::write(own.join("a.desktop"), "[Desktop Entry]\nHidden=true\n").unwrap();
        fs::write(system.join("a.desktop"), FILES).unwrap();
        fs::write(system.join("b.desktop"), FILES).unwrap();
        fs::write(own.join("kde/c.desktop"), FILES).unwrap();
        let hidden = FILES.replacen("Exec=", "NoDisplay=true\nExec=", 1);
        fs::write(own.join("d.desktop"), hidden).unwrap();
        let folders = [own, system, root.join("none")];
        let all = read_all(&folders, "en", &[]);
        let every = read_every(&folders, "en", &[]);
        fs::remove_dir_all(root).unwrap();
        // The first one has no name
        assert_eq!(every.len(), 3);
        assert!(every.iter().any(|entry| entry.app.id == "d"));
        let ids: Vec<_> = all.iter().map(|entry| entry.app.id.as_str()).collect();
        assert_eq!(ids, ["b", "kde-c"]);
        assert_eq!(all[0].app.name, "Files");
    }
}
