//! Opens apps and lists the open ones when the user asks for it in a chat. An AI only says the name
//! of an app or that the user wants the list. It never learns what is installed or open.

use crate::words::{Text, Words};

/// At once. More would hardly be what somebody means.
const MOST: usize = 3;
/// Rows of a card.
const LISTED: usize = 6;
/// Names in the bubble, if several fit and there is no card for them.
const OFFERED: usize = 4;
/// Characters of a name that the user has made up.
const LONGEST_NAME: usize = 18;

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
    /// A name in the icon theme or a path.
    pub icon: String,
}

/// An app with a window.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Open {
    pub name: String,
    pub icon: String,
    /// What the desktop calls its window, if it lets us bring that to the front.
    pub window: Option<String>,
}

/// What is on this computer, looked up only when an answer needs it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Desk {
    pub installed: Vec<App>,
    /// Nothing if the desktop does not tell.
    pub open: Option<Vec<Open>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Apps that are open.
    Open,
    /// Apps of which one is to be chosen.
    Which,
    /// Pages on the web that an answer is based on.
    Sources,
    /// Who uses the CPU the most,
    Cpu,
    /// or the memory.
    Ram,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Open => "open",
            Kind::Which => "which",
            Kind::Sources => "sources",
            Kind::Cpu => "cpu",
            Kind::Ram => "ram",
        }
    }
}

/// Hangs below the panel for as long as the answer is there. Only for the user, never for an AI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub kind: Kind,
    pub rows: Vec<Row>,
    /// How many did not fit.
    pub more: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    pub icon: String,
    /// How much it uses, as the user reads it.
    pub amount: String,
    /// The same in percent of the first row.
    pub share: u8,
    pub press: Press,
}

/// What a click on a row does.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Press {
    Open(App),
    Raise(String),
    /// An address on the web.
    Visit(String),
    #[default]
    Nothing,
}

impl Card {
    pub fn new(kind: Kind, mut rows: Vec<Row>) -> Self {
        let more = rows.len().saturating_sub(LISTED);
        rows.truncate(LISTED);
        Self { kind, rows, more }
    }
}

/// What comes of an errand.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    pub open: Vec<App>,
    /// What the user reads. Names from this computer may be in it.
    pub said: String,
    pub card: Option<Card>,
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

    /// Whatever goes wrong is said in our own words.
    pub fn plan(&self, answer: &str, desk: &Desk, words: &Words) -> Result<Plan, Text> {
        if self.open.len() > MOST {
            return Err(Text::new("say-app-too_many").number("n", MOST));
        }
        let mut apps: Vec<App> = Vec::new();
        let mut choice = None;
        for name in &self.open {
            let found = desk.find(name)?;
            if let [app] = found[..] {
                if !apps.contains(app) {
                    apps.push(app.clone());
                }
            } else if choice.is_some() || self.list {
                // There is only one card
                return Err(several(&found, words));
            } else {
                choice = Some(found);
            }
        }
        if let Some(found) = choice {
            let rows = found.into_iter().map(|app| Row {
                name: app.name.clone(),
                icon: app.icon.clone(),
                press: Press::Open(app.clone()),
                ..Row::default()
            });
            return Ok(Plan {
                open: apps,
                said: words.say(&Text::new("say-app-which")),
                card: Some(Card::new(Kind::Which, rows.collect())),
            });
        }
        // It may have been found by something else than the name that the answer has
        let told = |app: &App| {
            let answer = format!(" {} ", plain(answer));
            let mut names = app.also.iter().chain([&app.name]).map(|name| plain(name));
            names.any(|name| !name.is_empty() && answer.contains(&format!(" {name}")))
        };
        let mut said = answer.to_owned();
        if !apps.iter().all(told) {
            let names: Vec<_> = apps.iter().map(|app| app.name.as_str()).collect();
            said = words.say(&opening(&names.join(", ")));
        }
        let mut card = None;
        if self.list {
            let open = desk.open.as_ref().ok_or(Text::new("say-app-unseen"))?;
            if open.is_empty() {
                said = words.say(&Text::new("say-app-none_open"));
            } else {
                let rows = open.iter().map(|open| Row {
                    name: open.name.clone(),
                    icon: open.icon.clone(),
                    press: open.window.clone().map_or(Press::Nothing, Press::Raise),
                    ..Row::default()
                });
                card = Some(Card::new(Kind::Open, rows.collect()));
            }
        }
        Ok(Plan {
            open: apps,
            said,
            card,
        })
    }
}

/// Says that an app is about to open.
pub fn opening(names: &str) -> Text {
    Text::new("say-app-opening").name("names", names)
}

fn several(found: &[&App], words: &Words) -> Text {
    let names: Vec<_> = found.iter().map(|app| app.name.as_str()).collect();
    let left = names.len().saturating_sub(OFFERED);
    let mut names = names[..names.len() - left].join(", ");
    if left > 0 {
        names = format!("{names} {}", words.say(&more(left)));
    }
    Text::new("say-app-several").name("names", names)
}

pub fn more(left: usize) -> Text {
    Text::new("say-app-more").number("n", left)
}

impl Desk {
    /// The app that is meant, or several that fit equally well. The best kind of match counts: "code" is Code and not a tool that
    /// has the word in its description.
    fn find(&self, wanted: &str) -> Result<Vec<&App>, Text> {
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
        found.ok_or_else(nothing)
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
            icon: String::new(),
        }
    }

    fn open(name: &str, window: Option<&str>) -> Open {
        Open {
            name: name.into(),
            icon: String::new(),
            window: window.map(Into::into),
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
            open: Some(vec![open("Firefox", Some("{1}")), open("Konsole", None)]),
        }
    }

    fn found(wanted: &str) -> Result<String, String> {
        let words = Words::new(Language::English);
        let desk = desk();
        let found = desk.find(wanted).map(|found| {
            let names: Vec<_> = found.iter().map(|app| app.name.as_str()).collect();
            names.join(", ")
        });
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
        let both = "Firefox, Google Chrome";
        assert_eq!(found("web browser").as_deref(), Ok(both));
        assert_eq!(
            found("Photoshop"),
            Err("I can't find Photoshop here.".into())
        );
        // Nothing that is not in the menu can be opened
        for wanted in ["", " ", "f", "/usr/bin/firefox", "rm -rf ~", "*"] {
            assert!(found(wanted).is_err(), "{wanted}");
        }
    }

    fn planned(open: &[&str], list: bool, answer: &str, desk: &Desk) -> Result<Plan, String> {
        let words = Words::new(Language::English);
        let open = open.iter().map(|name| name.to_string()).collect();
        let done = Errand { open, list }.plan(answer, desk, &words);
        done.map_err(|text| words.say(&text))
    }

    fn names(card: &Card) -> Vec<&str> {
        card.rows.iter().map(|row| row.name.as_str()).collect()
    }

    #[test]
    fn says_what_it_really_opens() {
        let plan = |open: &[&str], answer: &str| {
            planned(open, false, answer, &desk()).map(|plan| {
                assert_eq!(plan.card, None);
                let names: Vec<_> = plan.open.into_iter().map(|app| app.name).collect();
                format!("{names:?} {}", plan.said)
            })
        };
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
    fn lets_the_user_choose_on_the_card() {
        let plan = planned(&["steam", "web browser"], false, "Tamam.", &desk()).unwrap();
        assert_eq!(plan.open.len(), 1, "what is clear is opened");
        assert_eq!(plan.said, "More than one fits. Which one?");
        let card = plan.card.unwrap();
        assert_eq!(card.kind, Kind::Which);
        assert_eq!(names(&card), ["Firefox", "Google Chrome"]);
        let Press::Open(app) = &card.rows[1].press else {
            panic!("{card:?}");
        };
        assert_eq!(app.name, "Google Chrome");

        // One card cannot ask two things
        let which = Err("Which one? Firefox, Google Chrome".to_owned());
        let wanted = ["web browser", "web browser"];
        assert_eq!(planned(&wanted, false, "Tamam.", &desk()), which);
        assert_eq!(planned(&wanted[..1], true, "Tamam.", &desk()), which);
    }

    #[test]
    fn lists_what_is_open_on_the_card() {
        let mut desk = desk();
        let list = |desk: &Desk| planned(&[], true, "Aşağıda.", desk);
        let plan = list(&desk).unwrap();
        assert_eq!(plan.said, "Aşağıda.");
        let card = plan.card.unwrap();
        assert_eq!(card.kind, Kind::Open);
        assert_eq!((names(&card), card.more), (vec!["Firefox", "Konsole"], 0));
        assert_eq!(card.rows[0].press, Press::Raise("{1}".into()));
        assert_eq!(card.rows[1].press, Press::Nothing);

        let many = (1..=9).map(|n| open(&format!("App {n}"), None));
        desk.open = Some(many.collect());
        let card = list(&desk).unwrap().card.unwrap();
        assert_eq!((card.rows.len(), card.more), (6, 3));
        desk.open = Some(Vec::new());
        let none = list(&desk).unwrap();
        assert_eq!(
            (none.said.as_str(), none.card),
            ("I see no open windows.", None)
        );
        desk.open = None;
        assert!(list(&desk).is_err());
    }
}
