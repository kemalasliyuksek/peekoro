//! When to remind the user of a break. It counts only how long they have been at the computer and
//! knows nothing about what they do there. Nothing of it is written down.

use crate::words::Text;

/// After this long without a key or the mouse, the user was away and had a break. Whoever asks the
/// system tells it only then.
pub const AWAY: u64 = 5 * 60;
/// Between the first reminder and the second. There is no third one.
const AGAIN: u64 = 15 * 60;
const REMINDERS: u8 = 2;
/// How long after a reminder Peeko stretches with the user.
const INVITES: u64 = 5 * 60;
/// Later than this, it is too late to say welcome back.
const JUST_BACK: u64 = 10 * 60;
/// How long one can read what it says.
const TELL_FOR: u64 = 30;

/// All times are in seconds.
#[derive(Debug, Default)]
pub struct Breaks {
    /// At the computer since the last break.
    spent: u64,
    /// When it was looked at last.
    seen: Option<u64>,
    reminders: u8,
    /// How much was spent at the last reminder.
    reminded: u64,
    /// The user has taken the break that Peeko asked for, and was not welcomed yet.
    returned: bool,
    /// What it says, and when that began.
    said: Option<(Text, u64)>,
    /// Picks other words the next time.
    turn: usize,
}

impl Breaks {
    /// To be called every few seconds. `here` is false once the user is away for `AWAY`.
    pub fn watch(&mut self, here: bool, now: u64) {
        // A clock that was turned back adds nothing
        let passed = self
            .seen
            .replace(now)
            .map_or(0, |seen| now.saturating_sub(seen));
        // The computer slept if nobody looked for so long
        if !here || passed >= AWAY {
            *self = Self {
                seen: self.seen,
                returned: self.returned || self.reminders > 0,
                turn: self.turn,
                ..Self::default()
            };
        } else {
            self.spent += passed;
            self.returned &= self.spent < JUST_BACK;
        }
    }

    /// Starts anew, for when the reminders are off.
    pub fn forget(&mut self) {
        *self = Self::default();
    }

    /// Whether to say something now, if the user wants a break every so often. It stays due until
    /// it was told, however long something else has the word.
    pub fn is_due(&self, every: u64) -> bool {
        match self.reminders {
            0 => self.spent >= every,
            1..REMINDERS => self.spent >= self.reminded + AGAIN,
            _ => false,
        }
    }

    fn say(&mut self, words: &'static str) {
        self.said = self.seen.map(|now| (Text::one_of(words, self.turn), now));
        self.turn = self.turn.wrapping_add(1);
    }

    /// What stands in the bubble now.
    pub fn line(&self) -> Option<&Text> {
        let (line, since) = self.said.as_ref()?;
        let fresh = self.seen?.abs_diff(*since) < TELL_FOR;
        fresh.then_some(line)
    }

    /// Peeko says it now.
    pub fn tell(&mut self) {
        self.say(match self.reminders {
            0 => "break-ask",
            _ => "break-again",
        });
        self.reminders = self.reminders.saturating_add(1);
        self.reminded = self.spent;
    }

    /// Peeko does what it has asked for, so the words have served their purpose.
    pub fn hush(&mut self) {
        self.said = None;
    }

    /// Whether Peeko stretches with the user if it comes out now.
    pub fn invites(&self) -> bool {
        self.reminders > 0 && self.spent < self.reminded + INVITES
    }

    /// Whether the user has just come back from a break that Peeko asked for. Not while they are
    /// still away: nobody would hear it.
    pub fn is_back(&self) -> bool {
        self.returned && self.spent > 0
    }

    pub fn welcome(&mut self) {
        self.say("break-back");
        self.returned = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: u64 = 60;
    const HOUR: u64 = 60 * MINUTE;

    /// Goes on with a clock of its own.
    #[derive(Default)]
    struct Day {
        breaks: Breaks,
        now: u64,
    }

    impl Day {
        fn pass(&mut self, here: bool, minutes: u64) {
            for _ in 0..minutes * 60 {
                self.now += 1;
                self.breaks.watch(here, self.now);
            }
        }

        fn work(minutes: u64) -> Self {
            let mut day = Day::default();
            day.breaks.watch(true, 0);
            day.pass(true, minutes);
            day
        }
    }

    #[test]
    fn reminds_twice_and_then_no_more() {
        let mut day = Day::work(59);
        assert!(!day.breaks.is_due(HOUR));
        day.pass(true, 1);
        assert!(day.breaks.is_due(HOUR));
        day.breaks.tell();
        day.pass(true, 14);
        assert!(!day.breaks.is_due(HOUR));
        day.pass(true, 1);
        assert!(day.breaks.is_due(HOUR));
        day.breaks.tell();
        day.pass(true, 5 * 60);
        assert!(!day.breaks.is_due(HOUR));
    }

    #[test]
    fn waits_until_it_can_say_it() {
        let mut day = Day::work(60);
        day.pass(true, 40);
        assert!(day.breaks.is_due(HOUR));
        day.breaks.tell();
        day.pass(true, 14);
        assert!(!day.breaks.is_due(HOUR), "counts from when it was said");
    }

    #[test]
    fn a_break_starts_everything_anew() {
        let mut day = Day::work(50);
        day.pass(false, 1);
        day.pass(true, 59);
        assert!(!day.breaks.is_due(HOUR));
        day.pass(true, 1);
        assert!(day.breaks.is_due(HOUR));
        day.breaks.tell();
        day.breaks.tell();
        day.pass(false, 1);
        day.pass(true, 60);
        assert!(day.breaks.is_due(HOUR), "it may ask again");
    }

    #[test]
    fn a_break_that_is_due_is_not_asked_for_while_the_user_is_away() {
        let mut day = Day::work(70);
        day.pass(false, 1);
        assert!(!day.breaks.is_due(HOUR));
    }

    #[test]
    fn sleep_of_the_computer_is_a_break() {
        let mut day = Day::work(59);
        day.now += AWAY;
        day.pass(true, 2);
        assert!(!day.breaks.is_due(HOUR));
    }

    #[test]
    fn a_busy_computer_or_a_wrong_clock_is_none() {
        let mut day = Day::work(59);
        day.now += AWAY - 2;
        day.pass(true, 1);
        assert!(day.breaks.is_due(HOUR));
        let mut day = Day::work(59);
        day.now = 0;
        day.pass(true, 1);
        assert!(!day.breaks.is_due(HOUR), "the turn itself adds nothing");
        day.pass(true, 1);
        assert!(day.breaks.is_due(HOUR));
    }

    #[test]
    fn stretches_along_only_shortly_after_a_reminder() {
        let mut day = Day::work(60);
        assert!(!day.breaks.invites());
        day.breaks.tell();
        assert!(day.breaks.invites());
        day.pass(true, 5);
        assert!(!day.breaks.invites());
        day.pass(true, 10);
        day.breaks.tell();
        assert!(day.breaks.invites());
        day.pass(false, 1);
        assert!(!day.breaks.invites());
    }

    #[test]
    fn welcomes_back_only_from_a_break_it_asked_for() {
        let mut day = Day::work(30);
        day.pass(false, 20);
        day.pass(true, 1);
        assert!(!day.breaks.is_back());
        day.pass(true, 60);
        day.breaks.tell();
        assert!(!day.breaks.is_back());
        day.pass(false, 20);
        day.pass(true, 1);
        assert!(day.breaks.is_back());
        day.breaks.welcome();
        assert!(!day.breaks.is_back());
    }

    #[test]
    fn a_welcome_does_not_come_late() {
        let mut day = Day::work(60);
        day.breaks.tell();
        day.pass(false, 1);
        day.pass(true, 9);
        assert!(day.breaks.is_back());
        day.pass(true, 1);
        assert!(!day.breaks.is_back());
    }

    #[test]
    fn what_it_says_stays_long_enough_to_be_read() {
        let says = |day: &Day, words: &str| matches!(day.breaks.line(), Some(Text::Words { id, .. }) if *id == words);
        let mut day = Day::work(60);
        assert_eq!(day.breaks.line(), None);
        day.breaks.tell();
        assert!(says(&day, "break-ask"));
        day.pass(true, 1);
        assert_eq!(day.breaks.line(), None);
        day.breaks.tell();
        assert!(says(&day, "break-again"));
        day.pass(false, 1);
        assert_eq!(day.breaks.line(), None, "nobody is there");
        assert!(!day.breaks.is_back(), "nor is anybody back");
        day.breaks.watch(true, day.now + 1);
        assert!(day.breaks.is_back());
        day.breaks.welcome();
        assert!(says(&day, "break-back"));
        day.breaks.hush();
        assert_eq!(day.breaks.line(), None);
    }

    #[test]
    fn turning_it_on_later_does_not_ask_at_once() {
        let mut day = Day::work(300);
        day.breaks.forget();
        day.pass(true, 59);
        assert!(!day.breaks.is_due(HOUR));
        assert!(!day.breaks.is_back());
    }
}
