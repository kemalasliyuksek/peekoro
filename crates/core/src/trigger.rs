//! Notices a pointer resting on the screen edge when the system only reports "entered".
//!
//! The strip that watches the edge would swallow clicks meant for the window below. So it steps
//! aside as soon as it is touched and comes back a moment later: being touched again right away
//! means that the pointer stayed.

use std::time::Duration;

const PAUSE: Duration = Duration::from_millis(150);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Armed,
    SteppedAside(Duration),
    Checking(Duration),
    Off,
}

#[derive(Debug)]
pub struct Trigger(State);

impl Default for Trigger {
    fn default() -> Self {
        Self(State::Armed)
    }
}

impl Trigger {
    /// Whether the strip should be on the screen.
    pub fn is_shown(&self) -> bool {
        matches!(self.0, State::Armed | State::Checking(_))
    }

    /// True when only a touch can change anything.
    pub fn is_idle(&self) -> bool {
        matches!(self.0, State::Armed | State::Off)
    }

    /// The pointer entered the strip. Returns true if it has been resting there; the trigger
    /// then stays off until [`Trigger::arm`].
    pub fn touch(&mut self) -> bool {
        match self.0 {
            State::Armed => self.0 = State::SteppedAside(Duration::ZERO),
            State::Checking(_) => self.0 = State::Off,
            State::SteppedAside(_) | State::Off => {}
        }
        self.0 == State::Off
    }

    /// Steps aside for a pet that comes out unasked, until [`Trigger::arm`].
    pub fn disarm(&mut self) {
        self.0 = State::Off;
    }

    pub fn arm(&mut self) {
        if self.0 == State::Off {
            self.0 = State::Armed;
        }
    }

    pub fn tick(&mut self, elapsed: Duration) {
        self.0 = match self.0 {
            State::SteppedAside(t) if t + elapsed >= PAUSE => State::Checking(Duration::ZERO),
            State::SteppedAside(t) => State::SteppedAside(t + elapsed),
            State::Checking(t) if t + elapsed >= PAUSE => State::Armed,
            State::Checking(t) => State::Checking(t + elapsed),
            idle => idle,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_pointer_is_noticed_on_the_second_touch() {
        let mut trigger = Trigger::default();
        assert!(!trigger.touch());
        assert!(!trigger.is_shown());
        trigger.tick(PAUSE);
        assert!(trigger.is_shown());
        assert!(trigger.touch());
        assert!(!trigger.is_shown());
    }

    #[test]
    fn passing_twice_with_a_gap_is_not_resting() {
        let mut trigger = Trigger::default();
        for _ in 0..3 {
            assert!(!trigger.touch());
            trigger.tick(PAUSE);
            trigger.tick(PAUSE);
            assert!(trigger.is_shown() && trigger.is_idle());
        }
    }

    #[test]
    fn stays_off_until_armed() {
        let mut trigger = Trigger::default();
        trigger.touch();
        trigger.tick(PAUSE);
        trigger.touch();
        trigger.tick(PAUSE * 10);
        assert!(!trigger.is_shown());
        trigger.arm();
        assert!(trigger.is_shown() && !trigger.touch());
    }
}
