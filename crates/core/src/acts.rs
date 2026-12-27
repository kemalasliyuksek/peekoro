//! Little things Peeko does while it stands outside: reactions to a click, and what comes to its
//! mind when nothing happens. How to add one: design/README.md.

use std::time::Duration;

use crate::pet::Mood;
use crate::plant::Plant;
use crate::rates::Date;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Giggle,
    Love,
    Jump,
    Wave,
    Surprise,
    /// After too many clicks.
    Dizzy,
    /// Letting off steam when clicked while hot.
    Puff,
    Look,
    Flick,
    Chase,
    Sit,
    /// Builds a tower of blocks that falls over.
    BlocksFall,
    /// The tower stands.
    BlocksStand,
    /// These pass the time.
    Bubbles,
    Plane,
    Butterfly,
    Sneeze,
    Ball,
    /// Plays on a console.
    Game,
    Book,
    Somersault,
    /// Looks at space.
    Telescope,
    Painting,
    /// Conjures with a hat.
    Magic,
    Kite,
    /// Skips.
    Rope,
    Ukulele,
    Cocoa,
    /// Builds a Peeko of snow.
    SnowPeeko,
    /// Plays tag with the robot fish.
    Tag,
    /// These are its plant, from one day to the next. See `Plant`.
    Sprout,
    Leaves,
    Tall,
    Bud,
    Bloom,
    /// The sea brings it shells, the first time it is out on a day. See `Shells`.
    Shell,
    Yawn,
    /// Falling asleep. Sleep follows.
    Doze,
    /// While asleep.
    Dream,
    /// Waking up when clicked or needed.
    Wake,
    /// These go with the weather.
    Rain,
    Snow,
    Cold,
    Sun,
    /// An AI agent is working.
    Work,
    /// One waits for the user.
    Ask,
    /// One has finished.
    Done,
    /// A limit is nearly used up.
    Hungry,
    /// A limit starts anew.
    Fed,
    /// The exchange rates are calm.
    Toss,
    /// One rose a lot.
    Rise,
    /// One fell a lot.
    Sink,
    /// Something plays. Listens to it with headphones.
    Music,
    /// It is time for a break. Stretches with the user.
    Stretch,
    /// These belong to a chat. A thought cloud grows. `Think` follows.
    Ponder,
    /// Loops until there is an answer.
    Think,
    /// Has the answer.
    Found,
    /// There is none.
    GiveUp,
    /// Says one sentence.
    Talk,
    /// The same, helped by a paw.
    TalkPaw,
}

impl Act {
    pub fn name(self) -> &'static str {
        match self {
            Act::Giggle => "giggle",
            Act::Love => "love",
            Act::Jump => "jump",
            Act::Wave => "wave",
            Act::Surprise => "surprise",
            Act::Dizzy => "dizzy",
            Act::Puff => "puff",
            Act::Look => "look",
            Act::Flick => "flick",
            Act::Chase => "chase",
            Act::Sit => "sit",
            Act::BlocksFall => "blocks_fall",
            Act::BlocksStand => "blocks_stand",
            Act::Bubbles => "bubbles",
            Act::Plane => "plane",
            Act::Butterfly => "butterfly",
            Act::Sneeze => "sneeze",
            Act::Ball => "ball",
            Act::Game => "game",
            Act::Book => "book",
            Act::Somersault => "somersault",
            Act::Telescope => "telescope",
            Act::Painting => "painting",
            Act::Magic => "magic",
            Act::Kite => "kite",
            Act::Rope => "rope",
            Act::Ukulele => "ukulele",
            Act::Cocoa => "cocoa",
            Act::SnowPeeko => "snow_peeko",
            Act::Tag => "tag",
            Act::Sprout => "sprout",
            Act::Leaves => "leaves",
            Act::Tall => "tall",
            Act::Bud => "bud",
            Act::Bloom => "bloom",
            Act::Shell => "shell",
            Act::Yawn => "yawn",
            Act::Doze => "doze",
            Act::Dream => "dream",
            Act::Wake => "wake",
            Act::Rain => "rain",
            Act::Snow => "snow",
            Act::Cold => "cold",
            Act::Sun => "sun",
            Act::Work => "work",
            Act::Ask => "ask",
            Act::Done => "done",
            Act::Hungry => "hungry",
            Act::Fed => "fed",
            Act::Toss => "toss",
            Act::Rise => "rise",
            Act::Sink => "sink",
            Act::Music => "music",
            Act::Stretch => "stretch",
            Act::Ponder => "ponder",
            Act::Think => "think",
            Act::Found => "found",
            Act::GiveUp => "give_up",
            Act::Talk => "talk",
            Act::TalkPaw => "talk_paw",
        }
    }

    /// What it may say meanwhile. Some speak for themselves.
    pub fn words(self) -> Option<&'static str> {
        Some(match self {
            Act::Giggle => "act-giggle",
            Act::Love => "act-love",
            Act::Jump => "act-jump",
            Act::Wave => "act-wave",
            Act::Surprise => "act-surprise",
            Act::Dizzy => "act-dizzy",
            Act::Chase => "act-chase",
            Act::Sit => "act-sit",
            Act::Yawn => "act-yawn",
            Act::Doze => "act-doze",
            Act::Dream => "act-dream",
            Act::Wake => "act-wake",
            Act::Rain => "act-rain",
            Act::Snow => "act-snow",
            Act::Cold => "act-cold",
            Act::Sun => "act-sun",
            Act::Work => "act-work",
            Act::Ask => "act-ask",
            Act::Done => "act-done",
            Act::Hungry => "act-hungry",
            Act::Fed => "act-fed",
            Act::Toss => "act-toss",
            Act::Rise => "act-rise",
            Act::Sink => "act-sink",
            Act::Music => "act-music",
            Act::Stretch => "act-stretch",
            Act::Shell => "act-shell",
            Act::BlocksFall | Act::BlocksStand => "act-blocks",
            // The heat has the word
            Act::Puff => return None,
            Act::Look | Act::Flick => return None,
            Act::Bubbles
            | Act::Plane
            | Act::Butterfly
            | Act::Sneeze
            | Act::Ball
            | Act::Game
            | Act::Book
            | Act::Somersault
            | Act::Telescope
            | Act::Painting
            | Act::Magic
            | Act::Kite
            | Act::Rope
            | Act::Ukulele
            | Act::Cocoa
            | Act::SnowPeeko
            | Act::Tag
            | Act::Sprout
            | Act::Leaves
            | Act::Tall
            | Act::Bud
            | Act::Bloom => return None,
            // The chat has the word
            Act::Ponder | Act::Think | Act::Found | Act::GiveUp | Act::Talk | Act::TalkPaw => {
                return None;
            }
        })
    }
}

impl Act {
    /// What it says further on, and from which frame.
    pub fn later(self) -> &'static [(usize, &'static str)] {
        match self {
            Act::BlocksFall => &[
                (68, "act-blocks-steady"),
                (80, "act-blocks-falls"),
                (101, "act-blocks-fell"),
            ],
            Act::Shell => &[(49, "act-shell-listen"), (69, "act-shell-keep")],
            Act::BlocksStand => &[(68, "act-blocks-steady"), (86, "act-blocks-stands")],
            _ => &[],
        }
    }
}

/// What it does when it is asked to in a chat, or because it fits what is said there, by the names an
/// AI knows. `persona/acts.md` explains them. What brings shells or stands for news about the
/// weather, agents or exchange rates is not among them: it would not be true.
pub const SHOWS: &[(&str, Act)] = &[
    ("giggle", Act::Giggle),
    ("love", Act::Love),
    ("jump", Act::Jump),
    ("wave", Act::Wave),
    ("surprise", Act::Surprise),
    ("dizzy", Act::Dizzy),
    ("look", Act::Look),
    ("flick", Act::Flick),
    ("chase", Act::Chase),
    ("sit", Act::Sit),
    // Whether the tower stands is up to the dice
    ("blocks", Act::BlocksFall),
    ("bubbles", Act::Bubbles),
    ("plane", Act::Plane),
    ("butterfly", Act::Butterfly),
    ("sneeze", Act::Sneeze),
    ("ball", Act::Ball),
    ("game", Act::Game),
    ("book", Act::Book),
    ("somersault", Act::Somersault),
    ("telescope", Act::Telescope),
    ("painting", Act::Painting),
    ("magic", Act::Magic),
    ("kite", Act::Kite),
    ("rope", Act::Rope),
    ("ukulele", Act::Ukulele),
    ("cocoa", Act::Cocoa),
    ("snow_peeko", Act::SnowPeeko),
    ("tag", Act::Tag),
    ("yawn", Act::Yawn),
    ("stretch", Act::Stretch),
];

/// Nothing for a name that is not in `SHOWS`.
pub fn show(name: &str) -> Option<Act> {
    let &(_, act) = SHOWS.iter().find(|(known, _)| *known == name)?;
    Some(act)
}

/// Reactions to a click.
pub fn reactions(mood: Mood) -> &'static [Act] {
    match mood {
        Mood::Calm => &[Act::Giggle, Act::Love, Act::Jump, Act::Wave, Act::Surprise],
        Mood::Hot => &[Act::Puff],
    }
}

/// What it does by itself. Listed more than once means more often.
pub fn fidgets(mood: Mood) -> &'static [Act] {
    match mood {
        Mood::Calm => &[Act::Look, Act::Look, Act::Flick, Act::Flick, Act::Chase],
        Mood::Hot => &[],
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum When {
    Always,
    Day,
    Night,
    /// While snow would be no surprise.
    Winter,
    /// While the plant was not watered yet today.
    Thirsty,
}

/// What it is like outside, by the user's clock.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Outside {
    pub night: bool,
    pub winter: bool,
    pub today: Date,
}

impl Outside {
    /// `south`: the user lives south of the equator.
    pub fn new(hour: i32, today: Date, south: bool) -> Self {
        Self {
            night: is_night(hour),
            winter: is_winter(today.1, south),
            today,
        }
    }
}

/// What it does for a while now and then, and how often compared to the others.
const GAMES: &[(Act, u64, When)] = &[
    (Act::Sit, OFTEN, When::Always),
    (Act::BlocksFall, OFTEN, When::Always),
    (Act::Bubbles, OFTEN, When::Always),
    (Act::Plane, OFTEN, When::Always),
    (Act::Butterfly, OFTEN, When::Day),
    (Act::Sneeze, RARELY, When::Always),
    (Act::Ball, OFTEN, When::Always),
    (Act::Game, OFTEN, When::Always),
    (Act::Book, OFTEN, When::Always),
    (Act::Somersault, RARELY, When::Always),
    (Act::Telescope, OFTEN, When::Night),
    (Act::Painting, OFTEN, When::Always),
    (Act::Magic, OFTEN, When::Always),
    (Act::Kite, OFTEN, When::Day),
    (Act::Rope, OFTEN, When::Always),
    (Act::Ukulele, OFTEN, When::Always),
    (Act::Cocoa, OFTEN, When::Always),
    (Act::SnowPeeko, OFTEN, When::Winter),
    (Act::Tag, OFTEN, When::Always),
    // Stands for the stage that is next
    (Act::Sprout, DAILY, When::Thirsty),
];
/// It has only one chance a day.
const DAILY: u64 = 12;
const OFTEN: u64 = 4;
const RARELY: u64 = 1;
/// The tower stands one time in so many.
const STANDS: u64 = 6;

/// Chooses what to do for a while, so that it does not come back to something too soon.
#[derive(Debug, Default)]
pub struct Games {
    /// The latest is last.
    shown: Vec<Act>,
}

impl Games {
    pub fn pick(
        &mut self,
        mood: Mood,
        outside: Outside,
        plant: &Plant,
        dice: &mut Dice,
    ) -> Option<Act> {
        if mood != Mood::Calm {
            return None;
        }
        let fits = |when| match when {
            When::Always => true,
            When::Day => !outside.night,
            When::Night => outside.night,
            When::Winter => outside.winter,
            When::Thirsty => plant.is_thirsty(outside.today),
        };
        let options: Vec<_> = GAMES.iter().filter(|&&(_, _, when)| fits(when)).collect();
        let lately = &self.shown[self.shown.len().saturating_sub(options.len() * 2 / 3)..];
        let fresh = || options.iter().filter(|(act, _, _)| !lately.contains(act));
        let mut roll = dice.roll() % fresh().map(|(_, often, _)| often).sum::<u64>();
        let &&(act, _, _) = fresh().find(|(_, often, _)| {
            let found = roll < *often;
            roll = roll.saturating_sub(*often);
            found
        })?;
        self.shown.push(act);
        if self.shown.len() > GAMES.len() {
            self.shown.remove(0);
        }
        Some(match act {
            Act::Sprout => plant.next(),
            act => dice.build(act),
        })
    }
}

/// Everything it could pick.
#[cfg(test)]
pub fn games() -> impl Iterator<Item = Act> {
    GAMES
        .iter()
        .map(|&(act, _, _)| act)
        .chain([Act::BlocksStand])
        .chain(crate::plant::STAGES)
}

/// From when to when it is dark enough for the stars, by the user's clock.
fn is_night(hour: i32) -> bool {
    !(6..20).contains(&hour)
}

/// The three coldest months, which are others in the south.
fn is_winter(month: u8, south: bool) -> bool {
    let coldest = if south { [6, 7, 8] } else { [12, 1, 2] };
    coldest.contains(&month)
}

/// What it does instead when nothing has happened for a long time.
pub const SLEEPY: &[Act] = &[Act::Yawn, Act::Look];

/// Small random numbers. Good enough to be surprising, not for secrets.
#[derive(Debug, Clone)]
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// SplitMix64
    fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Whether a tower stands shows only once it is built.
    pub fn build(&mut self, act: Act) -> Act {
        match act {
            Act::BlocksFall if self.roll().is_multiple_of(STANDS) => Act::BlocksStand,
            act => act,
        }
    }

    /// Decides between things whose number is not known yet.
    pub fn any(&mut self) -> usize {
        self.roll() as usize
    }

    pub fn between(&mut self, shortest: Duration, longest: Duration) -> Duration {
        let share = (self.roll() >> 40) as f32 / (1u32 << 24) as f32;
        shortest + (longest - shortest).mul_f32(share)
    }

    /// One of the options, but not the one given if there is any other.
    pub fn pick<T: Copy + PartialEq>(&mut self, options: &[T], not: Option<T>) -> Option<T> {
        let others = || options.iter().copied().filter(|&o| Some(o) != not);
        let count = others().count() as u64;
        if count == 0 {
            return options.first().copied();
        }
        others().nth((self.roll() % count) as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plant::STAGES;

    #[test]
    fn dice_reach_everything_and_never_repeat() {
        let mut dice = Dice::new(1);
        let options = reactions(Mood::Calm);
        let mut last = None;
        let mut seen = Vec::new();
        for _ in 0..200 {
            let act = dice.pick(options, last);
            assert_ne!(act, last);
            if !seen.contains(&act) {
                seen.push(act);
            }
            last = act;
        }
        assert_eq!(seen.len(), options.len());
        assert_eq!(dice.pick(&[Act::Puff], Some(Act::Puff)), Some(Act::Puff));
        assert_eq!(dice.pick::<Act>(&[], None), None);
    }

    const TODAY: Date = (2026, 12, 26);

    fn outside(night: bool, winter: bool) -> Outside {
        Outside {
            night,
            winter,
            today: TODAY,
        }
    }

    fn watered() -> Plant {
        let mut plant = Plant::default();
        plant.grow(TODAY);
        plant
    }

    fn play(outside: Outside, times: usize) -> Vec<Act> {
        let (mut games, mut dice, plant) = (Games::default(), Dice::new(5), watered());
        let pick = |_| games.pick(Mood::Calm, outside, &plant, &mut dice).unwrap();
        (0..times).map(pick).collect()
    }

    #[test]
    fn plays_most_other_games_before_one_comes_again() {
        for (night, winter) in [(false, true), (true, true), (false, false), (true, false)] {
            let same = |act| match act {
                Act::BlocksStand => Act::BlocksFall,
                other => other,
            };
            let played: Vec<_> = play(outside(night, winter), 3000)
                .into_iter()
                .map(same)
                .collect();
            for some in played.windows(11) {
                assert!(!some[1..].contains(&some[0]), "{some:?}");
            }
            for &(act, often, when) in GAMES {
                let count = played.iter().filter(|&&a| a == act).count();
                let fits = match when {
                    When::Always => true,
                    When::Day => !night,
                    When::Night => night,
                    When::Winter => winter,
                    When::Thirsty => false,
                };
                let expected = match often {
                    _ if !fits => 0..1,
                    RARELY => 40..140,
                    _ => 150..230,
                };
                assert!(expected.contains(&count), "{act:?} {count}");
            }
        }
    }

    #[test]
    fn plays_on_when_night_falls_and_rests_in_the_heat() {
        let (mut games, mut dice, plant) = (Games::default(), Dice::new(2), Plant::default());
        for i in 0..200 {
            let now = outside(i % 7 < 3, i % 5 < 2);
            assert!(games.pick(Mood::Calm, now, &plant, &mut dice).is_some());
        }
        let hot = games.pick(Mood::Hot, outside(false, false), &plant, &mut dice);
        assert_eq!(hot, None);
    }

    #[test]
    fn the_tower_falls_more_often_than_it_stands() {
        let played = play(outside(false, false), 6000);
        let count = |act| played.iter().filter(|&&a| a == act).count();
        let (fell, stood) = (count(Act::BlocksFall), count(Act::BlocksStand));
        assert!(fell > 3 * stood && stood > 30, "{fell} {stood}");
    }

    #[test]
    fn the_plant_is_watered_once_a_day_and_soon() {
        let (mut games, mut dice, mut plant) = (Games::default(), Dice::new(3), Plant::default());
        let mut seen = Vec::new();
        let mut waited = 0;
        for day in 1..=30 {
            let now = Outside {
                today: (2027, 1, day),
                ..Outside::default()
            };
            for turn in 0..40 {
                let act = games.pick(Mood::Calm, now, &plant, &mut dice).unwrap();
                if STAGES.contains(&act) {
                    seen.push(act);
                    waited += turn;
                    plant.grow(now.today);
                }
            }
        }
        assert_eq!(seen, STAGES.repeat(6));
        assert!(waited / 30 < 8, "{waited}");
    }

    #[test]
    fn snow_is_for_the_winter_of_the_user() {
        let months = |south| -> Vec<_> { (1..=12).filter(|&m| is_winter(m, south)).collect() };
        assert_eq!(months(false), [1, 2, 12]);
        assert_eq!(months(true), [6, 7, 8]);
    }

    #[test]
    fn the_stars_are_for_the_night() {
        let night: Vec<_> = (0..24).filter(|&hour| is_night(hour)).collect();
        assert_eq!(night, [0, 1, 2, 3, 4, 5, 20, 21, 22, 23]);
    }

    #[test]
    fn dice_stay_between_the_limits() {
        let mut dice = Dice::new(7);
        let (a, b) = (Duration::from_secs(12), Duration::from_secs(30));
        let rolls: Vec<_> = (0..500).map(|_| dice.between(a, b)).collect();
        assert!(rolls.iter().all(|r| (a..=b).contains(r)));
        let middle = (a + b) / 2;
        assert!(rolls.iter().any(|&r| r < middle) && rolls.iter().any(|&r| r > middle));
    }
}
