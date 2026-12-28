//! What the page with the tools is set to, before anything is started with it.

use crate::alarms::Days;
use crate::timers::{LONGEST_COUNTDOWN, LONGEST_FOCUS, span, written_minutes};
use crate::words::Text;

/// What can be turned up and down there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dial {
    Focus,
    Countdown,
    Hour,
    Minute,
    /// On which days the alarm rings.
    Days,
}

impl Dial {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "focus" => Dial::Focus,
            "countdown" => Dial::Countdown,
            "hour" => Dial::Hour,
            "minute" => Dial::Minute,
            "days" => Dial::Days,
            _ => return None,
        })
    }
}

/// All in minutes, the alarm since midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dials {
    focus: i64,
    countdown: i64,
    alarm: i64,
    /// One of `DAYS`.
    days: usize,
}

/// Only once, or again and again.
const DAYS: [Option<Days>; 4] = [
    None,
    Some(Days::DAILY),
    Some(Days::WEEKDAYS),
    Some(Days::WEEKEND),
];

impl Default for Dials {
    fn default() -> Self {
        Self {
            focus: 25,
            countdown: 10,
            alarm: 7 * 60 + 30,
            days: 0,
        }
    }
}

const FOCUS_STEP: i64 = 5;
/// How far a button that is held down moves the minutes of the alarm.
const LEAP: i64 = 5;

/// Longer times change in bigger steps: up to so many minutes in steps of so many.
const STEPS: [(i64, i64); 4] = [(10, 1), (60, 5), (180, 15), (LONGEST_COUNTDOWN, 60)];

/// The next one of the times a countdown can be set to.
fn next_length(minutes: i64, up: bool) -> i64 {
    let next = if up {
        let step = STEPS.iter().find(|(end, _)| minutes < *end);
        step.map(|(_, step)| (minutes / step + 1) * step)
    } else {
        let step = STEPS.iter().find(|(end, _)| minutes <= *end);
        step.map(|(_, step)| (minutes - 1).div_euclid(*step) * step)
    };
    next.unwrap_or(minutes).clamp(1, LONGEST_COUNTDOWN)
}

impl Dials {
    pub fn focus(&self) -> i64 {
        self.focus
    }

    pub fn countdown(&self) -> i64 {
        self.countdown
    }

    /// `far` while the button is held down.
    pub fn turn(&mut self, dial: Dial, up: bool, far: bool) {
        let sign = if up { 1 } else { -1 };
        match dial {
            Dial::Focus => {
                let next = self.focus + sign * FOCUS_STEP;
                self.focus = next.clamp(FOCUS_STEP, LONGEST_FOCUS);
            }
            Dial::Countdown => self.countdown = next_length(self.countdown, up),
            Dial::Hour => self.alarm = (self.alarm + sign * 60).rem_euclid(24 * 60),
            Dial::Days => {
                let next = self.days as i64 + sign;
                self.days = next.rem_euclid(DAYS.len() as i64) as usize;
            }
            Dial::Minute => {
                let (hour, minute) = (self.alarm / 60, self.alarm % 60);
                let next = match (far, up) {
                    (false, _) => minute + sign,
                    (true, true) => (minute / LEAP + 1) * LEAP,
                    (true, false) => (minute - 1).div_euclid(LEAP) * LEAP,
                };
                // The hour has a dial of its own
                self.alarm = hour * 60 + next.rem_euclid(60);
            }
        }
    }

    /// In minutes since midnight.
    pub fn alarm(&self) -> i64 {
        self.alarm
    }

    /// Nothing for an alarm that rings only once.
    pub fn days(&self) -> Option<Days> {
        DAYS[self.days]
    }

    /// Like 25 min. The clock of the alarm needs no words, and its days have theirs in QML.
    pub fn written(&self, dial: Dial) -> Text {
        let minutes = |minutes: i64| span(minutes as u64 * 60_000);
        match dial {
            Dial::Focus => minutes(self.focus),
            Dial::Countdown => minutes(self.countdown),
            Dial::Hour | Dial::Minute | Dial::Days => {
                let clock = written_minutes(self.alarm);
                let part = if dial == Dial::Hour {
                    &clock[..2]
                } else {
                    &clock[3..]
                };
                Text::Exactly(part.into())
            }
        }
    }

    pub fn to_text(self) -> String {
        let Self {
            focus,
            countdown,
            alarm,
            days,
        } = self;
        format!("{focus} {countdown} {alarm} {days}\n")
    }

    /// What makes no sense stays as it usually is.
    pub fn parse(text: &str) -> Self {
        let mut numbers = text.split_whitespace().map(|word| word.parse().ok());
        let mut read = |least: i64, most: i64, usual: i64| {
            let number = numbers.next().flatten();
            number
                .filter(|n| (least..=most).contains(n))
                .unwrap_or(usual)
        };
        let usual = Self::default();
        Self {
            focus: read(FOCUS_STEP, LONGEST_FOCUS, usual.focus),
            countdown: read(1, LONGEST_COUNTDOWN, usual.countdown),
            alarm: read(0, 24 * 60 - 1, usual.alarm),
            days: read(0, DAYS.len() as i64 - 1, 0) as usize,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turned(dials: Dials, dial: Dial, up: bool, far: bool) -> Dials {
        let mut dials = dials;
        dials.turn(dial, up, far);
        dials
    }

    #[test]
    fn a_countdown_goes_the_same_way_up_and_down() {
        let mut dials = Dials {
            countdown: 1,
            ..Dials::default()
        };
        let mut way = vec![1];
        while way.len() < 100 && dials.countdown < LONGEST_COUNTDOWN {
            dials.turn(Dial::Countdown, true, false);
            way.push(dials.countdown);
        }
        assert_eq!(way[8..13], [9, 10, 15, 20, 25]);
        assert!(way.windows(3).any(|w| w == [60, 75, 90]));
        assert!(way.windows(3).any(|w| w == [165, 180, 240]));
        assert_eq!(way.last(), Some(&LONGEST_COUNTDOWN));
        assert_eq!(turned(dials, Dial::Countdown, true, true), dials);
        for length in way.iter().rev() {
            assert_eq!(dials.countdown, *length);
            dials.turn(Dial::Countdown, false, false);
        }
        assert_eq!(dials.countdown, 1, "never nothing");
    }

    #[test]
    fn a_focus_stays_within_what_is_allowed() {
        let mut dials = Dials::default();
        for _ in 0..100 {
            dials.turn(Dial::Focus, true, true);
        }
        assert_eq!(dials.focus(), LONGEST_FOCUS);
        for _ in 0..100 {
            dials.turn(Dial::Focus, false, true);
        }
        assert_eq!(dials.focus(), 5);
    }

    #[test]
    fn the_hour_and_the_minute_go_round_on_their_own() {
        let at = |alarm| Dials {
            alarm,
            ..Dials::default()
        };
        let turn = |alarm, dial, up, far| turned(at(alarm), dial, up, far).alarm;
        assert_eq!(turn(23 * 60 + 30, Dial::Hour, true, false), 30);
        assert_eq!(turn(30, Dial::Hour, false, false), 23 * 60 + 30);
        assert_eq!(turn(7 * 60 + 59, Dial::Minute, true, false), 7 * 60);
        assert_eq!(turn(7 * 60, Dial::Minute, false, false), 7 * 60 + 59);
        assert_eq!(turn(7 * 60 + 32, Dial::Minute, true, true), 7 * 60 + 35);
        assert_eq!(turn(7 * 60 + 32, Dial::Minute, false, true), 7 * 60 + 30);
        assert_eq!(turn(7 * 60 + 58, Dial::Minute, true, true), 7 * 60);
        assert_eq!(turn(7 * 60, Dial::Minute, false, true), 7 * 60 + 55);
    }

    #[test]
    fn survives_being_written_down() {
        let dials = Dials {
            focus: 50,
            countdown: 3,
            alarm: 0,
            days: 2,
        };
        assert_eq!(dials.days(), Some(Days::WEEKDAYS));
        assert_eq!(Dials::parse(&dials.to_text()), dials);
        assert_eq!(Dials::parse(""), Dials::default());
        assert_eq!(Dials::parse("0 -4 1440 4"), Dials::default());
        // As 0.43 has written it
        assert_eq!(Dials::parse("25 10 450\n").days(), None);
        let half = Dials::parse("nonsense 45");
        assert_eq!((half.focus, half.countdown), (25, 45));
    }
}
