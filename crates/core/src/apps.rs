//! Opens apps and lists the open ones when the user asks for it in a chat. An AI only says the name
//! of an app or that the user wants the list. It never learns what is installed or open.

use crate::words::{Text, Words};

/// At once. More would hardly be what somebody means.
const MOST: usize = 3;
/// Names of open apps in the bubble.
const LISTED: usize = 8;
/// Names to choose from, if several fit.
const OFFERED: usize = 4;
/// Characters of a name that the user has made up.
const LONGEST_NAME: usize = 18;
/// Where an answer leaves room for the open apps.
const ROOM: &str = "{apps}";

/// An app from the menu of the desktop.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct App {
    /// What the system calls it.
    pub id: String,
    /// As the menu shows it.
    pub name: String,
    /// The same in English, or a technical name.
    pub also: Vec<String>,
    /// What it is, such as "Web Browser", and what else the menu finds it by.
    pub kinds: Vec<String>,
}

/// What is on this computer, looked up only when an answer needs it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Desk {
    pub installed: Vec<App>,
    /// Names of apps with a window. Nothing if the desktop does not tell.
    pub open: Option<Vec<String>>,
}

/// What an AI has asked for, before anything of it was looked at.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Errand {
    /// Names of apps to open.
    pub open: Vec<String>,
    /// Whether the user wants to know which ones are open.
    pub list: bool,
}

impl Errand {
    pub fn is_empty(&self) -> bool {
        self.open.is_empty() && !self.list
    }

    /// The apps to open, and the answer with the names filled in. It is only for the user: the names
    /// must not get into the next question. Whatever goes wrong is said in our own words.
    pub fn plan(
        &self,
        answer: &str,
        desk: &Desk,
        words: &Words,
    ) -> Result<(Vec<App>, String), Text> {
        if self.open.len() > MOST {
            return Err(Text::new("say-app-too_many").number("n", MOST));
        }
        let mut apps: Vec<App> = Vec::new();
        for name in &self.open {
            let app = desk.find(name, words)?;
            if !apps.contains(app) {
                apps.push(app.clone());
            }
        }
        let mut said = answer.to_owned();
        // It may have been found by something else than the name that the answer has
        let told = |app: &App| {
            let answer = format!(" {} ", plain(answer));
            let mut names = app.also.iter().chain([&app.name]).map(|name| plain(name));
            names.any(|name| !name.is_empty() && answer.contains(&format!(" {name}")))
        };
        if !apps.iter().all(told) {
            let names: Vec<_> = apps.iter().map(|app| app.name.as_str()).collect();
            said = words.say(&Text::new("say-app-opening").name("names", names.join(", ")));
            if self.list {
                said = format!("{said} {ROOM}");
            }
        }
        if self.list {
            let open = desk.open.as_ref().ok_or(Text::new("say-app-unseen"))?;
            if open.is_empty() {
                return Ok((apps, words.say(&Text::new("say-app-none_open"))));
            }
            let mut names = open[..open.len().min(LISTED)].join(", ");
            if open.len() > LISTED {
                let more = Text::new("say-app-more").number("n", open.len() - LISTED);
                names = format!("{names} {}", words.say(&more));
            }
            said = if said.contains(ROOM) {
                said.replace(ROOM, &names)
            } else {
                words.say(&Text::new("say-app-running").name("names", names))
            };
        }
        Ok((apps, said))
    }
}

impl Desk {
    /// The one app that is meant. The best kind of match counts: "code" is Code and not a tool that
    /// has the word in its description.
    fn find(&self, wanted: &str, words: &Words) -> Result<&App, Text> {
        let name = plain(wanted);
        let parts: Vec<_> = name.split(' ').filter(|part| !part.is_empty()).collect();
        let short: String = wanted.trim().chars().take(LONGEST_NAME).collect();
        let nothing = || Text::new("say-app-unknown").name("name", short.clone());
        if parts.is_empty() {
            return Err(nothing());
        }
        // Every word has to begin one of the words of the text
        let within = |text: &str| {
            let text = plain(text);
            let has = |part: &&str| text.split(' ').any(|word| word.starts_with(part));
            name.chars().count() > 1 && parts.iter().all(has)
        };
        let named = |app: &App, fits: &dyn Fn(&str) -> bool| {
            fits(&app.name) || app.also.iter().any(|also| fits(also))
        };
        let same = |text: &str| plain(text) == name;
        let ways: [&dyn Fn(&App) -> bool; 4] = [
            &|app| named(app, &same),
            &|app| named(app, &within),
            &|app| app.kinds.iter().any(|kind| same(kind)),
            &|app| app.kinds.iter().any(|kind| within(kind)),
        ];
        let found = ways.iter().find_map(|fits| {
            let mut found: Vec<&App> = Vec::new();
            for app in self.installed.iter().filter(|app| fits(app)) {
                // The same app can be there twice, such as from two stores
                if !found.iter().any(|other| other.name == app.name) {
                    found.push(app);
                }
            }
            (!found.is_empty()).then_some(found)
        });
        match found.as_deref() {
            None => Err(nothing()),
            Some([app]) => Ok(app),
            Some(several) => {
                let mut names: Vec<_> = several.iter().map(|app| app.name.as_str()).collect();
                let left = names.len().saturating_sub(OFFERED);
                names.truncate(OFFERED);
                let mut names = names.join(", ");
                if left > 0 {
                    let more = Text::new("say-app-more").number("n", left);
                    names = format!("{names} {}", words.say(&more));
                }
                Err(Text::new("say-app-several").name("names", names))
            }
        }
    }
}

/// Without anything that people leave out when they write a name in a hurry.
fn plain(text: &str) -> String {
    let letters = text.chars().flat_map(|c| {
        let c = match c {
            'İ' | 'I' | 'ı' | 'î' => 'i',
            _ => c,
        };
        c.to_lowercase()
    });
    let simple: String = letters
        .map(|c| match c {
            'ş' => 's',
            'ç' => 'c',
            'ğ' => 'g',
            'ö' => 'o',
            'ü' | 'û' => 'u',
            'â' | 'ä' | 'á' | 'à' => 'a',
            'é' | 'è' | 'ê' => 'e',
            // The dot of a capital İ in some spellings
            '\u{307}' => '\u{0}',
            c if c.is_alphanumeric() || c == '+' => c,
            _ => ' ',
        })
        .filter(|c| *c != '\u{0}')
        .collect();
    simple.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::Language;

    fn app(name: &str, also: &[&str], kinds: &[&str]) -> App {
        let all = |texts: &[&str]| texts.iter().map(|text| text.to_string()).collect();
        App {
            id: name.to_lowercase(),
            name: name.into(),
            also: all(also),
            kinds: all(kinds),
        }
    }

    fn desk() -> Desk {
        Desk {
            installed: vec![
                app("Firefox", &["firefox"], &["Web Browser", "internet"]),
                app("Google Chrome", &[], &["Web Browser", "Web Tarayıcı"]),
                app("Dosyalar", &["Files", "nautilus"], &["dosya yönetimi"]),
                app("Konsole", &[], &["Terminal", "Uçbirim"]),
                app("Visual Studio Code", &["code"], &["Text Editor"]),
                app("İşaretçi", &[], &["code highlighter"]),
                app("Steam", &[], &[]),
                app("Steam", &["steam-runtime"], &[]),
            ],
            open: Some(vec!["Firefox".into(), "Konsole".into()]),
        }
    }

    fn found(wanted: &str) -> Result<String, String> {
        let words = Words::new(Language::English);
        let desk = desk();
        let found = desk.find(wanted, &words).map(|app| app.name.clone());
        found.map_err(|text| words.say(&text))
    }

    #[test]
    fn finds_the_app_that_is_meant() {
        for (wanted, name) in [
            ("firefox", "Firefox"),
            ("  FIREFOX ", "Firefox"),
            ("FİREFOX", "Firefox"),
            ("chrome", "Google Chrome"),
            ("code", "Visual Studio Code"),
            ("files", "Dosyalar"),
            ("ucbirim", "Konsole"),
            ("terminal", "Konsole"),
            ("ISARETCI", "İşaretçi"),
            ("steam", "Steam"),
            // A path is only a name like any other
            ("../code", "Visual Studio Code"),
        ] {
            assert_eq!(found(wanted).as_deref(), Ok(name), "{wanted}");
        }
        assert_eq!(found("visual studio").as_deref(), Ok("Visual Studio Code"));
    }

    #[test]
    fn asks_instead_of_guessing() {
        let both = Err("Which one? Firefox, Google Chrome".to_owned());
        assert_eq!(found("web browser"), both);
        assert_eq!(
            found("Photoshop"),
            Err("I can't find Photoshop here.".into())
        );
        // Nothing that is not in the menu can be opened
        for wanted in ["", " ", "f", "/usr/bin/firefox", "rm -rf ~", "*"] {
            assert!(found(wanted).is_err(), "{wanted}");
        }
    }

    fn plan(open: &[&str], list: bool, answer: &str, desk: &Desk) -> Result<String, String> {
        let words = Words::new(Language::English);
        let open = open.iter().map(|name| name.to_string()).collect();
        let done = Errand { open, list }.plan(answer, desk, &words);
        done.map(|(apps, said)| {
            let names: Vec<_> = apps.into_iter().map(|app| app.name).collect();
            format!("{names:?} {said}")
        })
        .map_err(|text| words.say(&text))
    }

    #[test]
    fn says_what_it_really_opens() {
        let plan = |open: &[&str], answer: &str| plan(open, false, answer, &desk());
        let one = plan(&["firefox"], "Firefox'u açıyorum.");
        assert_eq!(one.as_deref(), Ok("[\"Firefox\"] Firefox'u açıyorum."));
        let kind = plan(&["terminal"], "Uçbirimi açıyorum.");
        assert_eq!(kind.as_deref(), Ok("[\"Konsole\"] Opening Konsole."));
        let twice = plan(&["firefox", "Firefox"], "Firefox!");
        assert_eq!(twice.as_deref(), Ok("[\"Firefox\"] Firefox!"));
        // All of them or none
        assert!(plan(&["firefox", "Photoshop"], "Tamam.").is_err());
        assert!(plan(&["firefox", "steam", "code", "files"], "Tamam.").is_err());
    }

    #[test]
    fn fills_in_what_is_open() {
        let mut desk = desk();
        let list = |answer: &str, desk: &Desk| plan(&[], true, answer, desk);
        let filled = list("Şu an {apps} açık.", &desk);
        assert_eq!(
            filled.as_deref(),
            Ok("[] Şu an Firefox, Konsole açık."),
            "in the room for it"
        );
        let forgotten = list("Bir sürü şey açık.", &desk);
        assert_eq!(
            forgotten.as_deref(),
            Ok("[] Open right now: Firefox, Konsole")
        );
        desk.open = Some((1..=11).map(|n| format!("App {n}")).collect());
        let many = list("{apps}", &desk).unwrap();
        assert!(many.ends_with("App 7, App 8 and 3 more"), "{many}");
        desk.open = Some(Vec::new());
        assert_eq!(
            list("{apps}", &desk).as_deref(),
            Ok("[] I see no open windows.")
        );
        desk.open = None;
        assert!(list("{apps}", &desk).is_err());
    }
}
