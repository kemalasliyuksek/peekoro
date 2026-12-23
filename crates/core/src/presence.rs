//! Decides how far the pet has come out of the screen edge.

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    Hidden,
    Peeking,
    Out,
}

impl Goal {
    fn reveal(self) -> f32 {
        match self {
            Goal::Hidden => 0.0,
            Goal::Peeking => 1.0,
            Goal::Out => 2.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Timing {
    /// How long the pointer must rest on the edge, so that passing by does not wake the pet.
    pub dwell: Duration,
    pub leave_after_peek: Duration,
    pub leave_after_out: Duration,
    /// Time to move one step: hidden to peeking, or peeking to out.
    pub step: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            dwell: Duration::from_millis(150),
            leave_after_peek: Duration::from_millis(400),
            leave_after_out: Duration::from_millis(1500),
            step: Duration::from_millis(500),
        }
    }
}

#[derive(Debug)]
pub struct Presence {
    timing: Timing,
    goal: Goal,
    reveal: f32,
    pointer_near: bool,
    suppressed: bool,
    /// Time since the pointer last arrived or left.
    since_change: Duration,
}

impl Presence {
    pub fn new(timing: Timing) -> Self {
        Self {
            timing,
            goal: Goal::Hidden,
            reveal: 0.0,
            pointer_near: false,
            suppressed: false,
            since_change: Duration::ZERO,
        }
    }

    pub fn goal(&self) -> Goal {
        self.goal
    }

    /// 0 = hidden, 1 = peeking, 2 = fully out. Continuous, so a change of mind never jumps.
    pub fn reveal(&self) -> f32 {
        self.reveal
    }

    /// True when nothing will change until the next input, so the caller can stop its timer.
    pub fn is_settled(&self) -> bool {
        let waiting = match self.goal {
            Goal::Hidden => self.pointer_near && !self.suppressed,
            Goal::Peeking | Goal::Out => !self.pointer_near,
        };
        self.reveal == self.goal.reveal() && !waiting
    }

    pub fn set_pointer_near(&mut self, near: bool) {
        if self.pointer_near != near {
            self.pointer_near = near;
            self.since_change = Duration::ZERO;
        }
    }

    /// Fullscreen or focus mode: go away and ignore the pointer until lifted.
    pub fn set_suppressed(&mut self, suppressed: bool) {
        if self.suppressed != suppressed {
            self.suppressed = suppressed;
            self.since_change = Duration::ZERO;
            if suppressed {
                self.goal = Goal::Hidden;
            }
        }
    }

    pub fn click(&mut self) {
        if self.goal == Goal::Peeking {
            self.goal = Goal::Out;
        }
    }

    pub fn tick(&mut self, elapsed: Duration) {
        self.since_change = self.since_change.saturating_add(elapsed);
        self.goal = match self.goal {
            Goal::Hidden if self.wakes() => Goal::Peeking,
            Goal::Peeking if self.left_for(self.timing.leave_after_peek) => Goal::Hidden,
            Goal::Out if self.left_for(self.timing.leave_after_out) => Goal::Hidden,
            unchanged => unchanged,
        };

        let target = self.goal.reveal();
        let step = if self.timing.step.is_zero() {
            f32::INFINITY
        } else {
            elapsed.as_secs_f32() / self.timing.step.as_secs_f32()
        };
        self.reveal = if self.reveal < target {
            (self.reveal + step).min(target)
        } else {
            (self.reveal - step).max(target)
        };
    }

    fn wakes(&self) -> bool {
        self.pointer_near && !self.suppressed && self.since_change >= self.timing.dwell
    }

    fn left_for(&self, limit: Duration) -> bool {
        !self.pointer_near && self.since_change >= limit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_millis(10);

    fn run(pet: &mut Presence, ms: u64) {
        for _ in 0..ms / 10 {
            pet.tick(FRAME);
        }
    }

    fn peeking() -> Presence {
        let mut pet = Presence::new(Timing::default());
        pet.set_pointer_near(true);
        run(&mut pet, 1000);
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Peeking, 1.0));
        pet
    }

    #[test]
    fn passing_by_does_not_wake_it() {
        let mut pet = Presence::new(Timing::default());
        pet.set_pointer_near(true);
        run(&mut pet, 100);
        pet.set_pointer_near(false);
        run(&mut pet, 1000);
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Hidden, 0.0));
    }

    #[test]
    fn repeated_reports_do_not_restart_the_dwell() {
        let mut pet = Presence::new(Timing::default());
        for _ in 0..20 {
            pet.set_pointer_near(true);
            pet.tick(FRAME);
        }
        assert_eq!(pet.goal(), Goal::Peeking);
    }

    #[test]
    fn click_brings_it_out_only_while_peeking() {
        let mut pet = Presence::new(Timing::default());
        pet.click();
        assert_eq!(pet.goal(), Goal::Hidden);

        let mut pet = peeking();
        pet.click();
        run(&mut pet, 1000);
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Out, 2.0));
    }

    #[test]
    fn hides_after_the_pointer_leaves() {
        let mut pet = peeking();
        pet.set_pointer_near(false);
        run(&mut pet, 300);
        assert_eq!(pet.goal(), Goal::Peeking);
        run(&mut pet, 1000);
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Hidden, 0.0));
    }

    #[test]
    fn turning_back_halfway_never_jumps() {
        let mut pet = peeking();
        pet.set_pointer_near(false);
        let mut last = pet.reveal();
        for frame in 0..200 {
            if frame == 60 {
                assert!(pet.reveal() > 0.0 && pet.reveal() < 1.0);
                pet.set_pointer_near(true);
            }
            pet.tick(FRAME);
            assert!((pet.reveal() - last).abs() < 0.021);
            last = pet.reveal();
        }
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Peeking, 1.0));
    }

    #[test]
    fn fullscreen_hides_it_and_keeps_it_hidden() {
        let mut pet = peeking();
        pet.set_suppressed(true);
        run(&mut pet, 2000);
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Hidden, 0.0));
        pet.click();
        assert_eq!(pet.goal(), Goal::Hidden);
        pet.set_suppressed(false);
        run(&mut pet, 1000);
        assert_eq!(pet.goal(), Goal::Peeking);
    }

    #[test]
    fn settles_only_when_no_timer_is_needed() {
        let mut pet = Presence::new(Timing::default());
        assert!(pet.is_settled());
        pet.set_pointer_near(true);
        assert!(!pet.is_settled());
        run(&mut pet, 1000);
        assert!(pet.is_settled());
        pet.set_pointer_near(false);
        assert!(!pet.is_settled());
        run(&mut pet, 2000);
        assert!(pet.is_settled());
    }
}
