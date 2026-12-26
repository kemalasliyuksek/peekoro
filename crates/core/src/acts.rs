//! Little things Peeko does while it stands outside: reactions to a click, and what comes to its
//! mind when nothing happens. How to add one: design/README.md.

use std::time::Duration;

use crate::pet::Mood;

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
            Act::BlocksFall | Act::BlocksStand => "act-blocks",
            // The heat has the word
            Act::Puff => return None,
            Act::Look | Act::Flick => return None,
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
            Act::BlocksStand => &[(68, "act-blocks-steady"), (86, "act-blocks-stands")],
            _ => &[],
        }
    }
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

/// What it sits down for now and then. The tower falls more often than it stands.
pub fn games(mood: Mood) -> &'static [Act] {
    match mood {
        Mood::Calm => &[
            Act::Sit,
            Act::Sit,
            Act::Sit,
            Act::Sit,
            Act::Sit,
            Act::BlocksFall,
            Act::BlocksFall,
            Act::BlocksFall,
            Act::BlocksFall,
            Act::BlocksFall,
            Act::BlocksStand,
        ],
        Mood::Hot => &[],
    }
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
