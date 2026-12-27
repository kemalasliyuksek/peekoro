//! What Peeko may do with the computer itself when it is asked to in a chat. This list is all there
//! is: nothing on it loses work, and the user can undo all of it.

use crate::words::Text;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deed {
    Lock,
    /// Lets the user choose a part of the screen. Peeko never gets the picture.
    Capture,
    /// Of every screen.
    Brightness(Level),
    /// Of everything that can be heard.
    Volume(Level),
    Mute(bool),
    /// Do Not Disturb for so many minutes. None at all is until the user ends it.
    Quiet(i64),
    EndQuiet,
}

/// In percent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Up,
    Down,
    At(i64),
}

/// By the names an AI knows. What has a number has an action of its own.
pub const PRESSES: &[(&str, Deed)] = &[
    ("lock", Deed::Lock),
    ("screenshot", Deed::Capture),
    ("brighter", Deed::Brightness(Level::Up)),
    ("dimmer", Deed::Brightness(Level::Down)),
    ("louder", Deed::Volume(Level::Up)),
    ("quieter", Deed::Volume(Level::Down)),
    ("mute", Deed::Mute(true)),
    ("unmute", Deed::Mute(false)),
    ("disturb", Deed::EndQuiet),
];
const NOTCH: u8 = 20;
/// A screen that is darker than this could look as if it were off.
pub const DARKEST: u8 = 10;
const MOST: usize = 5;
/// Minutes, a whole day.
const LONGEST: i64 = 24 * 60;

impl Level {
    /// From where it is now. More than 100 can be there already, but does not come from here.
    pub fn from(self, now: u8, lowest: u8) -> u8 {
        match self {
            Level::Up => now.saturating_add(NOTCH).min(100).max(now),
            // What is even lower was set by hand
            Level::Down => now.saturating_sub(NOTCH).max(lowest.min(now)),
            Level::At(percent) => percent.clamp(lowest.into(), 100) as u8,
        }
    }
}

/// In which order to do it, or why not. After the lock nobody would see the rest.
pub fn plan(deeds: &[Deed]) -> Result<Vec<Deed>, Text> {
    if deeds.len() > MOST {
        return Err(Text::new("say-music-many").number("n", MOST));
    }
    let long = |deed: &Deed| matches!(deed, Deed::Quiet(minutes) if *minutes > LONGEST);
    if deeds.iter().any(long) {
        return Err(Text::new("say-timer-long"));
    }
    let mut deeds = deeds.to_vec();
    deeds.sort_by_key(|deed| match deed {
        Deed::Lock => 2,
        Deed::Capture => 1,
        _ => 0,
    });
    Ok(deeds)
}

/// Why something was not done, as far as the user can do something about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// This desktop or computer has no such thing. What it said is for the log.
    Cannot(String),
    /// Somebody else has switched on Do Not Disturb.
    NotMine,
}

impl Refusal {
    pub fn text(&self) -> Text {
        Text::new(match self {
            Refusal::Cannot(_) => "say-computer-cannot",
            Refusal::NotMine => "say-computer-not_mine",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_level_goes_on_from_where_it_is() {
        use Level::*;
        for (level, now, lowest, then) in [
            (Up, 50, 0, 70),
            (Up, 90, 0, 100),
            (Up, 130, 0, 130),
            (Down, 50, 10, 30),
            (Down, 25, DARKEST, 10),
            (Down, 4, DARKEST, 4),
            (Down, 10, 0, 0),
            (At(40), 90, 10, 40),
            (At(0), 90, DARKEST, 10),
            (At(-5), 90, 0, 0),
            (At(i64::MAX), 90, 0, 100),
        ] {
            assert_eq!(level.from(now, lowest), then, "{level:?} from {now}");
        }
    }

    #[test]
    fn the_lock_comes_last() {
        let deeds = [Deed::Lock, Deed::Capture, Deed::Mute(true), Deed::Quiet(0)];
        let order = [Deed::Mute(true), Deed::Quiet(0), Deed::Capture, Deed::Lock];
        assert_eq!(plan(&deeds), Ok(order.to_vec()));
        assert_eq!(plan(&[Deed::Quiet(1440)]).map(|p| p.len()), Ok(1));
        let long = Text::new("say-timer-long");
        assert_eq!(plan(&[Deed::Lock, Deed::Quiet(1441)]), Err(long));
        assert!(plan(&[Deed::Lock; 6]).is_err());
    }
}
