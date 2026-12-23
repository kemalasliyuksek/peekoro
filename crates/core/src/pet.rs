//! Turns behaviour into what to draw and where clicks land, in sprite pixels.

use std::time::Duration;

use crate::presence::{Goal, Presence, Timing};
use crate::shapes::{IDLE, PEEK, WALK};
use crate::trigger::Trigger;

/// x, y, width, height
pub type Rect = (i32, i32, i32, i32);

pub const STAGE_WIDTH: i32 = 56;
pub const STAGE_HEIGHT: i32 = 62;

const PEEK_WIDTH: i32 = 52;
const POSE_WIDTH: i32 = 52;
const POSE_TOP: i32 = 14;
const OUT_X: i32 = 2;
/// The sheet starts with the frames that lead out of the edge; the rest loop.
const PEEK_ENTER: usize = 11;
const FRAME_TIME: Duration = Duration::from_millis(100);
/// Share of the way out spent ducking back before walking out.
const DUCK: f32 = 0.2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sheet {
    Peek,
    Walk,
    Idle,
}

impl Sheet {
    fn shapes(self) -> &'static [&'static [Rect]] {
        match self {
            Sheet::Peek => &PEEK,
            Sheet::Walk => &WALK,
            Sheet::Idle => &IDLE,
        }
    }

    pub fn frame_count(self) -> usize {
        self.shapes().len()
    }

    pub fn size(self) -> (i32, i32) {
        match self {
            Sheet::Peek => (PEEK_WIDTH, STAGE_HEIGHT),
            Sheet::Walk | Sheet::Idle => (POSE_WIDTH, 46),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sprite {
    pub sheet: Sheet,
    pub frame: usize,
    pub x: i32,
    pub y: i32,
    pub mirrored: bool,
}

#[derive(Debug)]
pub struct Pet {
    trigger: Trigger,
    presence: Presence,
    /// Runs while the pet rests in place, to loop its animation from the start.
    resting: Duration,
}

impl Default for Pet {
    fn default() -> Self {
        Self {
            trigger: Trigger::default(),
            presence: Presence::new(Timing::default()),
            resting: Duration::ZERO,
        }
    }
}

impl Pet {
    pub fn touch_edge(&mut self) {
        if self.trigger.touch() {
            self.presence.wake();
        }
    }

    pub fn set_hovered(&mut self, hovered: bool) {
        self.presence.set_pointer_near(hovered);
    }

    pub fn click(&mut self) {
        self.presence.click();
    }

    pub fn tick(&mut self, elapsed: Duration) {
        self.trigger.tick(elapsed);
        let before = self.presence.reveal();
        self.presence.tick(elapsed);
        self.resting = if self.presence.reveal() == before {
            self.resting.saturating_add(elapsed)
        } else {
            Duration::ZERO
        };
        if !self.is_visible() {
            self.trigger.arm();
        }
    }

    pub fn is_trigger_shown(&self) -> bool {
        self.trigger.is_shown()
    }

    pub fn is_visible(&self) -> bool {
        self.presence.reveal() > 0.0 || self.presence.goal() != Goal::Hidden
    }

    /// False when nothing moves until the next input, so the caller can stop its timer.
    pub fn needs_ticks(&self) -> bool {
        self.is_visible() || !self.trigger.is_idle()
    }

    pub fn sprite(&self) -> Sprite {
        let reveal = self.presence.reveal();
        let looped =
            |len: usize| (self.resting.as_millis() / FRAME_TIME.as_millis()) as usize % len;
        let peek = |frame| Sprite {
            sheet: Sheet::Peek,
            frame,
            x: STAGE_WIDTH - PEEK_WIDTH,
            y: 0,
            mirrored: false,
        };
        let entering =
            |amount: f32| peek(((amount * PEEK_ENTER as f32) as usize).min(PEEK_ENTER - 1));

        if reveal < 1.0 {
            return entering(reveal);
        }
        if reveal == 1.0 {
            return peek(PEEK_ENTER + looped(PEEK.len() - PEEK_ENTER));
        }
        if reveal >= 2.0 {
            return Sprite {
                sheet: Sheet::Idle,
                frame: looped(IDLE.len()),
                x: OUT_X,
                y: POSE_TOP,
                mirrored: false,
            };
        }
        let way = reveal - 1.0;
        if way < DUCK {
            return entering(1.0 - way / DUCK);
        }
        let distance = STAGE_WIDTH - OUT_X;
        let walked = ((way - DUCK) / (1.0 - DUCK) * distance as f32) as i32;
        let leaving = self.presence.goal() == Goal::Hidden;
        // One frame per pixel of travel keeps the feet from sliding, whichever way it faces.
        let steps = if leaving { distance - walked } else { walked };
        Sprite {
            sheet: Sheet::Walk,
            frame: steps as usize % WALK.len(),
            x: STAGE_WIDTH - walked,
            y: POSE_TOP,
            mirrored: !leaving,
        }
    }

    /// Where the pet takes the pointer; everything else belongs to the window below.
    pub fn shape(&self) -> Vec<Rect> {
        let sprite = self.sprite();
        let (width, _) = sprite.sheet.size();
        let mut rects: Vec<Rect> = sprite.sheet.shapes()[sprite.frame]
            .iter()
            .map(|&(x, y, w, h)| {
                let x = if sprite.mirrored { width - x - w } else { x } + sprite.x;
                (x, y + sprite.y, w.min(STAGE_WIDTH - x), h)
            })
            .filter(|&(_, _, w, _)| w > 0)
            .collect();
        // Ready before the window appears: KWin only looks for a resting pointer at that moment.
        if self.presence.goal() == Goal::Peeking || !self.is_visible() {
            // The pointer that woke it rests on the edge. Without this it would count as gone
            // wherever the outline does not reach, and the pet would come and go forever.
            rects.push((STAGE_WIDTH - 1, 0, 1, STAGE_HEIGHT));
        }
        rects
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_millis(16);

    fn run(pet: &mut Pet, ms: u64) {
        for _ in 0..ms / 16 {
            pet.tick(FRAME);
        }
    }

    fn peeking() -> Pet {
        let mut pet = Pet::default();
        pet.touch_edge();
        while !pet.is_trigger_shown() {
            pet.tick(FRAME);
        }
        pet.touch_edge();
        pet.set_hovered(true);
        run(&mut pet, 1000);
        assert_eq!(pet.sprite().sheet, Sheet::Peek);
        assert!(pet.sprite().frame >= PEEK_ENTER);
        pet
    }

    fn valid(pet: &Pet) {
        let sprite = pet.sprite();
        assert!(sprite.frame < sprite.sheet.frame_count());
        for (x, y, w, h) in pet.shape() {
            assert!(x >= 0 && y >= 0 && w > 0 && h > 0, "{:?}", (x, y, w, h));
            assert!(x + w <= STAGE_WIDTH && y + h <= STAGE_HEIGHT);
        }
    }

    #[test]
    fn sleeps_without_a_timer() {
        let pet = Pet::default();
        assert!(!pet.needs_ticks() && !pet.is_visible() && pet.is_trigger_shown());
    }

    #[test]
    fn a_whole_visit_stays_on_stage_and_ends_asleep() {
        let mut pet = peeking();
        pet.click();
        let mut seen = Vec::new();
        for i in 0..900 {
            if i == 200 {
                pet.set_hovered(false);
            }
            pet.tick(FRAME);
            valid(&pet);
            let sprite = pet.sprite();
            let kind = (sprite.sheet, sprite.mirrored);
            if seen.last() != Some(&kind) {
                seen.push(kind);
            }
        }
        use Sheet::*;
        assert_eq!(
            seen,
            [
                (Peek, false),
                (Walk, true),
                (Idle, false),
                (Walk, false),
                (Peek, false)
            ]
        );
        assert!(!pet.needs_ticks() && !pet.is_visible() && pet.is_trigger_shown());
    }

    #[test]
    fn walking_never_skips_far() {
        let mut pet = peeking();
        pet.click();
        let mut last = None;
        while pet.sprite().sheet != Sheet::Idle {
            pet.tick(FRAME);
            let sprite = pet.sprite();
            if sprite.sheet == Sheet::Walk {
                if let Some(x) = last {
                    assert!((0..=1).contains(&(x - sprite.x)));
                }
                last = Some(sprite.x);
            }
        }
        assert_eq!(pet.sprite().x, OUT_X);
        assert!(last.unwrap() - OUT_X <= 1);
    }

    #[test]
    fn resting_on_the_edge_keeps_it_there_at_any_height() {
        let pet = peeking();
        for y in 0..STAGE_HEIGHT {
            let covered = pet
                .shape()
                .iter()
                .any(|&(x, top, w, h)| x + w == STAGE_WIDTH && (top..top + h).contains(&y));
            assert!(covered, "row {y}");
        }
    }

    #[test]
    fn the_edge_is_covered_before_it_appears_but_not_while_it_leaves() {
        let edge = (STAGE_WIDTH - 1, 0, 1, STAGE_HEIGHT);
        let mut pet = Pet::default();
        assert!(pet.shape().contains(&edge));
        pet = peeking();
        pet.set_hovered(false);
        run(&mut pet, 700);
        assert!(pet.is_visible() && !pet.shape().contains(&edge));
        run(&mut pet, 1000);
        assert!(!pet.is_visible() && pet.shape().contains(&edge));
    }

    #[test]
    fn clicks_beside_it_are_not_taken() {
        let pet = peeking();
        assert!(pet.shape().iter().all(|&(x, ..)| x > 20));
    }
}
