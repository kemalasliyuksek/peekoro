//! How Peeko hangs in the user's hand: the faster it is moved, the more everything on it streams.

use std::time::Duration;

/// Held still. Below that it is pulled up, above it is let down.
const STILL: usize = 4;
#[cfg(test)]
const SPEEDS: usize = 2 * STILL + 1;
/// The sheet begins with so many frames of being held still. Every other speed has `BEATS`.
const CALM_BEATS: usize = 24;
const BEATS: usize = 8;
#[cfg(test)]
pub const FRAMES: usize = CALM_BEATS + (SPEEDS - 1) * BEATS;
/// Sprite pixels in a second that lead from one speed to the next.
const PACE: f32 = 40.0;
/// How long a movement of the hand is remembered. Without this it would twitch.
const MEMORY: Duration = Duration::from_millis(100);
/// It goes from one speed to the next, never further, and takes this long for it.
const STEP: Duration = Duration::from_millis(50);

#[derive(Debug, Clone, Copy)]
pub struct Carry {
    speed: usize,
    /// Sprite pixels in a second, down is positive.
    velocity: f32,
    /// Sprite pixels since the last tick.
    moved: f32,
    since_step: Duration,
}

impl Default for Carry {
    fn default() -> Self {
        Self {
            speed: STILL,
            velocity: 0.0,
            moved: 0.0,
            since_step: Duration::ZERO,
        }
    }
}

impl Carry {
    pub fn drag(&mut self, pixels: f32) {
        if pixels.is_finite() {
            self.moved += pixels;
        }
    }

    pub fn tick(&mut self, elapsed: Duration) {
        if elapsed.is_zero() {
            return;
        }
        let now = std::mem::take(&mut self.moved) / elapsed.as_secs_f32();
        let share = (elapsed.as_secs_f32() / MEMORY.as_secs_f32()).min(1.0);
        self.velocity += (now - self.velocity) * share;
        self.since_step += elapsed;
        if self.since_step >= STEP {
            self.since_step = Duration::ZERO;
            let most = STILL as f32;
            let wanted = (self.velocity / PACE).round().clamp(-most, most) + most;
            self.go_to(wanted as usize);
        }
    }

    fn go_to(&mut self, wanted: usize) {
        self.speed = if self.speed < wanted {
            self.speed + 1
        } else {
            self.speed.max(wanted + 1) - 1
        };
    }

    /// One step towards hanging still, to be put down. Returns whether it does already.
    pub fn calm_down(&mut self) -> bool {
        if self.speed == STILL {
            return true;
        }
        self.velocity = 0.0;
        self.go_to(STILL);
        false
    }

    /// Where the legs are after so many frames.
    pub fn frame(&self, beat: usize) -> usize {
        match self.speed {
            STILL => beat % CALM_BEATS,
            speed => CALM_BEATS + (speed - usize::from(speed > STILL)) * BEATS + beat % BEATS,
        }
    }
}

/// Frames in which the legs swing there and back.
pub const SWING: u32 = BEATS as u32;

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: Duration = Duration::from_millis(50);

    fn pulled(carry: &mut Carry, pixels: f32, ticks: usize) -> Vec<usize> {
        let step = |_| {
            carry.drag(pixels);
            carry.tick(TICK);
            carry.speed
        };
        (0..ticks).map(step).collect()
    }

    #[test]
    fn follows_the_hand_step_by_step_and_comes_to_rest() {
        let mut carry = Carry::default();
        let mut seen = vec![STILL];
        seen.extend(pulled(&mut carry, 20.0, 10));
        assert_eq!(carry.speed, SPEEDS - 1);
        seen.extend(pulled(&mut carry, -20.0, 20));
        assert_eq!(carry.speed, 0);
        seen.extend(pulled(&mut carry, 0.0, 20));
        assert_eq!(carry.speed, STILL);
        assert!(seen.windows(2).all(|two| two[0].abs_diff(two[1]) <= 1));
    }

    #[test]
    fn a_slow_hand_leaves_it_calm() {
        let mut carry = Carry::default();
        assert!(pulled(&mut carry, 0.5, 40).iter().all(|&s| s == STILL));
    }

    #[test]
    fn every_speed_has_frames_of_its_own() {
        let mut seen = Vec::new();
        for speed in 0..SPEEDS {
            let carry = Carry {
                speed,
                ..Carry::default()
            };
            let beats = if speed == STILL { CALM_BEATS } else { BEATS };
            seen.extend((0..beats).map(|beat| carry.frame(beat)));
            assert_eq!(carry.frame(beats), carry.frame(0));
        }
        seen.sort_unstable();
        assert_eq!(seen, (0..FRAMES).collect::<Vec<_>>());
    }
}
