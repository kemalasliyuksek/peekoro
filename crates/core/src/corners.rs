//! Little things Peeko does while it hides, where only its paws are to be seen. They are quiet: they
//! come seldom, say nothing and take no clicks.

use crate::acts::Dice;
use crate::settings::Energy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    Bubble,
    Tail,
    Drum,
    Peep,
    Yoyo,
    Butterfly,
    Slip,
}

impl Corner {
    pub const ALL: [Corner; 7] = [
        Corner::Bubble,
        Corner::Tail,
        Corner::Drum,
        Corner::Peep,
        Corner::Yoyo,
        Corner::Butterfly,
        Corner::Slip,
    ];

    /// Its drawing, without what tells the mood.
    pub fn sheet(self) -> &'static str {
        match self {
            Corner::Bubble => "corner_bubble",
            Corner::Tail => "corner_tail",
            Corner::Drum => "corner_drum",
            Corner::Peep => "corner_peep",
            Corner::Yoyo => "corner_yoyo",
            Corner::Butterfly => "corner_butterfly",
            Corner::Slip => "corner_slip",
        }
    }
}

/// How often the paws move, about every three minutes, until one of these comes in place of that.
pub fn pause(energy: Energy, dice: &mut Dice) -> usize {
    let (fewest, most) = match energy {
        Energy::Calm => (6, 9),
        Energy::Normal => (2, 3),
        Energy::Playful => (1, 2),
    };
    fewest + dice.any() % (most - fewest + 1)
}
