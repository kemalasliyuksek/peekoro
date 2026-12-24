//! What the user can change, and how it is written down.
//!
//! The file is a small subset of TOML: one `name = value` per line. Whatever is missing or makes
//! no sense falls back to the default, so a damaged file never keeps Peeko from starting.

use std::time::Duration;

use crate::chat::{Personality, STEP};
use crate::placement::DEFAULT_ANCHOR;
use crate::rates::{CURRENCIES, EUR, GOLD, Money, USD};
use crate::words::{Language, Text};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closing {
    Button,
    /// Also by clicking anywhere else.
    Outside,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Energy {
    Calm,
    Normal,
    Playful,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sleep {
    Soon,
    Late,
    Never,
}

impl Sleep {
    pub fn after(self) -> Option<Duration> {
        match self {
            Sleep::Soon => Some(Duration::from_secs(5 * 60)),
            Sleep::Late => Some(Duration::from_secs(15 * 60)),
            Sleep::Never => None,
        }
    }
}

/// How long a job has to take before its end is worth a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Done {
    Never,
    Short,
    Medium,
    Long,
}

impl Done {
    pub fn after(self) -> Option<Duration> {
        match self {
            Done::Never => None,
            Done::Short => Some(Duration::from_secs(30)),
            Done::Medium => Some(Duration::from_secs(2 * 60)),
            Done::Long => Some(Duration::from_secs(5 * 60)),
        }
    }
}

/// Percent from the top of the screen.
const POSITION: Range = Range(5, 95, 5);
/// Degrees Celsius.
const LIMIT: Range = Range(80, 100, 1);
/// Percent
const TRAIT: Range = Range(0, 100, STEP);

/// Lowest, highest, step
#[derive(Clone, Copy)]
struct Range(u8, u8, u8);

impl Range {
    fn step(self, value: u8, up: bool) -> u8 {
        let Range(lowest, highest, step) = self;
        let value = if up {
            value.saturating_add(step)
        } else {
            value.saturating_sub(step)
        };
        value.clamp(lowest, highest)
    }

    fn read(self, text: &str) -> Option<u8> {
        let value = text.parse().ok()?;
        (self.0..=self.1).contains(&value).then_some(value)
    }
}

/// A fixed set of values with their names in the file and their words on the screen.
type Choices<T> = [(T, &'static str, &'static str)];

const CLOSING: &Choices<Closing> = &[
    (Closing::Button, "button", "value-button"),
    (Closing::Outside, "outside", "value-outside"),
];
const ENERGY: &Choices<Energy> = &[
    (Energy::Calm, "calm", "value-calm"),
    (Energy::Normal, "normal", "value-normal"),
    (Energy::Playful, "playful", "value-playful"),
];
const SLEEP: &Choices<Sleep> = &[
    (Sleep::Soon, "soon", "value-soon"),
    (Sleep::Late, "late", "value-late"),
    (Sleep::Never, "never", "value-never"),
];
const DONE: &Choices<Done> = &[
    (Done::Never, "never", "value-no"),
    (Done::Short, "short", "value-short"),
    (Done::Medium, "medium", "value-medium"),
    (Done::Long, "long", "value-long"),
];
/// The number is `rates::BIG`.
const RATES: &Choices<bool> = &[
    (false, "false", "value-nothing"),
    (true, "true", "value-big_change"),
];
const SWITCH: &Choices<bool> = &[(false, "false", "value-no"), (true, "true", "value-yes")];

fn read<T: Copy>(choices: &Choices<T>, text: &str) -> Option<T> {
    let found = choices.iter().find(|(_, name, _)| *name == text)?;
    Some(found.0)
}

fn find<T: Copy + PartialEq>(choices: &Choices<T>, value: T) -> usize {
    choices.iter().position(|c| c.0 == value).unwrap_or(0)
}

/// Goes round, so that both arrows always lead somewhere.
fn turn<T: Copy + PartialEq>(choices: &Choices<T>, value: T, up: bool) -> T {
    let step = if up { 1 } else { choices.len() - 1 };
    choices[(find(choices, value) + step) % choices.len()].0
}

const NO_MONEY: &str = "none";

fn turn_money(value: Option<Money>, gold: bool, up: bool) -> Option<Money> {
    let mut all = vec![None];
    all.extend(CURRENCIES.map(Some));
    all.extend(gold.then_some(Some(GOLD)));
    let place = all.iter().position(|m| *m == value).unwrap_or(0);
    all[(place + if up { 1 } else { all.len() - 1 }) % all.len()]
}

fn read_money(text: &str) -> Option<Option<Money>> {
    if text == NO_MONEY {
        return Some(None);
    }
    Money::from_code(text).map(Some)
}

fn written_money(value: Option<Money>) -> String {
    format!("\"{}\"", value.map_or(NO_MONEY, Money::code))
}

fn shown_money(value: Option<Money>) -> Text {
    value.map_or(Text::new("value-nothing"), Money::name)
}

fn shown_percent(value: u8) -> Text {
    Text::new("percent").number("n", value)
}

fn step_trait(value: &mut u8, up: bool) {
    *value = TRAIT.step(*value, up);
}

/// Only the steps that have words in `persona/traits`.
fn read_trait(text: &str) -> Option<u8> {
    TRAIT.read(text).filter(|value| value.is_multiple_of(STEP))
}

const SYSTEM: &str = "system";

fn turn_language(value: Option<Language>, up: bool) -> Option<Language> {
    let mut all = vec![None];
    all.extend(Language::ALL.map(Some));
    let place = all.iter().position(|l| *l == value).unwrap_or(0);
    all[(place + if up { 1 } else { all.len() - 1 }) % all.len()]
}

fn read_language(text: &str) -> Option<Option<Language>> {
    if text == SYSTEM {
        return Some(None);
    }
    Language::from_code(text).map(Some)
}

/// Everything that can be changed, in the order it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Closing,
    Position,
    Energy,
    Sleep,
    Language,
    ShowsHeat,
    CpuLimit,
    GpuLimit,
    ShowsRain,
    WatchesClaude,
    TellsWaiting,
    TellsLimits,
    TellsDone,
    RatesIn,
    FirstRate,
    SecondRate,
    ThirdRate,
    TellsRates,
    Chats,
    Smarts,
    Humor,
    Seriousness,
    Warmth,
    Curiosity,
    Remembers,
}

impl Setting {
    pub const ALL: [Setting; 25] = [
        Setting::Closing,
        Setting::Position,
        Setting::Energy,
        Setting::Sleep,
        Setting::Language,
        Setting::ShowsHeat,
        Setting::CpuLimit,
        Setting::GpuLimit,
        Setting::ShowsRain,
        Setting::WatchesClaude,
        Setting::TellsWaiting,
        Setting::TellsLimits,
        Setting::TellsDone,
        Setting::RatesIn,
        Setting::FirstRate,
        Setting::SecondRate,
        Setting::ThirdRate,
        Setting::TellsRates,
        Setting::Chats,
        Setting::Smarts,
        Setting::Humor,
        Setting::Seriousness,
        Setting::Warmth,
        Setting::Curiosity,
        Setting::Remembers,
    ];

    fn key(self) -> &'static str {
        match self {
            Setting::Closing => "closing",
            Setting::Position => "position",
            Setting::Energy => "energy",
            Setting::Sleep => "sleep",
            Setting::Language => "language",
            Setting::ShowsHeat => "shows_heat",
            Setting::CpuLimit => "cpu_limit",
            Setting::GpuLimit => "gpu_limit",
            Setting::ShowsRain => "shows_rain",
            Setting::WatchesClaude => "watches_claude",
            Setting::TellsWaiting => "tells_waiting",
            Setting::TellsLimits => "tells_limits",
            Setting::TellsDone => "tells_done",
            Setting::RatesIn => "rates_in",
            Setting::FirstRate => "first_rate",
            Setting::SecondRate => "second_rate",
            Setting::ThirdRate => "third_rate",
            Setting::TellsRates => "tells_rates",
            Setting::Chats => "chats",
            Setting::Smarts => "smarts",
            Setting::Humor => "humor",
            Setting::Seriousness => "seriousness",
            Setting::Warmth => "warmth",
            Setting::Curiosity => "curiosity",
            Setting::Remembers => "remembers",
        }
    }

    pub fn label(self) -> Text {
        Text::new(match self {
            Setting::Closing => "set-closing",
            Setting::Position => "set-position",
            Setting::Energy => "set-energy",
            Setting::Sleep => "set-sleep",
            Setting::Language => "set-language",
            Setting::ShowsHeat => "set-shows_heat",
            Setting::CpuLimit => "set-cpu_limit",
            Setting::GpuLimit => "set-gpu_limit",
            Setting::ShowsRain => "set-shows_rain",
            Setting::WatchesClaude => "set-watches_claude",
            Setting::TellsWaiting => "set-tells_waiting",
            Setting::TellsLimits => "set-tells_limits",
            Setting::TellsDone => "set-tells_done",
            Setting::RatesIn => "set-rates_in",
            Setting::FirstRate => "set-first_rate",
            Setting::SecondRate => "set-second_rate",
            Setting::ThirdRate => "set-third_rate",
            Setting::TellsRates => "set-tells_rates",
            Setting::Chats => "set-chats",
            Setting::Smarts => "set-smarts",
            Setting::Humor => "set-humor",
            Setting::Seriousness => "set-seriousness",
            Setting::Warmth => "set-warmth",
            Setting::Curiosity => "set-curiosity",
            Setting::Remembers => "set-remembers",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub closing: Closing,
    position: u8,
    pub energy: Energy,
    pub sleep: Sleep,
    /// Without one it speaks the language of the system.
    pub language: Option<Language>,
    /// Whether it comes out by itself when the computer gets hot.
    pub shows_heat: bool,
    cpu_limit: u8,
    gpu_limit: u8,
    /// Whether it comes out by itself before rain or snow.
    pub shows_rain: bool,
    /// Whether it asks Claude Code about its sessions and limits.
    pub watches_claude: bool,
    /// What it comes out for by itself while it watches: an agent that waits for the user,
    pub tells_waiting: bool,
    /// a limit that runs low or starts anew,
    pub tells_limits: bool,
    /// and the end of a job.
    pub tells_done: Done,
    /// The user's own money. Without it there are no exchange rates.
    pub rates_in: Option<Money>,
    /// What they show the price of.
    pub rates: [Option<Money>; 3],
    /// Whether it comes out by itself when one of them changed a lot.
    pub tells_rates: bool,
    /// Whether the user can chat with Peeko, which asks Claude.
    pub chats: bool,
    /// How it is in a chat.
    pub personality: Personality,
    /// Whether it takes notes about the user in a chat and sends them along.
    pub remembers: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            closing: Closing::Button,
            position: (DEFAULT_ANCHOR * 100.0) as u8,
            energy: Energy::Normal,
            sleep: Sleep::Soon,
            language: None,
            shows_heat: true,
            // Some laptops hold themselves at 93 to 94 under any load. A higher limit would never
            // be reached there.
            cpu_limit: 93,
            gpu_limit: 87,
            shows_rain: true,
            watches_claude: false,
            tells_waiting: true,
            tells_limits: true,
            tells_done: Done::Short,
            rates_in: None,
            rates: [Some(USD), Some(EUR), Some(GOLD)],
            tells_rates: true,
            chats: false,
            personality: Personality::default(),
            remembers: false,
        }
    }
}

impl Settings {
    /// Height on the screen edge, 0 = top, 1 = bottom.
    pub fn anchor(&self) -> f64 {
        f64::from(self.position) / 100.0
    }

    pub fn cpu_limit(&self) -> f32 {
        f32::from(self.cpu_limit)
    }

    pub fn gpu_limit(&self) -> f32 {
        f32::from(self.gpu_limit)
    }

    /// The value as it is shown.
    pub fn shown(&self, setting: Setting) -> Text {
        match setting {
            Setting::Closing => Text::new(CLOSING[find(CLOSING, self.closing)].2),
            Setting::Position => match self.position {
                0..=5 => Text::new("value-top"),
                95.. => Text::new("value-bottom"),
                position => Text::new("percent").number("n", position),
            },
            Setting::Energy => Text::new(ENERGY[find(ENERGY, self.energy)].2),
            Setting::Sleep => Text::new(SLEEP[find(SLEEP, self.sleep)].2),
            Setting::Language => self
                .language
                .map_or(Text::new("value-system"), Language::name),
            Setting::ShowsHeat => Text::new(SWITCH[find(SWITCH, self.shows_heat)].2),
            Setting::CpuLimit => Text::new("degrees").number("n", self.cpu_limit),
            Setting::GpuLimit => Text::new("degrees").number("n", self.gpu_limit),
            Setting::ShowsRain => Text::new(SWITCH[find(SWITCH, self.shows_rain)].2),
            Setting::WatchesClaude => Text::new(SWITCH[find(SWITCH, self.watches_claude)].2),
            Setting::TellsWaiting => Text::new(SWITCH[find(SWITCH, self.tells_waiting)].2),
            Setting::TellsLimits => Text::new(SWITCH[find(SWITCH, self.tells_limits)].2),
            Setting::TellsDone => Text::new(DONE[find(DONE, self.tells_done)].2),
            Setting::RatesIn => self
                .rates_in
                .map_or(Text::new("value-no_currency"), Money::name),
            Setting::FirstRate => shown_money(self.rates[0]),
            Setting::SecondRate => shown_money(self.rates[1]),
            Setting::ThirdRate => shown_money(self.rates[2]),
            Setting::TellsRates => Text::new(RATES[find(RATES, self.tells_rates)].2),
            Setting::Chats => Text::new(SWITCH[find(SWITCH, self.chats)].2),
            Setting::Smarts => shown_percent(self.personality.smarts),
            Setting::Humor => shown_percent(self.personality.humor),
            Setting::Seriousness => shown_percent(self.personality.seriousness),
            Setting::Warmth => shown_percent(self.personality.warmth),
            Setting::Curiosity => shown_percent(self.personality.curiosity),
            Setting::Remembers => Text::new(SWITCH[find(SWITCH, self.remembers)].2),
        }
    }

    /// One step to the next or the previous value.
    pub fn step(&mut self, setting: Setting, up: bool) {
        match setting {
            Setting::Closing => self.closing = turn(CLOSING, self.closing, up),
            Setting::Position => self.position = POSITION.step(self.position, up),
            Setting::Energy => self.energy = turn(ENERGY, self.energy, up),
            Setting::Sleep => self.sleep = turn(SLEEP, self.sleep, up),
            Setting::Language => self.language = turn_language(self.language, up),
            Setting::ShowsHeat => self.shows_heat = turn(SWITCH, self.shows_heat, up),
            Setting::CpuLimit => self.cpu_limit = LIMIT.step(self.cpu_limit, up),
            Setting::GpuLimit => self.gpu_limit = LIMIT.step(self.gpu_limit, up),
            Setting::ShowsRain => self.shows_rain = turn(SWITCH, self.shows_rain, up),
            Setting::WatchesClaude => self.watches_claude = turn(SWITCH, self.watches_claude, up),
            Setting::TellsWaiting => self.tells_waiting = turn(SWITCH, self.tells_waiting, up),
            Setting::TellsLimits => self.tells_limits = turn(SWITCH, self.tells_limits, up),
            Setting::TellsDone => self.tells_done = turn(DONE, self.tells_done, up),
            Setting::RatesIn => self.rates_in = turn_money(self.rates_in, false, up),
            Setting::FirstRate => self.rates[0] = turn_money(self.rates[0], true, up),
            Setting::SecondRate => self.rates[1] = turn_money(self.rates[1], true, up),
            Setting::ThirdRate => self.rates[2] = turn_money(self.rates[2], true, up),
            Setting::TellsRates => self.tells_rates = turn(RATES, self.tells_rates, up),
            Setting::Chats => self.chats = turn(SWITCH, self.chats, up),
            Setting::Smarts => step_trait(&mut self.personality.smarts, up),
            Setting::Humor => step_trait(&mut self.personality.humor, up),
            Setting::Seriousness => step_trait(&mut self.personality.seriousness, up),
            Setting::Warmth => step_trait(&mut self.personality.warmth, up),
            Setting::Curiosity => step_trait(&mut self.personality.curiosity, up),
            Setting::Remembers => self.remembers = turn(SWITCH, self.remembers, up),
        }
    }

    pub fn parse(text: &str) -> Self {
        let mut settings = Self::default();
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or_default();
            if let Some((key, value)) = line.split_once('=') {
                settings.set(key.trim(), value.trim().trim_matches('"'));
            }
        }
        settings
    }

    fn set(&mut self, key: &str, value: &str) {
        fn put<T>(place: &mut T, value: Option<T>) {
            if let Some(value) = value {
                *place = value;
            }
        }
        let Some(setting) = Setting::ALL.into_iter().find(|s| s.key() == key) else {
            return;
        };
        match setting {
            Setting::Closing => put(&mut self.closing, read(CLOSING, value)),
            Setting::Position => put(&mut self.position, POSITION.read(value)),
            Setting::Energy => put(&mut self.energy, read(ENERGY, value)),
            Setting::Sleep => put(&mut self.sleep, read(SLEEP, value)),
            Setting::Language => put(&mut self.language, read_language(value)),
            Setting::ShowsHeat => put(&mut self.shows_heat, read(SWITCH, value)),
            Setting::CpuLimit => put(&mut self.cpu_limit, LIMIT.read(value)),
            Setting::GpuLimit => put(&mut self.gpu_limit, LIMIT.read(value)),
            Setting::ShowsRain => put(&mut self.shows_rain, read(SWITCH, value)),
            Setting::WatchesClaude => put(&mut self.watches_claude, read(SWITCH, value)),
            Setting::TellsWaiting => put(&mut self.tells_waiting, read(SWITCH, value)),
            Setting::TellsLimits => put(&mut self.tells_limits, read(SWITCH, value)),
            Setting::TellsDone => put(&mut self.tells_done, read(DONE, value)),
            Setting::RatesIn => put(
                &mut self.rates_in,
                read_money(value).filter(|money| *money != Some(GOLD)),
            ),
            Setting::FirstRate => put(&mut self.rates[0], read_money(value)),
            Setting::SecondRate => put(&mut self.rates[1], read_money(value)),
            Setting::ThirdRate => put(&mut self.rates[2], read_money(value)),
            Setting::TellsRates => put(&mut self.tells_rates, read(RATES, value)),
            Setting::Chats => put(&mut self.chats, read(SWITCH, value)),
            Setting::Smarts => put(&mut self.personality.smarts, read_trait(value)),
            Setting::Humor => put(&mut self.personality.humor, read_trait(value)),
            Setting::Seriousness => put(&mut self.personality.seriousness, read_trait(value)),
            Setting::Warmth => put(&mut self.personality.warmth, read_trait(value)),
            Setting::Curiosity => put(&mut self.personality.curiosity, read_trait(value)),
            Setting::Remembers => put(&mut self.remembers, read(SWITCH, value)),
        }
    }

    pub fn to_text(&self) -> String {
        Setting::ALL
            .into_iter()
            .map(|setting| {
                let value = match setting {
                    Setting::Closing => format!("\"{}\"", CLOSING[find(CLOSING, self.closing)].1),
                    Setting::Position => self.position.to_string(),
                    Setting::Energy => format!("\"{}\"", ENERGY[find(ENERGY, self.energy)].1),
                    Setting::Sleep => format!("\"{}\"", SLEEP[find(SLEEP, self.sleep)].1),
                    Setting::Language => {
                        format!("\"{}\"", self.language.map_or(SYSTEM, Language::code))
                    }
                    Setting::ShowsHeat => self.shows_heat.to_string(),
                    Setting::CpuLimit => self.cpu_limit.to_string(),
                    Setting::GpuLimit => self.gpu_limit.to_string(),
                    Setting::ShowsRain => self.shows_rain.to_string(),
                    Setting::WatchesClaude => self.watches_claude.to_string(),
                    Setting::TellsWaiting => self.tells_waiting.to_string(),
                    Setting::TellsLimits => self.tells_limits.to_string(),
                    Setting::TellsDone => format!("\"{}\"", DONE[find(DONE, self.tells_done)].1),
                    Setting::RatesIn => written_money(self.rates_in),
                    Setting::FirstRate => written_money(self.rates[0]),
                    Setting::SecondRate => written_money(self.rates[1]),
                    Setting::ThirdRate => written_money(self.rates[2]),
                    Setting::TellsRates => RATES[find(RATES, self.tells_rates)].1.into(),
                    Setting::Chats => self.chats.to_string(),
                    Setting::Smarts => self.personality.smarts.to_string(),
                    Setting::Humor => self.personality.humor.to_string(),
                    Setting::Seriousness => self.personality.seriousness.to_string(),
                    Setting::Warmth => self.personality.warmth.to_string(),
                    Setting::Curiosity => self.personality.curiosity.to_string(),
                    Setting::Remembers => self.remembers.to_string(),
                };
                format!("{} = {value}\n", setting.key())
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::Words;

    #[test]
    fn every_value_survives_being_written_down() {
        for setting in Setting::ALL {
            for up in [true, false] {
                let mut settings = Settings::default();
                for _ in 0..25 {
                    settings.step(setting, up);
                    assert_eq!(Settings::parse(&settings.to_text()), settings);
                }
            }
        }
    }

    #[test]
    fn a_damaged_file_falls_back_line_by_line() {
        let text = "\u{0}garbage\nclosing = \"sideways\"\nposition = 200\nenergy = \"playful\" # yes\n\
                    cpu_limit = -4\ngpu_limit = 82\nsleep\n= 3\nfuture = 1\n";
        let mut expected = Settings::default();
        expected.step(Setting::Energy, true);
        for _ in 0..5 {
            expected.step(Setting::GpuLimit, false);
        }
        assert_eq!(Settings::parse(text), expected);
        assert_eq!(Settings::parse(""), Settings::default());
    }

    #[test]
    fn the_own_money_is_never_gold() {
        let mut settings = Settings::default();
        for _ in 0..CURRENCIES.len() + 1 {
            settings.step(Setting::RatesIn, false);
            assert_ne!(settings.rates_in, Some(GOLD));
        }
        assert_eq!(settings, Settings::default(), "once around");
        settings.step(Setting::FirstRate, false);
        assert_eq!(Settings::parse("rates_in = \"XAU\"").rates_in, None);
        assert_eq!(Settings::parse("first_rate = \"none\"").rates[0], None);
        assert_eq!(Settings::parse("first_rate = \"XXX\"").rates[0], Some(USD));
    }

    #[test]
    fn a_trait_keeps_to_its_steps() {
        let mut settings = Settings::parse("humor = 60\nwarmth = 75\ncuriosity = 125");
        let expected = Personality {
            warmth: 75,
            ..Personality::default()
        };
        assert_eq!(settings.personality, expected);
        for _ in 0..9 {
            settings.step(Setting::Humor, false);
        }
        assert_eq!(settings.personality.humor, 0);
        let usual = Settings::default();
        assert!(
            !usual.chats && !usual.remembers,
            "off until the user wants it"
        );
    }

    #[test]
    fn numbers_stop_at_their_limits_and_choices_go_round() {
        let mut settings = Settings::default();
        for _ in 0..50 {
            settings.step(Setting::CpuLimit, true);
            settings.step(Setting::Position, false);
        }
        let hottest = Text::new("degrees").number("n", 100);
        assert_eq!(settings.shown(Setting::CpuLimit), hottest);
        assert_eq!(settings.shown(Setting::Position), Text::new("value-top"));
        let before = settings;
        for _ in 0..3 {
            settings.step(Setting::Sleep, false);
        }
        assert_eq!(settings, before);
    }

    #[test]
    fn every_step_changes_what_is_shown_in_every_language() {
        for language in Language::ALL {
            let words = Words::new(language);
            for setting in Setting::ALL {
                let mut settings = Settings::default();
                let before = words.say(&settings.shown(setting));
                settings.step(setting, true);
                let after = words.say(&settings.shown(setting));
                assert_ne!(after, before, "{language:?} {setting:?}");
                assert_ne!(words.say(&setting.label()), "");
            }
        }
    }
}
