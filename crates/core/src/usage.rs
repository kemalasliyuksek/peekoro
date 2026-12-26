//! Who uses the computer the most: apps and services with their part of the CPU, the memory and the
//! graphics.
//! Only for the user. An AI can have it shown but never learns what is in it.

use std::time::Duration;

use crate::apps::{Card, Kind, Row};
use crate::news::short;
use crate::vitals::{Gpu, Vitals};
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
    /// The graphics card, or the one in the processor if there is no other.
    Gpu,
    /// The one in the processor, if there is a graphics card too.
    Integrated,
}

impl Part {
    const ALL: [Part; 4] = [Part::Cpu, Part::Ram, Part::Gpu, Part::Integrated];

    pub fn is_graphics(self) -> bool {
        matches!(self, Part::Gpu | Part::Integrated)
    }

    /// Why nobody can see who uses it, if that is so. One that sleeps would have to be woken.
    pub fn unseen(self, vitals: &Vitals) -> Option<Text> {
        let gpu = match self {
            Part::Cpu | Part::Ram => return None,
            Part::Gpu => vitals.gpu,
            Part::Integrated => vitals.integrated,
        };
        match gpu {
            Some(Gpu::Awake { .. }) => None,
            Some(Gpu::Asleep) => Some(Text::new("say-gpu-asleep")),
            None => Some(Text::new("say-gpu-unseen")),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Part::Cpu => "cpu",
            Part::Ram => "ram",
            Part::Gpu => "gpu",
            Part::Integrated => "igpu",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|part| part.name() == name)
    }
}

/// How to find out who uses a graphics card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Graphics {
    /// The kernel counts for the card at this address.
    Counted(String),
    /// Bytes of its memory by process. NVIDIA also tells how busy each one keeps the card, but
    /// gives everything to one of them when there are several.
    Memory(Vec<(u32, u64)>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Amount {
    /// Percent.
    Load(f32),
    Bytes(u64),
}

impl Amount {
    fn size(self) -> f64 {
        match self {
            Amount::Load(load) => load.into(),
            Amount::Bytes(bytes) => bytes as f64,
        }
    }

    /// Whether there would be more than a zero to show.
    fn counts(self) -> bool {
        let least = match self {
            Amount::Load(_) => 0.05,
            Amount::Bytes(_) => MEGABYTE,
        };
        self.size() >= least
    }

    fn text(self) -> Text {
        let short = |value: f64| {
            if value < 9.95 {
                format!("{value:.1}")
            } else {
                format!("{value:.0}")
            }
        };
        match self {
            Amount::Load(load) => Text::new("percent").number("n", short(load.into())),
            Amount::Bytes(bytes) => {
                let megabytes = bytes as f64 / MEGABYTE;
                if megabytes < 999.5 {
                    Text::new("use-megabytes").number("n", format!("{megabytes:.0}"))
                } else {
                    Text::new("use-gigabytes").number("n", short(megabytes / 1024.0))
                }
            }
        }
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
    /// Of the card in [`Usage::graphics`], if it uses that at all.
    pub graphics: Option<Amount>,
}

impl User {
    fn amount(&self, part: Part) -> Option<Amount> {
        match part {
            Part::Cpu => Some(Amount::Load(self.cpu)),
            Part::Ram => Some(Amount::Bytes(self.ram)),
            Part::Gpu | Part::Integrated => self.graphics,
        }
    }

    fn needs(&self, part: Part) -> f64 {
        self.amount(part).map_or(0.0, Amount::size)
    }

    fn counts(&self, part: Part) -> bool {
        self.amount(part).is_some_and(Amount::counts)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Usage {
    pub users: Vec<User>,
    /// How long the CPU was watched for it. Zero the first time, when its load is not known yet.
    pub over: Duration,
    /// Which graphics card was looked at, once that is known.
    pub graphics: Option<Part>,
}

impl Usage {
    /// Whether it says anything about this part. Nobody using it is an answer too.
    pub fn covers(&self, part: Part) -> bool {
        match part {
            Part::Cpu => !self.over.is_zero(),
            Part::Ram => true,
            Part::Gpu | Part::Integrated => self.graphics == Some(part),
        }
    }

    /// What stands below the rows: that there are none, or what the card can't show.
    pub fn note(&self, part: Part) -> Option<Text> {
        let users = self.ranked(part);
        let Some(first) = users.first() else {
            return Some(Text::new("use-nobody"));
        };
        let first = first.amount(part);
        // The kernel hides what has more rights than Peeko, such as KWin
        let hides = part.is_graphics() && matches!(first, Some(Amount::Load(_)));
        hides.then(|| Text::new("use-unseen"))
    }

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

    /// Without rows if nobody uses it.
    pub fn card(&self, part: Part, words: &Words) -> Card {
        let users = self.ranked(part);
        let most = users.first().map_or(0.0, |user| user.needs(part));
        let rows = users.iter().map(|user| Row {
            name: called(user, words),
            icon: user.icon.clone(),
            amount: user
                .amount(part)
                .map_or_else(String::new, |a| words.say(&a.text())),
            share: (user.needs(part) / most * 100.0).round() as u8,
            ..Row::default()
        });
        let card = Card::new(Kind::Used(part), rows.collect());
        // There is always more, and nobody asked for that
        Card { more: 0, ..card }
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
        Part::Gpu | Part::Integrated => match user.graphics {
            Some(Amount::Bytes(_)) => "say-most-gpu_memory",
            _ => "say-most-gpu",
        },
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
            graphics: None,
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
            graphics: None,
        }
    }

    fn rows(part: Part) -> Vec<String> {
        rows_of(&usage(), part)
    }

    fn rows_of(usage: &Usage, part: Part) -> Vec<String> {
        let words = Words::new(Language::Turkish);
        let card = usage.card(part, &words);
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
        assert_eq!(Part::from_name("igpu"), Some(Part::Integrated));
        assert_eq!(Part::from_name("gpu; rm"), None);
    }

    fn graphics(amounts: [Option<Amount>; 3]) -> Usage {
        let mut usage = usage();
        usage.graphics = Some(Part::Gpu);
        for (user, amount) in usage.users.iter_mut().zip(amounts) {
            user.graphics = amount;
        }
        usage
    }

    #[test]
    fn shows_the_load_of_one_card_and_the_memory_of_another() {
        let load = |load| Some(Amount::Load(load));
        let counted = graphics([load(3.0), None, load(60.0)]);
        assert_eq!(
            rows_of(&counted, Part::Gpu),
            ["Steam %60 100", "Docker %3,0 5"]
        );
        let bytes = |megabytes: u64| Some(Amount::Bytes(megabytes << 20));
        let memory = graphics([None, bytes(214), bytes(2048)]);
        assert_eq!(
            rows_of(&memory, Part::Gpu),
            ["Steam 2,0 GB 100", "Firefox 214 MB 10"]
        );

        let words = Words::new(Language::English);
        let says = |usage: &Usage| {
            let leader = usage.leader(Part::Gpu, None).unwrap();
            words.say(&most(Part::Gpu, leader, &words))
        };
        assert_ne!(says(&counted), says(&memory));
        // Only the kernel hides somebody, and only on that card
        assert!(counted.note(Part::Gpu) == Some(Text::new("use-unseen")));
        assert_eq!(memory.note(Part::Gpu), None);
        assert_eq!(counted.note(Part::Cpu), None);
    }

    #[test]
    fn nobody_is_an_answer_but_not_before_it_was_measured() {
        let idle = graphics([None; 3]);
        assert!(idle.covers(Part::Gpu));
        assert!(rows_of(&idle, Part::Gpu).is_empty());
        assert_eq!(idle.note(Part::Gpu), Some(Text::new("use-nobody")));
        assert!(!idle.covers(Part::Integrated));
        assert!(!usage().covers(Part::Gpu));
        assert!(usage().covers(Part::Cpu));
        let first = Usage {
            over: Duration::ZERO,
            ..usage()
        };
        assert!(!first.covers(Part::Cpu), "a load needs two looks");
        assert!(first.covers(Part::Ram));
        assert_eq!(first.culprit(), None);
    }

    #[test]
    fn never_looks_at_a_card_that_sleeps() {
        let awake = Gpu::Awake {
            load: None,
            temp: None,
            kind: None,
        };
        let vitals = Vitals {
            gpu: Some(Gpu::Asleep),
            integrated: Some(awake),
            ..Vitals::default()
        };
        assert_eq!(Part::Gpu.unseen(&vitals), Some(Text::new("say-gpu-asleep")));
        assert_eq!(Part::Integrated.unseen(&vitals), None);
        let nothing = Vitals::default();
        assert_eq!(
            Part::Integrated.unseen(&nothing),
            Some(Text::new("say-gpu-unseen"))
        );
        assert_eq!(Part::Ram.unseen(&nothing), None);
    }
}
