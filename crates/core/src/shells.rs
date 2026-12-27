//! The shells Peeko collects, and what they buy: more things to wear. They come from days spent
//! with it and never from money, and nothing takes them away again.

use crate::acts::Act;
use crate::plant::STAGES;
use crate::rates::{Date, date, written_day};
use crate::settings::Wear;

/// So that the first thing is not far away.
const WELCOME: u32 = 10;
/// What Peeko brings the first time it is out on a day.
const DAILY: u32 = 3;
const WATERED: u32 = 1;
/// On top of that, once the plant has a flower.
const FLOWER: u32 = 5;

/// What has to be bought, by the names of the folders with the drawings. Everything else is free.
/// The names are written down once something was bought, so never rename them.
pub const SHOP: &[(Wear, &str, u32)] = &[
    (Wear::Starfish, "starfish", 15),
    (Wear::Necklace, "necklace", 15),
    (Wear::SailorCap, "sailor_cap", 30),
    (Wear::Goggles, "goggles", 30),
    (Wear::Garland, "garland", 30),
    (Wear::PirateHat, "pirate_hat", 60),
];

fn offer(thing: Wear) -> Option<(&'static str, u32)> {
    let &(_, name, price) = SHOP.iter().find(|(wear, _, _)| *wear == thing)?;
    Some((name, price))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// It was free or bought before.
    AlreadyThere,
    /// So many shells are missing.
    TooFew(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shells {
    count: u32,
    /// The last day Peeko brought some, by the user's clock.
    brought: Option<Date>,
    /// The names of what was bought. One that this version does not know stays, or going back to
    /// an older version would lose it.
    bought: Vec<String>,
}

impl Default for Shells {
    fn default() -> Self {
        Self {
            count: WELCOME,
            brought: None,
            bought: Vec::new(),
        }
    }
}

impl Shells {
    pub fn count(&self) -> u32 {
        self.count
    }

    /// Whether Peeko has not brought any yet today.
    pub fn are_due(&self, today: Date) -> bool {
        self.brought != Some(today)
    }

    /// Call it once it was seen to bring them: what was broken off comes again.
    pub fn bring(&mut self, today: Date) {
        if self.are_due(today) {
            self.earn(DAILY);
            self.brought = Some(today);
        }
    }

    /// Call it once the plant has grown, with the stage that was seen. The plant itself sees to it
    /// that this happens once a day at most.
    pub fn water(&mut self, stage: Act) {
        if STAGES.contains(&stage) {
            self.earn(WATERED);
        }
        if stage == Act::Bloom {
            self.earn(FLOWER);
        }
    }

    fn earn(&mut self, shells: u32) {
        self.count = self.count.saturating_add(shells);
    }

    pub fn has(&self, thing: Wear) -> bool {
        offer(thing).is_none_or(|(name, _)| self.bought.iter().any(|bought| bought == name))
    }

    /// What is left after buying it. Only keep this once it is written down, so that nobody pays
    /// for something that is gone after a restart.
    pub fn after_buying(&self, thing: Wear) -> Result<Self, Refusal> {
        let (name, price) = offer(thing)
            .filter(|_| !self.has(thing))
            .ok_or(Refusal::AlreadyThere)?;
        let count = self
            .count
            .checked_sub(price)
            .ok_or(Refusal::TooFew(price.saturating_sub(self.count)))?;
        let mut after = self.clone();
        after.count = count;
        after.bought.push(name.to_owned());
        Ok(after)
    }

    pub fn to_text(&self) -> String {
        let mut text = format!("shells {}\n", self.count);
        if let Some(day) = self.brought {
            text += &format!("brought {}\n", written_day(day));
        }
        for name in &self.bought {
            text += &format!("bought {name}\n");
        }
        text
    }

    /// Nothing if any of it cannot be read: whoever asks keeps such a file instead of writing over
    /// what somebody has collected.
    pub fn parse(text: &str) -> Option<Self> {
        let (mut count, mut brought, mut bought) = (None, None, Vec::new());
        for line in text.lines() {
            match line.split_once(' ')? {
                ("shells", number) if count.is_none() => count = Some(number.parse().ok()?),
                ("brought", day) if brought.is_none() => brought = Some(date(day)?),
                ("bought", name) if is_name(name) => bought.push(name.to_owned()),
                _ => return None,
            }
        }
        Some(Self {
            count: count?,
            brought,
            bought,
        })
    }
}

fn is_name(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plant::Plant;

    const TODAY: Date = (2026, 12, 27);
    const TOMORROW: Date = (2026, 12, 28);

    fn with(count: u32) -> Shells {
        Shells {
            count,
            ..Shells::default()
        }
    }

    #[test]
    fn come_once_a_day() {
        let mut shells = Shells::default();
        assert!(shells.are_due(TODAY));
        shells.bring(TODAY);
        shells.bring(TODAY);
        assert_eq!(shells.count(), 13);
        assert!(!shells.are_due(TODAY));
        shells.bring(TOMORROW);
        assert_eq!(shells.count(), 16);
    }

    #[test]
    fn a_missed_day_takes_nothing_away() {
        let mut shells = Shells::default();
        shells.bring(TODAY);
        shells.bring((2027, 3, 1));
        assert_eq!(shells.count(), 16);
    }

    #[test]
    fn five_days_with_the_plant_bring_twenty_five() {
        let (mut shells, mut plant) = (with(0), Plant::default());
        for day in 1..=5 {
            shells.bring((2026, 12, day));
            shells.water(plant.next());
            plant.grow((2026, 12, day));
        }
        assert_eq!(shells.count(), 25);
    }

    #[test]
    fn nothing_but_the_plant_counts_as_watering() {
        let mut shells = with(0);
        shells.water(Act::Kite);
        assert_eq!(shells.count(), 0);
        shells.water(Act::Sprout);
        assert_eq!(shells.count(), 1);
        shells.water(Act::Bloom);
        assert_eq!(shells.count(), 7);
    }

    #[test]
    fn the_first_thing_can_be_bought_on_the_second_day() {
        let mut shells = Shells::default();
        shells.bring(TODAY);
        assert_eq!(shells.after_buying(Wear::Starfish), Err(Refusal::TooFew(2)));
        shells.bring(TOMORROW);
        let after = shells.after_buying(Wear::Starfish).unwrap();
        assert_eq!(after.count(), 1);
        assert!(after.has(Wear::Starfish));
        assert!(!after.are_due(TOMORROW));
    }

    #[test]
    fn everything_can_be_bought_once_for_its_price() {
        for &(thing, _, price) in SHOP {
            assert!(!with(price).has(thing));
            assert_eq!(with(price - 1).after_buying(thing), Err(Refusal::TooFew(1)));
            let after = with(price).after_buying(thing).unwrap();
            assert_eq!(after.count(), 0);
            assert!(after.has(thing));
            let rich = Shells {
                count: 1000,
                ..after
            };
            assert_eq!(rich.after_buying(thing), Err(Refusal::AlreadyThere));
        }
        let all = SHOP.iter().fold(with(180), |shells, &(thing, _, _)| {
            shells.after_buying(thing).unwrap()
        });
        assert_eq!(all.count(), 0);
        assert!(SHOP.iter().all(|&(thing, _, _)| all.has(thing)));
    }

    #[test]
    fn nothing_is_paid_before_the_result_is_kept() {
        let shells = with(60);
        shells.after_buying(Wear::PirateHat).unwrap();
        assert_eq!(shells, with(60));
    }

    #[test]
    fn what_came_before_the_shop_is_free() {
        for thing in [Wear::Beanie, Wear::Crown, Wear::Monocle, Wear::BowTie] {
            assert!(with(0).has(thing));
            assert_eq!(with(100).after_buying(thing), Err(Refusal::AlreadyThere));
        }
    }

    #[test]
    fn never_run_over() {
        let mut shells = with(u32::MAX);
        shells.bring(TODAY);
        assert_eq!(shells.count(), u32::MAX);
    }

    #[test]
    fn are_the_same_after_a_restart() {
        let mut shells = with(100);
        assert_eq!(Shells::parse(&shells.to_text()), Some(shells.clone()));
        shells.bring(TODAY);
        for thing in [Wear::PirateHat, Wear::Necklace] {
            shells = shells.after_buying(thing).unwrap();
            assert_eq!(Shells::parse(&shells.to_text()), Some(shells.clone()));
        }
        assert_eq!(
            shells.to_text(),
            "shells 28\nbrought 2026-12-27\nbought pirate_hat\nbought necklace\n"
        );
    }

    #[test]
    fn what_a_newer_version_sold_is_kept() {
        let text = "shells 4\nbought diving_bell\n";
        let shells = Shells::parse(text).unwrap();
        assert!(!shells.has(Wear::Starfish));
        assert_eq!(shells.to_text(), text);
    }

    #[test]
    fn a_damaged_file_is_not_taken_for_a_new_one() {
        for damaged in [
            "",
            "\0\0\0",
            "shells",
            "shells -4\n",
            "shells 4294967296\n",
            "shells 5\nshells 9\n",
            "brought 2026-12-27\n",
            "shells 5\nbrought soon\n",
            "shells 5\nbought \n",
            "shells 5\nbought a hat\n",
            "shells 5\nfound 3\n",
        ] {
            assert_eq!(Shells::parse(damaged), None, "{damaged:?}");
        }
    }
}
