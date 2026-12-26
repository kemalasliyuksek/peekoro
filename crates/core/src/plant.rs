//! Peeko's plant: it waters it once a day at most, and every time it grows a bit. After the flower
//! it begins anew.

use crate::acts::Act;
use crate::rates::{Date, date, written_day};

pub const STAGES: [Act; 5] = [Act::Sprout, Act::Leaves, Act::Tall, Act::Bud, Act::Bloom];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Plant {
    /// Which of the stages is next.
    next: usize,
    /// The last day it was watered, by the user's clock.
    watered: Option<Date>,
}

impl Plant {
    pub fn is_thirsty(&self, today: Date) -> bool {
        self.watered != Some(today)
    }

    pub fn next(&self) -> Act {
        STAGES[self.next]
    }

    /// Call it once it was seen to grow: what was broken off comes again.
    pub fn grow(&mut self, today: Date) {
        self.next = (self.next + 1) % STAGES.len();
        self.watered = Some(today);
    }

    /// Whatever cannot be read is a new plant.
    pub fn parse(text: &str) -> Self {
        let read = || {
            let (next, day) = text.trim().split_once(' ')?;
            Some(Self {
                next: next.parse().ok().filter(|&next| next < STAGES.len())?,
                watered: Some(date(day)?),
            })
        };
        read().unwrap_or_default()
    }

    /// Empty for a new plant.
    pub fn to_text(&self) -> String {
        let written = |day| format!("{} {}\n", self.next, written_day(day));
        self.watered.map(written).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_once_a_day_and_begins_anew_after_the_flower() {
        let mut plant = Plant::default();
        let mut seen = Vec::new();
        for day in 1..=6 {
            let today = (2026, 12, day);
            assert!(plant.is_thirsty(today));
            seen.push(plant.next());
            plant.grow(today);
            assert!(!plant.is_thirsty(today));
        }
        assert_eq!(seen[..5], STAGES);
        assert_eq!(seen[5], Act::Sprout);
    }

    #[test]
    fn is_the_same_after_a_restart() {
        let mut plant = Plant::default();
        assert_eq!(Plant::parse(&plant.to_text()), plant);
        for day in 1..=7 {
            plant.grow((2026, 12, day));
            assert_eq!(Plant::parse(&plant.to_text()), plant);
        }
        for broken in ["", "\u{0}", "5 2026-12-01", "-1 2026-12-01", "2", "2 soon"] {
            assert_eq!(Plant::parse(broken), Plant::default(), "{broken:?}");
        }
    }
}
