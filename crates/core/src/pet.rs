//! Turns behaviour into what to draw and where clicks land, in sprite pixels.

use std::time::Duration;

use crate::acts::{Act, Dice, Games, Outside, SLEEPY, fidgets, reactions};
use crate::carry::{Carry, SWING};
use crate::corners::{self, Corner};
use crate::hats::boxes;
use crate::plant::{Plant, STAGES};
use crate::presence::{Goal, Presence, Timing};
use crate::rates::Date;
use crate::settings::{Energy, Settings};
pub use crate::shapes::SHEETS;
use crate::shapes::frames;
use crate::shells::Shells;
use crate::trigger::Trigger;
use crate::vitals::Heat;
use crate::words::Text;

/// x, y, width, height
pub type Rect = (i32, i32, i32, i32);

pub const STAGE_WIDTH: i32 = 56;
pub const STAGE_HEIGHT: i32 = 62;

const PEEK_WIDTH: i32 = 52;
const POSE_WIDTH: i32 = 52;
const POSE_TOP: i32 = 14;
const OUT_X: i32 = 2;
/// What Peeko stands on outside. Its shadow falls onto the edge of that.
pub const GROUND: i32 = 55;
/// The peek sheet starts with the paws letting go of the edge, then the frame that looks like
/// the resting hint, then the way out. Everything from `PEEK_LOOP` on repeats.
const PEEK_HINT: usize = 2;
const PEEK_LOOP: usize = 26;
const HINT_WIDTH: i32 = 4;
const FRAME_TIME: Duration = Duration::from_millis(100);
const TURN_TIME: Duration = Duration::from_millis(50);
/// Reading, only its eye moves from time to time.
const LINE_TIME: Duration = Duration::from_millis(400);
/// Of the frames of its sleep only every so many are shown while nobody is there: each one costs
/// something, and it may sleep there all night.
const SKIP: usize = 2;
/// Somebody may still read what the panel says this long after the pointer has moved there.
const READS_FOR: Duration = Duration::from_secs(30);
/// How much faster it finishes what it is doing when something else is waiting.
const HURRY: u32 = 8;
/// Long acts hurry more, so that nobody waits longer than this.
const PATIENCE: Duration = Duration::from_millis(500);
/// Share of the way out spent ducking back before walking out. On the way in, the paws take
/// hold of the edge again in this time.
const DUCK: f32 = 0.2;
/// Share of that time in which nothing shows between walking off and taking hold.
const GONE: f32 = 0.4;

/// Rest between two things it does by itself.
const FIDGET_EVERY: (Duration, Duration) = (Duration::from_secs(12), Duration::from_secs(30));
/// And between two times it plays for a while.
const GAME_EVERY: (Duration, Duration) = (Duration::from_secs(40), Duration::from_secs(80));
/// It starts to yawn this long before it falls asleep.
const SLEEPY_FOR: Duration = Duration::from_secs(60);
const DREAM_EVERY: (Duration, Duration) = (Duration::from_secs(20), Duration::from_secs(45));
/// With a book at the edge it is quite still for so long between two times it reads on.
const READ_EVERY: (Duration, Duration) = (Duration::from_secs(12), Duration::from_secs(22));
/// It turns the page every so many times, and otherwise finds something funny one time in so many.
const PAGE_EVERY: usize = 3;
const FUNNY: usize = 10;
static SNORE: Text = Text::new("act-snore");
/// This many clicks, each soon after the one before, make it dizzy.
const DIZZY_CLICKS: u8 = 6;
/// Characters of an answer for which it says one more sentence, and the most it says.
const SENTENCE: usize = 80;
const SENTENCES: usize = 3;
const SOON: Duration = Duration::from_millis(900);
/// Long enough to read a few words.
const SAY_FOR: Duration = Duration::from_millis(2500);
/// After it has come out to show how it feels, it does not do so again for this long.
const SHOW_PAUSE: Duration = Duration::from_secs(180);
/// What stands below its paws at the edge needs this long to go in before Peeko comes out.
const CLEARING: Duration = Duration::from_millis(320);
/// How often it waves when a countdown or an alarm rings.
const WAVES: u8 = 3;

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
    /// Loops after dozing off.
    Sleep,
    /// From facing us to walking off.
    Turn,
    /// From walking in to facing us.
    Arrive,
    /// The user takes it by the head, carries it along the edge and lets it go.
    PickUp,
    Held,
    PutDown,
    /// These play once when the mood begins or ends: standing outside, peeking and hidden.
    Enter,
    Leave,
    PeekEnter,
    PeekLeave,
    HintEnter,
    HintLeave,
    /// Plays once while peeking, to announce what is coming.
    PeekRain,
    PeekSnow,
    PeekAsk,
    PeekDone,
    PeekHungry,
    PeekFed,
    /// The same with a coin on a little wave.
    PeekRise,
    PeekSink,
    /// Says a few words.
    PeekTalk,
    /// Something small while it hides.
    Corner(Corner),
    /// Reads at the edge while the user focuses: fetches the book, reads two lines, turns the page,
    /// finds something funny and takes the book away. In between it rests in the first frame of the lines.
    ReadBegin,
    ReadLines,
    ReadPage,
    ReadGiggle,
    ReadEnd,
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
            Sheet::Sleep => "sleep",
            Sheet::Turn => "turn",
            Sheet::Arrive => "arrive",
            Sheet::PickUp => "pick_up",
            Sheet::Held => "held",
            Sheet::PutDown => "put_down",
            Sheet::PeekEnter => "peek_enter",
            Sheet::PeekLeave => "peek_leave",
            Sheet::HintEnter => "hint_enter",
            Sheet::HintLeave => "hint_leave",
            Sheet::PeekRain => "peek_rain",
            Sheet::PeekSnow => "peek_snow",
            Sheet::PeekAsk => "peek_ask",
            Sheet::PeekDone => "peek_done",
            Sheet::PeekHungry => "peek_hungry",
            Sheet::PeekFed => "peek_fed",
            Sheet::PeekRise => "peek_rise",
            Sheet::PeekSink => "peek_sink",
            Sheet::PeekTalk => "peek_talk",
            Sheet::Corner(corner) => corner.sheet(),
            Sheet::ReadBegin => "read_begin",
            Sheet::ReadLines => "read_lines",
            Sheet::ReadPage => "read_page",
            Sheet::ReadGiggle => "read_giggle",
            Sheet::ReadEnd => "read_end",
            Sheet::Act(act) => act.name(),
        }
    }

    pub fn size(self) -> (i32, i32) {
        match self {
            Sheet::Hint | Sheet::HintEnter | Sheet::HintLeave => (HINT_WIDTH, STAGE_HEIGHT),
            Sheet::Peek
            | Sheet::PeekEnter
            | Sheet::PeekLeave
            | Sheet::PeekRain
            | Sheet::PeekSnow
            | Sheet::PeekAsk
            | Sheet::PeekDone
            | Sheet::PeekHungry
            | Sheet::PeekFed
            | Sheet::PeekRise
            | Sheet::PeekSink
            | Sheet::PeekTalk
            | Sheet::Corner(_)
            | Sheet::ReadBegin
            | Sheet::ReadLines
            | Sheet::ReadPage
            | Sheet::ReadGiggle
            | Sheet::ReadEnd => (PEEK_WIDTH, STAGE_HEIGHT),
            // What enters and leaves here is not cut off before the edge
            Sheet::PickUp
            | Sheet::Held
            | Sheet::PutDown
            | Sheet::Act(
                Act::Work
                | Act::Ask
                | Act::Done
                | Act::Hungry
                | Act::Fed
                | Act::Toss
                | Act::Rise
                | Act::Sink
                | Act::Bubbles
                | Act::Plane
                | Act::Butterfly
                | Act::Sneeze
                | Act::Ball
                | Act::Game
                | Act::Book
                | Act::Somersault
                | Act::Telescope
                | Act::Painting
                | Act::Magic
                | Act::Kite
                | Act::Rope
                | Act::Ukulele
                | Act::Cocoa
                | Act::SnowPeeko
                | Act::Tag
                | Act::Sprout
                | Act::Leaves
                | Act::Tall
                | Act::Bud
                | Act::Bloom
                | Act::Shell
                | Act::Ponder
                | Act::Think
                | Act::Found
                | Act::GiveUp
                | Act::Talk
                | Act::TalkPaw,
            ) => (STAGE_WIDTH - OUT_X, 46),
            _ => (POSE_WIDTH, 46),
        }
    }

    fn is_reading(self) -> bool {
        matches!(
            self,
            Sheet::ReadBegin
                | Sheet::ReadLines
                | Sheet::ReadPage
                | Sheet::ReadGiggle
                | Sheet::ReadEnd
        )
    }

    fn position(self) -> (i32, i32) {
        match self.size() {
            (HINT_WIDTH, _) => (STAGE_WIDTH - HINT_WIDTH, 0),
            (_, STAGE_HEIGHT) => (STAGE_WIDTH - PEEK_WIDTH, 0),
            _ => (OUT_X, POSE_TOP),
        }
    }

    fn frame_time(self) -> Duration {
        match self {
            Sheet::Turn | Sheet::Arrive => TURN_TIME,
            Sheet::ReadLines => LINE_TIME,
            _ => FRAME_TIME,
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

/// Something that plays once. It starts and ends in a pose that fits what comes before and after.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Playing {
    mood: Mood,
    sheet: Sheet,
    time: Duration,
}

impl Playing {
    fn new(mood: Mood, sheet: Sheet) -> Self {
        Self {
            mood,
            sheet,
            time: Duration::ZERO,
        }
    }

    fn length(&self) -> Duration {
        self.sheet.frame_time() * frames(self.mood, self.sheet).len() as u32
    }

    fn frame(&self) -> usize {
        let frame = self.time.as_millis() / self.sheet.frame_time().as_millis();
        (frame as usize).min(frames(self.mood, self.sheet).len() - 1)
    }
}

/// Where it is when it is not on the way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Hidden,
    Peeking,
    Outside,
}

/// How far it is with a question from the chat, or with a thought of its own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Chatting {
    #[default]
    Quiet,
    Thinking,
    /// Has an answer and so many sentences left to say.
    Answered(usize),
    /// There is no answer.
    Lost,
    /// Comes up with something to say by itself.
    Musing,
}

impl Chatting {
    fn is_thinking(self) -> bool {
        matches!(self, Chatting::Thinking | Chatting::Musing)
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
    /// The mood it shows. Follows `mood` through an animation, never by itself.
    shown: Mood,
    /// Plays instead of resting.
    playing: Option<Playing>,
    /// The act that a click asked for. Begins once the pose allows it.
    wanted: Option<Act>,
    /// Has turned towards the edge and may walk off.
    turned: bool,
    /// Came out to show a mood, so it also shows when that is over.
    owes_relief: bool,
    last_act: Option<Act>,
    games: Games,
    plant: Plant,
    /// Nothing if it is not known what it has. Then it does not collect any either.
    shells: Option<Shells>,
    outside: Outside,
    next_game: Duration,
    /// What it says about the act, and for how much longer.
    aside: Option<(Text, Duration)>,
    /// Time until it does something by itself.
    next_fidget: Duration,
    /// Time outside without a click or news.
    undisturbed: Duration,
    asleep: bool,
    settings: Settings,
    /// What goes with the weather outside.
    weather: Option<Act>,
    /// What there is to show about AI agents.
    topics: Vec<Act>,
    /// Music has started, or it has come out while something plays: puts on the headphones first.
    tuned: bool,
    /// It is time for a break. True until it has stretched for this one.
    stretches: Option<bool>,
    /// What it does about the latest news, with the number of the story, and the last one it did.
    news: Option<(u64, Act)>,
    shown_news: u64,
    /// The same as news: the first thing it does outside. The bubble tells the rest.
    promised: Option<Act>,
    /// Announces it while peeking.
    herald: Option<Sheet>,
    /// Someone is busy with it, so it does nothing on its own.
    attentive: bool,
    chatting: Chatting,
    /// What it does once it has said its answer. Whoever interrupts it does not get to see it.
    encore: Option<Act>,
    /// The thought cloud is there. Like sleep, it is left only through an animation.
    in_thought: bool,
    /// It has just thought of what to say by itself.
    has_idea: bool,
    /// Clicks in a row and the time since the last one.
    clicks: (u8, Duration),
    dice: Dice,
    /// Time since it last came out to show its mood.
    since_shown: Duration,
    /// While something rings: how often it still waves.
    rings: Option<u8>,
    /// A countdown stands below its paws.
    tagged: bool,
    /// How long that has been on its way in.
    cleared: Duration,
    /// The pointer is on it.
    hovered: bool,
    /// Since the pointer moved around it. It may have been left there for the night.
    unpointed: Duration,
    /// The user has it by the head.
    held: bool,
    /// Its feet are off the ground. Follows `held` through an animation, never by itself.
    aloft: bool,
    carry: Carry,
    /// So many more taps until it does something else instead, and what that was last time.
    taps_left: usize,
    last_corner: Option<Corner>,
    /// The user focuses, so it reads while it hides.
    accompanies: bool,
    /// It holds the book. Follows that through an animation, never by itself.
    reading: bool,
    /// How often it has read on.
    reads: usize,
}

impl Default for Pet {
    fn default() -> Self {
        Self {
            trigger: Trigger::default(),
            presence: Presence::new(Timing::default()),
            resting: Duration::ZERO,
            tapping: None,
            mood: Mood::Calm,
            shown: Mood::Calm,
            playing: None,
            wanted: None,
            turned: false,
            owes_relief: false,
            last_act: None,
            games: Games::default(),
            plant: Plant::default(),
            shells: None,
            outside: Outside::default(),
            next_game: GAME_EVERY.0,
            aside: None,
            next_fidget: FIDGET_EVERY.0,
            undisturbed: Duration::ZERO,
            asleep: false,
            settings: Settings::default(),
            weather: None,
            topics: Vec::new(),
            tuned: false,
            stretches: None,
            news: None,
            shown_news: 0,
            promised: None,
            herald: None,
            attentive: false,
            chatting: Chatting::Quiet,
            encore: None,
            in_thought: false,
            has_idea: false,
            clicks: (0, Duration::ZERO),
            dice: Dice::new(0),
            since_shown: SHOW_PAUSE,
            rings: None,
            tagged: false,
            cleared: Duration::ZERO,
            hovered: false,
            unpointed: Duration::ZERO,
            held: false,
            aloft: false,
            carry: Carry::default(),
            taps_left: 2,
            last_corner: None,
            accompanies: false,
            reading: false,
            reads: 0,
        }
    }
}

/// How far Peeko reaches into the screen while it looks around the edge.
pub fn peek_reach() -> i32 {
    let shapes = frames(Mood::Calm, Sheet::Peek).iter().copied().flatten();
    let left = shapes.map(|&(x, ..)| x).min();
    PEEK_WIDTH - left.unwrap_or(0)
}

impl Pet {
    /// The seed decides what it comes up with.
    pub fn new(seed: u64) -> Self {
        Self {
            dice: Dice::new(seed),
            ..Self::default()
        }
    }

    pub fn configure(&mut self, settings: Settings) {
        self.settings = settings;
    }

    /// Keeps it up to date about the weather outside.
    pub fn notice(&mut self, weather: Option<Act>) {
        self.weather = weather;
        self.promised = self.promised.filter(|_| self.promised == weather);
    }

    /// Some games are only for the night, the winter, or once a day.
    pub fn look_outside(&mut self, outside: Outside) {
        self.outside = outside;
    }

    pub fn plant(&self) -> Plant {
        self.plant
    }

    /// Brings back the plant of last time.
    pub fn set_plant(&mut self, plant: Plant) {
        self.plant = plant;
    }

    pub fn shells(&self) -> Option<&Shells> {
        self.shells.as_ref()
    }

    /// Gives it the shells of last time, or what is left of them after buying something.
    pub fn set_shells(&mut self, shells: Option<Shells>) {
        self.shells = shells;
    }

    /// Whether the sea has some for it. Before it knows which day it is, it does not.
    fn finds_shells(&self) -> bool {
        let today = self.outside.today;
        let due = |shells: &Shells| shells.are_due(today);
        today != Date::default() && self.shells.as_ref().is_some_and(due)
    }

    /// Keeps it up to date about AI agents and exchange rates: everything there is to show.
    pub fn follow(&mut self, topics: Vec<Act>) {
        let plays = topics.contains(&Act::Music);
        self.tuned = plays && (self.tuned || !self.topics.contains(&Act::Music));
        self.topics = topics;
    }

    /// Whether it stretches with the user when it is outside, once for every time this begins.
    pub fn stretch_along(&mut self, on: bool) {
        if !on {
            self.stretches = None;
        } else if self.stretches.is_none() {
            self.stretches = Some(true);
            if self.is_out() {
                self.rouse();
            }
        }
    }

    /// Whether it is about to stretch with the user, but has not begun yet.
    pub fn has_to_stretch(&self) -> bool {
        self.stretches == Some(true)
    }

    pub fn is_stretching(&self) -> bool {
        self.is_playing(Sheet::Act(Act::Stretch))
    }

    /// The first thing it does outside. Every story is numbered from 1 and acted out once.
    pub fn set_news(&mut self, news: Option<(u64, Act)>) {
        self.news = news.filter(|&(id, _)| id != self.shown_news);
    }

    /// Looks around the edge to show something, or shows it in place of what it says there.
    fn come_out(&mut self) -> bool {
        self.presence.interrupt() || self.presence.show()
    }

    /// Looks around the edge with a few words to say, if it is hiding and nothing is wrong.
    pub fn whisper(&mut self) -> bool {
        let calm = (self.mood, self.shown) == (Mood::Calm, Mood::Calm);
        let whispers = calm && self.tapping.is_none() && self.presence.whisper();
        if whispers {
            self.trigger.disarm();
        }
        whispers
    }

    /// The words can be seen now.
    pub fn is_whispering(&self) -> bool {
        self.presence.is_whispering()
    }

    /// There is news that goes with this act: comes out if it is hiding, wakes up if it sleeps.
    pub fn call(&mut self, act: Act) {
        self.rouse();
        if self.come_out() {
            self.trigger.disarm();
            self.herald = match act {
                Act::Ask => Some(Sheet::PeekAsk),
                Act::Done => Some(Sheet::PeekDone),
                Act::Hungry => Some(Sheet::PeekHungry),
                Act::Fed => Some(Sheet::PeekFed),
                Act::Rise => Some(Sheet::PeekRise),
                Act::Sink => Some(Sheet::PeekSink),
                _ => None,
            };
        }
    }

    /// The user wants to see it without going to the edge.
    pub fn invite(&mut self) {
        if !self.is_called_out() {
            self.rouse();
            self.trigger.disarm();
            self.presence.wake();
            self.presence.click();
        }
    }

    /// A countdown or an alarm rings: looks around the edge until it is answered, or waves if it is
    /// outside.
    pub fn ring(&mut self) {
        self.rings = Some(if self.is_called_out() { WAVES } else { 0 });
        self.rouse();
        self.look_after_ringing();
    }

    /// Whether it stands at the edge and waits for an answer.
    pub fn is_calling(&self) -> bool {
        self.presence.is_calling()
    }

    fn look_after_ringing(&mut self) {
        if self.rings.is_some() && !self.is_calling() && self.presence.call() {
            self.trigger.disarm();
        }
    }

    /// Nothing rings any more.
    pub fn stop_ringing(&mut self) {
        self.rings = None;
        self.presence.hang_up();
    }

    /// Whether there is a countdown to show below the paws while it hides.
    pub fn set_tagged(&mut self, tagged: bool) {
        self.tagged = tagged;
    }

    /// It goes in before Peeko comes out, and comes back once Peeko is gone.
    pub fn is_tag_shown(&self) -> bool {
        self.tagged && !self.is_called_out() && self.presence.reveal() <= 1.0
    }

    /// Whether Peeko still waits for that.
    fn makes_way(&mut self, elapsed: Duration) -> bool {
        if !self.is_called_out() {
            self.cleared = Duration::ZERO;
            return false;
        }
        let waits = self.tagged && self.cleared < CLEARING && self.place().is_some();
        self.cleared = self.cleared.saturating_add(elapsed);
        waits && !self.is_out()
    }

    /// Something is coming that goes with this act.
    pub fn announce(&mut self, act: Act) {
        self.rouse();
        self.weather = Some(act);
        self.promised = Some(act);
        // The heat has more pressing news
        let shows = self.settings.shows_rain && self.mood == Mood::Calm && self.shown == self.mood;
        if shows && self.come_out() {
            self.trigger.disarm();
            self.herald = Some(if act == Act::Snow {
                Sheet::PeekSnow
            } else {
                Sheet::PeekRain
            });
        }
    }

    /// While attentive it stays awake and starts nothing by itself.
    pub fn set_attentive(&mut self, attentive: bool) {
        if attentive && !self.attentive {
            self.rouse();
            self.hush();
        }
        self.attentive = attentive;
    }

    /// Whether a question from the chat is open. Until it is answered, Peeko thinks.
    pub fn set_thinking(&mut self, thinking: bool) {
        if thinking && self.chatting != Chatting::Thinking {
            self.rouse();
            self.encore = None;
            self.chatting = Chatting::Thinking;
        } else if !thinking && self.chatting == Chatting::Thinking {
            self.chatting = Chatting::Quiet;
        }
    }

    /// What it thought about is over: how many characters it has to say, or none without an answer.
    pub fn answer(&mut self, length: Option<usize>) {
        if self.chatting == Chatting::Thinking {
            self.chatting = length.map_or(Chatting::Lost, |length| {
                Chatting::Answered((1 + length / SENTENCE).min(SENTENCES))
            });
        }
    }

    /// Whether it could do something it is asked for. The heat leaves it no strength for that.
    pub fn may_perform(&self) -> bool {
        self.mood == Mood::Calm
    }

    /// Does this after the answer it has just got.
    pub fn perform(&mut self, act: Act) {
        if self.may_perform() && matches!(self.chatting, Chatting::Answered(_)) {
            self.encore = Some(self.dice.build(act));
        }
    }

    /// Lets it think of something to say, if it has nothing else to do. `take_idea` tells when it
    /// has.
    pub fn muse(&mut self) -> bool {
        let idle = self.is_out()
            && (self.mood, self.shown) == (Mood::Calm, Mood::Calm)
            && self.chatting == Chatting::Quiet
            && self.playing.is_none()
            && self.wanted.is_none()
            && self.news.or(self.promised.map(|act| (0, act))).is_none()
            && !(self.asleep || self.attentive || self.in_thought || self.held || self.aloft);
        if idle {
            self.chatting = Chatting::Musing;
        }
        idle
    }

    /// True once, when it has thought of something.
    pub fn take_idea(&mut self) -> bool {
        std::mem::take(&mut self.has_idea)
    }

    /// Nobody listens to the answer any more.
    pub fn hush(&mut self) {
        self.chatting = Chatting::Quiet;
        self.encore = None;
    }

    /// What a question from the chat makes it do next, standing outside.
    fn chat_idea(&self) -> Option<Act> {
        match (self.chatting, self.in_thought) {
            (Chatting::Thinking | Chatting::Lost | Chatting::Musing, false) => Some(Act::Ponder),
            // The thought cloud goes round once
            (Chatting::Musing, true) => {
                (self.resting >= self.round(Place::Outside).1).then_some(Act::Found)
            }
            (Chatting::Answered(_), true) => Some(Act::Found),
            (Chatting::Lost, true) => Some(Act::GiveUp),
            (Chatting::Answered(1..), false) => Some(if self.last_act == Some(Act::TalkPaw) {
                Act::Talk
            } else {
                Act::TalkPaw
            }),
            (Chatting::Quiet, false) => self.encore,
            _ => None,
        }
    }

    /// The more energy, the shorter the rest between two things it does by itself.
    fn between(&mut self, (shortest, longest): (Duration, Duration)) -> Duration {
        let rest = self.dice.between(shortest, longest);
        match self.settings.energy {
            Energy::Calm => rest * 3,
            Energy::Normal => rest,
            Energy::Playful => rest / 2,
        }
    }

    pub fn touch_edge(&mut self) {
        if self.trigger.touch() {
            self.presence.wake();
        }
    }

    pub fn set_hovered(&mut self, hovered: bool) {
        self.hovered = hovered;
        self.presence.set_pointer_near(hovered || self.held);
    }

    /// The pointer moves over it or what is around it. That does not wake it.
    pub fn point(&mut self) {
        self.unpointed = Duration::ZERO;
    }

    /// The user takes hold of it. Returns whether that works: on its way it cannot be caught.
    /// Around the edge it stays as it is, outside it is lifted off the ground.
    pub fn grab(&mut self) -> bool {
        let peeks = self.presence.goal() == Goal::Peeking && self.place() == Some(Place::Peeking);
        if !self.held && (peeks || self.is_out()) {
            self.held = true;
            self.clicks = (0, Duration::ZERO);
            self.rouse();
            self.presence.set_pointer_near(true);
        }
        self.held
    }

    /// The hand has moved so many sprite pixels, down is positive.
    pub fn carry(&mut self, pixels: f32) {
        if self.held {
            self.carry.drag(pixels);
        }
    }

    pub fn let_go(&mut self) {
        if std::mem::take(&mut self.held) {
            self.presence.set_pointer_near(self.hovered);
        }
    }

    pub fn is_held(&self) -> bool {
        self.held
    }

    /// Tells it how to feel, and how long ago it was told last.
    pub fn feel(&mut self, mood: Mood, elapsed: Duration) {
        self.since_shown = self.since_shown.saturating_add(elapsed);
        if self.mood == mood {
            return;
        }
        self.mood = mood;
        if self.chatting == Chatting::Musing {
            self.hush();
        }
        self.aside = None;
        self.wanted = None;
        self.undisturbed = Duration::ZERO;
        let news =
            mood.shows_itself() && self.settings.shows_heat && self.since_shown >= SHOW_PAUSE;
        let relief = std::mem::take(&mut self.owes_relief) && !mood.shows_itself();
        if (news || relief) && self.come_out() {
            self.trigger.disarm();
            if news {
                self.since_shown = Duration::ZERO;
                self.owes_relief = true;
            }
        }
    }

    /// How long to rest until the next tap, given a random number from 0 to 1.
    pub fn next_tap(&self, random: f32) -> Duration {
        let (shortest, longest) = if self.may_read() {
            READ_EVERY
        } else {
            self.mood.tap_every()
        };
        shortest + (longest - shortest).mul_f32(random.clamp(0.0, 1.0))
    }

    pub fn mood(&self) -> Mood {
        self.mood
    }

    /// On its way out or already there: the time to find out what to say.
    pub fn is_called_out(&self) -> bool {
        self.presence.goal() == Goal::Out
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

    /// There is something to pay attention to: keeps it awake, or wakes it up.
    pub fn rouse(&mut self) {
        self.undisturbed = Duration::ZERO;
        if self.asleep {
            self.wanted = Some(Act::Wake);
        } else if self.is_playing(Sheet::Act(Act::Doze)) {
            self.wanted = Some(Act::Surprise);
        }
    }

    fn react(&mut self) {
        self.rouse();
        let (count, since) = self.clicks;
        let count = if since <= SOON { count + 1 } else { 1 };
        self.clicks = (count, Duration::ZERO);
        // Changing moods, waking up and being dizzy are not cut short
        let busy = self.shown != self.mood
            || matches!(self.wanted, Some(Act::Wake | Act::Surprise))
            || self.playing.is_some_and(|p| {
                matches!(p.sheet, Sheet::Enter | Sheet::Leave)
                    || matches!(p.sheet, Sheet::Act(Act::Dizzy | Act::Wake))
                    || matches!(p.sheet, Sheet::Act(Act::Found | Act::GiveUp))
            })
            || self.in_thought
            || matches!(self.chatting, Chatting::Thinking | Chatting::Lost);
        if !busy {
            // A click cuts it short
            self.hush();
        }
        if busy {
            self.clicks.0 = 0;
        } else if count >= DIZZY_CLICKS && self.mood == Mood::Calm {
            self.clicks.0 = 0;
            self.wanted = Some(Act::Dizzy);
        } else {
            self.wanted = self.dice.pick(reactions(self.mood), self.last_act);
        }
    }

    fn is_playing(&self, sheet: Sheet) -> bool {
        self.playing.is_some_and(|p| p.sheet == sheet)
    }

    fn act(&mut self, act: Act) {
        let playing = Playing::new(self.shown, Sheet::Act(act));
        self.playing = Some(playing);
        self.last_act = Some(act);
        let news = self.news.take_if(|(_, about)| *about == act);
        if let Some((id, _)) = news {
            self.shown_news = id;
        }
        let promised = self.promised.take_if(|promised| *promised == act);
        let rings = act == Act::Wave && self.rings.is_some();
        let quiet = news.is_some() || promised.is_some() || rings;
        self.aside = act.words().filter(|_| !quiet).map(|words| {
            let line = Text::one_of(words, self.dice.any());
            (line, SAY_FOR.max(playing.length()))
        });
        self.asleep &= act == Act::Dream;
        self.has_idea |= act == Act::Found && self.chatting == Chatting::Musing;
        self.in_thought = false;
        self.chatting = match (act, self.chatting) {
            (Act::GiveUp, Chatting::Lost) => Chatting::Quiet,
            (Act::Found, Chatting::Musing) => Chatting::Answered(1),
            (Act::Talk | Act::TalkPaw, Chatting::Answered(left)) => {
                Chatting::Answered(left.saturating_sub(1))
            }
            (_, same) => same,
        };
        if act == Act::Wake {
            // Nobody plays right after getting up
            self.next_game = self.between(GAME_EVERY);
        }
        self.rest();
    }

    /// Until the next thing it does by itself.
    fn rest(&mut self) {
        self.next_fidget = if self.asleep {
            self.dice.between(DREAM_EVERY.0, DREAM_EVERY.1)
        } else {
            self.between(FIDGET_EVERY)
        };
    }

    /// What it says about what it is doing.
    pub fn aside(&self) -> Option<&Text> {
        let line = self.aside.as_ref().map(|(line, _)| line);
        line.or(self.asleep.then_some(&SNORE))
    }

    pub fn close(&mut self) {
        self.hush();
        self.presence.close();
    }

    /// A small sign of life while hidden. Returns whether it would rather play now. For that the
    /// user must not have asked for quiet; `play_hidden` begins it.
    pub fn tap(&mut self) -> bool {
        if self.is_visible() || self.playing.is_some() || self.shown != self.mood {
            return false;
        }
        if self.reading {
            self.read_on();
            return false;
        }
        self.taps_left = self.taps_left.saturating_sub(1);
        if self.taps_left == 0 && self.may_play_hidden() {
            return true;
        }
        self.tapping = Some(Duration::ZERO);
        false
    }

    /// Whether the user focuses now.
    pub fn set_accompanying(&mut self, accompanies: bool) {
        self.accompanies = accompanies;
    }

    fn may_read(&self) -> bool {
        self.accompanies
            && self.settings.plays_hidden
            && (self.mood, self.shown) == (Mood::Calm, Mood::Calm)
            && !self.is_visible()
            && self.rings.is_none()
    }

    fn read_on(&mut self) {
        self.reads += 1;
        let sheet = if self.reads.is_multiple_of(PAGE_EVERY) {
            Sheet::ReadPage
        } else if self.dice.any().is_multiple_of(FUNNY) {
            Sheet::ReadGiggle
        } else {
            Sheet::ReadLines
        };
        self.playing = Some(Playing::new(self.shown, sheet));
    }

    fn may_play_hidden(&self) -> bool {
        self.settings.plays_hidden
            && (self.mood, self.shown) == (Mood::Calm, Mood::Calm)
            && !(self.is_visible() || self.tagged || self.rings.is_some())
            && self.playing.is_none()
            && self.tapping.is_none()
    }

    /// Does something small at the edge without coming out.
    pub fn play_hidden(&mut self) {
        if !self.may_play_hidden() {
            return;
        }
        self.taps_left = corners::pause(self.settings.energy, &mut self.dice);
        self.last_corner = self.dice.pick(&Corner::ALL, self.last_corner);
        self.playing = self
            .last_corner
            .map(|corner| Playing::new(self.shown, Sheet::Corner(corner)));
    }

    pub fn tick(&mut self, elapsed: Duration) {
        let taps = FRAME_TIME * (frames(self.shown, Sheet::Hint).len() as u32 - 1);
        self.tapping = self
            .tapping
            .map(|t| t + elapsed)
            .filter(|t| !self.is_visible() && *t < taps);
        self.trigger.tick(elapsed);
        self.clicks.1 = self.clicks.1.saturating_add(elapsed);
        self.unpointed = self.unpointed.saturating_add(elapsed);
        let out = self.is_out();
        self.aside = self
            .aside
            .take()
            .filter(|&(_, left)| out && left > elapsed)
            .map(|(line, left)| (line, left - elapsed));

        let mut next = self.presence.clone();
        if !self.makes_way(elapsed) {
            next.tick(elapsed);
        }
        let moves = next.reveal() != self.presence.reveal();
        match self.place() {
            // It goes only once its pose allows it
            Some(place) if !self.stay(place, moves, elapsed) && moves => self.go(next),
            Some(_) if moves => {}
            Some(_) => self.presence = next,
            None => self.go(next),
        }

        if self.presence.goal() == Goal::Hidden {
            // Sent away out of the hand
            self.let_go();
        }
        if self.aloft {
            self.carry.tick(elapsed);
        }
        if self.is_out() && !self.attentive && !self.held {
            self.undisturbed = self.undisturbed.saturating_add(elapsed);
        } else if self.is_out() {
            self.undisturbed = Duration::ZERO;
        } else {
            self.undisturbed = Duration::ZERO;
            self.wanted = None;
            self.hush();
        }
        if !self.is_visible() || self.is_out() {
            self.herald = None;
        }
        if !self.is_visible() {
            self.trigger.arm();
        }
        self.look_after_ringing();
    }

    fn place(&self) -> Option<Place> {
        let reveal = self.presence.reveal();
        if reveal <= 0.0 {
            Some(Place::Hidden)
        } else if reveal == 1.0 {
            Some(Place::Peeking)
        } else if reveal >= 2.0 {
            Some(Place::Outside)
        } else {
            None
        }
    }

    fn go(&mut self, next: Presence) {
        self.presence = next;
        self.resting = Duration::ZERO;
        self.turned = false;
        if self.presence.goal() == Goal::Out && self.presence.reveal() >= 2.0 {
            self.playing = Some(Playing::new(self.shown, Sheet::Arrive));
            self.tuned = self.topics.contains(&Act::Music);
            self.rest();
        }
    }

    /// Lives on in one place. Nothing ever starts in the middle of something else: that is first
    /// brought to an end, quickly. Returns whether it still needs to stay for that.
    fn stay(&mut self, place: Place, leaving: bool, elapsed: Duration) -> bool {
        if self.playing.is_some() {
            self.play(leaving, elapsed);
            return true;
        }
        let changing = self.shown != self.mood;
        if place == Place::Hidden && self.reading != self.may_read() {
            self.tapping = None;
            let sheet = if self.reading {
                Sheet::ReadEnd
            } else {
                Sheet::ReadBegin
            };
            self.playing = Some(Playing::new(self.shown, sheet));
            return true;
        }
        if place == Place::Hidden {
            // On the way out already, it shows the change where it can be seen
            if changing && !self.is_visible() {
                self.tapping = None;
                self.change(Sheet::HintEnter, Sheet::HintLeave);
            }
            return false;
        }
        self.next_fidget = self.next_fidget.saturating_sub(elapsed);
        self.next_game = self.next_game.saturating_sub(elapsed);
        let turning = leaving && place == Place::Outside && !self.turned;
        // Only from the ground can it walk off or change its mood
        let grounded = !self.held || leaving || changing;
        let lifting = place == Place::Outside && self.aloft == grounded;
        let idea = if place != Place::Outside || leaving || self.held || self.aloft {
            None
        } else if self.wanted.is_some()
            || self.chatting != Chatting::Quiet
            || self.in_thought
            || self.encore.is_some()
        {
            self.wanted.or_else(|| self.chat_idea())
        } else if self.is_settled(place) {
            self.idea()
        } else {
            None
        };
        // Nobody waits for the thought any more
        let dropped = self.in_thought && self.chatting == Chatting::Quiet;
        // Not every mood has the drawings
        let talk = self.is_whispering().then_some(Sheet::PeekTalk);
        let herald = self
            .herald
            .or(talk)
            .filter(|&sheet| place == Place::Peeking && !frames(self.shown, sheet).is_empty());
        if !(leaving || changing || dropped || lifting || idea.is_some() || herald.is_some()) {
            self.resting = self.resting.saturating_add(elapsed);
            return false;
        }
        if self.turned {
            return false;
        }
        if !self.settle(place, elapsed) {
            return true;
        }
        if self.asleep && (leaving || changing || lifting) {
            self.wanted = None;
            self.act(Act::Wake);
        } else if self.in_thought && (leaving || changing || dropped || lifting) {
            // The cloud shrinks the way it grew
            self.in_thought = false;
            let mut ponder = Playing::new(self.shown, Sheet::Act(Act::Ponder));
            ponder.time = ponder.length() - FRAME_TIME;
            self.playing = Some(ponder);
        } else if lifting && self.aloft {
            if self.carry.calm_down() {
                self.playing = Some(Playing::new(self.shown, Sheet::PutDown));
            }
        } else if lifting {
            self.wanted = None;
            self.carry = Carry::default();
            self.playing = Some(Playing::new(self.shown, Sheet::PickUp));
        } else if turning {
            self.playing = Some(Playing::new(self.shown, Sheet::Turn));
        } else if leaving {
            return false;
        } else if changing {
            if place == Place::Peeking {
                self.change(Sheet::PeekEnter, Sheet::PeekLeave);
            } else {
                self.change(Sheet::Enter, Sheet::Leave);
            }
        } else if let Some(act) = idea {
            self.wanted = None;
            if self.chatting == Chatting::Quiet {
                self.encore = None;
            }
            // It may have been wanted in another mood, and not every mood has the drawings
            if !frames(self.shown, Sheet::Act(act)).is_empty() {
                self.act(act);
            }
        } else if let Some(sheet) = herald {
            self.herald = None;
            self.playing = Some(Playing::new(self.shown, sheet));
        }
        true
    }

    /// One mood ends before another begins.
    fn change(&mut self, enter: Sheet, leave: Sheet) {
        self.playing = Some(if self.shown == Mood::Calm {
            Playing::new(self.mood, enter)
        } else {
            Playing::new(self.shown, leave)
        });
    }

    /// How far the loop it rests in has come, and how long one round takes.
    fn round(&self, place: Place) -> (Duration, Duration) {
        let count = match self.loop_sheet(place) {
            Sheet::Held => SWING,
            Sheet::Peek => (frames(self.shown, Sheet::Peek).len() - PEEK_LOOP) as u32,
            sheet => frames(self.shown, sheet).len() as u32,
        };
        let length = FRAME_TIME * count;
        let time = self.resting.as_nanos() % length.as_nanos();
        (Duration::from_nanos(time as u64), length)
    }

    fn is_settled(&self, place: Place) -> bool {
        self.round(place).0 < FRAME_TIME
    }

    /// Brings the loop it rests in to its first frame, the shorter way around.
    fn settle(&mut self, place: Place, elapsed: Duration) -> bool {
        // Only once that frame has been seen
        if self.is_settled(place) {
            return true;
        }
        let (time, length) = self.round(place);
        let step = elapsed * HURRY;
        self.resting = if time < length / 2 {
            time.saturating_sub(step)
        } else {
            // Not past the end, where the next round would begin
            (time + step).min(length)
        };
        false
    }

    fn loop_sheet(&self, place: Place) -> Sheet {
        match place {
            Place::Hidden => Sheet::Hint,
            Place::Peeking => Sheet::Peek,
            Place::Outside if self.aloft => Sheet::Held,
            Place::Outside if self.asleep => Sheet::Sleep,
            Place::Outside if self.in_thought => Sheet::Act(Act::Think),
            Place::Outside => Sheet::Idle,
        }
    }

    fn play(&mut self, leaving: bool, elapsed: Duration) {
        let Some(mut playing) = self.playing else {
            return;
        };
        let length = playing.length();
        let changing = self.shown != self.mood;
        let (hurried, back) = match playing.sheet {
            // Changing its mind on the way to a mood leads back the same way
            Sheet::Enter | Sheet::PeekEnter | Sheet::HintEnter => {
                let wrong = playing.mood != self.mood;
                (leaving || wrong || self.held, wrong)
            }
            Sheet::Leave | Sheet::PeekLeave | Sheet::HintLeave => {
                let wrong = playing.mood == self.mood;
                (leaving || wrong || self.held, wrong)
            }
            Sheet::Turn | Sheet::Arrive => (false, false),
            Sheet::ReadBegin => (!self.may_read(), true),
            Sheet::ReadLines | Sheet::ReadPage | Sheet::ReadGiggle => {
                (!self.may_read(), playing.time < length / 2)
            }
            // At its leisure if nobody is there
            Sheet::ReadEnd => (self.is_visible() || changing, false),
            Sheet::PickUp => (!self.held || leaving || changing, playing.time < length / 2),
            Sheet::PutDown => {
                let again = self.held && !leaving && !changing;
                (leaving || again, again && playing.time < length / 2)
            }
            Sheet::Act(Act::Ponder) => {
                let dropped = leaving || changing || self.held || self.chatting == Chatting::Quiet;
                (dropped || !self.chatting.is_thinking(), dropped)
            }
            sheet => {
                // Nobody falls asleep in a hurry, and waking up cannot be taken back
                let back = match sheet {
                    Sheet::Act(Act::Doze) => true,
                    // The cloud of these is there only at the beginning
                    Sheet::Act(Act::Wake | Act::Found | Act::GiveUp) => false,
                    _ => playing.time < length / 2,
                };
                let asked = self.chatting == Chatting::Thinking;
                let hushed = self.chatting == Chatting::Quiet
                    && matches!(sheet, Sheet::Act(Act::Talk | Act::TalkPaw));
                let waiting = self.wanted.is_some() || asked || hushed || self.held;
                let unheard = sheet == Sheet::PeekTalk && !self.is_whispering();
                (leaving || changing || waiting || unheard, back)
            }
        };
        let before = playing.frame();
        let last = length - playing.sheet.frame_time();
        playing.time = if !hurried {
            playing.time + elapsed
        } else {
            let speed = (length.as_millis() / 2).div_ceil(PATIENCE.as_millis()) as u32;
            let step = elapsed * speed.max(HURRY);
            if back {
                // Neither end is skipped
                if before == 0 {
                    Duration::ZERO
                } else {
                    playing
                        .time
                        .saturating_sub(step)
                        .max(Duration::from_nanos(1))
                }
            } else if playing.time < last {
                (playing.time + step).min(last)
            } else {
                length
            }
        };
        if !hurried && let Sheet::Act(act) = playing.sheet {
            let now = playing.frame();
            let line = act
                .later()
                .iter()
                .find(|(at, _)| before < *at && *at <= now);
            if let Some(&(_, line)) = line {
                self.aside = Some((
                    Text::new(line),
                    SAY_FOR.max(length.saturating_sub(playing.time)),
                ));
            }
        }
        self.playing = Some(playing);
        let undone = hurried && back && playing.time.is_zero();
        if !undone && playing.time < length {
            return;
        }
        self.playing = None;
        // What follows starts from its first frame
        self.resting = Duration::ZERO;
        if undone {
            return;
        }
        match playing.sheet {
            Sheet::Enter | Sheet::PeekEnter | Sheet::HintEnter => self.shown = playing.mood,
            Sheet::Leave | Sheet::PeekLeave | Sheet::HintLeave => self.shown = Mood::Calm,
            Sheet::Turn => self.turned = true,
            Sheet::ReadBegin => self.reading = true,
            Sheet::ReadEnd => self.reading = false,
            Sheet::PickUp => self.aloft = true,
            Sheet::PutDown => {
                self.aloft = false;
                self.rest();
            }
            Sheet::Act(Act::Doze) => {
                self.asleep = true;
                self.rest();
            }
            Sheet::Act(Act::Ponder) => self.in_thought = true,
            Sheet::Act(act) if STAGES.contains(&act) => {
                self.plant.grow(self.outside.today);
                if let Some(shells) = &mut self.shells {
                    shells.water(act);
                }
            }
            Sheet::Act(Act::Shell) => {
                if let Some(shells) = &mut self.shells {
                    shells.bring(self.outside.today);
                }
            }
            Sheet::Act(Act::Talk | Act::TalkPaw) if self.chatting == Chatting::Answered(0) => {
                // The encore is still to come
                self.chatting = Chatting::Quiet;
            }
            _ => {}
        }
    }

    /// What comes to its mind, if it is time.
    fn idea(&mut self) -> Option<Act> {
        if self.shown != self.mood {
            // The change of mood comes first, and the idea would be lost
            return None;
        }
        let wave = Sheet::Act(Act::Wave);
        if let Some(waves @ 1..) = self.rings
            && !self.asleep
            && !frames(self.shown, wave).is_empty()
        {
            self.rings = Some(waves - 1);
            return Some(Act::Wave);
        }
        if self.attentive {
            return None;
        }
        let due = self.next_fidget.is_zero();
        if self.asleep {
            return due.then_some(Act::Dream);
        }
        let news = self.news.map(|(_, act)| act).or(self.promised);
        if self.mood == Mood::Calm && news.is_some() {
            return news;
        }
        if self.mood == Mood::Calm && self.stretches == Some(true) {
            self.stretches = Some(false);
            return Some(Act::Stretch);
        }
        if self.mood == Mood::Calm && self.finds_shells() {
            return Some(Act::Shell);
        }
        if self.mood == Mood::Calm && std::mem::take(&mut self.tuned) {
            return Some(Act::Music);
        }
        let bedtime = self.settings.sleep.after();
        let bedtime = bedtime.filter(|_| self.mood == Mood::Calm);
        if bedtime.is_some_and(|b| self.undisturbed >= b) {
            return Some(Act::Doze);
        }
        let sleepy = bedtime.is_some_and(|b| self.undisturbed + SLEEPY_FOR >= b);
        if self.next_game.is_zero()
            && !sleepy
            && let Some(game) =
                self.games
                    .pick(self.mood, self.outside, &self.plant, &mut self.dice)
        {
            self.next_game = self.between(GAME_EVERY);
            return Some(game);
        }
        if !due {
            return None;
        }
        if sleepy {
            return self.dice.pick(SLEEPY, self.last_act);
        }
        let mut options = fidgets(self.mood).to_vec();
        if self.mood == Mood::Calm {
            for &act in self.weather.iter().chain(&self.topics) {
                let often = if act == Act::Music { 6 } else { 2 };
                options.extend(std::iter::repeat_n(act, often));
            }
        }
        self.dice.pick(&options, self.last_act)
    }

    /// Something moves too fast for the slow pace that is enough for standing still.
    pub fn is_lively(&self) -> bool {
        let turning = self.is_playing(Sheet::Arrive) || self.is_playing(Sheet::Turn);
        let hurried = self.chatting.is_thinking() != self.in_thought;
        let lifting = self.held != self.aloft && self.is_out();
        let plays_hidden = !self.is_visible()
            && self
                .playing
                .is_some_and(|p| matches!(p.sheet, Sheet::Corner(_)) || p.sheet.is_reading());
        if plays_hidden && self.shown == self.mood {
            return false;
        }
        turning
            || hurried
            || lifting
            || self.wanted.is_some()
            || self.shown != self.mood
            || !self.is_out()
    }

    pub fn is_trigger_shown(&self) -> bool {
        self.trigger.is_shown()
    }

    pub fn is_visible(&self) -> bool {
        self.presence.reveal() > 0.0 || self.presence.goal() != Goal::Hidden
    }

    /// Fast asleep and nobody there, so what is around it may rest too. The pointer does not wake it,
    /// but whoever moves it over the panel wants to read that.
    pub fn is_at_rest(&self) -> bool {
        self.asleep && self.is_out() && self.unpointed >= READS_FOR
    }

    /// False when nothing moves until the next input, so the caller can stop its timer.
    pub fn needs_ticks(&self) -> bool {
        self.is_visible()
            || !self.trigger.is_idle()
            || self.tapping.is_some()
            || self.playing.is_some()
            || self.shown != self.mood
            || self.reading != self.may_read()
    }

    pub fn sprite(&self) -> Sprite {
        let mood = self.shown;
        if let Some(playing) = self.playing {
            let (x, y) = playing.sheet.position();
            return Sprite {
                mood: playing.mood,
                sheet: playing.sheet,
                frame: playing.frame(),
                x,
                y,
                mirrored: false,
            };
        }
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

        if self.reading {
            let sheet = Sheet::ReadLines;
            let (x, y) = sheet.position();
            return Sprite {
                mood,
                sheet,
                frame: 0,
                x,
                y,
                mirrored: false,
            };
        }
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
            let sheet = self.loop_sheet(Place::Outside);
            let frame = if self.turned {
                return Sprite {
                    mood,
                    sheet: Sheet::Walk,
                    frame: 0,
                    x: OUT_X,
                    y: POSE_TOP,
                    mirrored: false,
                };
            } else if sheet == Sheet::Held {
                self.carry
                    .frame((self.resting.as_millis() / FRAME_TIME.as_millis()) as usize)
            } else {
                let frame = looped(frames(mood, sheet).len());
                if self.is_at_rest() {
                    frame - frame % SKIP
                } else {
                    frame
                }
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
        let hat = self.settings.head.and_then(|hat| {
            let boxes = boxes(hat, sprite.mood, sprite.sheet, sprite.mirrored);
            let [x, y, w, h] = boxes.get(sprite.frame)?.map(i32::from);
            Some((x, y, w, h))
        });
        let mut rects: Vec<Rect> = sprite
            .shapes()
            .iter()
            .copied()
            .chain(hat)
            .map(|(x, y, w, h)| {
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
    use crate::acts::{SHOWS, games};
    use crate::settings::Wear;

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

    #[test]
    fn makes_room_for_itself_before_it_comes_out() {
        let mut pet = Pet::default();
        pet.set_tagged(true);
        assert!(pet.is_tag_shown());
        pet.invite();
        assert!(!pet.is_tag_shown());
        run(&mut pet, 256);
        assert_eq!(pet.sprite().sheet, Sheet::Peek);
        assert_eq!(pet.sprite().frame, PEEK_HINT, "still waits");
        run(&mut pet, 2500);
        assert!(pet.is_out());
        pet.close();
        run(&mut pet, 400);
        assert!(!pet.is_tag_shown(), "still walks off");
        run(&mut pet, 2500);
        assert!(!pet.is_visible() && pet.is_tag_shown());

        // While it only looks around the edge there is room for both
        let mut pet = peeking();
        pet.set_tagged(true);
        assert!(pet.is_tag_shown());
        pet.click();
        run(&mut pet, 256);
        assert_eq!(pet.sprite().sheet, Sheet::Peek);
        run(&mut pet, 2500);
        assert!(pet.is_out());
    }

    #[test]
    fn looks_around_the_edge_until_somebody_answers() {
        let ringing = |mut pet: Pet| {
            pet.ring();
            for _ in 0..4000 {
                pet.tick(FRAME);
                valid(&pet);
                assert!(!pet.is_called_out());
            }
            assert!(pet.is_whispering() && pet.is_calling());
            soon(&mut pet, Sheet::PeekTalk);
            pet
        };
        let mut pet = ringing(Pet::default());
        pet.call(Act::Done);
        assert!(pet.is_whispering(), "news has to wait");
        pet.stop_ringing();
        run(&mut pet, 3000);
        assert!(!pet.is_visible() && pet.is_trigger_shown() && !pet.needs_ticks());

        // On its way in when it begins
        let mut pet = out();
        pet.close();
        run(&mut pet, 100);
        let mut pet = ringing(pet);
        pet.click();
        run(&mut pet, 4000);
        assert!(pet.is_out() && !pet.is_playing(Sheet::Act(Act::Wave)));

        let mut hot = Pet::default();
        hot.feel(Mood::Hot, SECOND);
        hot.ring();
        run(&mut hot, 20_000);
        assert!(hot.is_whispering());
    }

    #[test]
    fn waves_when_something_rings_outside() {
        for attentive in [false, true] {
            let mut pet = out();
            pet.ring();
            pet.set_attentive(attentive);
            let mut waved = 0;
            let mut before = None;
            for _ in 0..1000 {
                pet.tick(FRAME);
                valid(&pet);
                let now = Some(pet.sprite().sheet);
                if now != before && now == Some(Sheet::Act(Act::Wave)) {
                    waved += 1;
                }
                before = now;
                assert_eq!(pet.aside(), None, "the bubble says what rings");
            }
            assert!(pet.is_out());
            assert!(waved >= 1);
            assert_eq!(pet.rings, Some(0));
        }
    }

    #[test]
    fn waves_no_more_once_it_was_heard() {
        let mut pet = out();
        pet.ring();
        pet.stop_ringing();
        run(&mut pet, 4000);
        assert!(!pet.is_playing(Sheet::Act(Act::Wave)));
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
                (Arrive, false),
                (Idle, false),
                (Turn, false),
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

    /// Lets it finish what it is doing, which must not take long.
    fn soon(pet: &mut Pet, sheet: Sheet) {
        for _ in 0..700 / 16 {
            if pet.sprite().sheet == sheet {
                return;
            }
            valid(pet);
            pet.tick(FRAME);
        }
        panic!("{:?} instead of {sheet:?}", pet.sprite());
    }

    fn soon_acts(pet: &mut Pet) -> Act {
        let before = pet.sprite();
        for _ in 0..700 / 16 {
            pet.tick(FRAME);
            let now = pet.sprite();
            if let Sheet::Act(act) = now.sheet
                && (now.sheet != before.sheet || now.frame < before.frame)
                && pet.wanted.is_none()
            {
                return act;
            }
        }
        panic!("{:?} does not react", pet.sprite());
    }

    /// Plays the animation that `feel` starts and returns its frames.
    fn play(pet: &mut Pet, mood: Mood, sheet: Sheet) -> Vec<usize> {
        let mut seen = Vec::new();
        pet.feel(mood, SECOND);
        soon(pet, sheet);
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
            if let Sheet::Act(act) = sheet {
                for (at, _) in act.later() {
                    assert!(*at < frames(mood, sheet).len());
                }
            }
        }
        for mood in SHEETS.map(|(mood, _)| mood) {
            let acts = reactions(mood).iter().chain(fidgets(mood)).copied();
            let games = games().filter(|_| mood == Mood::Calm);
            for act in acts.chain(games) {
                let count = frames(mood, Sheet::Act(act)).len();
                assert!(count > 1, "{mood:?} {act:?}");
            }
            assert_eq!(frames(mood, Sheet::Held).len(), crate::carry::FRAMES);
            for sheet in [
                Sheet::Hint,
                Sheet::Peek,
                Sheet::Walk,
                Sheet::Idle,
                Sheet::PickUp,
                Sheet::PutDown,
            ] {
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

    /// Runs until it has done all it was about to, and returns the sheets it went through.
    fn sheets(pet: &mut Pet, ms: u64) -> Vec<Sheet> {
        let mut seen = vec![pet.sprite().sheet];
        for _ in 0..ms / 16 {
            pet.tick(FRAME);
            valid(pet);
            if seen.last() != Some(&pet.sprite().sheet) {
                seen.push(pet.sprite().sheet);
            }
        }
        seen
    }

    #[test]
    fn is_carried_and_put_down() {
        for mood in [Mood::Calm, Mood::Hot] {
            let mut pet = out();
            pet.feel(mood, SECOND);
            run(&mut pet, 4000);
            assert!(pet.grab() && pet.is_held());
            assert_eq!(
                sheets(&mut pet, 30_000),
                [Sheet::Idle, Sheet::PickUp, Sheet::Held],
                "it does nothing by itself in the hand"
            );
            for _ in 0..40 {
                pet.carry(5.0);
                pet.tick(FRAME);
                valid(&pet);
            }
            let fast = pet.sprite().frame;
            assert!(fast >= crate::carry::FRAMES - SWING as usize, "{fast}");
            pet.let_go();
            let seen = sheets(&mut pet, 1700);
            assert_eq!(seen, [Sheet::Held, Sheet::PutDown, Sheet::Idle]);
        }
    }

    #[test]
    fn finishes_what_it_does_before_it_is_lifted() {
        let mut pet = out();
        pet.act(Act::Game);
        run(&mut pet, 3000);
        assert!(pet.grab());
        let seen = sheets(&mut pet, 1500);
        assert_eq!(seen.first(), Some(&Sheet::Act(Act::Game)));
        assert_eq!(seen[seen.len() - 2..], [Sheet::PickUp, Sheet::Held]);
    }

    #[test]
    fn wakes_up_in_the_hand() {
        let mut pet = out();
        pet.asleep = true;
        assert!(pet.grab());
        let seen = sheets(&mut pet, 4000);
        assert!(seen.contains(&Sheet::Act(Act::Wake)), "{seen:?}");
        assert_eq!(seen.last(), Some(&Sheet::Held));
        assert!(!pet.asleep);
    }

    #[test]
    fn a_short_grip_ends_on_the_ground() {
        for held in (0..40).map(|ticks| ticks * 16) {
            let mut pet = out();
            run(&mut pet, 500);
            assert!(pet.grab());
            run(&mut pet, held);
            pet.let_go();
            run(&mut pet, 2500);
            assert!(!pet.aloft && !pet.is_held(), "{held}");
            // And once more while it is still being put down
            assert!(pet.grab());
            run(&mut pet, 1000);
            pet.let_go();
            run(&mut pet, held);
            assert!(pet.grab());
            run(&mut pet, 2500);
            assert_eq!(pet.sprite().sheet, Sheet::Held, "{held}");
        }
    }

    #[test]
    fn is_put_down_before_it_changes_its_mood_or_leaves() {
        let mut pet = out();
        pet.grab();
        run(&mut pet, 2000);
        pet.feel(Mood::Hot, SECOND);
        let seen = sheets(&mut pet, 6000);
        let way = [
            Sheet::Held,
            Sheet::PutDown,
            Sheet::Idle,
            Sheet::Enter,
            Sheet::Idle,
            Sheet::PickUp,
            Sheet::Held,
        ];
        assert_eq!(
            seen.iter()
                .filter(|s| **s != Sheet::Idle)
                .collect::<Vec<_>>(),
            way.iter()
                .filter(|s| **s != Sheet::Idle)
                .collect::<Vec<_>>()
        );
        pet.close();
        let seen = sheets(&mut pet, 6000);
        assert!(!pet.is_held() && !pet.is_visible());
        let at = |sheet| seen.iter().position(|s| *s == sheet).unwrap();
        assert!(at(Sheet::PutDown) < at(Sheet::Walk), "{seen:?}");
    }

    #[test]
    fn stays_at_the_edge_as_long_as_it_is_held() {
        let mut pet = Pet::default();
        assert!(!pet.grab(), "nobody is there");
        pet.call(Act::Done);
        run(&mut pet, 100);
        assert!(!pet.grab(), "it is on its way");
        pet = peeking();
        assert!(pet.grab());
        pet.set_hovered(false);
        assert_eq!(sheets(&mut pet, 5000), [Sheet::Peek]);
        pet.let_go();
        run(&mut pet, 3000);
        assert!(!pet.is_visible());
    }

    #[test]
    fn plays_at_the_edge_now_and_then_without_taking_a_click() {
        let mut pet = Pet::new(3);
        let mut seen = Vec::new();
        for _ in 0..200 {
            if pet.tap() {
                pet.play_hidden();
                assert!(!pet.is_lively(), "ten pictures a second are enough");
                assert_ne!(seen.last(), pet.last_corner.as_ref());
                seen.extend(pet.last_corner);
            }
            assert!(pet.needs_ticks());
            while pet.needs_ticks() {
                assert!(pet.shape().is_empty() && !pet.is_visible());
                valid(&pet);
                pet.tick(FRAME);
            }
            assert_eq!(pet.sprite().sheet, Sheet::Hint);
        }
        assert!((60..=100).contains(&seen.len()), "{}", seen.len());
        assert!(Corner::ALL.iter().all(|corner| seen.contains(corner)));
    }

    #[test]
    fn plays_no_hidden_game_when_there_is_something_else() {
        let quiet = |change: fn(&mut Pet)| {
            let mut pet = Pet::default();
            change(&mut pet);
            run(&mut pet, 12_000);
            (0..30).all(|_| {
                let wants = pet.tap();
                pet.tapping = None;
                pet.play_hidden();
                !wants && pet.playing.is_none()
            })
        };
        assert!(!quiet(|_| {}));
        assert!(quiet(|pet| pet.settings.plays_hidden = false));
        assert!(quiet(|pet| pet.set_tagged(true)));
        assert!(quiet(|pet| pet.feel(Mood::Hot, SECOND)));
    }

    #[test]
    fn ends_the_hidden_game_soon_when_somebody_comes() {
        for after in (0..7000).step_by(400) {
            for corner in Corner::ALL {
                let mut pet = Pet {
                    playing: Some(Playing::new(Mood::Calm, Sheet::Corner(corner))),
                    ..Pet::default()
                };
                run(&mut pet, after);
                pet.invite();
                run(&mut pet, 700);
                assert_eq!(pet.sprite().sheet, Sheet::Peek, "{corner:?} {after}");
            }
        }
    }

    fn reading() -> Pet {
        let mut pet = Pet::new(5);
        pet.set_tagged(true);
        pet.set_accompanying(true);
        assert!(pet.needs_ticks());
        while pet.needs_ticks() {
            pet.tick(FRAME);
            assert!(!pet.is_lively() || !pet.needs_ticks());
        }
        assert_eq!(pet.sprite().sheet, Sheet::ReadLines);
        pet
    }

    #[test]
    fn reads_at_the_edge_while_the_user_focuses() {
        let mut pet = reading();
        let mut seen = Vec::new();
        for _ in 0..300 {
            assert!(pet.next_tap(0.0) >= READ_EVERY.0 && pet.next_tap(1.0) <= READ_EVERY.1);
            assert!(!pet.tap(), "it has something to do already");
            seen.push(pet.sprite().sheet);
            while pet.needs_ticks() {
                assert!(pet.shape().is_empty() && !pet.is_visible());
                valid(&pet);
                pet.tick(FRAME);
            }
            assert_eq!(
                (pet.sprite().sheet, pet.sprite().frame),
                (Sheet::ReadLines, 0)
            );
        }
        let count = |sheet| seen.iter().filter(|s| **s == sheet).count();
        assert_eq!(count(Sheet::ReadPage), 100);
        assert!((8..40).contains(&count(Sheet::ReadGiggle)), "{seen:?}");
        // Over, or a pause
        pet.set_accompanying(false);
        assert_eq!(sheets(&mut pet, 3000).last(), Some(&Sheet::Hint));
        assert!(!pet.needs_ticks() && pet.next_tap(0.0) > READ_EVERY.1);
    }

    #[test]
    fn takes_the_book_away_before_anything_else() {
        type Change = fn(&mut Pet);
        let changes: [(Change, Sheet); 5] = [
            (Pet::invite, Sheet::Peek),
            (Pet::ring, Sheet::Peek),
            (|pet| pet.feel(Mood::Hot, SECOND), Sheet::HintEnter),
            (|pet| pet.settings.plays_hidden = false, Sheet::Hint),
            (|pet| pet.set_accompanying(false), Sheet::Hint),
        ];
        for (change, then) in changes {
            for after in (0..5000).step_by(300) {
                let mut pet = reading();
                pet.settings.shows_heat = false;
                pet.tap();
                run(&mut pet, after);
                change(&mut pet);
                let seen = sheets(&mut pet, 4000);
                let end = seen.iter().position(|s| *s == Sheet::ReadEnd).unwrap();
                let rest = &seen[end + 1..];
                assert!(rest.contains(&then), "{after} {seen:?}");
                assert!(!rest.iter().any(|s| s.is_reading()), "{after} {seen:?}");
            }
        }
    }

    #[test]
    fn puts_the_book_away_soon_when_somebody_comes_and_reads_on_afterwards() {
        for after in (0..5000).step_by(300) {
            let mut pet = reading();
            pet.tap();
            run(&mut pet, after);
            pet.invite();
            let mut waits = 0;
            while pet.sprite().sheet != Sheet::Peek {
                pet.tick(FRAME);
                waits += 16;
            }
            assert!(waits <= 1100, "{after}: {waits}");
            run(&mut pet, 3000);
            assert!(pet.is_out());
            pet.close();
            run(&mut pet, 9000);
            assert!(pet.reading && !pet.is_visible());
        }
        // Somebody comes while it still fetches the book
        for after in (0..2700).step_by(300) {
            let mut pet = Pet::default();
            pet.set_accompanying(true);
            run(&mut pet, after);
            pet.invite();
            let mut waits = 0;
            while pet.sprite().sheet != Sheet::Peek {
                pet.tick(FRAME);
                waits += 16;
            }
            assert!(waits <= 1100, "{after}: {waits}");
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
    fn a_change_of_mind_goes_back_the_same_way() {
        let mut pet = out();
        pet.feel(Mood::Hot, SECOND);
        soon(&mut pet, Sheet::Enter);
        run(&mut pet, 500);
        let reached = pet.sprite().frame;
        pet.feel(Mood::Calm, SECOND);
        while pet.sprite().sheet == Sheet::Enter {
            assert!(pet.sprite().frame <= reached);
            pet.tick(FRAME);
        }
        assert_eq!(
            (pet.sprite().mood, pet.sprite().sheet),
            (Mood::Calm, Sheet::Idle)
        );
    }

    /// One and the same pose may be left or entered only where animations meet.
    fn is_joint(sprite: Sprite) -> bool {
        let last = frames(sprite.mood, sprite.sheet).len() - 1;
        let near = |frame: usize| sprite.frame.abs_diff(frame) <= 1;
        match sprite.sheet {
            Sheet::Walk | Sheet::Hint => true,
            Sheet::Peek => sprite.frame <= PEEK_LOOP + 1 || near(last),
            // Hanging still, after any of its swings
            Sheet::Held => sprite.frame <= 24 && sprite.frame.is_multiple_of(SWING as usize),
            _ => near(0) || near(last),
        }
    }

    fn has_cloud(sprite: Sprite) -> bool {
        match sprite.sheet {
            Sheet::Act(Act::Think) => true,
            Sheet::Act(Act::Ponder) => sprite.frame >= 4,
            Sheet::Act(Act::Found) => sprite.frame < 2,
            Sheet::Act(Act::GiveUp) => sprite.frame < 7,
            _ => false,
        }
    }

    /// The acts it goes through until it stands still, or for the given time.
    fn acts(pet: &mut Pet, ms: u64) -> Vec<Act> {
        let mut seen = Vec::new();
        for _ in 0..ms / 16 {
            pet.tick(FRAME);
            if let Sheet::Act(act) = pet.sprite().sheet
                && seen.last() != Some(&act)
            {
                seen.push(act);
            }
        }
        seen
    }

    #[test]
    fn thinks_until_there_is_an_answer_and_then_says_it() {
        for mood in [Mood::Calm, Mood::Hot] {
            let mut pet = out();
            pet.set_attentive(true);
            pet.feel(mood, SECOND);
            run(&mut pet, 3000);
            pet.set_thinking(true);
            assert_eq!(acts(&mut pet, 30_000), [Act::Ponder, Act::Think]);
            // Clicks do not make it forget the question
            pet.click();
            run(&mut pet, 500);
            assert_eq!(pet.sprite().sheet, Sheet::Act(Act::Think));
            pet.answer(Some(200));
            let said = [
                Act::Think,
                Act::Found,
                Act::TalkPaw,
                Act::Talk,
                Act::TalkPaw,
            ];
            assert_eq!(acts(&mut pet, 12_000), said);
            assert_eq!(pet.sprite().sheet, Sheet::Idle);

            // A short answer is one sentence
            pet.set_thinking(true);
            run(&mut pet, 2000);
            pet.answer(Some(20));
            assert_eq!(acts(&mut pet, 6000), [Act::Think, Act::Found, Act::TalkPaw]);
        }
    }

    fn answered(act: Act) -> Pet {
        let mut pet = out();
        pet.set_attentive(true);
        pet.set_thinking(true);
        run(&mut pet, 2000);
        pet.answer(Some(20));
        pet.perform(act);
        pet
    }

    #[test]
    fn does_what_it_was_asked_for_once_it_has_answered() {
        for &(name, act) in SHOWS {
            let mut pet = answered(act);
            let mut seen = acts(&mut pet, 40_000);
            if act == Act::BlocksFall && seen.last() == Some(&Act::BlocksStand) {
                *seen.last_mut().unwrap() = act;
            }
            assert_eq!(seen, [Act::Think, Act::Found, Act::TalkPaw, act], "{name}");
            assert_eq!(
                pet.sprite().sheet,
                Sheet::Idle,
                "{name} ends, and comes once"
            );
        }
    }

    #[test]
    fn drops_what_it_was_asked_for_when_something_else_happens() {
        let interruptions: [fn(&mut Pet); 4] = [
            |pet| pet.click(),
            |pet| pet.set_thinking(true),
            |pet| pet.hush(),
            |pet| pet.feel(Mood::Hot, SECOND),
        ];
        for (number, interrupt) in interruptions.into_iter().enumerate() {
            let mut pet = answered(Act::Telescope);
            while !pet.is_playing(Sheet::Act(Act::TalkPaw)) {
                pet.tick(FRAME);
            }
            interrupt(&mut pet);
            let seen = acts(&mut pet, 8000);
            assert!(!seen.contains(&Act::Telescope), "{number}: {seen:?}");
        }
        // Another question cuts it short
        let mut pet = answered(Act::Telescope);
        while !pet.is_playing(Sheet::Act(Act::Telescope)) {
            pet.tick(FRAME);
        }
        run(&mut pet, 1000);
        pet.set_thinking(true);
        soon(&mut pet, Sheet::Act(Act::Ponder));
    }

    #[test]
    fn performs_only_with_an_answer_and_never_in_the_heat() {
        let mut pet = out();
        pet.set_attentive(true);
        pet.perform(Act::Chase);
        assert_eq!(acts(&mut pet, 5000), []);
        pet.feel(Mood::Hot, SECOND);
        run(&mut pet, 3000);
        assert!(!pet.may_perform());
        pet.set_thinking(true);
        run(&mut pet, 2000);
        pet.answer(Some(20));
        pet.perform(Act::Chase);
        assert_eq!(acts(&mut pet, 6000), [Act::Think, Act::Found, Act::TalkPaw]);
    }

    #[test]
    fn gives_up_without_an_answer_even_if_it_had_no_time_to_think() {
        let mut pet = out();
        pet.set_attentive(true);
        pet.set_thinking(true);
        pet.answer(None);
        let seen = acts(&mut pet, 6000);
        assert!(
            seen.ends_with(&[Act::Ponder, Act::Think, Act::GiveUp])
                || seen.ends_with(&[Act::Ponder, Act::GiveUp]),
            "{seen:?}"
        );
        assert_eq!(pet.sprite().sheet, Sheet::Idle);
        // An answer to nothing is none
        pet.answer(Some(100));
        assert_eq!(acts(&mut pet, 3000), []);
    }

    #[test]
    fn news_takes_the_place_of_a_whisper() {
        let whispering = || {
            let mut pet = Pet::default();
            assert!(pet.whisper() && !pet.is_trigger_shown());
            run(&mut pet, 1000);
            assert!(pet.is_whispering());
            soon(&mut pet, Sheet::PeekTalk);
            run(&mut pet, 5000);
            soon(&mut pet, Sheet::PeekTalk);
            pet
        };
        let mut pet = whispering();
        pet.call(Act::Done);
        assert!(!pet.is_whispering());
        soon(&mut pet, Sheet::PeekDone);
        let mut pet = whispering();
        pet.feel(Mood::Hot, SECOND);
        assert!(!pet.is_whispering());
        assert!(!pet.whisper(), "not while it is hot");
        let mut pet = whispering();
        pet.click();
        run(&mut pet, 2000);
        assert!(pet.is_out() && !pet.whisper());
        let mut pet = whispering();
        run(&mut pet, 12_000);
        assert!(!pet.is_visible() && pet.is_trigger_shown() && !pet.needs_ticks());
    }

    #[test]
    fn thinks_of_something_to_say_by_itself() {
        let idle = || {
            let mut pet = out();
            while !pet.muse() {
                pet.tick(FRAME);
            }
            pet
        };
        let mut pet = idle();
        assert!(!pet.muse(), "one thing at a time");
        let mut seen = Vec::new();
        while !pet.take_idea() {
            seen.extend(acts(&mut pet, 16));
            assert!(seen.len() < 1000, "{seen:?}");
        }
        seen.dedup();
        assert_eq!(seen, [Act::Ponder, Act::Think, Act::Found]);
        assert!(!pet.take_idea());
        assert_eq!(acts(&mut pet, 5000), [Act::Found, Act::TalkPaw]);

        // Whatever comes in between, it has not thought of anything
        let interruptions: [fn(&mut Pet); 4] = [
            Pet::click,
            Pet::close,
            |pet| pet.set_attentive(true),
            |pet| pet.feel(Mood::Hot, SECOND),
        ];
        for interrupt in interruptions {
            let mut pet = idle();
            run(&mut pet, 200);
            interrupt(&mut pet);
            run(&mut pet, 6000);
            assert!(!pet.take_idea());
            assert_eq!(pet.chatting, Chatting::Quiet);
        }

        let mut asleep = out();
        asleep.asleep = true;
        assert!(!asleep.muse());
        assert!(!peeking().muse());
    }

    #[test]
    fn a_thought_or_an_answer_nobody_waits_for_ends_soon() {
        let thinking = || {
            let mut pet = out();
            pet.set_attentive(true);
            pet.set_thinking(true);
            run(&mut pet, 2500);
            pet
        };
        let mut pet = thinking();
        pet.set_thinking(false);
        soon(&mut pet, Sheet::Idle);

        let mut pet = thinking();
        pet.answer(Some(200));
        run(&mut pet, 2500);
        pet.hush();
        soon(&mut pet, Sheet::Idle);
        assert_eq!(acts(&mut pet, 3000), []);

        let mut pet = thinking();
        pet.close();
        soon(&mut pet, Sheet::Walk);
        run(&mut pet, 3000);
        assert!(!pet.is_visible() && !pet.needs_ticks());

        // The heat comes in between, and then it goes on thinking
        let mut pet = thinking();
        pet.feel(Mood::Hot, SECOND);
        run(&mut pet, 5000);
        let sprite = pet.sprite();
        assert_eq!(
            (sprite.mood, sprite.sheet),
            (Mood::Hot, Sheet::Act(Act::Think))
        );

        // A new question cuts the old answer short
        let mut pet = thinking();
        pet.answer(Some(200));
        run(&mut pet, 2500);
        pet.set_thinking(true);
        run(&mut pet, 1700);
        assert_eq!(pet.sprite().sheet, Sheet::Act(Act::Think));
    }

    #[test]
    fn can_be_woken_while_it_gets_hot() {
        // Falling asleep, about to sleep and fast asleep
        for before in [500, 2000, 4000, 20_000] {
            let mut pet = out();
            pet.undisturbed = Duration::from_secs(300);
            while !pet.is_playing(Sheet::Act(Act::Doze)) {
                pet.tick(FRAME);
            }
            run(&mut pet, before);
            pet.feel(Mood::Hot, SECOND);
            pet.rouse();
            for _ in 0..1000 {
                pet.tick(FRAME);
                valid(&pet);
            }
            assert!(!pet.asleep && pet.sprite().mood == Mood::Hot);
        }
    }

    #[test]
    fn nothing_ever_changes_at_once() {
        for seed in 0..40 {
            let mut pet = Pet::new(seed);
            let mut dice = Dice::new(seed + 1000);
            let mut last = pet.sprite();
            let mut next = Duration::ZERO;
            for _ in 0..200_000 / 16 {
                next = next.saturating_sub(FRAME);
                if next.is_zero() {
                    next = dice.between(FRAME, Duration::from_millis(2500));
                    match dice
                        .pick(
                            &[
                                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
                                19, 20, 21, 22, 23, 24,
                            ],
                            None,
                        )
                        .unwrap()
                    {
                        0 | 1 => pet.click(),
                        2 => pet.close(),
                        3 => pet.feel(Mood::Hot, Duration::from_secs(60)),
                        4 => pet.feel(Mood::Calm, Duration::from_secs(60)),
                        5 => pet.touch_edge(),
                        6 => pet.set_hovered(true),
                        7 => pet.undisturbed += Duration::from_secs(150),
                        9 | 10 => pet.set_thinking(pet.is_out()),
                        11 => pet.set_thinking(false),
                        12 => {
                            pet.answer(Some(200));
                            pet.perform(Act::Chase);
                        }
                        13 => pet.answer(None),
                        14 => pet.hush(),
                        15 => _ = pet.muse(),
                        16 => _ = pet.whisper(),
                        17 => pet.ring(),
                        18 => pet.stop_ringing(),
                        19 | 20 => _ = pet.grab(),
                        21 => pet.let_go(),
                        23 | 24 => pet.play_hidden(),
                        22 => pet.carry(dice.between(FRAME, SECOND).as_millis() as f32 - 500.0),
                        _ => pet.rouse(),
                    }
                }
                pet.tick(FRAME);
                valid(&pet);
                let now = pet.sprite();
                let place = format!("seed {seed}: {last:?} -> {now:?}");
                if (now.mood, now.sheet) != (last.mood, last.sheet) {
                    assert!(is_joint(last) && is_joint(now), "{place}");
                    assert_eq!(has_cloud(last), has_cloud(now), "{place}");
                }
                if now.mood != last.mood {
                    use Sheet::*;
                    let changes = |s| {
                        matches!(
                            s,
                            Enter | Leave | PeekEnter | PeekLeave | HintEnter | HintLeave
                        )
                    };
                    assert!(changes(last.sheet) || changes(now.sheet), "{place}");
                }
                last = now;
            }
        }
    }

    #[test]
    fn comes_out_by_itself_to_show_heat_but_not_all_the_time() {
        let mut pet = Pet::default();
        pet.feel(Mood::Hot, SECOND);
        assert!(pet.is_visible() && !pet.is_trigger_shown());
        // It comes as it was and turns red where it can be seen
        assert_eq!(
            (pet.sprite().mood, pet.sprite().sheet),
            (Mood::Calm, Sheet::Peek)
        );
        run(&mut pet, 1000);
        assert_eq!(pet.sprite().sheet, Sheet::PeekEnter);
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

        // It comes once more to shake the sweat off
        pet.feel(Mood::Calm, SECOND);
        run(&mut pet, 1000);
        assert_eq!(pet.sprite().sheet, Sheet::PeekLeave);
        run(&mut pet, 7000);
        assert!(!pet.is_visible() && !pet.needs_ticks());

        // Soon after, only the paws tell
        for (mood, sheet) in [
            (Mood::Hot, Sheet::HintEnter),
            (Mood::Calm, Sheet::HintLeave),
        ] {
            pet.feel(mood, SECOND);
            assert!(!pet.is_visible() && pet.needs_ticks());
            pet.tick(FRAME);
            assert_eq!(pet.sprite().sheet, sheet);
            run(&mut pet, 2000);
            assert!(!pet.needs_ticks());
            assert_eq!((pet.sprite().mood, pet.sprite().sheet), (mood, Sheet::Hint));
        }
        pet.feel(Mood::Hot, SHOW_PAUSE);
        assert!(pet.is_visible());
    }

    #[test]
    fn stays_hot_from_the_paws_all_the_way_out_and_back() {
        let mut pet = Pet::default();
        pet.feel(Mood::Hot, SECOND);
        pet.set_hovered(true);
        run(&mut pet, 3000);
        pet.click();
        let mut seen = Vec::new();
        for i in 0..500 {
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
        assert_eq!(seen, [Peek, Walk, Arrive, Idle, Turn, Walk, Peek, Hint]);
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
        for i in 0..30 {
            pet.click();
            let act = soon_acts(&mut pet);
            assert!(reactions(Mood::Calm).contains(&act));
            assert_ne!(Some(act), last);
            assert!(pet.is_out() && pet.aside().is_some());
            last = Some(act);
            // Every other time it is clicked again before it is done
            run(&mut pet, if i % 2 == 0 { 1000 } else { 4000 });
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
        soon(&mut pet, Sheet::Act(Act::Dizzy));
        for _ in 0..5 {
            assert_eq!(acting(&pet), Some(Act::Dizzy));
            pet.click();
            run(&mut pet, 200);
        }
        run(&mut pet, 4000);
        pet.click();
        assert_ne!(soon_acts(&mut pet), Act::Dizzy);
    }

    #[test]
    fn does_little_things_by_itself_but_rests_in_between() {
        let mut pet = out();
        let (mut acts, mut busy, mut last) = (Vec::new(), 0, None);
        let ticks = 600_000 / 16;
        for _ in 0..ticks {
            pet.rouse();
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
        assert!(busy < ticks / 2);
        let sat = acts
            .iter()
            .filter(|&&a| games().any(|game| game == a))
            .count();
        assert!((6..=12).contains(&sat), "{sat}");
    }

    #[test]
    fn the_plant_has_grown_only_once_it_was_seen() {
        let mut pet = out();
        pet.act(Act::Sprout);
        run(&mut pet, 1000);
        pet.feel(Mood::Hot, SECOND);
        soon(&mut pet, Sheet::Enter);
        assert_eq!(pet.plant(), Plant::default());
        pet.feel(Mood::Calm, SECOND);
        soon(&mut pet, Sheet::Idle);
        pet.act(Act::Sprout);
        run(&mut pet, 11_000);
        assert_eq!(pet.plant().next(), Act::Leaves);
        assert!(!pet.plant().is_thirsty(Outside::default().today));
    }

    const TODAY: Date = (2026, 12, 27);

    fn collecting() -> Pet {
        let mut pet = out();
        pet.set_shells(Some(Shells::default()));
        pet.look_outside(Outside {
            today: TODAY,
            ..Outside::default()
        });
        pet
    }

    /// It stands still for a moment before it does something by itself.
    fn begins(pet: &mut Pet, act: Act) {
        for _ in 0..3000 / 16 {
            pet.tick(FRAME);
            if let Some(now) = acting(pet) {
                return assert_eq!(now, act);
            }
        }
        panic!("{:?} instead of {act:?}", pet.sprite());
    }

    fn shells(pet: &Pet) -> u32 {
        pet.shells().unwrap().count()
    }

    #[test]
    fn brings_shells_once_a_day_when_it_is_out() {
        let mut pet = collecting();
        let first = shells(&pet);
        for day in [TODAY, (2026, 12, 28)] {
            pet.look_outside(Outside {
                today: day,
                ..Outside::default()
            });
            let before = shells(&pet);
            begins(&mut pet, Act::Shell);
            assert!(pet.aside().is_some());
            assert_eq!(shells(&pet), before, "not before it was seen");
            run(&mut pet, 10_000);
            assert!(shells(&pet) > before);
            assert_ne!(acting(&pet), Some(Act::Shell));
        }
        assert_eq!(shells(&pet) - first, 6);
    }

    #[test]
    fn shells_that_were_not_seen_come_again() {
        let mut pet = collecting();
        let before = shells(&pet);
        begins(&mut pet, Act::Shell);
        run(&mut pet, 1000);
        pet.feel(Mood::Hot, SECOND);
        soon(&mut pet, Sheet::Enter);
        run(&mut pet, 20_000);
        assert_eq!(shells(&pet), before, "not in the heat");
        pet.feel(Mood::Calm, SECOND);
        run(&mut pet, 15_000);
        assert!(shells(&pet) > before);
    }

    #[test]
    fn news_comes_before_shells() {
        let mut pet = collecting();
        pet.set_news(Some((1, Act::Done)));
        begins(&mut pet, Act::Done);
        run(&mut pet, 15_000);
        assert!(shells(&pet) > Shells::default().count());
    }

    #[test]
    fn nobody_collects_what_cannot_be_counted_or_dated() {
        for (shells, today) in [(None, TODAY), (Some(Shells::default()), Date::default())] {
            let mut pet = out();
            pet.set_shells(shells.clone());
            pet.look_outside(Outside {
                today,
                ..Outside::default()
            });
            for _ in 0..1000 {
                pet.tick(FRAME);
                assert_ne!(acting(&pet), Some(Act::Shell));
            }
            assert_eq!(pet.shells(), shells.as_ref());
        }
    }

    #[test]
    fn watering_brings_a_shell_too() {
        let mut pet = collecting();
        run(&mut pet, 12_000);
        let before = shells(&pet);
        pet.act(Act::Sprout);
        run(&mut pet, 11_000);
        assert_eq!(shells(&pet), before + 1);
    }

    #[test]
    fn heat_and_closing_come_before_any_act() {
        let mut pet = out();
        pet.click();
        soon_acts(&mut pet);
        run(&mut pet, 500);
        pet.feel(Mood::Hot, SECOND);
        assert_eq!(pet.aside(), None);
        soon(&mut pet, Sheet::Enter);
        pet.click();
        run(&mut pet, 500);
        assert_eq!(pet.sprite().sheet, Sheet::Enter);
        run(&mut pet, 3000);
        pet.click();
        assert_eq!(soon_acts(&mut pet), Act::Puff);
        run(&mut pet, 500);
        pet.close();
        assert!(!pet.is_out());
        soon(&mut pet, Sheet::Walk);
        assert_eq!(pet.playing, None);
    }

    #[test]
    fn talks_its_way_through_the_blocks_and_tidies_up_when_interrupted() {
        let mut pet = out();
        pet.act(Act::BlocksFall);
        let mut said = Vec::new();
        while acting(&pet) == Some(Act::BlocksFall) {
            if said.last() != Some(&pet.aside().cloned()) {
                said.push(pet.aside().cloned());
            }
            pet.tick(FRAME);
        }
        assert_eq!(said.len(), 4);
        assert_eq!(said[3], Some(Text::new("act-blocks-fell")));

        for at in [2000, 6000, 9000, 12_000] {
            let mut pet = out();
            pet.act(Act::BlocksFall);
            run(&mut pet, at);
            pet.click();
            let mut waited = Duration::ZERO;
            while acting(&pet) == Some(Act::BlocksFall) {
                pet.tick(FRAME);
                waited += FRAME;
            }
            assert!(waited <= PATIENCE + FRAME * 4, "{waited:?} at {at}");
        }
    }

    #[test]
    fn comes_all_the_way_out_when_invited() {
        let mut pet = Pet::new(1);
        pet.invite();
        assert!(pet.is_called_out());
        for _ in 0..600 {
            pet.tick(Duration::from_millis(16));
        }
        assert!(pet.is_out());
        pet.close();
        assert!(!pet.is_called_out());
        // Changes its mind on the way
        pet.invite();
        assert!(pet.is_called_out());
    }

    #[test]
    fn settings_decide_when_it_sleeps_and_how_much_it_does() {
        let acts_in = |settings: Settings, seconds: u64| {
            let mut pet = out();
            pet.configure(settings);
            let (mut count, mut last) = (0, None);
            for _ in 0..seconds * 1000 / 16 {
                pet.tick(FRAME);
                let act = acting(&pet);
                count += (act.is_some() && act != last) as u32;
                last = act;
            }
            (count, pet.asleep)
        };
        let mut settings = Settings::parse("sleep = never\nenergy = calm");
        let (calm, asleep) = acts_in(settings, 1200);
        assert!(!asleep);
        settings.energy = Energy::Playful;
        assert!(acts_in(settings, 1200).0 > 2 * calm);
        assert!(!acts_in(Settings::parse("sleep = late"), 800).1);
        assert!(acts_in(Settings::parse("sleep = late"), 960).1);
    }

    #[test]
    fn keeps_still_and_awake_while_someone_is_busy_with_it() {
        let mut pet = asleep();
        pet.set_attentive(true);
        soon(&mut pet, Sheet::Act(Act::Wake));
        run(&mut pet, 3000);
        for _ in 0..400 {
            run(&mut pet, 1000);
            assert_eq!(pet.sprite().sheet, Sheet::Idle);
        }
        pet.click();
        soon_acts(&mut pet);
        pet.set_attentive(false);
        run(&mut pet, 330_000);
        assert!(pet.asleep);
    }

    #[test]
    fn stays_inside_when_it_is_told_not_to_show_heat() {
        let mut pet = Pet::default();
        pet.configure(Settings::parse("shows_heat = false"));
        pet.feel(Mood::Hot, SECOND);
        run(&mut pet, 3000);
        assert!(!pet.is_visible());
        assert_eq!(pet.sprite().mood, Mood::Hot);
    }

    #[test]
    fn announces_rain_at_the_edge_and_opens_the_umbrella_outside() {
        let mut pet = Pet::default();
        pet.announce(Act::Rain);
        assert!(pet.is_visible() && !pet.is_trigger_shown());
        soon(&mut pet, Sheet::PeekRain);
        run(&mut pet, 12_000);
        assert!(!pet.is_visible() && !pet.needs_ticks(), "and leaves again");

        pet.touch_edge();
        while !pet.is_trigger_shown() {
            pet.tick(FRAME);
        }
        pet.touch_edge();
        pet.set_hovered(true);
        run(&mut pet, 3000);
        pet.click();
        run(&mut pet, 2500);
        soon(&mut pet, Sheet::Act(Act::Rain));
        assert_eq!(pet.aside(), None, "leaves the word to the news");
        run(&mut pet, 8000);
        assert_eq!(pet.promised, None);
    }

    #[test]
    fn rain_waits_for_the_heat_and_for_permission() {
        let mut pet = Pet::default();
        pet.configure(Settings::parse("shows_rain = false"));
        pet.announce(Act::Snow);
        assert!(!pet.is_visible());

        let mut pet = out();
        pet.feel(Mood::Hot, SECOND);
        run(&mut pet, 4000);
        pet.announce(Act::Rain);
        run(&mut pet, 4000);
        assert!(!matches!(pet.sprite().sheet, Sheet::Act(_)));
        pet.feel(Mood::Calm, SECOND);
        run(&mut pet, 2500);
        soon(&mut pet, Sheet::Act(Act::Rain));
    }

    #[test]
    fn the_weather_shows_now_and_then_until_it_changes() {
        let mut pet = out();
        pet.configure(Settings::parse("sleep = never"));
        let rains = |pet: &mut Pet| {
            (0..20_000).any(|_| {
                pet.tick(Duration::from_millis(50));
                acting(pet) == Some(Act::Rain)
            })
        };
        assert!(!rains(&mut pet));
        pet.notice(Some(Act::Rain));
        assert!(rains(&mut pet));
        pet.notice(None);
        run(&mut pet, 10_000);
        assert!(!rains(&mut pet));
    }

    #[test]
    fn comes_out_with_news_and_acts_it_out_once() {
        let mut pet = Pet::default();
        pet.set_news(Some((1, Act::Ask)));
        pet.call(Act::Ask);
        assert!(pet.is_visible() && !pet.is_trigger_shown());
        soon(&mut pet, Sheet::PeekAsk);
        run(&mut pet, 12_000);
        assert!(!pet.is_visible() && !pet.needs_ticks(), "and leaves again");

        let mut pet = out();
        pet.configure(Settings::parse("sleep = never"));
        for (id, act) in [(1, Act::Done), (2, Act::Done), (3, Act::Fed)] {
            pet.set_news(Some((id, act)));
            pet.call(act);
            run(&mut pet, 2500);
            soon(&mut pet, Sheet::Act(act));
            assert_eq!(pet.aside(), None, "leaves the word to the news");
            for _ in 0..1000 {
                pet.set_news(Some((id, act)));
                pet.tick(FRAME);
            }
            assert_ne!(acting(&pet), Some(act));
        }
    }

    #[test]
    fn news_wakes_it_up() {
        let mut pet = asleep();
        pet.set_news(Some((1, Act::Ask)));
        pet.call(Act::Ask);
        soon(&mut pet, Sheet::Act(Act::Wake));
        run(&mut pet, 2500);
        soon(&mut pet, Sheet::Act(Act::Ask));
    }

    #[test]
    fn comes_out_with_news_even_when_hot() {
        let mut pet = Pet::default();
        pet.configure(Settings::parse("shows_heat = false"));
        pet.feel(Mood::Hot, SECOND);
        run(&mut pet, 4000);
        assert!(!pet.is_visible());
        pet.set_news(Some((1, Act::Ask)));
        pet.call(Act::Ask);
        run(&mut pet, 3000);
        assert!(pet.is_visible());
        assert_eq!(pet.sprite().sheet, Sheet::Peek);
    }

    #[test]
    fn shows_what_agents_do_now_and_then_but_not_in_the_heat() {
        let mut pet = out();
        pet.configure(Settings::parse("sleep = never"));
        let shown = |pet: &mut Pet| {
            let mut acts = Vec::new();
            for _ in 0..20_000 {
                pet.tick(Duration::from_millis(50));
                acts.extend(acting(pet).filter(|act| matches!(act, Act::Work | Act::Hungry)));
            }
            acts
        };
        assert!(shown(&mut pet).is_empty());
        pet.follow(vec![Act::Work, Act::Hungry]);
        let acts = shown(&mut pet);
        assert!(acts.contains(&Act::Work) && acts.contains(&Act::Hungry));
        pet.feel(Mood::Hot, SECOND);
        run(&mut pet, 20_000);
        assert!(shown(&mut pet).is_empty());
    }

    #[test]
    fn stretches_once_for_every_break_after_the_news() {
        let acts = |pet: &mut Pet, seconds: u32| {
            let (mut acts, mut before) = (Vec::new(), None);
            for _ in 0..seconds * 20 {
                pet.tick(Duration::from_millis(50));
                let now = acting(pet);
                acts.extend(now.filter(|_| now != before));
                before = now;
            }
            acts
        };
        let mut pet = peeking();
        pet.configure(Settings::parse("sleep = never"));
        pet.stretch_along(true);
        pet.follow(vec![Act::Music]);
        pet.set_news(Some((1, Act::Ask)));
        pet.click();
        let first = acts(&mut pet, 60);
        assert_eq!(first[..3], [Act::Ask, Act::Stretch, Act::Music]);
        pet.stretch_along(true);
        assert!(!acts(&mut pet, 300).contains(&Act::Stretch));
        pet.stretch_along(false);
        pet.feel(Mood::Hot, SECOND);
        pet.stretch_along(true);
        assert!(!acts(&mut pet, 60).contains(&Act::Stretch));
        pet.follow(vec![]);
        pet.follow(vec![Act::Music]);
        pet.feel(Mood::Calm, SECOND);
        assert_eq!(acts(&mut pet, 30)[..2], [Act::Stretch, Act::Music]);
    }

    #[test]
    fn wakes_up_to_stretch() {
        let mut pet = asleep();
        pet.stretch_along(true);
        let mut stretched = false;
        for _ in 0..10_000 / 16 {
            pet.tick(FRAME);
            stretched |= acting(&pet) == Some(Act::Stretch);
        }
        assert!(stretched);
    }

    #[test]
    fn puts_on_headphones_first_and_often_but_not_in_the_heat() {
        let listens = |pet: &mut Pet, seconds: u32| {
            let (mut times, mut before) = (0, false);
            for _ in 0..seconds * 20 {
                pet.tick(Duration::from_millis(50));
                let now = acting(pet) == Some(Act::Music);
                times += u32::from(now && !before);
                before = now;
            }
            times
        };
        let mut pet = peeking();
        pet.configure(Settings::parse("sleep = never"));
        pet.follow(vec![Act::Music]);
        pet.click();
        assert_eq!(listens(&mut pet, 5), 1, "as soon as it is out");
        assert!(listens(&mut pet, 1000) >= 10);
        pet.feel(Mood::Hot, SECOND);
        run(&mut pet, 20_000);
        pet.follow(vec![]);
        pet.follow(vec![Act::Music]);
        assert_eq!(listens(&mut pet, 300), 0);
        pet.feel(Mood::Calm, SECOND);
        pet.follow(vec![]);
        run(&mut pet, 20_000);
        assert_eq!(listens(&mut pet, 300), 0, "nothing plays");
        pet.follow(vec![Act::Music]);
        assert_eq!(listens(&mut pet, 10), 1, "as soon as it plays");
    }

    fn asleep() -> Pet {
        let mut pet = out();
        run(&mut pet, 310_000);
        assert_eq!(pet.sprite().sheet, Sheet::Sleep);
        pet
    }

    #[test]
    fn yawns_dozes_off_and_dreams_when_left_alone() {
        let mut pet = out();
        let mut acts = Vec::new();
        let mut last = pet.sprite();
        for _ in 0..500_000 / 16 {
            pet.tick(FRAME);
            valid(&pet);
            let sprite = pet.sprite();
            if sprite.sheet != last.sheet {
                acts.extend(acting(&pet));
                if acting(&pet) == Some(Act::Dream) {
                    // Between two breaths
                    assert_eq!(last.frame, 0);
                }
            }
            last = sprite;
        }
        let at = |act| acts.iter().position(|&a| a == act).unwrap();
        assert!(at(Act::Look) < at(Act::Yawn) && at(Act::Yawn) < at(Act::Doze));
        let doze = at(Act::Doze);
        assert!(acts[doze + 1..].iter().all(|&a| a == Act::Dream));
        assert!(acts.len() > doze + 3);
        assert!(pet.is_out() && pet.aside().is_some());
    }

    #[test]
    fn a_click_or_news_wakes_it_and_keeps_it_awake() {
        for wake in [Pet::click, Pet::rouse] {
            let mut pet = asleep();
            wake(&mut pet);
            soon(&mut pet, Sheet::Act(Act::Wake));
            // Clicking on does not cut it short
            pet.click();
            run(&mut pet, 500);
            assert_eq!(acting(&pet), Some(Act::Wake));
            run(&mut pet, 3000);
            assert_eq!(pet.sprite().sheet, Sheet::Idle);
            run(&mut pet, 200_000);
            assert!(!pet.asleep);
        }
        let mut pet = out();
        for _ in 0..600 {
            run(&mut pet, 1000);
            pet.rouse();
            assert!(!matches!(acting(&pet), Some(Act::Yawn | Act::Doze)));
        }
    }

    #[test]
    fn rests_only_while_it_sleeps_and_nobody_points_at_it() {
        let shown = |pet: &mut Pet| {
            let mut frames = std::collections::BTreeSet::new();
            for _ in 0..4_000 / 16 {
                pet.tick(FRAME);
                valid(pet);
                let sprite = pet.sprite();
                if sprite.sheet == Sheet::Sleep {
                    frames.insert(sprite.frame);
                }
            }
            frames.len()
        };
        let all = frames(Mood::Calm, Sheet::Sleep).len();
        let mut pet = out();
        run(&mut pet, 100_000);
        assert!(!pet.is_at_rest());
        // The pointer was left on it
        let mut pet = asleep();
        assert!(pet.hovered && pet.is_at_rest());
        assert_eq!(shown(&mut pet), all / SKIP);
        pet.point();
        assert!(!pet.is_at_rest() && pet.asleep);
        assert_eq!(shown(&mut pet), all);
        run(&mut pet, 30_000);
        assert!(pet.is_at_rest());
        pet.click();
        soon(&mut pet, Sheet::Act(Act::Wake));
        assert!(!pet.is_at_rest());
    }

    #[test]
    fn is_startled_when_clicked_while_dozing_off() {
        let mut pet = out();
        while acting(&pet) != Some(Act::Doze) {
            pet.tick(FRAME);
        }
        run(&mut pet, 1000);
        pet.click();
        soon(&mut pet, Sheet::Act(Act::Surprise));
        run(&mut pet, 5000);
        assert!(!pet.asleep && pet.sprite().sheet != Sheet::Sleep);
    }

    #[test]
    fn heat_and_closing_end_the_sleep() {
        let mut pet = asleep();
        pet.feel(Mood::Hot, SECOND);
        soon(&mut pet, Sheet::Act(Act::Wake));
        soon(&mut pet, Sheet::Enter);
        run(&mut pet, 400_000);
        assert_eq!(pet.sprite().sheet, Sheet::Idle);

        let mut pet = asleep();
        pet.close();
        soon(&mut pet, Sheet::Act(Act::Wake));
        soon(&mut pet, Sheet::Walk);
        assert_eq!(pet.aside(), None);
        run(&mut pet, 3000);
        assert!(!pet.is_visible() && !pet.needs_ticks());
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
    fn a_click_on_the_hat_is_one_on_peeko() {
        let area = |pet: &Pet| {
            let shape = pet.shape();
            let inside = |x, y| {
                let mut rects = shape.iter();
                rects.any(|&(l, t, w, h)| (l..l + w).contains(&x) && (t..t + h).contains(&y))
            };
            let all = (0..STAGE_WIDTH).flat_map(|x| (0..STAGE_HEIGHT).map(move |y| (x, y)));
            all.filter(|&(x, y)| inside(x, y)).count()
        };
        // The crown and the flower stand between the gills, where a click counts anyway
        for hat in [Wear::Beanie, Wear::StrawHat] {
            let mut pet = out();
            let bare = area(&pet);
            let mut settings = Settings::default();
            settings.head = Some(hat);
            pet.configure(settings);
            assert!(area(&pet) > bare, "{hat:?}");
            valid(&pet);
            pet.close();
            while pet.is_visible() {
                pet.tick(FRAME);
                valid(&pet);
            }
        }
        for (mood, sheet) in SHEETS {
            for mirrored in [false, true] {
                let boxes = boxes(Wear::StrawHat, mood, sheet, mirrored);
                let whole = boxes.is_empty() || boxes.len() == frames(mood, sheet).len();
                assert!(whole, "{sheet:?}");
            }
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
