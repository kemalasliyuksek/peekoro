//! What the user can change, and how it is written down.
//!
//! The file is a small subset of TOML: one `name = value` per line. Whatever is missing or makes
//! no sense falls back to the default, so a damaged file never keeps Peeko from starting.

use std::time::Duration;

use crate::chat::{Personality, STEP};
use crate::layout::{Layout, Page, TABS};
use crate::placement::DEFAULT_ANCHOR;
use crate::rates::{COINS, CURRENCIES, EUR, GOLD, Money, USD};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    /// Whatever the desktop uses
    System,
    Light,
    Dark,
}

/// The colours of Peeko and of everything around it. By day and by night, see `Theme`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Colour {
    Rose,
    Lavender,
    Gold,
    Mint,
    Ocean,
    Coal,
}

impl Colour {
    /// Its name in the file, and that of its folder with drawings.
    pub fn name(self) -> &'static str {
        COLOUR[find(COLOUR, self)].1
    }
}

/// What Peeko can wear. One thing on the head, one on the face and one around the neck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wear {
    Beanie,
    StrawHat,
    Crown,
    Flower,
    Glasses,
    Monocle,
    Scarf,
    BowTie,
    // These have to be bought, see `SHOP` in `shells.rs`
    Starfish,
    SailorCap,
    PirateHat,
    Goggles,
    Necklace,
    Garland,
}

impl Wear {
    /// Everything there is for the place it belongs to, and which place that is in `worn`.
    fn place(self) -> (usize, &'static Choices<Option<Wear>>) {
        let places = [NECK, HEAD, FACE].into_iter().enumerate();
        let mut places = places.filter(|(_, things)| things.iter().any(|c| c.0 == Some(self)));
        places.next().expect("everything has a place")
    }

    pub fn layer(self) -> usize {
        self.place().0
    }

    pub fn label(self) -> Text {
        let (_, things) = self.place();
        Text::new(things[find(things, Some(self))].2)
    }
}

/// One change of how Peeko looks and how lively it is, asked for in a chat. There is no way to make
/// one of anything else: what costs money or concerns what the user keeps to themselves is changed
/// by hand only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Restyle(Setting, &'static str);

const PLACES: [(&str, Setting, &Choices<Option<Wear>>); 3] = [
    ("head", Setting::WearsHead, HEAD),
    ("face", Setting::WearsFace, FACE),
    ("neck", Setting::WearsNeck, NECK),
];
const BARE: &str = "none";
/// Every place at once.
const EVERYWHERE: &str = "all";

fn things() -> impl Iterator<Item = (Setting, Wear, &'static str)> {
    PLACES.into_iter().flat_map(|(_, setting, things)| {
        let named = things.iter().map(move |thing| (setting, thing.0, thing.1));
        named.filter_map(|(setting, thing, name)| Some((setting, thing?, name)))
    })
}

impl Restyle {
    /// Names of all there is to wear.
    pub fn things() -> Vec<&'static str> {
        things().map(|(_, _, name)| name).collect()
    }

    pub fn places() -> Vec<&'static str> {
        let places = PLACES.map(|(place, ..)| place);
        places.into_iter().chain([EVERYWHERE]).collect()
    }

    pub fn colours() -> Vec<&'static str> {
        COLOUR.iter().map(|colour| colour.1).collect()
    }

    pub fn themes() -> Vec<&'static str> {
        THEME.iter().map(|theme| theme.1).collect()
    }

    pub fn energies() -> Vec<&'static str> {
        ENERGY.iter().map(|energy| energy.1).collect()
    }

    pub fn wear(name: &str) -> Option<Self> {
        let (setting, _, name) = things().find(|(_, _, known)| *known == name)?;
        Some(Self(setting, name))
    }

    /// Empty for a place that is none.
    pub fn take_off(place: &str) -> Vec<Self> {
        let meant = PLACES
            .iter()
            .filter(|(name, ..)| *name == place || place == EVERYWHERE);
        meant.map(|&(_, setting, _)| Self(setting, BARE)).collect()
    }

    fn one_of(setting: Setting, names: Vec<&'static str>, name: &str) -> Option<Self> {
        let name = names.into_iter().find(|known| *known == name)?;
        Some(Self(setting, name))
    }

    pub fn colour(name: &str) -> Option<Self> {
        Self::one_of(Setting::Colour, Self::colours(), name)
    }

    pub fn theme(name: &str) -> Option<Self> {
        Self::one_of(Setting::Theme, Self::themes(), name)
    }

    pub fn energy(name: &str) -> Option<Self> {
        Self::one_of(Setting::Energy, Self::energies(), name)
    }

    fn thing(self) -> Option<Wear> {
        let mut all = things().filter(|(setting, _, name)| (*setting, *name) == (self.0, self.1));
        all.next().map(|(_, thing, _)| thing)
    }
}

/// When it has a tip if there is nothing else to say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tips {
    Never,
    /// While it stands outside anyway.
    Outside,
    /// It also looks around the edge for one.
    Itself,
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

/// Which page the panel opens with. One that is off gives way to the computer.
const OPENS: &Choices<Option<Page>> = &[
    (None, "last", "value-last"),
    (Some(Page::Computer), "computer", "page-computer"),
    (Some(Page::Agents), "agents", "page-agents"),
    (Some(Page::Rates), "rates", "page-rates"),
    (Some(Page::Weather), "weather", "page-weather"),
    (Some(Page::Tools), "tools", "page-tools"),
];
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
    fn values(self) -> Vec<String> {
        let Range(lowest, highest, step) = self;
        (lowest..=highest)
            .step_by(step.into())
            .map(|value| value.to_string())
            .collect()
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
const THEME: &Choices<Theme> = &[
    (Theme::System, "system", "value-as_system"),
    (Theme::Light, "light", "value-light"),
    (Theme::Dark, "dark", "value-dark"),
];
/// The same names in the same order as in `design/themes.py`.
const COLOUR: &Choices<Colour> = &[
    (Colour::Rose, "rose", "value-rose"),
    (Colour::Lavender, "lavender", "value-lavender"),
    (Colour::Gold, "gold", "value-golden"),
    (Colour::Mint, "mint", "value-mint"),
    (Colour::Ocean, "ocean", "value-ocean"),
    (Colour::Coal, "coal", "value-coal"),
];
/// The names are those of the folders with their drawings, see `ITEMS` in `design/wear.py`.
const HEAD: &Choices<Option<Wear>> = &[
    (None, "none", "value-nothing"),
    (Some(Wear::Beanie), "beanie", "value-beanie"),
    (Some(Wear::StrawHat), "straw_hat", "value-straw_hat"),
    (Some(Wear::Crown), "crown", "value-crown"),
    (Some(Wear::Flower), "flower", "value-flower"),
    (Some(Wear::Starfish), "starfish", "value-starfish"),
    (Some(Wear::SailorCap), "sailor_cap", "value-sailor_cap"),
    (Some(Wear::PirateHat), "pirate_hat", "value-pirate_hat"),
];
const FACE: &Choices<Option<Wear>> = &[
    (None, "none", "value-nothing"),
    (Some(Wear::Glasses), "glasses", "value-glasses"),
    (Some(Wear::Monocle), "monocle", "value-monocle"),
    (Some(Wear::Goggles), "goggles", "value-goggles"),
];
const NECK: &Choices<Option<Wear>> = &[
    (None, "none", "value-nothing"),
    (Some(Wear::Scarf), "scarf", "value-scarf"),
    (Some(Wear::BowTie), "bow_tie", "value-bow_tie"),
    (Some(Wear::Necklace), "necklace", "value-necklace"),
    (Some(Wear::Garland), "garland", "value-garland"),
];
const TIPS: &Choices<Tips> = &[
    (Tips::Never, "never", "value-off"),
    (Tips::Outside, "outside", "value-when_out"),
    (Tips::Itself, "itself", "value-by_itself"),
];
const DONE: &Choices<Done> = &[
    (Done::Never, "never", "value-no"),
    (Done::Short, "short", "value-short"),
    (Done::Medium, "medium", "value-medium"),
    (Done::Long, "long", "value-long"),
];
/// The numbers are `rates::BIG` and `rates::BIG_FOR_COIN`.
const RATES: &Choices<bool> = &[
    (false, "false", "value-nothing"),
    (true, "true", "value-big_change"),
];
/// Dollars a month for the chat.
const BUDGET: &Choices<Option<u8>> = &[
    (None, "none", "value-no_limit"),
    (Some(1), "1", "value-budget"),
    (Some(2), "2", "value-budget"),
    (Some(5), "5", "value-budget"),
    (Some(10), "10", "value-budget"),
];
/// Minutes at the computer after which it is time for a break.
const BREAKS: &Choices<Option<u8>> = &[
    (None, "never", "value-off"),
    (Some(30), "30", "value-minutes"),
    (Some(60), "60", "value-minutes"),
    (Some(90), "90", "value-minutes"),
];
const SWITCH: &Choices<bool> = &[(false, "false", "value-no"), (true, "true", "value-yes")];

fn read<T: Copy>(choices: &Choices<T>, text: &str) -> Option<T> {
    let found = choices.iter().find(|(_, name, _)| *name == text)?;
    Some(found.0)
}

fn find<T: Copy + PartialEq>(choices: &Choices<T>, value: T) -> usize {
    choices.iter().position(|c| c.0 == value).unwrap_or(0)
}

fn names<T>(choices: &Choices<T>) -> Vec<String> {
    choices.iter().map(|(_, name, _)| (*name).into()).collect()
}

const NO_MONEY: &str = "none";

fn moneys(own: bool) -> Vec<String> {
    let mut all = vec![NO_MONEY.into()];
    all.extend(CURRENCIES.map(|money| money.code().into()));
    if !own {
        all.push(GOLD.code().into());
        all.extend(COINS.map(|money| money.code().into()));
    }
    all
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

/// Only the steps that have words in `persona/traits`.
fn read_trait(text: &str) -> Option<u8> {
    TRAIT.read(text).filter(|value| value.is_multiple_of(STEP))
}

const SYSTEM: &str = "system";

fn languages() -> Vec<String> {
    let mut all = vec![SYSTEM.into()];
    all.extend(Language::ALL.map(|language| language.code().into()));
    all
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
    Theme,
    Tips,
    Sounds,
    Budget,
    OpensApps,
    SearchesWeb,
    Colour,
    ShowsMusic,
    Breaks,
    PlaysHidden,
    OpensWith,
    WearsHead,
    WearsFace,
    WearsNeck,
    ControlsComputer,
    FourthRate,
    FifthRate,
    FocusQuiet,
    FocusWaiting,
    WatchesGemini,
}

impl Setting {
    pub const ALL: [Setting; 45] = [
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
        Setting::Theme,
        Setting::Tips,
        Setting::Sounds,
        Setting::Budget,
        Setting::OpensApps,
        Setting::SearchesWeb,
        Setting::Colour,
        Setting::ShowsMusic,
        Setting::Breaks,
        Setting::PlaysHidden,
        Setting::OpensWith,
        Setting::WearsHead,
        Setting::WearsFace,
        Setting::WearsNeck,
        Setting::ControlsComputer,
        Setting::FourthRate,
        Setting::FifthRate,
        Setting::FocusQuiet,
        Setting::FocusWaiting,
        Setting::WatchesGemini,
    ];

    /// Its name in the file.
    pub fn key(self) -> &'static str {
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
            Setting::Theme => "theme",
            Setting::Tips => "tips",
            Setting::Sounds => "sounds",
            Setting::Budget => "budget",
            Setting::OpensApps => "opens_apps",
            Setting::SearchesWeb => "searches_web",
            Setting::Colour => "colour",
            Setting::ShowsMusic => "shows_music",
            Setting::Breaks => "breaks",
            Setting::FocusQuiet => "focus_quiet",
            Setting::FocusWaiting => "focus_waiting",
            Setting::WatchesGemini => "watches_gemini",
            Setting::PlaysHidden => "plays_hidden",
            Setting::OpensWith => "opens_with",
            Setting::WearsHead => "wears_head",
            Setting::WearsFace => "wears_face",
            Setting::WearsNeck => "wears_neck",
            Setting::ControlsComputer => "controls_computer",
            Setting::FourthRate => "fourth_rate",
            Setting::FifthRate => "fifth_rate",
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
            Setting::Theme => "set-theme",
            Setting::Tips => "set-tips",
            Setting::Sounds => "set-sounds",
            Setting::Budget => "set-budget",
            Setting::OpensApps => "set-opens_apps",
            Setting::SearchesWeb => "set-searches_web",
            Setting::Colour => "set-colour",
            Setting::ShowsMusic => "set-shows_music",
            Setting::Breaks => "set-breaks",
            Setting::FocusQuiet => "set-focus_quiet",
            Setting::FocusWaiting => "set-focus_waiting",
            Setting::WatchesGemini => "set-watches_gemini",
            Setting::PlaysHidden => "set-plays_hidden",
            Setting::OpensWith => "set-opens_with",
            Setting::WearsHead => "set-wears_head",
            Setting::WearsFace => "set-wears_face",
            Setting::WearsNeck => "set-wears_neck",
            Setting::ControlsComputer => "set-controls_computer",
            Setting::FourthRate => "set-fourth_rate",
            Setting::FifthRate => "set-fifth_rate",
        })
    }

    fn is_number(self) -> bool {
        self.values()
            .iter()
            .all(|value| value.parse::<u8>().is_ok())
    }

    /// Everything it can be, as it stands in the file.
    fn values(self) -> Vec<String> {
        match self {
            Setting::Closing => names(CLOSING),
            Setting::Position => POSITION.values(),
            Setting::Energy => names(ENERGY),
            Setting::Sleep => names(SLEEP),
            Setting::Language => languages(),
            Setting::CpuLimit | Setting::GpuLimit => LIMIT.values(),
            Setting::TellsDone => names(DONE),
            Setting::RatesIn => moneys(true),
            Setting::FirstRate
            | Setting::SecondRate
            | Setting::ThirdRate
            | Setting::FourthRate
            | Setting::FifthRate => moneys(false),
            Setting::TellsRates => names(RATES),
            Setting::Smarts
            | Setting::Humor
            | Setting::Seriousness
            | Setting::Warmth
            | Setting::Curiosity => TRAIT.values(),
            Setting::Theme => names(THEME),
            Setting::Tips => names(TIPS),
            Setting::Budget => names(BUDGET),
            Setting::Colour => names(COLOUR),
            Setting::Breaks => names(BREAKS),
            Setting::ShowsHeat
            | Setting::ShowsRain
            | Setting::WatchesClaude
            | Setting::TellsWaiting
            | Setting::TellsLimits
            | Setting::Chats
            | Setting::Remembers
            | Setting::Sounds
            | Setting::OpensApps
            | Setting::SearchesWeb
            | Setting::ShowsMusic
            | Setting::PlaysHidden
            | Setting::ControlsComputer
            | Setting::FocusQuiet
            | Setting::FocusWaiting
            | Setting::WatchesGemini => names(SWITCH),
            Setting::OpensWith => names(OPENS),
            Setting::WearsHead => names(HEAD),
            Setting::WearsFace => names(FACE),
            Setting::WearsNeck => names(NECK),
        }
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
    /// Whether it asks Antigravity about the limits for Gemini.
    pub watches_gemini: bool,
    /// What it comes out for by itself while it watches: an agent that waits for the user,
    pub tells_waiting: bool,
    /// a limit that runs low or starts anew,
    pub tells_limits: bool,
    /// and the end of a job.
    pub tells_done: Done,
    /// The user's own money. Without it there are no exchange rates.
    pub rates_in: Option<Money>,
    /// What they show the price of.
    pub rates: [Option<Money>; 5],
    /// Whether it comes out by itself when one of them changed a lot.
    pub tells_rates: bool,
    /// Whether the user can chat with Peeko, which asks Claude.
    pub chats: bool,
    /// How it is in a chat.
    pub personality: Personality,
    /// Whether it takes notes about the user in a chat and sends them along.
    pub remembers: bool,
    pub theme: Theme,
    pub tips: Tips,
    /// Whether alarms and countdowns can be heard.
    pub sounds: bool,
    /// Dollars a month after which the chat asks Claude nothing more.
    pub budget: Option<u8>,
    /// Whether it opens apps and lists the open ones when it is asked in a chat.
    pub opens_apps: bool,
    /// Whether it looks things up on the web when it is asked in a chat.
    pub searches_web: bool,
    pub colour: Colour,
    /// Whether it asks the players what they play.
    pub shows_music: bool,
    breaks: Option<u8>,
    /// Does something small at the edge now and then while it hides.
    pub plays_hidden: bool,
    /// The page the panel opens with. Without one it is the last.
    pub opens_with: Option<Page>,
    pub head: Option<Wear>,
    face: Option<Wear>,
    neck: Option<Wear>,
    /// Whether it locks the screen, changes the volume and the like when it is asked in a chat.
    pub controls_computer: bool,
    /// Whether Do Not Disturb is on while the user focuses.
    pub focus_quiet: bool,
    /// Whether an agent that waits may interrupt a focus.
    pub focus_waiting: bool,
    /// What the panel shows. Not a [`Setting`], since it has no list of choices.
    pub layout: Layout,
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
            watches_gemini: false,
            tells_waiting: true,
            tells_limits: true,
            tells_done: Done::Short,
            rates_in: None,
            rates: [Some(USD), Some(EUR), Some(GOLD), None, None],
            tells_rates: true,
            chats: false,
            personality: Personality::default(),
            remembers: false,
            theme: Theme::System,
            tips: Tips::Outside,
            sounds: true,
            budget: Some(2),
            opens_apps: false,
            searches_web: false,
            colour: Colour::Rose,
            shows_music: false,
            breaks: None,
            focus_quiet: true,
            focus_waiting: true,
            plays_hidden: true,
            opens_with: None,
            head: None,
            face: None,
            neck: None,
            controls_computer: false,
            layout: Layout::default(),
        }
    }
}

impl Settings {
    /// Height on the screen edge, 0 = top, 1 = bottom.
    pub fn anchor(&self) -> f64 {
        f64::from(self.position) / 100.0
    }

    /// The highest and the lowest place on the edge.
    pub fn reach() -> (f64, f64) {
        let Range(highest, lowest, _) = POSITION;
        (f64::from(highest) / 100.0, f64::from(lowest) / 100.0)
    }

    /// The user has carried Peeko there. Between the steps of the arrows is fine too.
    pub fn move_to(&mut self, anchor: f64) {
        let (highest, lowest) = Self::reach();
        self.position = (anchor.clamp(highest, lowest) * 100.0).round() as u8;
    }

    /// Seconds at the computer after which it reminds the user of a break.
    pub fn break_every(&self) -> Option<u64> {
        self.breaks.map(|minutes| u64::from(minutes) * 60)
    }

    /// The folders with what it wears, from the lowest layer to the highest. Empty for nothing.
    pub fn worn(&self) -> [&'static str; 3] {
        [(NECK, self.neck), (HEAD, self.head), (FACE, self.face)]
            .map(|(choices, thing)| thing.map_or("", |_| choices[find(choices, thing)].1))
    }

    /// In place of what it wears there.
    pub fn put_on(&mut self, thing: Wear) {
        *[&mut self.neck, &mut self.head, &mut self.face][thing.layer()] = Some(thing);
    }

    /// With all of these changes, or the first thing that Peeko does not have.
    pub fn with(&self, changes: &[Restyle], owned: impl Fn(Wear) -> bool) -> Result<Self, Wear> {
        let mut settings = *self;
        for &change in changes {
            if let Some(missing) = change.thing().filter(|&thing| !owned(thing)) {
                return Err(missing);
            }
            let Restyle(setting, value) = change;
            settings.set(setting.key(), value);
        }
        Ok(settings)
    }

    /// How Peeko looks, by the names that `Restyle` knows, for an AI.
    pub fn looks(&self, owned: impl Fn(Wear) -> bool) -> String {
        let worn: Vec<_> = self.worn().into_iter().filter(|w| !w.is_empty()).collect();
        let list = |names: Vec<&str>| match names[..] {
            [] => "nothing".to_owned(),
            _ => names.join(" and "),
        };
        let missing = things().filter(|&(_, thing, _)| !owned(thing));
        let missing = missing.map(|(_, _, name)| name).collect();
        format!(
            "wearing {}, colour {}, theme {}, energy {}; not yours yet: {}",
            list(worn),
            self.colour.name(),
            THEME[find(THEME, self.theme)].1,
            ENERGY[find(ENERGY, self.energy)].1,
            list(missing),
        )
    }

    /// Somebody may have written something into the file that was never bought.
    pub fn take_off_unless(&mut self, owned: impl Fn(Wear) -> bool) {
        for place in [&mut self.neck, &mut self.head, &mut self.face] {
            *place = place.filter(|&thing| owned(thing));
        }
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
            Setting::FourthRate => shown_money(self.rates[3]),
            Setting::FifthRate => shown_money(self.rates[4]),
            Setting::TellsRates => Text::new(RATES[find(RATES, self.tells_rates)].2),
            Setting::Chats => Text::new(SWITCH[find(SWITCH, self.chats)].2),
            Setting::Smarts => shown_percent(self.personality.smarts),
            Setting::Humor => shown_percent(self.personality.humor),
            Setting::Seriousness => shown_percent(self.personality.seriousness),
            Setting::Warmth => shown_percent(self.personality.warmth),
            Setting::Curiosity => shown_percent(self.personality.curiosity),
            Setting::Remembers => Text::new(SWITCH[find(SWITCH, self.remembers)].2),
            Setting::Theme => Text::new(THEME[find(THEME, self.theme)].2),
            Setting::Tips => Text::new(TIPS[find(TIPS, self.tips)].2),
            Setting::Sounds => Text::new(SWITCH[find(SWITCH, self.sounds)].2),
            Setting::OpensApps => Text::new(SWITCH[find(SWITCH, self.opens_apps)].2),
            Setting::SearchesWeb => Text::new(SWITCH[find(SWITCH, self.searches_web)].2),
            Setting::Colour => Text::new(COLOUR[find(COLOUR, self.colour)].2),
            Setting::ShowsMusic => Text::new(SWITCH[find(SWITCH, self.shows_music)].2),
            Setting::PlaysHidden => Text::new(SWITCH[find(SWITCH, self.plays_hidden)].2),
            Setting::OpensWith => Text::new(OPENS[find(OPENS, self.opens_with)].2),
            Setting::WearsHead => Text::new(HEAD[find(HEAD, self.head)].2),
            Setting::WearsFace => Text::new(FACE[find(FACE, self.face)].2),
            Setting::WearsNeck => Text::new(NECK[find(NECK, self.neck)].2),
            Setting::ControlsComputer => Text::new(SWITCH[find(SWITCH, self.controls_computer)].2),
            Setting::FocusQuiet => Text::new(SWITCH[find(SWITCH, self.focus_quiet)].2),
            Setting::FocusWaiting => Text::new(SWITCH[find(SWITCH, self.focus_waiting)].2),
            Setting::WatchesGemini => Text::new(SWITCH[find(SWITCH, self.watches_gemini)].2),
            Setting::Breaks => {
                let words = Text::new(BREAKS[find(BREAKS, self.breaks)].2);
                self.breaks.into_iter().fold(words, |w, n| w.number("n", n))
            }
            Setting::Budget => {
                let words = Text::new(BUDGET[find(BUDGET, self.budget)].2);
                self.budget.into_iter().fold(words, |w, n| w.number("n", n))
            }
        }
    }

    /// Everything a setting can be, as it is shown.
    pub fn choices(&self, setting: Setting) -> Vec<Text> {
        let shown = |value: &String| {
            let mut settings = *self;
            settings.set(setting.key(), value);
            settings.shown(setting)
        };
        setting.values().iter().map(shown).collect()
    }

    /// Which of the `choices` it is.
    pub fn chosen(&self, setting: Setting) -> usize {
        let value = self.written(setting);
        let values = setting.values();
        let same = values.iter().position(|v| *v == value.trim_matches('"'));
        same.unwrap_or_else(|| {
            // Somebody has written a number between two steps into the file
            let number = |text: &str| text.parse().unwrap_or(0u8);
            let below = values.partition_point(|v| number(v) <= number(&value));
            below.saturating_sub(1)
        })
    }

    pub fn choose(&mut self, setting: Setting, choice: usize) {
        if let Some(value) = setting.values().get(choice) {
            self.set(setting.key(), value);
        }
    }

    /// One step to the next or the previous value. Numbers stop at their ends, the others go
    /// round, so that both arrows always lead somewhere.
    pub fn step(&mut self, setting: Setting, up: bool) {
        let (place, last) = (self.chosen(setting), setting.values().len() - 1);
        let next = match (up, setting.is_number()) {
            (true, true) => (place + 1).min(last),
            (false, true) => place.saturating_sub(1),
            (true, false) => (place + 1) % (last + 1),
            (false, false) => place.checked_sub(1).unwrap_or(last),
        };
        self.choose(setting, next);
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
        if let Some(page) = Page::ALL.into_iter().find(|page| page.key() == key) {
            return self.layout.read(page, value);
        }
        if key == TABS {
            return self.layout.read_tabs(value);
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
                read_money(value).filter(|money| money.is_none_or(Money::is_currency)),
            ),
            Setting::FirstRate => put(&mut self.rates[0], read_money(value)),
            Setting::SecondRate => put(&mut self.rates[1], read_money(value)),
            Setting::ThirdRate => put(&mut self.rates[2], read_money(value)),
            Setting::FourthRate => put(&mut self.rates[3], read_money(value)),
            Setting::FifthRate => put(&mut self.rates[4], read_money(value)),
            Setting::TellsRates => put(&mut self.tells_rates, read(RATES, value)),
            Setting::Chats => put(&mut self.chats, read(SWITCH, value)),
            Setting::Smarts => put(&mut self.personality.smarts, read_trait(value)),
            Setting::Humor => put(&mut self.personality.humor, read_trait(value)),
            Setting::Seriousness => put(&mut self.personality.seriousness, read_trait(value)),
            Setting::Warmth => put(&mut self.personality.warmth, read_trait(value)),
            Setting::Curiosity => put(&mut self.personality.curiosity, read_trait(value)),
            Setting::Remembers => put(&mut self.remembers, read(SWITCH, value)),
            Setting::Theme => put(&mut self.theme, read(THEME, value)),
            Setting::Tips => put(&mut self.tips, read(TIPS, value)),
            Setting::Sounds => put(&mut self.sounds, read(SWITCH, value)),
            Setting::Budget => put(&mut self.budget, read(BUDGET, value)),
            Setting::OpensApps => put(&mut self.opens_apps, read(SWITCH, value)),
            Setting::SearchesWeb => put(&mut self.searches_web, read(SWITCH, value)),
            Setting::Colour => put(&mut self.colour, read(COLOUR, value)),
            Setting::ShowsMusic => put(&mut self.shows_music, read(SWITCH, value)),
            Setting::Breaks => put(&mut self.breaks, read(BREAKS, value)),
            Setting::PlaysHidden => put(&mut self.plays_hidden, read(SWITCH, value)),
            Setting::OpensWith => put(&mut self.opens_with, read(OPENS, value)),
            Setting::WearsHead => put(&mut self.head, read(HEAD, value)),
            Setting::WearsFace => put(&mut self.face, read(FACE, value)),
            Setting::WearsNeck => put(&mut self.neck, read(NECK, value)),
            Setting::ControlsComputer => put(&mut self.controls_computer, read(SWITCH, value)),
            Setting::FocusQuiet => put(&mut self.focus_quiet, read(SWITCH, value)),
            Setting::FocusWaiting => put(&mut self.focus_waiting, read(SWITCH, value)),
            Setting::WatchesGemini => put(&mut self.watches_gemini, read(SWITCH, value)),
        }
    }

    pub fn to_text(&self) -> String {
        let settings = Setting::ALL
            .into_iter()
            .map(|setting| format!("{} = {}\n", setting.key(), self.written(setting)));
        let pages = Page::ALL
            .into_iter()
            .map(|page| format!("{} = \"{}\"\n", page.key(), self.layout.written(page)));
        let tabs = self.layout.tabs().collect::<Vec<_>>().join(", ");
        let tabs = format!("{TABS} = \"{tabs}\"\n");
        settings.chain(pages).chain([tabs]).collect()
    }

    fn written(&self, setting: Setting) -> String {
        match setting {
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
            Setting::FourthRate => written_money(self.rates[3]),
            Setting::FifthRate => written_money(self.rates[4]),
            Setting::TellsRates => RATES[find(RATES, self.tells_rates)].1.into(),
            Setting::Chats => self.chats.to_string(),
            Setting::Smarts => self.personality.smarts.to_string(),
            Setting::Humor => self.personality.humor.to_string(),
            Setting::Seriousness => self.personality.seriousness.to_string(),
            Setting::Warmth => self.personality.warmth.to_string(),
            Setting::Curiosity => self.personality.curiosity.to_string(),
            Setting::Remembers => self.remembers.to_string(),
            Setting::Theme => format!("\"{}\"", THEME[find(THEME, self.theme)].1),
            Setting::Tips => format!("\"{}\"", TIPS[find(TIPS, self.tips)].1),
            Setting::Sounds => self.sounds.to_string(),
            Setting::Budget => format!("\"{}\"", BUDGET[find(BUDGET, self.budget)].1),
            Setting::OpensApps => self.opens_apps.to_string(),
            Setting::SearchesWeb => self.searches_web.to_string(),
            Setting::Colour => format!("\"{}\"", self.colour.name()),
            Setting::ShowsMusic => self.shows_music.to_string(),
            Setting::PlaysHidden => self.plays_hidden.to_string(),
            Setting::OpensWith => format!("\"{}\"", OPENS[find(OPENS, self.opens_with)].1),
            Setting::WearsHead => format!("\"{}\"", HEAD[find(HEAD, self.head)].1),
            Setting::WearsFace => format!("\"{}\"", FACE[find(FACE, self.face)].1),
            Setting::WearsNeck => format!("\"{}\"", NECK[find(NECK, self.neck)].1),
            Setting::ControlsComputer => self.controls_computer.to_string(),
            Setting::FocusQuiet => self.focus_quiet.to_string(),
            Setting::FocusWaiting => self.focus_waiting.to_string(),
            Setting::WatchesGemini => self.watches_gemini.to_string(),
            Setting::Breaks => format!("\"{}\"", BREAKS[find(BREAKS, self.breaks)].1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Piece;
    use crate::pet::Sheet;
    use crate::shapes::SHEETS;
    use crate::shells::{SHOP, Shells};
    use crate::words::Words;

    fn free(thing: Wear) -> bool {
        Shells::default().has(thing)
    }

    #[test]
    fn puts_on_only_what_it_has() {
        let wear = |name| Restyle::wear(name).unwrap();
        let settings = Settings::default();
        let changes = [
            wear("crown"),
            wear("beanie"),
            wear("scarf"),
            Restyle::colour("mint").unwrap(),
        ];
        let dressed = settings.with(&changes, free).unwrap();
        assert_eq!(
            dressed.worn(),
            ["scarf", "beanie", ""],
            "the last hat counts"
        );
        assert_eq!(dressed.colour, Colour::Mint);
        let refused = settings.with(&[wear("scarf"), wear("pirate_hat")], free);
        assert_eq!(refused, Err(Wear::PirateHat));
        let bought = settings.with(&[wear("pirate_hat")], |_| true).unwrap();
        assert_eq!(bought.worn(), ["", "pirate_hat", ""]);
        let bare = dressed.with(&Restyle::take_off("neck"), free).unwrap();
        assert_eq!(bare.worn(), ["", "beanie", ""]);
        let bare = dressed.with(&Restyle::take_off("all"), free).unwrap();
        assert_eq!(bare.worn(), [""; 3]);
    }

    #[test]
    fn a_chat_changes_only_looks_and_energy() {
        let all = |names: Vec<&str>, make: &dyn Fn(&str) -> Option<Restyle>| -> Vec<_> {
            names.iter().map(|name| make(name).expect(name)).collect()
        };
        let mut changes = all(Restyle::things(), &Restyle::wear);
        changes.extend(all(Restyle::colours(), &Restyle::colour));
        changes.extend(all(Restyle::themes(), &Restyle::theme));
        changes.extend(all(Restyle::energies(), &Restyle::energy));
        changes.extend(Restyle::places().into_iter().flat_map(Restyle::take_off));
        let allowed = ["wears_", "colour", "theme", "energy"];
        let before = Settings::default();
        for change in changes {
            let after = before.with(&[change], |_| true).unwrap();
            for setting in Setting::ALL {
                let same = before.written(setting) == after.written(setting);
                let free = allowed.iter().any(|name| setting.key().starts_with(name));
                assert!(same || free, "{change:?} changes {}", setting.key());
            }
        }
        for name in ["", "none", "Crown", "true"] {
            assert_eq!(Restyle::wear(name), None);
            assert_eq!(Restyle::take_off(name), []);
            assert_eq!(Restyle::colour(name), None);
        }
    }

    #[test]
    fn says_how_it_looks() {
        let changes = ["crown", "scarf"].map(|name| Restyle::wear(name).unwrap());
        let settings = Settings::default().with(&changes, free).unwrap();
        let looks = settings.looks(free);
        let start = "wearing scarf and crown, colour rose, theme system, energy normal; ";
        assert!(looks.starts_with(start), "{looks}");
        assert!(looks.contains("not yours yet: starfish and"), "{looks}");
        let all = Settings::default().looks(|_| true);
        assert!(all.starts_with("wearing nothing") && all.ends_with("yet: nothing"));
    }

    #[test]
    fn remembers_where_it_was_carried() {
        for (anchor, position) in [(0.0, 5), (0.618, 62), (1.0, 95)] {
            let mut settings = Settings::default();
            settings.move_to(anchor);
            assert_eq!(settings.position, position);
            assert_eq!(Settings::parse(&settings.to_text()), settings);
        }
    }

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
    fn the_panel_survives_being_written_down() {
        let mut settings = Settings::default();
        settings.layout.shift(Piece::Fans, true);
        settings.layout.show(Piece::Cpu, false);
        settings.layout.show(Piece::Days, false);
        settings.layout.shift_tab(Page::Weather, true);
        assert_eq!(Settings::parse(&settings.to_text()), settings);
        assert_ne!(settings, Settings::default());
    }

    #[test]
    fn every_choice_can_be_made() {
        for setting in Setting::ALL {
            let mut settings = Settings::default();
            let choices = settings.choices(setting);
            assert_eq!(settings.shown(setting), choices[settings.chosen(setting)]);
            for (choice, shown) in choices.iter().enumerate() {
                settings.choose(setting, choice);
                assert_eq!(settings.chosen(setting), choice, "{setting:?}");
                assert_eq!(settings.shown(setting), *shown);
            }
            let before = settings;
            settings.choose(setting, choices.len());
            assert_eq!(settings, before, "there is no such choice");
        }
        let between = Settings::parse("position = 62");
        let choices = between.choices(Setting::Position);
        let below = Text::new("percent").number("n", 60);
        assert_eq!(choices[between.chosen(Setting::Position)], below);
    }

    #[test]
    fn every_colour_has_its_drawings_and_shades() {
        let app = concat!(env!("CARGO_MANIFEST_DIR"), "/../app");
        let shades = std::fs::read_to_string(format!("{app}/qml/Colours.qml")).unwrap();
        // Each begins with the name of the theme alone on a line, in the order of the setting
        let themes: Vec<&str> = shades
            .lines()
            .filter_map(|line| line.trim().strip_suffix("\": {")?.strip_prefix('"'))
            .collect();
        assert_eq!(themes, COLOUR.iter().map(|c| c.1).collect::<Vec<_>>());

        let drawings = |theme: &str| {
            let folder = std::fs::read_dir(format!("{app}/assets/{theme}")).unwrap();
            let mut files: Vec<_> = folder.map(|file| file.unwrap().file_name()).collect();
            files.sort();
            files
        };
        assert!(drawings("rose").len() > SHEETS.len());
        for theme in themes {
            assert_eq!(drawings(theme), drawings("rose"), "{theme}");
        }
    }

    #[test]
    fn everything_to_wear_has_its_drawings_and_its_place_in_the_window() {
        let app = concat!(env!("CARGO_MANIFEST_DIR"), "/../app");
        let window = std::fs::read_to_string(format!("{app}/qml/window/Sections.qml")).unwrap();
        for choices in [HEAD, FACE, NECK] {
            // The window shows them by the names of their folders, in the order of the choices
            let things: Vec<_> = choices.iter().map(|c| c.0.map_or("", |_| c.1)).collect();
            assert!(
                window.contains(&format!("things: {things:?}")),
                "{things:?}"
            );
            for thing in things.into_iter().filter(|thing| !thing.is_empty()) {
                let has = |sheet: &str| {
                    let file = format!("{app}/assets/worn/{thing}/{sheet}.png");
                    assert!(std::path::Path::new(&file).exists(), "{file}");
                };
                has("item");
                for (mood, sheet) in SHEETS {
                    has(&format!("{}-{}", mood.name(), sheet.name()));
                    if sheet == Sheet::Walk {
                        has(&format!("{}-walk_left", mood.name()));
                    }
                }
            }
        }
        let mut settings = Settings::default();
        assert_eq!(settings.worn(), ["", "", ""]);
        settings.choose(Setting::WearsFace, 2);
        settings.choose(Setting::WearsNeck, 1);
        assert_eq!(settings.worn(), ["scarf", "", "monocle"]);
    }

    #[test]
    fn only_wears_what_was_bought() {
        let mut settings = Settings::parse(
            "wears_head = \"pirate_hat\"\nwears_face = \"monocle\"\nwears_neck = \"garland\"",
        );
        assert_eq!(settings.worn(), ["garland", "pirate_hat", "monocle"]);
        settings.take_off_unless(|thing| Shells::default().has(thing));
        assert_eq!(settings.worn(), ["", "", "monocle"]);
    }

    #[test]
    fn everything_in_the_shop_has_a_place_and_the_same_name_there() {
        for &(thing, name, _) in SHOP {
            let mut settings = Settings::default();
            settings.put_on(thing);
            assert_eq!(settings.worn()[thing.layer()], name);
            assert_eq!(settings.worn().concat(), name);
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
    fn the_own_money_is_never_gold_or_a_coin() {
        let mut settings = Settings::default();
        for _ in 0..CURRENCIES.len() + 1 {
            settings.step(Setting::RatesIn, false);
            assert!(settings.rates_in.is_none_or(Money::is_currency));
        }
        assert_eq!(settings, Settings::default(), "once around");
        settings.step(Setting::FirstRate, false);
        assert_eq!(Settings::parse("rates_in = \"XAU\"").rates_in, None);
        assert_eq!(Settings::parse("rates_in = \"BTC\"").rates_in, None);
        let coin = Settings::parse("fifth_rate = \"BTC\"");
        assert_eq!(coin.rates[4], Some(COINS[0]));
        assert_eq!(coin.rates[..3], Settings::default().rates[..3]);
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
        let chats = usual.chats || usual.remembers || usual.opens_apps || usual.searches_web;
        let asks = usual.shows_music || usual.break_every().is_some();
        let asks = asks || usual.controls_computer || usual.watches_gemini;
        assert!(!chats && !asks, "off until the user wants it");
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
