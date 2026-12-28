//! What Peeko's words are in the user's language. Everything else only says which words it means,
//! so that a change of the language reaches them all. The words themselves are in `words/`.

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    Turkish,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::English, Language::Turkish];

    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Turkish => "tr",
        }
    }

    /// In the language itself, so that its speakers find it in any other.
    pub fn name(self) -> Text {
        Text::Exactly(
            match self {
                Language::English => "English",
                Language::Turkish => "Türkçe",
            }
            .into(),
        )
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.code() == code)
    }

    /// The first one Peeko speaks of those the user prefers, given as tags like `tr-TR`.
    pub fn preferred(tags: impl IntoIterator<Item = String>) -> Self {
        tags.into_iter()
            .find_map(|tag| Self::from_code(&two_letters(&tag)))
            .unwrap_or(Language::English)
    }

    fn source(self) -> &'static str {
        match self {
            Language::English => include_str!("../words/en.ftl"),
            Language::Turkish => include_str!("../words/tr.ftl"),
        }
    }
}

/// The language in a tag like `tr-TR` or `tr_TR`.
pub fn two_letters(tag: &str) -> String {
    let language = tag.split(['-', '_', '.']).next();
    language.unwrap_or_default().to_ascii_lowercase()
}

/// Something to say or to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Text {
    /// The same in every language, such as a name.
    Exactly(String),
    Words {
        id: &'static str,
        /// Which one, where the language has several. Any number will do.
        pick: usize,
        args: Vec<(&'static str, Arg)>,
    },
}

/// What is filled in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Arg {
    Name(String),
    /// Decides between singular and plural.
    Count(u64),
    /// As Rust writes it. Every language has its own commas.
    Number(String),
    Text(Box<Text>),
}

impl Text {
    pub const fn new(id: &'static str) -> Self {
        Self::one_of(id, 0)
    }

    pub const fn one_of(id: &'static str, pick: usize) -> Self {
        Text::Words {
            id,
            pick,
            args: Vec::new(),
        }
    }

    fn with(mut self, name: &'static str, arg: Arg) -> Self {
        if let Text::Words { args, .. } = &mut self {
            args.push((name, arg));
        }
        self
    }

    pub fn name(self, name: &'static str, value: impl Into<String>) -> Self {
        self.with(name, Arg::Name(value.into()))
    }

    pub fn count(self, name: &'static str, value: u64) -> Self {
        self.with(name, Arg::Count(value))
    }

    pub fn number(self, name: &'static str, value: impl ToString) -> Self {
        self.with(name, Arg::Number(value.to_string()))
    }

    pub fn text(self, name: &'static str, value: Text) -> Self {
        self.with(name, Arg::Text(value.into()))
    }
}

/// The names of all the texts in a file.
fn ids(source: &'static str) -> impl Iterator<Item = &'static str> {
    source
        .lines()
        .filter(|line| line.starts_with(|c: char| c.is_ascii_alphabetic()))
        .filter_map(|line| Some(line.split_once('=')?.0.trim()))
}

/// Starts the names of the fixed texts in the bubble and the window.
const PAGE: &str = "page-";

pub struct Words {
    bundle: FluentBundle<FluentResource>,
    pages: Vec<&'static str>,
    decimal: String,
    thousands: String,
}

impl Words {
    pub fn new(language: Language) -> Self {
        let source = language.source();
        // The tests read every file. A mistake in one would leave out only what it is in.
        let resource = FluentResource::try_new(source.into()).unwrap_or_else(|(some, _)| some);
        let mut bundle =
            FluentBundle::new_concurrent(language.code().parse().into_iter().collect());
        // Marks for mixing left-to-right with right-to-left. Not every font hides them.
        bundle.set_use_isolating(false);
        bundle.add_resource_overriding(resource);
        let mut words = Self {
            bundle,
            pages: ids(source).filter(|id| id.starts_with(PAGE)).collect(),
            decimal: ".".into(),
            thousands: String::new(),
        };
        words.decimal = words.say(&Text::new("decimal"));
        words.thousands = words.say(&Text::new("thousands"));
        words
    }

    pub fn say(&self, text: &Text) -> String {
        self.try_say(text).unwrap_or_else(|problem| {
            debug_assert!(false, "{problem}");
            String::new()
        })
    }

    fn try_say(&self, text: &Text) -> Result<String, String> {
        let (id, pick, args) = match text {
            Text::Exactly(text) => return Ok(text.clone()),
            Text::Words { id, pick, args } => (id, pick, args),
        };
        let message = self.bundle.get_message(id);
        let message = message.ok_or_else(|| format!("no words for {id}"))?;
        let choices: Vec<_> = message.attributes().map(|choice| choice.value()).collect();
        let pattern = message
            .value()
            .or_else(|| choices.get(pick % choices.len().max(1)).copied())
            .ok_or_else(|| format!("{id} is empty"))?;
        let mut filled = FluentArgs::new();
        for (name, arg) in args {
            let value = match arg {
                Arg::Name(name) => FluentValue::from(name.clone()),
                Arg::Count(count) => FluentValue::from(*count),
                Arg::Number(digits) => FluentValue::from(self.number(digits)),
                Arg::Text(text) => FluentValue::from(self.try_say(text)?),
            };
            filled.set(*name, value);
        }
        let mut errors = Vec::new();
        let said = self
            .bundle
            .format_pattern(pattern, Some(&filled), &mut errors);
        match errors.first() {
            Some(error) => Err(format!("{id}: {error}")),
            None => Ok(said.into_owned()),
        }
    }

    /// The fixed texts and their names. `%1` stands for a number.
    pub fn pages(&self) -> impl Iterator<Item = (&'static str, String)> {
        self.pages.iter().map(|&id| {
            let text = self.say(&Text::new(id).name("n", "%1"));
            (id.trim_start_matches(PAGE), text)
        })
    }

    fn number(&self, digits: &str) -> String {
        let (sign, digits) = match digits.strip_prefix('-') {
            Some(digits) => ("-", digits),
            None => ("", digits),
        };
        let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
        let mut text = String::from(sign);
        for (i, digit) in whole.chars().enumerate() {
            if i > 0 && (whole.len() - i).is_multiple_of(3) {
                text.push_str(&self.thousands);
            }
            text.push(digit);
        }
        if !part.is_empty() {
            text.push_str(&self.decimal);
            text.push_str(part);
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::{fs, path::Path};

    use super::*;

    /// The longest that is ever filled in.
    fn longest(name: &str) -> &'static str {
        match name {
            "name" => "a-long-folder-nam...",
            "limit" => "session",
            "sign" => "+",
            "change" => "12.3",
            // A gram of gold in won
            "price" => "234567",
            "home" => "TRY",
            "date" => "23 Dec",
            "sky" => "",
            _ => "100",
        }
    }

    /// Every text of a file with what is written there.
    fn entries(language: Language) -> BTreeMap<&'static str, String> {
        let mut entries: BTreeMap<_, String> = BTreeMap::new();
        let mut current = None;
        for line in language.source().lines().filter(|l| !l.starts_with('#')) {
            if line.starts_with(|c: char| c.is_ascii_alphabetic()) {
                current = Some(line.split_once('=').unwrap().0.trim());
            }
            if let Some(id) = current {
                let entry = entries.entry(id).or_default();
                entry.push_str(line);
                entry.push('\n');
            }
        }
        entries
    }

    fn variables(entry: &str) -> BTreeSet<&str> {
        entry
            .split('$')
            .skip(1)
            .map(|rest| {
                let end = rest.find(|c: char| !c.is_ascii_alphanumeric() && c != '_');
                &rest[..end.unwrap_or(rest.len())]
            })
            .collect()
    }

    /// Everything a text can become, with the longest that can be filled in.
    fn versions(words: &Words, id: &'static str, entry: &str) -> Vec<String> {
        let picks = entry.lines().filter(|l| l.trim_start().starts_with('.'));
        let limits: &[&str] = if entry.contains("$limit") {
            &["session", "week", "other"]
        } else {
            &[""]
        };
        let mut all = Vec::new();
        for pick in 0..picks.count().max(1) {
            for limit in limits {
                for count in [1, 2, 5, 11, 12] {
                    let mut text = Text::one_of(id, pick);
                    for name in variables(entry) {
                        text = match name {
                            "idle" | "busy" | "month" | "day" | "minutes" | "seconds" => {
                                text.count(leak(name), count)
                            }
                            "limit" => text.name("limit", *limit),
                            "name" if id.contains("-rate-") => text.name("name", "USD"),
                            "name" if id.contains("-most-") => {
                                text.name("name", "a-long-app-name...")
                            }
                            "name" if id.contains("-limit-") => text.name("name", "a-long-mode..."),
                            "change" | "price" | "percent" | "n" | "temp" | "feels" => {
                                text.number(leak(name), longest(name))
                            }
                            _ => text.name(leak(name), longest(name)),
                        };
                    }
                    let said = words.try_say(&text);
                    all.push(said.unwrap_or_else(|problem| panic!("{problem}")));
                }
            }
        }
        all
    }

    fn leak(name: &str) -> &'static str {
        name.to_owned().leak()
    }

    /// Chinese, Japanese and Korean letters are twice as wide.
    fn width(text: &str) -> usize {
        let wide = |c: char| matches!(c, '\u{1100}'..='\u{115F}' | '\u{2E80}'..='\u{A4CF}' | '\u{AC00}'..='\u{D7A3}' | '\u{F900}'..='\u{FAFF}' | '\u{FE30}'..='\u{FE6F}' | '\u{FF00}'..='\u{FF60}');
        text.chars().map(|c| if wide(c) { 2 } else { 1 }).sum()
    }

    fn files() -> impl Iterator<Item = (String, String)> {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        [
            "core/src",
            "apps/src",
            "app/src",
            "app/qml",
            "app/qml/window",
        ]
        .into_iter()
        .flat_map(move |folder| fs::read_dir(crates.join(folder)).unwrap())
        .map(|file| file.unwrap().path())
        .filter(|path| path.is_file())
        .map(|path| {
            let text = fs::read_to_string(&path).unwrap();
            // Tests may say what they like
            let code = text.split("#[cfg(test)]").next().unwrap().to_owned();
            (path.display().to_string(), code)
        })
    }

    #[test]
    fn every_file_can_be_read_to_the_end() {
        for language in Language::ALL {
            let read = FluentResource::try_new(language.source().into());
            let problems = read.err().map(|(_, problems)| problems);
            assert_eq!(problems, None, "{language:?}");
            let mut seen = BTreeSet::new();
            for id in ids(language.source()) {
                assert!(seen.insert(id), "{language:?} has {id} twice");
            }
        }
    }

    #[test]
    fn every_language_says_the_same_things() {
        let english = entries(Language::English);
        for language in Language::ALL {
            let other = entries(language);
            for (id, entry) in &english {
                let same = other.get(id);
                let same = same.unwrap_or_else(|| panic!("{language:?} lacks {id}"));
                assert_eq!(variables(entry), variables(same), "{language:?} {id}");
            }
            for id in other.keys() {
                assert!(english.contains_key(id), "{language:?} made up {id}");
            }
        }
    }

    #[test]
    fn everything_fits_the_bubble() {
        for language in Language::ALL {
            let words = Words::new(language);
            for (id, entry) in entries(language) {
                for text in versions(&words, id, &entry) {
                    assert!(!text.is_empty(), "{language:?} {id}");
                    let (all, lines) = match id.split('-').collect::<Vec<_>>()[..] {
                        ["act", ..] => (24, 1),
                        ["say", "rate" | "gold", _] => (52, 2),
                        ["say" | "tip", ..] => (48, 1),
                        // These have a place in the bubble
                        ["set", "position" | "energy" | "watches_claude" | "chats"] => (18, 1),
                        ["set", _] => (28, 1),
                        ["value", _] => (18, 1),
                        _ => continue,
                    };
                    assert!(width(&text) <= all, "{language:?} {id}: {text}");
                    assert_eq!(text.lines().count(), lines, "{language:?} {id}: {text}");
                    let line = text.lines().map(width).max().unwrap();
                    assert!(lines == 1 || line <= 26, "{language:?} {id}: {text}");
                }
            }
        }
    }

    #[test]
    fn the_tabs_fit_beside_the_buttons_of_the_panel() {
        for language in Language::ALL {
            let words = Words::new(language);
            let tabs = [
                "page-computer",
                "page-agents",
                "page-rates",
                "page-weather",
                "page-tools",
            ];
            // One name at a time stands between the pictures and the buttons
            for tab in tabs {
                let name = words.say(&Text::new(tab));
                assert!(width(&name) <= 10, "{language:?}: {name}");
            }
        }
    }

    /// A wrong name would only show as a gap in the bubble.
    #[test]
    fn all_words_exist_and_all_are_used() {
        let known: BTreeSet<_> = ids(Language::English.source()).collect();
        let mut used = BTreeSet::new();
        for (file, code) in files() {
            let mut take = |id: String| {
                assert!(known.contains(&*id), "{file} asks for {id}");
                used.insert(id);
            };
            for quoted in code.split('"').skip(1).step_by(2) {
                let kinds = [
                    "act-", "say-", "note-", "sky-", "set-", "value-", "limit-", "tip-",
                ];
                if kinds.iter().any(|kind| quoted.starts_with(kind)) || known.contains(quoted) {
                    take(quoted.to_owned());
                }
            }
            for word in code
                .split("words.")
                .skip(1)
                .filter(|_| file.ends_with(".qml"))
            {
                let end = word.find(|c: char| !c.is_ascii_alphanumeric() && c != '_');
                take(format!("{PAGE}{}", &word[..end.unwrap()]));
            }
        }
        let unused: Vec<_> = known.iter().filter(|id| !used.contains(**id)).collect();
        assert!(unused.is_empty(), "{unused:?}");
    }

    #[test]
    fn writes_numbers_the_way_the_language_does() {
        let words = Words::new(Language::English);
        assert_eq!(words.number("1234567.80"), "1,234,567.80");
        assert_eq!(words.number("-3"), "-3");
        assert_eq!(words.number("-123"), "-123");
        let words = Words::new(Language::Turkish);
        assert_eq!(words.number("5466"), "5.466");
        assert_eq!(words.number("0.0194"), "0,0194");
    }

    #[test]
    fn speaks_the_first_language_it_knows() {
        let preferred = |tags: &[&str]| Language::preferred(tags.iter().map(|t| t.to_string()));
        assert_eq!(preferred(&["tr-TR", "en-US"]), Language::Turkish);
        assert_eq!(preferred(&["ja-JP", "tr"]), Language::Turkish);
        assert_eq!(preferred(&["en_US.UTF-8", "tr-TR"]), Language::English);
        assert_eq!(preferred(&["C"]), Language::English);
        assert_eq!(preferred(&[]), Language::English);
    }

    #[test]
    fn picks_one_of_several() {
        let words = Words::new(Language::English);
        let said = |pick| words.say(&Text::one_of("act-jump", pick));
        assert_eq!(said(0), "Wheee!");
        assert_eq!(said(1), "Did you see that?");
        assert_eq!(said(usize::MAX - 1), said(0));
    }
}
