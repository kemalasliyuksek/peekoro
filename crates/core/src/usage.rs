//! Who uses the computer the most: apps and services with their part of the CPU and the memory.
//! Only for the user. An AI can have it shown but never learns what is in it.

use std::time::Duration;

use crate::apps::{Card, Kind, Row};
use crate::news::short;
use crate::words::{Text, Words};

/// Shorter would be chance, and the user is told only once.
const SURE_AFTER: Duration = Duration::from_secs(3);
/// Percent of the CPU. Whoever needs less does not make it hot.
const HEATS: f32 = 10.0;
/// Characters of a name in the bubble.
const NAME: usize = 18;
/// Two that are about equal would take turns otherwise.
const NEARLY: f64 = 0.8;
const MEGABYTE: f64 = 1024.0 * 1024.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Cpu,
    Ram,
}

impl Part {
    pub fn name(self) -> &'static str {
        match self {
            Part::Cpu => "cpu",
            Part::Ram => "ram",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [Part::Cpu, Part::Ram]
            .into_iter()
            .find(|part| part.name() == name)
    }
}

/// An app or a service with everything that belongs to it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct User {
    /// Empty for what runs in a login without a desktop.
    pub name: String,
    /// Empty for a service.
    pub icon: String,
    /// Percent of the whole CPU.
    pub cpu: f32,
    /// Bytes.
    pub ram: u64,
}

impl User {
    fn needs(&self, part: Part) -> f64 {
        match part {
            Part::Cpu => self.cpu.into(),
            Part::Ram => self.ram as f64,
        }
    }

    /// Whether there would be more than a zero to show.
    fn counts(&self, part: Part) -> bool {
        let least = match part {
            Part::Cpu => 0.05,
            Part::Ram => MEGABYTE,
        };
        self.needs(part) >= least
    }

    fn amount(&self, part: Part) -> Text {
        let megabytes = self.ram as f64 / MEGABYTE;
        let short = |value: f64| {
            if value < 9.95 {
                format!("{value:.1}")
            } else {
                format!("{value:.0}")
            }
        };
        match part {
            Part::Cpu => Text::new("percent").number("n", short(self.cpu.into())),
            Part::Ram if megabytes < 999.5 => {
                Text::new("use-megabytes").number("n", format!("{megabytes:.0}"))
            }
            Part::Ram => Text::new("use-gigabytes").number("n", short(megabytes / 1024.0)),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Usage {
    pub users: Vec<User>,
    /// How long the CPU was watched for it.
    pub over: Duration,
}

impl Usage {
    /// The most demanding first.
    fn ranked(&self, part: Part) -> Vec<&User> {
        let users = self.users.iter().filter(|user| user.counts(part));
        let mut users: Vec<_> = users.collect();
        users.sort_by(|a, b| {
            let order = b.needs(part).total_cmp(&a.needs(part));
            order.then_with(|| a.name.cmp(&b.name))
        });
        users
    }

    pub fn card(&self, part: Part, words: &Words) -> Option<Card> {
        let users = self.ranked(part);
        let most = users.first()?.needs(part);
        let rows = users.iter().map(|user| Row {
            name: called(user, words),
            icon: user.icon.clone(),
            amount: words.say(&user.amount(part)),
            share: (user.needs(part) / most * 100.0).round() as u8,
            ..Row::default()
        });
        let kind = match part {
            Part::Cpu => Kind::Cpu,
            Part::Ram => Kind::Ram,
        };
        let card = Card::new(kind, rows.collect());
        // There is always more, and nobody asked for that
        Some(Card { more: 0, ..card })
    }

    /// Who needs the most. `before` keeps its place until somebody clearly needs more.
    pub fn leader(&self, part: Part, before: Option<&str>) -> Option<&User> {
        let users = self.ranked(part);
        let first = users.first()?;
        let stays = users.iter().find(|user| {
            Some(&*user.name) == before && user.needs(part) >= first.needs(part) * NEARLY
        });
        Some(stays.unwrap_or(first))
    }

    /// Who makes the CPU hot, if that is clear.
    pub fn culprit(&self) -> Option<&User> {
        let first = self.leader(Part::Cpu, None)?;
        (self.over >= SURE_AFTER && first.cpu >= HEATS).then_some(first)
    }
}

fn called(user: &User, words: &Words) -> String {
    if user.name.is_empty() {
        words.say(&Text::new("use-session"))
    } else {
        user.name.clone()
    }
}

/// What Peeko says about the first one on the card.
pub fn most(part: Part, user: &User, words: &Words) -> Text {
    let id = match part {
        Part::Cpu => "say-most-cpu",
        Part::Ram => "say-most-ram",
    };
    Text::new(id).name("name", short(&called(user, words), NAME))
}

/// What Peeko says when somebody makes the CPU hot.
pub fn reason(user: &User, temp: f32, words: &Words) -> Text {
    Text::new("say-most-hot")
        .number("temp", format!("{temp:.0}"))
        .name("name", short(&called(user, words), NAME))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::Language;

    fn user(name: &str, cpu: f32, megabytes: u64) -> User {
        User {
            name: name.into(),
            icon: String::new(),
            cpu,
            ram: megabytes * 1024 * 1024,
        }
    }

    fn usage() -> Usage {
        Usage {
            users: vec![
                user("Docker", 4.04, 20),
                user("Firefox", 9.0, 1434),
                user("Steam", 31.4, 12_000),
                user("Idle", 0.01, 0),
                user("", 0.4, 999),
            ],
            over: SURE_AFTER,
        }
    }

    fn rows(part: Part) -> Vec<String> {
        let words = Words::new(Language::Turkish);
        let card = usage().card(part, &words).unwrap();
        let rows = card.rows.iter();
        rows.map(|row| format!("{} {} {}", row.name, row.amount, row.share))
            .collect()
    }

    #[test]
    fn shows_the_most_demanding_first() {
        let cpu = ["Steam %31 100", "Firefox %9,0 29", "Docker %4,0 13"];
        assert_eq!(rows(Part::Cpu)[..3], cpu);
        assert_eq!(rows(Part::Cpu)[3], "Oturum %0,4 1");
        assert_eq!(rows(Part::Cpu).len(), 4, "nobody with a zero");
        let ram = [
            "Steam 12 GB 100",
            "Firefox 1,4 GB 12",
            "Oturum 999 MB 8",
            "Docker 20 MB 0",
        ];
        assert_eq!(rows(Part::Ram), ram);
        let words = Words::new(Language::English);
        assert_eq!(Usage::default().card(Part::Cpu, &words), None);
    }

    #[test]
    fn two_that_are_about_equal_do_not_take_turns() {
        let mut usage = usage();
        usage.users[1].cpu = 28.0;
        let leader = |usage: &Usage, before| usage.leader(Part::Cpu, before).unwrap().name.clone();
        assert_eq!(leader(&usage, None), "Steam");
        assert_eq!(leader(&usage, Some("Firefox")), "Firefox");
        assert_eq!(leader(&usage, Some("Docker")), "Steam");
        assert_eq!(leader(&usage, Some("Gone")), "Steam");
    }

    #[test]
    fn blames_nobody_without_a_reason() {
        let mut usage = usage();
        assert_eq!(usage.culprit().unwrap().name, "Steam");
        usage.over = Duration::from_millis(400);
        assert_eq!(usage.culprit(), None, "too soon");
        usage.over = SURE_AFTER;
        usage.users.retain(|user| user.cpu < HEATS);
        assert_eq!(usage.culprit(), None, "it is something else");
    }

    #[test]
    fn knows_its_parts_by_name() {
        assert_eq!(Part::from_name("ram"), Some(Part::Ram));
        assert_eq!(Part::from_name("cpu"), Some(Part::Cpu));
        assert_eq!(Part::from_name("gpu; rm"), None);
    }
}
