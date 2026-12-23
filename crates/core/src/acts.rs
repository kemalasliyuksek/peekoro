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
        }
    }

    /// What it may say meanwhile. Empty for the ones that speak for themselves.
    pub fn lines(self) -> &'static [&'static str] {
        match self {
            Act::Giggle => &["Hehe. That tickles.", "Stop it. No, don't."],
            Act::Love => &["Aww. I like you too.", "That's nice. Go on."],
            Act::Jump => &["Wheee!", "Did you see that?"],
            Act::Wave => &["Hi there!", "Hello again."],
            Act::Surprise => &["Eek! Oh, it's you.", "You startled me."],
            Act::Dizzy => &["Everything is spinning.", "Too... many... clicks."],
            Act::Chase => &["Come back here, tail!", "Almost got it."],
            Act::Sit => &["Just sitting for a bit.", "Comfy down here."],
            Act::BlocksFall | Act::BlocksStand => {
                &["Let me build something.", "Blocks! My favourite."]
            }
            Act::Yawn => &["Aaah... excuse me.", "Is it late already?"],
            Act::Doze => &["Just resting my eyes."],
            Act::Dream => &["Mmm... little fish...", "Zzz... blub... zzz..."],
            Act::Wake => &["Huh? I wasn't asleep.", "Mmh. Five more minutes."],
            Act::Rain => &["Umbrella up!", "Not a drop on me."],
            Act::Snow => &["Snow! Snow! Snow!", "Achoo! Excuse me."],
            Act::Cold => &["Brrr. Scarf weather.", "Chilly out there."],
            Act::Sun => &["Too bright for me.", "How do I look?"],
            Act::Work => &["An agent is at work.", "Busy little fish."],
            Act::Ask => &["Someone waits for you.", "Knock knock. For you."],
            Act::Done => &["All done!", "That one is finished."],
            Act::Hungry => &["Not much limit left.", "Only a crumb left."],
            Act::Fed => &["Fresh limits! Dig in.", "The bowl is full again."],
            Act::Toss => &["Heads or tails?", "Calm rates today."],
            Act::Rise => &["A price went up a lot.", "Up goes the coin."],
            Act::Sink => &["A price fell a lot.", "Down goes the coin."],
            // The heat has the word
            Act::Puff => &[],
            Act::Look | Act::Flick => &[],
        }
    }
}

impl Act {
    /// What it says further on, and from which frame.
    pub fn later(self) -> &'static [(usize, &'static str)] {
        match self {
            Act::BlocksFall => &[
                (68, "Steady... steady..."),
                (80, "Eek!"),
                (101, "I meant to do that."),
            ],
            Act::BlocksStand => &[(68, "Steady... steady..."), (86, "It stands! Look, look!")],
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
