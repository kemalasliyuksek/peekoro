//! Small tips for when there is nothing else to say. They are rare, fit the situation, and none
//! comes again before the others had their turn.

use crate::chat::Personality;
use crate::settings::{Energy, Settings, Tips};
use crate::vitals::{Heat, Vitals};
use crate::words::Text;

/// Seconds between two tips.
const PAUSE: u64 = 2 * 60 * 60;
/// Shortest and longest time after the last one until Peeko comes out by itself for another.
const VISIT: (u64, u64) = (2 * 60 * 60, 4 * 60 * 60);
/// Not right after the computer has started or woken up.
const SETTLE: u64 = 10 * 60;
/// Seconds one stays in the bubble.
const TELL_FOR: u64 = 30;
/// Seconds in which nothing else happens before Peeko thinks of one.
const QUIET: u64 = 8;
const DAY: u64 = 24 * 60 * 60;
/// Something happens often if it did on this many of the last days.
const OFTEN: usize = 3;
const LATELY: u64 = 7;
const FULL_RAM: f32 = 90.0;
const LOW_BATTERY: f32 = 15.0;

/// What wears a computer or its user out if it happens often.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trouble {
    Hot,
    FullRam,
    LowBattery,
}

impl Trouble {
    const ALL: [(Trouble, &'static str); 3] = [
        (Trouble::Hot, "hot"),
        (Trouble::FullRam, "full_ram"),
        (Trouble::LowBattery, "low_battery"),
    ];
}

/// What decides whether a tip fits.
pub struct Scene<'a> {
    pub settings: &'a Settings,
    pub has_place: bool,
    pub starts_itself: bool,
    pub has_tray: bool,
    pub has_battery: bool,
    /// KDE Plasma 6, whose shortcuts Peeko knows.
    pub has_plasma: bool,
    /// Shortcuts use Ctrl, unlike on a Mac.
    pub has_ctrl: bool,
    /// Of the user's own clock, 0 to 23.
    pub hour: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Shows what Peekoro or the desktop can do. Said once and never again.
    Feature,
    /// About the computer or the time. Goes first, because it only fits now.
    Now,
    /// About Peeko itself and whatever else it likes to tell.
    Own,
}

struct Tip {
    words: &'static str,
    kind: Kind,
    /// Where in the window it leads.
    section: Option<&'static str>,
    fits: fn(&Scene, &Tipster) -> bool,
}

const fn feature(
    words: &'static str,
    section: Option<&'static str>,
    fits: fn(&Scene, &Tipster) -> bool,
) -> Tip {
    Tip {
        words,
        kind: Kind::Feature,
        section,
        fits,
    }
}

const fn current(words: &'static str, fits: fn(&Scene, &Tipster) -> bool) -> Tip {
    Tip {
        words,
        kind: Kind::Now,
        section: None,
        fits,
    }
}

const fn own(words: &'static str) -> Tip {
    Tip {
        words,
        kind: Kind::Own,
        section: None,
        fits: |_, _| true,
    }
}

/// The names are also what is written down, so they never change.
const TIPS: &[Tip] = &[
    feature("tip-weather", Some("weather"), |s, _| !s.has_place),
    feature("tip-claude", Some("agents"), |s, _| {
        !s.settings.watches_claude
    }),
    feature("tip-rates", Some("rates"), |s, _| {
        s.settings.rates_in.is_none()
    }),
    feature("tip-chat", Some("chat"), |s, _| !s.settings.chats),
    feature("tip-notes", Some("memory"), |s, _| {
        s.settings.chats && !s.settings.remembers
    }),
    feature("tip-personality", Some("personality"), |s, _| {
        s.settings.chats && s.settings.personality == Personality::default()
    }),
    feature("tip-startup", Some("general"), |s, _| !s.starts_itself),
    feature("tip-position", Some("general"), |s, _| {
        s.settings.anchor() == Settings::default().anchor()
    }),
    feature("tip-tray", None, |s, _| s.has_tray),
    feature("tip-energy", Some("general"), |s, _| {
        s.settings.energy != Energy::Calm
    }),
    feature("tip-dizzy", None, |_, _| true),
    feature("tip-clipboard", None, |s, _| s.has_plasma),
    feature("tip-emoji", None, |s, _| s.has_plasma),
    feature("tip-overview", None, |s, _| s.has_plasma),
    feature("tip-tiles", None, |s, _| s.has_plasma),
    feature("tip-desktop", None, |s, _| s.has_plasma),
    feature("tip-half", None, |s, _| s.has_plasma),
    feature("tip-tab", None, |s, _| s.has_ctrl),
    feature("tip-address", None, |s, _| s.has_ctrl),
    current("tip-dust", |_, t| t.is_often(Trouble::Hot)),
    current("tip-surface", |s, t| {
        s.has_battery && t.is_often(Trouble::Hot)
    }),
    current("tip-ram", |_, t| t.is_often(Trouble::FullRam)),
    current("tip-battery", |_, t| t.is_often(Trouble::LowBattery)),
    current("tip-late", |s, _| (1..5).contains(&s.hour)),
    own("tip-leg"),
    own("tip-brain"),
    own("tip-gills"),
    own("tip-home"),
    own("tip-name"),
    own("tip-young"),
    own("tip-water"),
    own("tip-night"),
    own("tip-lungs"),
    own("tip-worms"),
    own("tip-slurp"),
    own("tip-genes"),
    own("tip-heart"),
    own("tip-skin"),
    own("tip-brown"),
    own("tip-peso"),
    own("tip-rare"),
    own("tip-egg"),
    own("tip-tiger"),
    own("tip-age"),
    own("tip-feel"),
    own("tip-octopus"),
    own("tip-blue"),
    own("tip-otter"),
    own("tip-seahorse"),
    own("tip-jelly"),
    own("tip-star"),
    own("tip-shark"),
    own("tip-clown"),
    own("tip-moth"),
    own("tip-mouse"),
    own("tip-webcam"),
    own("tip-email"),
    own("tip-penguin"),
    own("tip-pixels"),
    own("tip-hide"),
    own("tip-blink"),
    own("tip-window"),
];

fn find(words: &str) -> Option<&'static Tip> {
    TIPS.iter().find(|tip| tip.words == words)
}

/// Knows which tips were told and what happens often. This is all that is written down.
#[derive(Debug, Default, PartialEq)]
pub struct Tipster {
    /// The last one is the latest.
    told: Vec<&'static str>,
    /// When that was, in seconds since 1970.
    last: Option<u64>,
    /// The latest days on which there was trouble, counted since 1970, in the order of `ALL`.
    days: [Vec<u64>; 3],
    /// Peeko thinks about this one.
    next: Option<&'static str>,
    /// It is in the bubble.
    shown: bool,
    /// Since when nothing else has happened.
    quiet: Option<u64>,
    /// When it comes out by itself.
    visit: Option<u64>,
}

impl Tipster {
    pub fn parse(text: &str) -> Self {
        let mut tipster = Self::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            let mut words = value.split_whitespace();
            match key.trim() {
                "told" => {
                    let known = words.filter_map(find).map(|tip| tip.words);
                    tipster.told = known.collect();
                }
                "last" => tipster.last = words.next().and_then(|last| last.parse().ok()),
                key => {
                    if let Some(at) = Trouble::ALL.iter().position(|(_, name)| *name == key) {
                        tipster.days[at] = words.filter_map(|day| day.parse().ok()).collect();
                    }
                }
            }
        }
        tipster
    }

    pub fn to_text(&self) -> String {
        let mut text = format!("told = {}\n", self.told.join(" "));
        if let Some(last) = self.last {
            text += &format!("last = {last}\n");
        }
        for ((_, name), days) in Trouble::ALL.iter().zip(&self.days) {
            let days: Vec<String> = days.iter().map(u64::to_string).collect();
            text += &format!("{name} = {}\n", days.join(" "));
        }
        text
    }

    /// Notes what troubles the computer today. Tells whether that has to be written down.
    pub fn watch(&mut self, vitals: &Vitals, heat: Heat, now: u64) -> bool {
        let today = now / DAY;
        let mut new = false;
        for ((trouble, _), days) in Trouble::ALL.iter().zip(&mut self.days) {
            let troubled = match trouble {
                Trouble::Hot => heat.any(),
                Trouble::FullRam => vitals.ram.is_some_and(|ram| ram >= FULL_RAM),
                Trouble::LowBattery => vitals
                    .battery
                    .is_some_and(|b| b.draining && b.level <= LOW_BATTERY),
            };
            // Days in the future come from a clock that was wrong
            days.retain(|&day| day <= today && day + LATELY > today);
            if troubled && !days.contains(&today) {
                days.push(today);
                new = true;
            }
        }
        new
    }

    fn is_often(&self, trouble: Trouble) -> bool {
        let at = Trouble::ALL.iter().position(|(t, _)| *t == trouble);
        at.is_some_and(|at| self.days[at].len() >= OFTEN)
    }

    /// Whether it is time for the next one. `free` is whether Peeko has nothing else to say.
    pub fn is_due(&mut self, settings: &Settings, free: bool, now: u64) -> bool {
        if !free || settings.tips == Tips::Never {
            self.quiet = None;
            return false;
        }
        let since = *self.quiet.get_or_insert(now);
        // A clock that was turned back does not keep it silent
        let rested = self
            .last
            .is_none_or(|last| last > now || last + PAUSE <= now);
        rested && now.saturating_sub(since) >= QUIET
    }

    /// Whether it is time to come out by itself. The number decides how long that takes.
    pub fn is_visit_due(&mut self, settings: &Settings, now: u64, number: usize) -> bool {
        if settings.tips != Tips::Itself {
            self.visit = None;
            return false;
        }
        let (shortest, longest) = VISIT;
        let after = shortest + number as u64 % (longest - shortest);
        // The first one ever comes soon. Otherwise every restart would put it off.
        let next = self.last.map_or(now, |last| last.min(now) + after);
        let visit = *self.visit.get_or_insert(next.max(now + SETTLE));
        visit <= now
    }

    /// Peeko starts to think about one. The number decides which.
    pub fn think(&mut self, scene: &Scene, number: usize) {
        self.quiet = None;
        self.next = self.choose(scene, number);
    }

    fn choose(&mut self, scene: &Scene, number: usize) -> Option<&'static str> {
        let fitting: Vec<_> = TIPS.iter().filter(|tip| (tip.fits)(scene, self)).collect();
        let mut fresh = self.fresh(&fitting);
        if fresh.is_empty() {
            // All had their turn. The latest one stays, so that it does not come twice in a row.
            let latest = self.told.last().copied();
            self.told.retain(|words| {
                let once = find(words).is_some_and(|tip| tip.kind == Kind::Feature);
                once || Some(*words) == latest
            });
            fresh = self.fresh(&fitting);
        }
        let urgent: Vec<_> = fresh.iter().filter(|tip| tip.kind == Kind::Now).collect();
        if let Some(tip) = urgent.get(number % urgent.len().max(1)) {
            return Some(tip.words);
        }
        let tip = fresh.get(number % fresh.len().max(1))?;
        Some(tip.words)
    }

    fn fresh(&self, fitting: &[&'static Tip]) -> Vec<&'static Tip> {
        let fresh = |tip: &&&'static Tip| !self.told.contains(&tip.words);
        fitting.iter().filter(fresh).copied().collect()
    }

    /// Peeko has thought of it and says it. Tells whether that has to be written down.
    pub fn tell(&mut self, now: u64) -> bool {
        let Some(words) = self.next.take() else {
            return false;
        };
        self.told.retain(|told| *told != words);
        self.told.push(words);
        self.last = Some(now);
        self.visit = None;
        self.shown = true;
        true
    }

    /// Where in the window the one in the bubble leads.
    pub fn section(&self) -> Option<&'static str> {
        find(self.told.last()?)?.section
    }

    /// What is in the bubble.
    pub fn line(&self, now: u64) -> Option<Text> {
        let fresh = |last: &u64| (*last..*last + TELL_FOR).contains(&now);
        self.last.filter(fresh).filter(|_| self.shown)?;
        self.told.last().map(|words| Text::new(words))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::vitals::Battery;

    const NOW: u64 = 20_000 * DAY + 15 * 60 * 60;
    const COOL: Heat = Heat {
        cpu: false,
        gpu: false,
    };
    const HOT: Heat = Heat { cpu: true, ..COOL };

    /// A computer on which everything is set up and nothing is wrong.
    fn scene(settings: &Settings) -> Scene<'_> {
        Scene {
            settings,
            has_place: true,
            starts_itself: true,
            has_tray: false,
            has_battery: false,
            has_plasma: false,
            has_ctrl: false,
            hour: 15,
        }
    }

    fn all_on() -> Settings {
        Settings::parse(
            "watches_claude = true\nrates_in = \"TRY\"\nchats = true\nremembers = true\n\
             humor = 0\nposition = 5\nenergy = \"calm\"",
        )
    }

    fn next(tipster: &mut Tipster, scene: &Scene, number: usize, now: u64) -> &'static str {
        tipster.think(scene, number);
        assert!(tipster.tell(now));
        tipster.told.last().unwrap()
    }

    #[test]
    fn shows_a_feature_only_while_it_is_off() {
        let fitting = |scene: &Scene| -> BTreeSet<&str> {
            let tipster = Tipster::default();
            let fits = TIPS.iter().filter(|tip| (tip.fits)(scene, &tipster));
            fits.filter(|tip| tip.kind == Kind::Feature)
                .map(|tip| tip.words)
                .collect()
        };
        let on = all_on();
        assert_eq!(fitting(&scene(&on)), BTreeSet::from(["tip-dizzy"]));
        let usual = Settings::default();
        let new = Scene {
            has_place: false,
            starts_itself: false,
            has_tray: true,
            has_plasma: true,
            has_ctrl: true,
            ..scene(&usual)
        };
        let all = TIPS.iter().filter(|tip| tip.kind == Kind::Feature);
        let mut all: BTreeSet<_> = all.map(|tip| tip.words).collect();
        // These two need a chat
        assert!(all.remove("tip-notes") && all.remove("tip-personality"));
        assert_eq!(fitting(&new), all);
        let chatting = Settings::parse("chats = true");
        let fits = fitting(&scene(&chatting));
        assert!(fits.contains("tip-notes") && fits.contains("tip-personality"));
        assert!(!fits.contains("tip-chat"));
    }

    #[test]
    fn every_one_has_its_turn_before_any_comes_again() {
        let settings = Settings::default();
        let scene = scene(&settings);
        let fits = TIPS
            .iter()
            .filter(|tip| (tip.fits)(&scene, &Tipster::default()));
        let (once, again): (Vec<_>, Vec<_>) = fits.partition(|tip| tip.kind == Kind::Feature);
        let mut tipster = Tipster::default();
        let told: Vec<_> = (0..once.len() + 5 * again.len())
            .map(|i| next(&mut tipster, &scene, i * 7919, NOW))
            .collect();
        let first: BTreeSet<_> = told[..once.len() + again.len()].iter().collect();
        assert_eq!(first.len(), once.len() + again.len());
        for tip in once {
            let count = told.iter().filter(|words| **words == tip.words).count();
            assert_eq!(count, 1, "{}", tip.words);
        }
        assert!(told.windows(2).all(|two| two[0] != two[1]));
    }

    #[test]
    fn trouble_is_worth_a_tip_only_if_it_comes_often() {
        let settings = all_on();
        let mut tipster = Tipster::default();
        let calm = Vitals::default();
        assert!(!tipster.watch(&calm, COOL, NOW));
        for day in [0, 1] {
            assert!(tipster.watch(&calm, HOT, NOW + day * DAY));
            assert!(!tipster.watch(&calm, HOT, NOW + day * DAY + 60), "noted");
        }
        assert!(!tipster.is_often(Trouble::Hot));
        // Six days later the first one is long ago
        tipster.watch(&calm, HOT, NOW + 7 * DAY);
        assert!(!tipster.is_often(Trouble::Hot));
        tipster.watch(&calm, HOT, NOW + 8 * DAY);
        tipster.watch(&calm, HOT, NOW + 9 * DAY);
        assert!(tipster.is_often(Trouble::Hot));
        assert!(!tipster.is_often(Trouble::FullRam));
        let mut later = Tipster::parse(&tipster.to_text());
        assert!(later.is_often(Trouble::Hot));
        later.watch(&calm, COOL, NOW + 14 * DAY);
        assert!(!later.is_often(Trouble::Hot), "that was last week");
        for number in 0..20 {
            tipster.told.clear();
            let words = next(&mut tipster, &scene(&settings), number, NOW);
            assert_eq!(words, "tip-dust", "it goes first");
        }
        let laptop = Scene {
            has_battery: true,
            ..scene(&settings)
        };
        assert_eq!(next(&mut tipster, &laptop, 0, NOW), "tip-surface");
    }

    #[test]
    fn a_full_ram_and_a_low_battery_are_noted_too() {
        let mut tipster = Tipster::default();
        let level = |level, draining| Vitals {
            ram: Some(90.0),
            battery: Some(Battery { level, draining }),
            ..Vitals::default()
        };
        assert!(tipster.watch(&level(9.0, false), COOL, NOW));
        assert_eq!(tipster.days, [vec![], vec![NOW / DAY], vec![]]);
        assert!(tipster.watch(&level(9.0, true), COOL, NOW));
        assert_eq!(tipster.days[2], [NOW / DAY]);
    }

    #[test]
    fn is_tired_only_at_night() {
        let settings = all_on();
        for (hour, late) in [(0, false), (1, true), (4, true), (5, false), (23, false)] {
            let scene = Scene {
                hour,
                ..scene(&settings)
            };
            let words = next(&mut Tipster::default(), &scene, 3, NOW);
            assert_eq!(words == "tip-late", late, "{hour}");
        }
    }

    #[test]
    fn waits_for_a_quiet_moment_and_two_hours() {
        let settings = Settings::default();
        let mut tipster = Tipster::default();
        assert!(!tipster.is_due(&settings, true, NOW));
        assert!(!tipster.is_due(&settings, false, NOW + 7), "news");
        assert!(!tipster.is_due(&settings, true, NOW + 8));
        assert!(!tipster.is_due(&settings, true, NOW + 15));
        assert!(tipster.is_due(&settings, true, NOW + 16));
        next(&mut tipster, &scene(&settings), 0, NOW + 20);
        let mut due_at = |now| {
            tipster.is_due(&settings, true, now);
            tipster.is_due(&settings, true, now + QUIET)
        };
        assert!(!due_at(NOW + 60));
        assert!(!due_at(NOW + PAUSE));
        assert!(due_at(NOW + PAUSE + 20));
        let off = Settings::parse("tips = \"never\"");
        assert!(!Tipster::default().is_due(&off, true, NOW));
        assert_eq!(off.tips, Tips::Never);
    }

    #[test]
    fn comes_out_by_itself_every_few_hours() {
        let settings = Settings::parse("tips = \"itself\"");
        for number in [0, 5000, usize::MAX] {
            let mut tipster = Tipster::default();
            assert!(!tipster.is_visit_due(&settings, NOW, number));
            assert!(!tipster.is_visit_due(&settings, NOW + SETTLE - 1, number));
            let mut told = NOW + SETTLE;
            assert!(tipster.is_visit_due(&settings, told, number), "the first");
            next(&mut tipster, &scene(&settings), number, told);
            for _ in 0..5 {
                let due = |now: &u64| tipster.is_visit_due(&settings, *now, number);
                let at = (told..).step_by(60).find(due).unwrap();
                assert!((VISIT.0..=VISIT.1 + 60).contains(&(at - told)));
                next(&mut tipster, &scene(&settings), number, at);
                told = at;
            }
            // The next morning it waits only a little
            let mut tipster = Tipster::parse(&tipster.to_text());
            let morning = told + DAY;
            assert!(!tipster.is_visit_due(&settings, morning, number));
            assert!(!tipster.is_visit_due(&settings, morning + SETTLE - 1, number));
            assert!(tipster.is_visit_due(&settings, morning + SETTLE, number));
            let usual = Settings::default();
            assert!(!tipster.is_visit_due(&usual, morning + DAY, number));
        }
    }

    #[test]
    fn leads_to_sections_that_exist() {
        let window = include_str!("../../app/qml/window/AppWindow.qml");
        for section in TIPS.iter().filter_map(|tip| tip.section) {
            assert!(
                window.contains(&format!("name: \"{section}\"")),
                "{section}"
            );
        }
        let mut tipster = Tipster::default();
        assert_eq!(tipster.section(), None);
        tipster.told = vec!["tip-leg", "tip-claude"];
        assert_eq!(tipster.section(), Some("agents"));
        tipster.told.reverse();
        assert_eq!(tipster.section(), None);
    }

    #[test]
    fn stays_in_the_bubble_for_a_while() {
        let settings = Settings::default();
        let mut tipster = Tipster::default();
        assert!(!tipster.tell(NOW), "it has not thought of one");
        let words = next(&mut tipster, &scene(&settings), 0, NOW);
        assert_eq!(tipster.line(NOW + 29), Some(Text::new(words)));
        assert_eq!(tipster.line(NOW + 30), None);
        let read = Tipster::parse(&tipster.to_text());
        assert_eq!(read.line(NOW + 1), None, "not after a restart");
    }

    #[test]
    fn remembers_through_a_restart_and_a_damaged_file() {
        let settings = Settings::default();
        let mut tipster = Tipster::default();
        tipster.watch(&Vitals::default(), HOT, NOW);
        next(&mut tipster, &scene(&settings), 2, NOW);
        next(&mut tipster, &scene(&settings), 5, NOW);
        tipster.shown = false;
        assert_eq!(Tipster::parse(&tipster.to_text()), tipster);
        let read = Tipster::parse("\u{0}=\ntold = tip-leg tip-gone\nlast = soon\nhot = 1 x 2\n=");
        assert_eq!(read.told, ["tip-leg"]);
        assert_eq!((read.last, &read.days[0]), (None, &vec![1, 2]));
    }
}
