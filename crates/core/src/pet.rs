//! Turns behaviour into what to draw and where clicks land, in sprite pixels.

use std::time::Duration;

use crate::acts::{Act, Dice, fidgets, reactions};
use crate::presence::{Goal, Presence, Timing};
pub use crate::shapes::SHEETS;
use crate::shapes::frames;
use crate::trigger::Trigger;
use crate::vitals::Heat;

/// x, y, width, height
pub type Rect = (i32, i32, i32, i32);

pub const STAGE_WIDTH: i32 = 56;
pub const STAGE_HEIGHT: i32 = 62;

const PEEK_WIDTH: i32 = 52;
const POSE_WIDTH: i32 = 52;
const POSE_TOP: i32 = 14;
const OUT_X: i32 = 2;
/// The peek sheet starts with the paws letting go of the edge, then the frame that looks like
/// the resting hint, then the way out. Everything from `PEEK_LOOP` on repeats.
const PEEK_HINT: usize = 2;
const PEEK_LOOP: usize = 26;
const HINT_WIDTH: i32 = 4;
const FRAME_TIME: Duration = Duration::from_millis(100);
/// Share of the way out spent ducking back before walking out. On the way in, the paws take
/// hold of the edge again in this time.
const DUCK: f32 = 0.2;
/// Share of that time in which nothing shows between walking off and taking hold.
const GONE: f32 = 0.4;

/// Rest between two things it does by itself.
const FIDGET_EVERY: (Duration, Duration) = (Duration::from_secs(12), Duration::from_secs(30));
/// This many clicks, each soon after the one before, make it dizzy.
const DIZZY_CLICKS: u8 = 6;
const SOON: Duration = Duration::from_millis(900);
/// Long enough to read a few words.
const SAY_FOR: Duration = Duration::from_millis(2500);
/// After it has come out to show how it feels, it does not do so again for this long.
const SHOW_PAUSE: Duration = Duration::from_secs(180);

/// How Peeko feels. Every mood brings its own drawings for everything Peeko does, so it looks the
/// same way whether it hides, peeks, walks or stands. How to add one: design/README.md.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mood {
    #[default]
    Calm,
    Hot,
}

impl Mood {
    pub fn of(heat: Heat) -> Self {
        if heat.any() { Mood::Hot } else { Mood::Calm }
    }

    pub fn name(self) -> &'static str {
        match self {
            Mood::Calm => "calm",
            Mood::Hot => "hot",
        }
    }

    /// Shortest and longest time between two moves of the paws while hidden. The stronger the
    /// mood, the more often.
    fn tap_every(self) -> (Duration, Duration) {
        let seconds = Duration::from_secs;
        match self {
            Mood::Calm => (seconds(90), seconds(270)),
            Mood::Hot => (seconds(20), seconds(40)),
        }
    }

    /// Whether it is worth coming out for by itself.
    fn shows_itself(self) -> bool {
        match self {
            Mood::Calm => false,
            Mood::Hot => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sheet {
    /// Paw tips on the edge. Frame 0 rests, the others are one move of the paws.
    Hint,
    Peek,
    Walk,
    Idle,
    /// Plays once when the mood begins while standing outside.
    Enter,
    /// Plays once when the mood ends while standing outside.
    Leave,
    Act(Act),
}

impl Sheet {
    pub fn name(self) -> &'static str {
        match self {
            Sheet::Hint => "hint",
            Sheet::Peek => "peek",
            Sheet::Walk => "walk",
            Sheet::Idle => "idle",
            Sheet::Enter => "enter",
            Sheet::Leave => "leave",
            Sheet::Act(act) => act.name(),
        }
    }

    pub fn size(self) -> (i32, i32) {
        match self {
            Sheet::Hint => (HINT_WIDTH, STAGE_HEIGHT),
            Sheet::Peek => (PEEK_WIDTH, STAGE_HEIGHT),
            Sheet::Walk | Sheet::Idle | Sheet::Enter | Sheet::Leave | Sheet::Act(_) => {
                (POSE_WIDTH, 46)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sprite {
    pub mood: Mood,
    pub sheet: Sheet,
    pub frame: usize,
    pub x: i32,
    pub y: i32,
    pub mirrored: bool,
}

impl Sprite {
    fn shapes(&self) -> &'static [Rect] {
        frames(self.mood, self.sheet)[self.frame]
    }
}

#[derive(Debug)]
pub struct Pet {
    trigger: Trigger,
    presence: Presence,
    /// Runs while the pet rests in place, to loop its animation from the start.
    resting: Duration,
    /// Time since the paws started to tap, if they are tapping.
    tapping: Option<Duration>,
    mood: Mood,
    /// What plays once instead of standing still: the way from one mood to another or an act.
    playing: Option<(Mood, Sheet, Duration)>,
    last_act: Option<Act>,
    /// What it says about the act, and for how much longer.
    aside: Option<(&'static str, Duration)>,
    /// Time until it does something by itself.
    next_fidget: Duration,
    /// Clicks in a row and the time since the last one.
    clicks: (u8, Duration),
    dice: Dice,
    /// Time since it last came out to show its mood.
    since_shown: Duration,
}

impl Default for Pet {
    fn default() -> Self {
        Self {
            trigger: Trigger::default(),
            presence: Presence::new(Timing::default()),
            resting: Duration::ZERO,
            tapping: None,
            mood: Mood::Calm,
            playing: None,
            last_act: None,
            aside: None,
            next_fidget: FIDGET_EVERY.0,
            clicks: (0, Duration::ZERO),
            dice: Dice::new(0),
            since_shown: SHOW_PAUSE,
        }
    }
}

impl Pet {
    /// The seed decides what it comes up with.
    pub fn new(seed: u64) -> Self {
        Self {
            dice: Dice::new(seed),
            ..Self::default()
        }
    }

    pub fn touch_edge(&mut self) {
        if self.trigger.touch() {
            self.presence.wake();
        }
    }

    pub fn set_hovered(&mut self, hovered: bool) {
        self.presence.set_pointer_near(hovered);
    }

    /// Tells it how to feel, and how long ago it was told last.
    pub fn feel(&mut self, mood: Mood, elapsed: Duration) {
        self.since_shown = self.since_shown.saturating_add(elapsed);
        let before = std::mem::replace(&mut self.mood, mood);
        if before == mood {
            return;
        }
        self.tapping = None;
        self.aside = None;
        if self.is_out() {
            let (owner, sheet) = if mood == Mood::Calm {
                (before, Sheet::Leave)
            } else {
                (mood, Sheet::Enter)
            };
            self.playing = Some((owner, sheet, Duration::ZERO));
        } else if mood.shows_itself() && self.since_shown >= SHOW_PAUSE && self.presence.show() {
            self.trigger.disarm();
            self.since_shown = Duration::ZERO;
        } else {
            self.tap();
        }
    }

    /// How long to rest until the next tap, given a random number from 0 to 1.
    pub fn next_tap(&self, random: f32) -> Duration {
        let (shortest, longest) = self.mood.tap_every();
        shortest + (longest - shortest).mul_f32(random.clamp(0.0, 1.0))
    }

    pub fn mood(&self) -> Mood {
        self.mood
    }

    /// Standing outside, ready to talk.
    pub fn is_out(&self) -> bool {
        self.presence.goal() == Goal::Out && self.presence.reveal() >= 2.0
    }

    pub fn click(&mut self) {
        if self.is_out() {
            self.react();
        } else {
            self.presence.click();
        }
    }

    fn react(&mut self) {
        let (count, since) = self.clicks;
        let count = if since <= SOON { count + 1 } else { 1 };
        self.clicks = (count, Duration::ZERO);
        // Changing moods and being dizzy are not cut short
        if let Some((_, Sheet::Enter | Sheet::Leave | Sheet::Act(Act::Dizzy), _)) = self.playing {
            self.clicks.0 = 0;
            return;
        }
        if count >= DIZZY_CLICKS && self.mood == Mood::Calm {
            self.clicks.0 = 0;
            self.act(Act::Dizzy);
        } else if let Some(act) = self.dice.pick(reactions(self.mood), self.last_act) {
            self.act(act);
        }
    }

    fn act(&mut self, act: Act) {
        self.playing = Some((self.mood, Sheet::Act(act), Duration::ZERO));
        self.last_act = Some(act);
        self.aside = self.dice.pick(act.lines(), None).map(|line| {
            let frames = frames(self.mood, Sheet::Act(act)).len() as u32;
            (line, SAY_FOR.max(FRAME_TIME * frames))
        });
        self.next_fidget = self.dice.between(FIDGET_EVERY.0, FIDGET_EVERY.1);
    }

    /// What it says about what it is doing.
    pub fn aside(&self) -> Option<&'static str> {
        self.aside.map(|(line, _)| line)
    }

    pub fn close(&mut self) {
        self.presence.close();
    }

    /// A small sign of life while hidden.
    pub fn tap(&mut self) {
        if !self.is_visible() {
            self.tapping = Some(Duration::ZERO);
        }
    }

    pub fn tick(&mut self, elapsed: Duration) {
        let taps = FRAME_TIME * (frames(self.mood, Sheet::Hint).len() as u32 - 1);
        self.tapping = self
            .tapping
            .map(|t| t + elapsed)
            .filter(|t| !self.is_visible() && *t < taps);
        self.trigger.tick(elapsed);
        let before = self.presence.reveal();
        self.presence.tick(elapsed);
        self.resting = if self.presence.reveal() == before {
            self.resting.saturating_add(elapsed)
        } else {
            Duration::ZERO
        };
        if let Some((owner, sheet, time)) = self.playing {
            let time = time + elapsed;
            let done = time >= FRAME_TIME * frames(owner, sheet).len() as u32;
            self.playing = (self.is_out() && !done).then_some((owner, sheet, time));
            if done {
                // What follows starts from its first frame
                self.resting = Duration::ZERO;
            }
        }
        self.clicks.1 = self.clicks.1.saturating_add(elapsed);
        self.aside = self
            .aside
            .filter(|&(_, left)| self.is_out() && left > elapsed)
            .map(|(line, left)| (line, left - elapsed));
        if self.is_out() && self.playing.is_none() {
            self.next_fidget = self.next_fidget.saturating_sub(elapsed);
            if self.next_fidget.is_zero()
                && let Some(act) = self.dice.pick(fidgets(self.mood), self.last_act)
            {
                self.act(act);
            }
        }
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
        self.is_visible() || !self.trigger.is_idle() || self.tapping.is_some()
    }

    pub fn sprite(&self) -> Sprite {
        let mood = self.mood;
        let reveal = self.presence.reveal();
        let looped =
            |len: usize| (self.resting.as_millis() / FRAME_TIME.as_millis()) as usize % len;
        let peek = |frame| Sprite {
            mood,
            sheet: Sheet::Peek,
            frame,
            x: STAGE_WIDTH - PEEK_WIDTH,
            y: 0,
            mirrored: false,
        };
        let between = |first: usize, amount: f32| {
            let count = (PEEK_LOOP - first) as f32;
            peek((first + (amount * count) as usize).min(PEEK_LOOP - 1))
        };

        if !self.is_visible() {
            return Sprite {
                mood,
                sheet: Sheet::Hint,
                frame: self
                    .tapping
                    .map_or(0, |t| 1 + (t.as_millis() / FRAME_TIME.as_millis()) as usize),
                x: STAGE_WIDTH - HINT_WIDTH,
                y: 0,
                mirrored: false,
            };
        }
        if reveal < 1.0 {
            return between(PEEK_HINT, reveal);
        }
        if reveal == 1.0 {
            return peek(PEEK_LOOP + looped(frames(mood, Sheet::Peek).len() - PEEK_LOOP));
        }
        if reveal >= 2.0 {
            let (mood, sheet, frame) = match self.playing {
                Some((owner, sheet, time)) => (
                    owner,
                    sheet,
                    (time.as_millis() / FRAME_TIME.as_millis()) as usize,
                ),
                None => (mood, Sheet::Idle, looped(frames(mood, Sheet::Idle).len())),
            };
            return Sprite {
                mood,
                sheet,
                frame,
                x: OUT_X,
                y: POSE_TOP,
                mirrored: false,
            };
        }
        let way = reveal - 1.0;
        let leaving = self.presence.goal() == Goal::Hidden;
        if leaving && way < DUCK * (1.0 - GONE) {
            let grip = 1.0 - way / (DUCK * (1.0 - GONE));
            return peek(((grip * (PEEK_HINT + 1) as f32) as usize).min(PEEK_HINT));
        }
        if !leaving && way < DUCK {
            return between(0, 1.0 - way / DUCK);
        }
        let distance = STAGE_WIDTH - OUT_X;
        let walked = ((way - DUCK).max(0.0) / (1.0 - DUCK) * distance as f32) as i32;
        // One frame per pixel of travel keeps the feet from sliding, whichever way it faces.
        let steps = if leaving { distance - walked } else { walked };
        Sprite {
            mood,
            sheet: Sheet::Walk,
            frame: steps as usize % frames(mood, Sheet::Walk).len(),
            x: STAGE_WIDTH - walked,
            y: POSE_TOP,
            mirrored: !leaving,
        }
    }

    /// Where the pet takes the pointer; everything else belongs to the window below.
    pub fn shape(&self) -> Vec<Rect> {
        if !self.is_visible() {
            return Vec::new();
        }
        let sprite = self.sprite();
        let (width, _) = sprite.sheet.size();
        let mut rects: Vec<Rect> = sprite
            .shapes()
            .iter()
            .map(|&(x, y, w, h)| {
                let x = if sprite.mirrored { width - x - w } else { x } + sprite.x;
                (x, y + sprite.y, w.min(STAGE_WIDTH - x), h)
            })
            .filter(|&(_, _, w, _)| w > 0)
            .collect();
        if self.presence.goal() == Goal::Peeking {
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
        assert!(pet.sprite().frame >= PEEK_LOOP);
        pet
    }

    fn valid(pet: &Pet) {
        let sprite = pet.sprite();
        assert!(sprite.frame < frames(sprite.mood, sprite.sheet).len());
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
        use Sheet::*;
        let mut pet = peeking();
        pet.click();
        let mut seen = Vec::new();
        for i in 0..900 {
            if i == 200 {
                assert!(pet.is_out());
                pet.close();
            }
            pet.tick(FRAME);
            valid(&pet);
            let sprite = pet.sprite();
            let kind = (sprite.sheet, sprite.mirrored);
            if seen.contains(&(Idle, false)) && sprite.sheet == Peek {
                assert!(sprite.frame <= PEEK_HINT, "peeked again on the way in");
            }
            if seen.last() != Some(&kind) {
                seen.push(kind);
            }
        }
        assert_eq!(
            seen,
            [
                (Peek, false),
                (Walk, true),
                (Idle, false),
                (Walk, false),
                (Peek, false),
                (Hint, false)
            ]
        );
        assert!(!pet.needs_ticks() && !pet.is_visible() && pet.is_trigger_shown());
    }

    fn out() -> Pet {
        let mut pet = peeking();
        pet.click();
        run(&mut pet, 2000);
        assert!(pet.is_out());
        pet
    }

    const SECOND: Duration = Duration::from_secs(1);

    /// Plays the animation that `feel` starts and returns its frames.
    fn play(pet: &mut Pet, mood: Mood, sheet: Sheet) -> Vec<usize> {
        let mut seen = Vec::new();
        pet.feel(mood, SECOND);
        while pet.sprite().sheet == sheet {
            valid(pet);
            if seen.last() != Some(&pet.sprite().frame) {
                seen.push(pet.sprite().frame);
            }
            // The next readings say the same and must not start it again
            pet.feel(mood, SECOND);
            pet.tick(FRAME);
        }
        seen
    }

    #[test]
    fn every_mood_can_do_everything() {
        for (mood, sheet) in SHEETS {
            assert!(!frames(mood, sheet).is_empty());
        }
        for mood in SHEETS.map(|(mood, _)| mood) {
            for &act in reactions(mood).iter().chain(fidgets(mood)) {
                let count = frames(mood, Sheet::Act(act)).len();
                assert!(count > 1, "{mood:?} {act:?}");
                // One bubble line, so that the bubble does not jump
                assert!(act.lines().iter().all(|line| line.len() <= 24));
            }
            for sheet in [Sheet::Hint, Sheet::Peek, Sheet::Walk, Sheet::Idle] {
                assert!(frames(mood, sheet).len() > 1, "{mood:?} {sheet:?}");
            }
            // The mood can change on the way, which must not break the movement
            for sheet in [Sheet::Peek, Sheet::Walk] {
                assert_eq!(frames(mood, sheet).len(), frames(Mood::Calm, sheet).len());
            }
            for sheet in [Sheet::Enter, Sheet::Leave] {
                assert_eq!(frames(mood, sheet).is_empty(), mood == Mood::Calm);
            }
        }
    }

    #[test]
    fn a_mood_begins_and_ends_with_its_own_animation() {
        let mut pet = out();
        pet.feel(Mood::Calm, SECOND);
        assert_eq!(pet.sprite().sheet, Sheet::Idle);
        for (mood, sheet) in [(Mood::Hot, Sheet::Enter), (Mood::Calm, Sheet::Leave)] {
            let seen = play(&mut pet, mood, sheet);
            assert_eq!(
                seen,
                (0..frames(Mood::Hot, sheet).len()).collect::<Vec<_>>()
            );
            let sprite = pet.sprite();
            assert_eq!(
                (sprite.mood, sprite.sheet, sprite.frame),
                (mood, Sheet::Idle, 0)
            );
        }
    }

    #[test]
    fn a_change_of_mood_or_leaving_ends_the_animation() {
        let mut pet = out();
        pet.feel(Mood::Hot, SECOND);
        run(&mut pet, 500);
        pet.feel(Mood::Calm, SECOND);
        assert_eq!((pet.sprite().sheet, pet.sprite().frame), (Sheet::Leave, 0));
        pet.close();
        run(&mut pet, 100);
        assert_eq!(pet.sprite().sheet, Sheet::Walk);
        assert_eq!(pet.playing, None);
    }

    #[test]
    fn comes_out_by_itself_to_show_heat_but_not_all_the_time() {
        let mut pet = Pet::default();
        pet.feel(Mood::Hot, SECOND);
        assert!(pet.is_visible() && !pet.is_trigger_shown());
        run(&mut pet, 2000);
        assert_eq!(
            (pet.sprite().mood, pet.sprite().sheet),
            (Mood::Hot, Sheet::Peek)
        );
        run(&mut pet, 6000);
        assert!(!pet.is_visible() && pet.is_trigger_shown() && !pet.needs_ticks());
        assert_eq!(
            (pet.sprite().mood, pet.sprite().sheet),
            (Mood::Hot, Sheet::Hint)
        );

        // Soon after, only the paws tell
        pet.feel(Mood::Calm, SECOND);
        pet.feel(Mood::Hot, SECOND);
        assert!(!pet.is_visible() && pet.needs_ticks());
        pet.feel(Mood::Calm, SECOND);
        pet.feel(Mood::Hot, SHOW_PAUSE);
        assert!(pet.is_visible());
    }

    #[test]
    fn stays_hot_from_the_paws_all_the_way_out_and_back() {
        let mut pet = Pet::default();
        pet.feel(Mood::Hot, SECOND);
        pet.set_hovered(true);
        run(&mut pet, 1000);
        pet.click();
        let mut seen = Vec::new();
        for i in 0..400 {
            if i == 200 {
                pet.close();
            }
            pet.tick(FRAME);
            valid(&pet);
            assert_eq!(pet.sprite().mood, Mood::Hot);
            if seen.last() != Some(&pet.sprite().sheet) {
                seen.push(pet.sprite().sheet);
            }
        }
        use Sheet::*;
        assert_eq!(seen, [Peek, Walk, Idle, Walk, Peek, Hint]);
    }

    #[test]
    fn moves_its_paws_more_often_when_hot() {
        let mut pet = Pet::default();
        assert!(pet.next_tap(0.0) >= Duration::from_secs(60));
        pet.feel(Mood::Hot, SECOND);
        assert!(pet.next_tap(1.0) <= Duration::from_secs(40));
    }

    fn acting(pet: &Pet) -> Option<Act> {
        match pet.sprite().sheet {
            Sheet::Act(act) => Some(act),
            _ => None,
        }
    }

    #[test]
    fn a_click_gets_a_different_reaction_each_time() {
        let mut pet = out();
        let mut last = None;
        for _ in 0..30 {
            pet.click();
            let act = acting(&pet);
            assert!(act.is_some_and(|a| reactions(Mood::Calm).contains(&a)));
            assert_ne!(act, last);
            assert!(pet.is_out() && pet.aside().is_some());
            last = act;
            while acting(&pet).is_some() {
                valid(&pet);
                pet.tick(FRAME);
            }
            assert_eq!((pet.sprite().sheet, pet.sprite().frame), (Sheet::Idle, 0));
        }
    }

    #[test]
    fn too_many_clicks_make_it_dizzy_until_it_has_recovered() {
        let mut pet = out();
        for _ in 0..DIZZY_CLICKS {
            assert_ne!(acting(&pet), Some(Act::Dizzy));
            pet.click();
            run(&mut pet, 200);
        }
        for _ in 0..5 {
            assert_eq!(acting(&pet), Some(Act::Dizzy));
            pet.click();
            run(&mut pet, 200);
        }
        run(&mut pet, 4000);
        pet.click();
        assert_ne!(acting(&pet), Some(Act::Dizzy));
    }

    #[test]
    fn does_little_things_by_itself_but_rests_in_between() {
        let mut pet = out();
        let (mut acts, mut busy, mut last) = (Vec::new(), 0, None);
        let ticks = 600_000 / 16;
        for _ in 0..ticks {
            pet.tick(FRAME);
            let act = acting(&pet);
            busy += act.is_some() as u32;
            if act != last {
                acts.extend(act);
            }
            last = act;
        }
        assert!((18..50).contains(&acts.len()), "{}", acts.len());
        assert!(fidgets(Mood::Calm).iter().all(|act| acts.contains(act)));
        assert!(busy < ticks / 4);
    }

    #[test]
    fn heat_and_closing_come_before_any_act() {
        let mut pet = out();
        pet.click();
        pet.feel(Mood::Hot, SECOND);
        assert_eq!((pet.sprite().sheet, pet.aside()), (Sheet::Enter, None));
        pet.click();
        assert_eq!(pet.sprite().sheet, Sheet::Enter);
        run(&mut pet, 3000);
        pet.click();
        assert_eq!(acting(&pet), Some(Act::Puff));
        pet.close();
        run(&mut pet, 100);
        assert_eq!((pet.sprite().sheet, pet.playing), (Sheet::Walk, None));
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
    fn takes_the_edge_when_woken_and_gives_it_back_when_leaving() {
        let edge = (STAGE_WIDTH - 1, 0, 1, STAGE_HEIGHT);
        let mut pet = Pet::default();
        assert!(pet.shape().is_empty());
        pet.touch_edge();
        while !pet.is_trigger_shown() {
            pet.tick(FRAME);
        }
        pet.touch_edge();
        assert!(pet.shape().contains(&edge));
        pet = peeking();
        pet.set_hovered(false);
        run(&mut pet, 700);
        assert!(pet.is_visible() && !pet.shape().contains(&edge));
        run(&mut pet, 1000);
        assert!(!pet.is_visible() && pet.shape().is_empty());
    }

    #[test]
    fn leaves_from_and_returns_to_the_resting_paws() {
        let mut pet = Pet::default();
        assert_eq!((pet.sprite().sheet, pet.sprite().frame), (Sheet::Hint, 0));
        pet.touch_edge();
        while !pet.is_trigger_shown() {
            pet.tick(FRAME);
        }
        pet.touch_edge();
        assert_eq!(
            (pet.sprite().sheet, pet.sprite().frame),
            (Sheet::Peek, PEEK_HINT)
        );
        let mut last = pet.sprite();
        while pet.is_visible() {
            last = pet.sprite();
            pet.tick(FRAME);
        }
        assert_eq!((last.sheet, last.frame), (Sheet::Peek, PEEK_HINT));
        assert_eq!((pet.sprite().sheet, pet.sprite().frame), (Sheet::Hint, 0));
    }

    #[test]
    fn taps_once_then_rests_without_a_timer() {
        let mut pet = Pet::default();
        pet.tap();
        let mut seen = std::collections::BTreeSet::new();
        while pet.needs_ticks() {
            assert_eq!(pet.sprite().sheet, Sheet::Hint);
            seen.insert(pet.sprite().frame);
            pet.tick(FRAME);
        }
        assert_eq!(seen, (1..frames(Mood::Calm, Sheet::Hint).len()).collect());
        assert_eq!(pet.sprite().frame, 0);
        let mut pet = peeking();
        pet.tap();
        assert_eq!(pet.sprite().sheet, Sheet::Peek);
    }

    #[test]
    fn clicks_beside_it_are_not_taken() {
        let pet = peeking();
        assert!(pet.shape().iter().all(|&(x, ..)| x > 20));
    }
}
