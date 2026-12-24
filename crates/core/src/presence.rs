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
    /// How long the pet keeps peeking after the pointer leaves it.
    pub leave_after_peek: Duration,
    /// How long it keeps peeking when it came by itself to show something.
    pub show: Duration,
    /// The same with a few words to read.
    pub whisper: Duration,
    /// Time from hidden to peeking.
    pub peek: Duration,
    /// Time from peeking to fully out.
    pub walk: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            leave_after_peek: Duration::from_millis(500),
            show: Duration::from_millis(5000),
            whisper: Duration::from_millis(9000),
            peek: Duration::from_millis(450),
            walk: Duration::from_millis(1400),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Presence {
    timing: Timing,
    goal: Goal,
    reveal: f32,
    pointer_near: bool,
    suppressed: bool,
    /// Came out by itself and nobody has reacted yet.
    showing: bool,
    /// It stays a little longer then, to be read.
    whispering: bool,
    /// Needs an answer, so it stays until there is one.
    calling: bool,
    /// Time without the pointer, counted once the pet has arrived where it was going.
    alone: Duration,
}

impl Presence {
    pub fn new(timing: Timing) -> Self {
        Self {
            timing,
            goal: Goal::Hidden,
            reveal: 0.0,
            pointer_near: false,
            suppressed: false,
            showing: false,
            whispering: false,
            calling: false,
            alone: Duration::ZERO,
        }
    }

    pub fn goal(&self) -> Goal {
        self.goal
    }

    /// 0 = hidden, 1 = peeking, 2 = fully out. Continuous, so a change of mind never jumps.
    pub fn reveal(&self) -> f32 {
        self.reveal
    }

    pub fn set_pointer_near(&mut self, near: bool) {
        if self.pointer_near != near {
            self.pointer_near = near;
            self.showing = false;
            self.alone = Duration::ZERO;
        }
    }

    /// Peeks out by itself to show how it feels. Returns whether it does.
    pub fn show(&mut self) -> bool {
        if self.goal != Goal::Hidden || self.reveal > 0.0 {
            return false;
        }
        self.wake();
        self.showing = self.goal == Goal::Peeking;
        self.showing
    }

    /// The same with a few words to say.
    pub fn whisper(&mut self) -> bool {
        let shows = self.show();
        self.whispering |= shows;
        shows
    }

    /// There are words to read, until it goes in or comes out all the way.
    pub fn is_whispering(&self) -> bool {
        let speaks = self.whispering || self.calling;
        speaks && self.goal == Goal::Peeking && self.reveal == 1.0
    }

    /// Looks around the edge until somebody answers. Returns whether it does. Only from inside or
    /// while it is there already: nobody turns around halfway.
    pub fn call(&mut self) -> bool {
        if self.goal == Goal::Hidden && self.reveal <= 0.0 {
            self.wake();
        }
        if self.goal == Goal::Peeking {
            self.showing = false;
            self.whispering = false;
            self.calling = true;
        }
        self.calling
    }

    pub fn is_calling(&self) -> bool {
        self.calling
    }

    /// It was answered.
    pub fn hang_up(&mut self) {
        if std::mem::take(&mut self.calling) {
            self.alone = Duration::ZERO;
        }
    }

    /// Something else is more important: from now on it only shows that.
    pub fn interrupt(&mut self) -> bool {
        let interrupted = std::mem::take(&mut self.whispering) && self.goal == Goal::Peeking;
        if interrupted {
            self.showing = true;
            self.alone = Duration::ZERO;
        }
        interrupted
    }

    pub fn wake(&mut self) {
        if self.goal == Goal::Hidden && !self.suppressed {
            self.goal = Goal::Peeking;
            self.alone = Duration::ZERO;
        }
    }

    /// Focus mode: go away and stay away until lifted.
    pub fn set_suppressed(&mut self, suppressed: bool) {
        if self.suppressed != suppressed {
            self.suppressed = suppressed;
            if suppressed {
                self.goal = Goal::Hidden;
                self.calling = false;
            }
        }
    }

    pub fn click(&mut self) {
        if self.goal == Goal::Peeking {
            self.goal = Goal::Out;
            self.whispering = false;
            self.calling = false;
            self.alone = Duration::ZERO;
        }
    }

    /// Sends it back in. Once out, it never leaves by itself.
    pub fn close(&mut self) {
        if self.goal == Goal::Out || self.whispering {
            self.whispering = false;
            self.goal = Goal::Hidden;
            self.alone = Duration::ZERO;
        }
    }

    pub fn tick(&mut self, elapsed: Duration) {
        let target = self.goal.reveal();
        if !self.pointer_near && self.reveal == target {
            self.alone = self.alone.saturating_add(elapsed);
        }
        let patience = if self.showing && self.whispering {
            self.timing.whisper
        } else if self.showing {
            self.timing.show
        } else {
            self.timing.leave_after_peek
        };
        if self.goal == Goal::Peeking && self.alone >= patience && !self.calling {
            self.goal = Goal::Hidden;
            self.showing = false;
            self.whispering = false;
            self.alone = Duration::ZERO;
        }

        let target = self.goal.reveal();
        let walking = self.reveal > 1.0 || (self.reveal == 1.0 && target > 1.0);
        let duration = if walking {
            self.timing.walk
        } else {
            self.timing.peek
        };
        let step = elapsed.as_secs_f32() / duration.as_secs_f32();
        // Stop at 1 on the way: the two halves move at different speeds.
        let stop = if walking {
            target.max(1.0)
        } else {
            target.min(1.0)
        };
        self.reveal = if self.reveal < stop {
            (self.reveal + step).min(stop)
        } else {
            (self.reveal - step).max(stop)
        };
        // Walking off the screen already hides it, so it does not peek once more.
        if walking && self.reveal == 1.0 && target < 1.0 {
            self.reveal = 0.0;
        }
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
        pet.wake();
        pet.set_pointer_near(true);
        run(&mut pet, 1000);
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Peeking, 1.0));
        pet
    }

    #[test]
    fn stays_until_it_is_answered() {
        let mut pet = Presence::new(Timing::default());
        assert!(pet.call());
        run(&mut pet, 1000);
        assert!(pet.is_whispering());
        run(&mut pet, 600_000);
        assert!(pet.is_whispering() && !pet.interrupt());
        pet.close();
        assert!(pet.is_calling(), "only an answer sends it away");
        pet.hang_up();
        assert!(!pet.is_whispering());
        run(&mut pet, 2000);
        assert_eq!(pet.reveal(), 0.0);

        let mut pet = out();
        assert!(!pet.call(), "the bubble outside does it");
        pet.close();
        run(&mut pet, 200);
        assert!(!pet.call(), "not on the way in");
        let mut pet = peeking();
        assert!(pet.call());
        pet.click();
        run(&mut pet, 3000);
        assert!(!pet.is_calling() && pet.reveal() == 2.0);
    }

    fn out() -> Presence {
        let mut pet = peeking();
        pet.click();
        run(&mut pet, 3000);
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Out, 2.0));
        pet
    }

    #[test]
    fn stays_hidden_until_woken() {
        let mut pet = Presence::new(Timing::default());
        pet.set_pointer_near(true);
        pet.click();
        run(&mut pet, 5000);
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Hidden, 0.0));
    }

    #[test]
    fn peeks_fully_even_if_the_pointer_is_already_gone() {
        let mut pet = Presence::new(Timing::default());
        pet.wake();
        run(&mut pet, 900);
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Peeking, 1.0));
        run(&mut pet, 2000);
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Hidden, 0.0));
    }

    #[test]
    fn stays_while_the_pointer_is_near() {
        let mut pet = peeking();
        run(&mut pet, 60_000);
        assert_eq!(pet.goal(), Goal::Peeking);
        let mut pet = out();
        run(&mut pet, 60_000);
        assert_eq!(pet.goal(), Goal::Out);
    }

    #[test]
    fn whispers_long_enough_to_be_read() {
        let whispering = || {
            let mut pet = Presence::new(Timing::default());
            assert!(pet.whisper() && !pet.is_whispering(), "on its way");
            run(&mut pet, 1000);
            assert!(pet.is_whispering());
            pet
        };
        let mut pet = whispering();
        run(&mut pet, 8000);
        assert!(pet.is_whispering());
        run(&mut pet, 1500);
        assert_eq!((pet.is_whispering(), pet.reveal()), (false, 0.0));

        // Somebody reads slowly
        let mut pet = whispering();
        pet.set_pointer_near(true);
        run(&mut pet, 60_000);
        assert!(!pet.whisper() && pet.is_whispering(), "still the same");
        pet.set_pointer_near(false);
        run(&mut pet, 1500);
        assert_eq!(pet.reveal(), 0.0);

        let mut pet = whispering();
        pet.click();
        assert!(!pet.is_whispering() && pet.goal() == Goal::Out);
        let mut pet = whispering();
        pet.close();
        assert_eq!(pet.goal(), Goal::Hidden);
        let mut pet = whispering();
        assert!(pet.interrupt() && !pet.is_whispering() && !pet.interrupt());
        run(&mut pet, 4000);
        assert_eq!(pet.goal(), Goal::Peeking);
        assert!(!peeking().whisper() && !out().whisper());
    }

    #[test]
    fn a_short_absence_is_forgiven() {
        let mut pet = peeking();
        for _ in 0..10 {
            pet.set_pointer_near(false);
            run(&mut pet, 300);
            pet.set_pointer_near(true);
            run(&mut pet, 100);
        }
        assert_eq!(pet.goal(), Goal::Peeking);
    }

    #[test]
    fn walks_all_the_way_out_and_stays_until_closed() {
        let mut pet = peeking();
        pet.click();
        pet.set_pointer_near(false);
        run(&mut pet, 1500);
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Out, 2.0));
        run(&mut pet, 600_000);
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Out, 2.0));
        pet.close();
        run(&mut pet, 1500);
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Hidden, 0.0));
    }

    #[test]
    fn waking_while_it_hides_never_jumps() {
        for start in [peeking as fn() -> Presence, out] {
            let mut pet = start();
            pet.set_pointer_near(false);
            pet.close();
            let mut last = pet.reveal();
            for frame in 0..1500 {
                if pet.goal() == Goal::Hidden && pet.reveal() < 0.5 && frame % 7 == 0 {
                    pet.wake();
                }
                pet.tick(FRAME);
                let walked_off = last > 1.0 && pet.reveal() == 0.0;
                assert!(walked_off || (pet.reveal() - last).abs() < 0.023);
                last = pet.reveal();
            }
        }
    }

    #[test]
    fn showing_itself_lasts_longer_unless_someone_reacts() {
        let mut pet = Presence::new(Timing::default());
        assert!(pet.show());
        run(&mut pet, 5000);
        assert_eq!(pet.goal(), Goal::Peeking);
        run(&mut pet, 1000);
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Hidden, 0.0));

        assert!(pet.show());
        run(&mut pet, 1000);
        pet.set_pointer_near(true);
        pet.set_pointer_near(false);
        run(&mut pet, 600);
        assert_eq!(pet.goal(), Goal::Hidden);
    }

    #[test]
    fn shows_itself_only_when_hidden_and_allowed() {
        assert!(!out().show());
        assert!(!peeking().show());
        let mut pet = Presence::new(Timing::default());
        pet.set_suppressed(true);
        assert!(!pet.show());
        assert_eq!(pet.goal(), Goal::Hidden);
    }

    #[test]
    fn closing_does_nothing_before_it_is_out() {
        let mut pet = peeking();
        pet.close();
        assert_eq!(pet.goal(), Goal::Peeking);
    }

    #[test]
    fn suppressing_hides_it_and_keeps_it_hidden() {
        let mut pet = out();
        pet.set_suppressed(true);
        run(&mut pet, 4000);
        pet.wake();
        pet.click();
        run(&mut pet, 1000);
        assert_eq!((pet.goal(), pet.reveal()), (Goal::Hidden, 0.0));
        pet.set_suppressed(false);
        pet.wake();
        assert_eq!(pet.goal(), Goal::Peeking);
    }
}
