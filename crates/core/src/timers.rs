//! Countdowns, alarms, stopwatches and the time to focus. All of them go by the clock on the wall, so they stay right
//! while the computer sleeps and after Peekoro was closed. Every moment is in milliseconds since
//! 1970.

use crate::rates::{Date, date, days};
use crate::words::Text;

/// There is no room for more cards.
pub const MOST: usize = 4;
/// Characters of a name.
const NAME: usize = 20;
const SECOND: u64 = 1000;
const MINUTE: u64 = 60 * SECOND;
const HOUR: u64 = 60 * MINUTE;
pub(crate) const DAY: u64 = 24 * HOUR;
const LONGEST: u64 = DAY;
/// The same in minutes.
pub(crate) const LONGEST_COUNTDOWN: i64 = (LONGEST / MINUTE) as i64;
/// An alarm further away belongs into a calendar.
const FURTHEST: u64 = 366 * DAY;
/// The sound comes again and again for this long. The card rings until somebody answers.
const HEARD_FOR: u64 = MINUTE;
const CHIME_EVERY: u64 = 4 * SECOND;
/// Whoever learns of it later than this has missed it.
const LATE: u64 = MINUTE;
/// How long a deleted one can be brought back.
pub(crate) const UNDO_FOR: u64 = 6 * SECOND;
const SNOOZE: u64 = 5 * MINUTE;
/// Nobody can keep it up for longer, and an AI may have misheard.
pub(crate) const LONGEST_FOCUS: i64 = 180;
/// The longest pause between two looks at the clock. After the computer has slept, it takes that
/// long to notice.
pub(crate) const LOOK_EVERY: u64 = 5 * SECOND;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Countdown,
    Alarm,
    Stopwatch,
    /// A countdown during which the user wants to be left alone. There is one at most.
    Focus,
}

impl Kind {
    const ALL: [Kind; 4] = [Kind::Countdown, Kind::Alarm, Kind::Stopwatch, Kind::Focus];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Countdown => "countdown",
            Kind::Alarm => "alarm",
            Kind::Stopwatch => "stopwatch",
            Kind::Focus => "focus",
        }
    }
}

/// What an AI can ask for. Nothing in it is trusted before `Timers::fulfil` has looked at it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wish {
    Countdown {
        seconds: i64,
        name: String,
    },
    /// In the user's own time, as 2026-12-24 and 07:30.
    Alarm {
        date: String,
        time: String,
        name: String,
    },
    /// Rings again and again, on days such as mon and at a time such as 07:30. Only
    /// `alarms::fulfil` knows what to do with it.
    Repeat {
        days: Vec<String>,
        time: String,
        name: String,
    },
    Stopwatch {
        name: String,
    },
    Focus {
        minutes: i64,
    },
    Extend {
        timer: i64,
        seconds: i64,
    },
    Pause(i64),
    Resume(i64),
    Lap(i64),
    Remove(i64),
}

/// Why a wish cannot be fulfilled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    Full,
    /// No room for another alarm that comes again.
    ManyRepeats,
    Past,
    TooLong,
    TooFar,
    LongFocus,
    /// There can be only one.
    Focusing,
    /// There is no such timer, or it cannot do that.
    Unknown,
}

impl Problem {
    pub fn text(self) -> Text {
        match self {
            Problem::Full => Text::new("say-timer-full").number("n", MOST),
            Problem::ManyRepeats => {
                Text::new("say-timer-many_repeats").number("n", crate::alarms::MOST)
            }
            Problem::Past => Text::new("say-timer-past"),
            Problem::TooLong => Text::new("say-timer-long"),
            Problem::TooFar => Text::new("say-timer-far"),
            Problem::LongFocus => {
                Text::new("say-timer-long_focus").count("hours", LONGEST_FOCUS as u64 / 60)
            }
            Problem::Focusing => Text::new("say-timer-focusing"),
            Problem::Unknown => Text::new("say-timer-unknown"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timer {
    id: u64,
    kind: Kind,
    name: String,
    /// When it rings. For a stopwatch, when it would have started without its pauses.
    mark: u64,
    /// How long a countdown takes in all.
    total: u64,
    /// What the clock shows while it is paused.
    held: Option<u64>,
    /// Finished laps, how long the last one took and when the next one began.
    laps: (u64, u64, u64),
    rang: Option<u64>,
    missed: bool,
    removed: Option<u64>,
    /// Which of the alarms that come again has made it. Not written down.
    series: Option<u64>,
}

/// Seconds the user's clock is ahead of UTC at a moment.
pub type Offset<'a> = &'a dyn Fn(u64) -> i64;

/// Days since 1970 and minutes since midnight, by the user's clock.
pub(crate) fn local(at: u64, offset: Offset) -> (i64, i64) {
    let minutes = ((at / SECOND) as i64 + offset(at)).div_euclid(60);
    (minutes.div_euclid(1440), minutes.rem_euclid(1440))
}

/// The day it is, by the user's clock. Like every moment here, `now` is in milliseconds.
pub fn today(now: u64, offset: Offset) -> Date {
    let (year, month, day) = civil(local(now, offset).0);
    (year as u16, month as u8, day as u8)
}

/// The moment of a time on the user's clock.
fn moment(date: Date, minutes: i64, offset: Offset) -> Option<u64> {
    let wall = days(date) * 86_400 + minutes * 60;
    let utc = |offset: i64| u64::try_from((wall - offset) * SECOND as i64).ok();
    // The first guess can be on the other side of a change to summer time
    let near = utc(offset(utc(0)?))?;
    utc(offset(near))
}

/// The same for a day that counts from 1970.
pub(crate) fn moment_of_day(day: i64, minutes: i64, offset: Offset) -> Option<u64> {
    let (year, month, day) = civil(day);
    moment((year as u16, month as u8, day as u8), minutes, offset)
}

/// When a clock shows this time next, in minutes since midnight, and whether that is tomorrow.
pub fn next_time(minutes: i64, now: u64, offset: Offset) -> Option<(u64, bool)> {
    let today = local(now, offset).0;
    [(today, false), (today + 1, true)]
        .into_iter()
        .find_map(|(day, tomorrow)| {
            let at = moment_of_day(day, minutes, offset)?;
            (at > now).then_some((at, tomorrow))
        })
}

/// Howard Hinnant's civil_from_days.
fn civil(day: i64) -> (i64, i64, i64) {
    let day = day + 719_468;
    let era = day.div_euclid(146_097);
    let doe = day.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, doy - (153 * mp + 2) / 5 + 1)
}

pub(crate) fn written_minutes(minutes: i64) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// Date, day of the week and time for an AI, which has no clock of its own.
pub fn written_moment(at: u64, offset: Offset) -> String {
    let (day, minutes) = local(at, offset);
    format!("{}, {}", written_day(day), written_minutes(minutes))
}

/// Like Thursday, 2026-12-24. `day` counts from 1970.
pub(crate) fn written_day(day: i64) -> String {
    let (year, month, date) = civil(day);
    let weekday = [
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
    ][day.rem_euclid(7) as usize];
    format!("{weekday}, {year}-{month:02}-{date:02}")
}

/// The month by the user's clock.
pub fn month(at: u64, offset: Offset) -> (i64, i64) {
    let (year, month, _) = civil(local(at, offset).0);
    (year, month)
}

fn written_seconds(seconds: u64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Hours and minutes, or only minutes.
pub(crate) fn span(length: u64) -> Text {
    let minutes = length.div_ceil(MINUTE);
    match (minutes / 60, minutes % 60) {
        (0, minutes) => Text::new("note-minutes").count("minutes", minutes),
        (hours, 0) => Text::new("note-hours").count("hours", hours),
        (hours, minutes) => Text::new("note-hours_minutes")
            .count("hours", hours)
            .count("minutes", minutes),
    }
}

/// How long a countdown was, to the second.
fn whole_length(length: u64) -> Text {
    let seconds = length.div_ceil(SECOND);
    match (seconds / 60, seconds % 60) {
        (0, seconds) => Text::new("note-for_seconds").count("seconds", seconds),
        (minutes @ 1..60, 0) => Text::new("note-for_minutes").count("minutes", minutes),
        (minutes @ 1..60, seconds) => Text::new("note-for_both")
            .count("minutes", minutes)
            .count("seconds", seconds),
        _ => span(length),
    }
}

/// What a card shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub id: u64,
    pub kind: Kind,
    pub title: Text,
    pub clock: String,
    /// Tenths of a second behind it, or nothing.
    pub tenths: String,
    /// Tenths of a countdown that are left.
    pub rest: u64,
    pub note: Option<Text>,
    pub state: State,
    pub offers_break: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Running,
    Paused,
    Ringing,
    /// Deleted, but it can still be brought back.
    Removed,
}

impl State {
    pub fn name(self) -> &'static str {
        match self {
            State::Running => "running",
            State::Paused => "paused",
            State::Ringing => "ringing",
            State::Removed => "removed",
        }
    }
}

/// A name as it is kept: on one line, and short enough for the card.
pub(crate) fn tidy(name: &str) -> String {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    name.chars().take(NAME).collect()
}

/// A name as an AI reads it, with a space before it, or nothing.
pub(crate) fn quoted(name: &str) -> String {
    if name.is_empty() {
        return String::new();
    }
    // The quote as a number, or the test that looks for words in the code loses its count
    format!(" \"{}\"", name.replace('\u{22}', "'"))
}

impl Timer {
    fn new(kind: Kind, name: &str, mark: u64) -> Self {
        Self {
            id: 0,
            kind,
            name: tidy(name),
            mark,
            total: 0,
            held: None,
            laps: (0, 0, 0),
            rang: None,
            missed: false,
            removed: None,
            series: None,
        }
    }

    /// What is left, or for a stopwatch what has passed.
    fn length(&self, now: u64) -> u64 {
        self.held.unwrap_or(match self.kind {
            Kind::Stopwatch => now.saturating_sub(self.mark),
            _ => self.mark.saturating_sub(now),
        })
    }

    fn state(&self) -> State {
        if self.removed.is_some() {
            State::Removed
        } else if self.rang.is_some() {
            State::Ringing
        } else if self.held.is_some() {
            State::Paused
        } else {
            State::Running
        }
    }

    fn clock(&self, now: u64, offset: Offset) -> String {
        match self.kind {
            Kind::Alarm => written_minutes(local(self.mark, offset).1),
            Kind::Countdown | Kind::Focus => written_seconds(self.length(now).div_ceil(SECOND)),
            Kind::Stopwatch => written_seconds(self.length(now) / SECOND),
        }
    }

    fn note(&self, now: u64, offset: Offset) -> Option<Text> {
        match (self.kind, self.state()) {
            (Kind::Alarm, State::Running) => {
                let left = self.length(now);
                let ahead = local(self.mark, offset).0 - local(now, offset).0;
                Some(match ahead {
                    ..=0 => Text::new("note-alarm_today").text("left", span(left)),
                    1 => Text::new("note-alarm_tomorrow").text("left", span(left)),
                    _ => Text::new("note-alarm_later").count("days", ahead as u64),
                })
            }
            (Kind::Stopwatch, State::Paused) => Some(Text::new("note-paused")),
            (Kind::Stopwatch, State::Running) if self.laps.0 > 0 => Some(
                Text::new("note-lap")
                    .count("lap", self.laps.0)
                    .name("time", written_seconds(self.laps.1 / SECOND)),
            ),
            _ => None,
        }
    }

    fn offers_break(&self) -> bool {
        self.kind == Kind::Focus && self.state() == State::Ringing && !self.missed
    }

    fn card(&self, now: u64, offset: Offset) -> Card {
        // A deleted one stands still. Brought back, it goes on as if nothing had happened
        let now = self.removed.unwrap_or(now);
        let tenths = self.kind == Kind::Stopwatch && self.length(now) < HOUR;
        Card {
            id: self.id,
            kind: self.kind,
            title: if self.name.is_empty() {
                Text::new(match self.kind {
                    Kind::Countdown => "note-countdown",
                    Kind::Alarm => "note-alarm",
                    Kind::Stopwatch => "note-stopwatch",
                    Kind::Focus => "note-focus",
                })
            } else {
                Text::Exactly(self.name.clone())
            },
            clock: self.clock(now, offset),
            tenths: if tenths {
                format!(".{}", self.length(now) / 100 % 10)
            } else {
                String::new()
            },
            rest: (self.length(now) * 10).div_ceil(self.total.max(1)).min(10),
            note: self.note(now, offset),
            state: self.state(),
            offers_break: self.offers_break(),
        }
    }

    fn line(&self, offset: Offset) -> Text {
        let at = || written_minutes(local(self.mark, offset).1);
        match (self.kind, self.missed, self.name.is_empty()) {
            (Kind::Alarm, false, true) => Text::new("say-rings-alarm").name("time", at()),
            (Kind::Alarm, false, false) => Text::new("say-rings-alarm_named")
                .name("time", at())
                .name("name", &self.name),
            (Kind::Alarm, true, _) => Text::new("say-rings-alarm_missed").name("time", at()),
            (Kind::Focus, false, _) => Text::new("say-rings-focus"),
            (Kind::Focus, true, _) => Text::new("say-rings-focus_missed").name("time", at()),
            (_, false, true) => {
                Text::new("say-rings-countdown").text("length", whole_length(self.total))
            }
            (_, false, false) => Text::new("say-rings-countdown_named").name("name", &self.name),
            (_, true, _) => Text::new("say-rings-countdown_missed").name("time", at()),
        }
    }

    fn describe(&self, now: u64, offset: Offset) -> String {
        let name = quoted(&self.name);
        let clock = self.clock(now, offset);
        let state = match (self.kind, self.state()) {
            (Kind::Alarm, State::Ringing) => format!("for {clock}, ringing now"),
            (Kind::Alarm, _) => format!("rings on {}", written_moment(self.mark, offset)),
            (_, State::Ringing) => "over, ringing now".into(),
            (Kind::Countdown | Kind::Focus, State::Paused) => format!("{clock} left, paused"),
            (Kind::Countdown | Kind::Focus, _) => format!("{clock} left"),
            (Kind::Stopwatch, State::Paused) => format!("at {clock}, paused"),
            (Kind::Stopwatch, _) => format!("at {clock}, {} laps", self.laps.0),
        };
        format!("timer {}, {}{name}: {state}", self.id, self.kind.name())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Timers {
    list: Vec<Timer>,
    count: u64,
    /// When the sound was last due.
    chimed: Option<u64>,
}

impl Timers {
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    fn there(&self) -> impl Iterator<Item = &Timer> {
        self.list.iter().filter(|timer| timer.removed.is_none())
    }

    /// All wishes come true or none.
    pub fn fulfil(&mut self, wishes: &[Wish], now: u64, offset: Offset) -> Result<(), Problem> {
        let mut next = self.clone();
        for wish in wishes {
            next.grant(wish, now, offset)?;
        }
        *self = next;
        Ok(())
    }

    fn grant(&mut self, wish: &Wish, now: u64, offset: Offset) -> Result<(), Problem> {
        match wish {
            Wish::Countdown { seconds, name } => {
                let length = millis(*seconds)?;
                let mut timer = Timer::new(Kind::Countdown, name, now + length);
                timer.total = length;
                self.add(timer)
            }
            Wish::Alarm { date, time, name } => {
                // There is no 31st of February
                let real = |&(year, month, day): &Date| {
                    civil(days((year, month, day))) == (year.into(), month.into(), day.into())
                };
                let day = self::date(date.trim()).filter(real);
                let day = day.ok_or(Problem::Unknown)?;
                let minutes = clock_minutes(time).ok_or(Problem::Unknown)?;
                let at = moment(day, minutes, offset).ok_or(Problem::Past)?;
                if at <= now {
                    return Err(Problem::Past);
                }
                if at - now > FURTHEST {
                    return Err(Problem::TooFar);
                }
                self.add(Timer::new(Kind::Alarm, name, at))
            }
            Wish::Repeat { .. } => Err(Problem::Unknown),
            Wish::Stopwatch { name } => self.add(Timer::new(Kind::Stopwatch, name, now)),
            Wish::Focus { minutes } => self.focus(*minutes, now),
            Wish::Extend { timer, seconds } => {
                let more = millis(*seconds)?;
                self.change(*timer, |timer| timer.extend(more, now))
            }
            Wish::Pause(timer) => self.change(*timer, |timer| timer.pause(now)),
            Wish::Resume(timer) => self.change(*timer, |timer| timer.resume(now)),
            Wish::Lap(timer) => self.change(*timer, |timer| timer.lap(now)),
            Wish::Remove(timer) => self.change(*timer, |timer| {
                timer.removed = Some(now);
                Ok(())
            }),
        }
    }

    /// Rings when the clock shows this time next, in minutes since midnight.
    pub fn alarm(&mut self, minutes: i64, now: u64, offset: Offset) -> Result<(), Problem> {
        let (at, _) = next_time(minutes, now, offset).ok_or(Problem::Past)?;
        self.add(Timer::new(Kind::Alarm, "", at))
    }

    /// One of the alarms that come again is due since `at`. The next `update` lets it ring. It needs
    /// no free place, and what nobody has answered since the last time makes way for it.
    pub fn recur(&mut self, series: u64, name: &str, at: u64) {
        self.list.retain(|timer| timer.series != Some(series));
        self.count += 1;
        self.list.push(Timer {
            id: self.count,
            series: Some(series),
            ..Timer::new(Kind::Alarm, name, at)
        });
    }

    /// Whether there is no room for another card.
    pub fn is_full(&self) -> bool {
        self.there().count() >= MOST
    }

    /// Begins to focus. The one before has to be over.
    pub fn focus(&mut self, minutes: i64, now: u64) -> Result<(), Problem> {
        if self.focusing().is_some() && !self.is_focus_over() {
            return Err(Problem::Focusing);
        }
        if minutes > LONGEST_FOCUS {
            return Err(Problem::LongFocus);
        }
        let length = millis(minutes.saturating_mul(60))?;
        let mut next = self.clone();
        // Otherwise there could be two after an undo. One that rings is answered by this
        next.list.retain(|timer| timer.kind != Kind::Focus);
        let mut timer = Timer::new(Kind::Focus, "", now + length);
        timer.total = length;
        next.add(timer)?;
        *self = next;
        Ok(())
    }

    fn focusing(&self) -> Option<&Timer> {
        self.there().find(|timer| timer.kind == Kind::Focus)
    }

    /// Whether the user wants to be left alone now. Not during a pause.
    pub fn is_focused(&self) -> bool {
        self.focusing()
            .is_some_and(|timer| timer.state() == State::Running)
    }

    /// Whether the time is over and the user has not answered yet.
    pub fn is_focus_over(&self) -> bool {
        self.focusing()
            .is_some_and(|timer| timer.state() == State::Ringing)
    }

    /// Whether the answer to this one can be a break. Not if it ended while nobody was there.
    pub fn offers_break(&self, id: u64) -> bool {
        self.focusing()
            .is_some_and(|timer| timer.id == id && timer.offers_break())
    }

    /// What the button for it can do.
    pub fn focus_button(&self) -> &'static str {
        if self.focusing().is_some() {
            "end"
        } else if self.is_full() {
            "full"
        } else {
            "begin"
        }
    }

    /// Returns whether there was one. It can be brought back like any other.
    pub fn end_focus(&mut self, now: u64) -> bool {
        let Some(timer) = self.focusing() else {
            return false;
        };
        let button = match timer.state() {
            State::Ringing => Button::Done,
            _ => Button::Remove,
        };
        let id = timer.id;
        self.press(id, button, now)
    }

    fn add(&mut self, mut timer: Timer) -> Result<(), Problem> {
        if self.is_full() {
            return Err(Problem::Full);
        }
        // Its place is needed
        if self.list.len() >= MOST {
            self.list.retain(|timer| timer.removed.is_none());
        }
        self.count += 1;
        timer.id = self.count;
        self.list.push(timer);
        Ok(())
    }

    fn change(
        &mut self,
        id: i64,
        change: impl FnOnce(&mut Timer) -> Result<(), Problem>,
    ) -> Result<(), Problem> {
        let known =
            |timer: &&mut Timer| u64::try_from(id) == Ok(timer.id) && timer.removed.is_none();
        let timer = self.list.iter_mut().find(known).ok_or(Problem::Unknown)?;
        change(timer)
    }

    /// The buttons on a card. Returns whether anything has changed.
    pub fn press(&mut self, id: u64, button: Button, now: u64) -> bool {
        let Some(timer) = self.list.iter_mut().find(|timer| timer.id == id) else {
            return false;
        };
        let done = match (button, timer.state()) {
            (Button::Undo, State::Removed) => {
                timer.removed = None;
                Ok(())
            }
            (_, State::Removed) => Err(Problem::Unknown),
            (Button::Done, State::Ringing) => {
                self.list.retain(|timer| timer.id != id);
                Ok(())
            }
            (Button::Snooze, State::Ringing) => {
                timer.mark = now + SNOOZE;
                timer.total = SNOOZE;
                timer.rang = None;
                Ok(())
            }
            (_, State::Ringing) => Err(Problem::Unknown),
            (Button::Hold, State::Paused) => timer.resume(now),
            (Button::Hold, _) => timer.pause(now),
            (Button::More, _) => {
                let focus = timer.kind == Kind::Focus;
                timer.extend(if focus { SNOOZE } else { MINUTE }, now)
            }
            (Button::Lap, _) => timer.lap(now),
            (Button::Remove, _) => {
                timer.removed = Some(now);
                Ok(())
            }
            (Button::Done | Button::Snooze | Button::Undo, _) => Err(Problem::Unknown),
        };
        done.is_ok()
    }

    /// The user has seen everything that rings.
    pub fn answer_all(&mut self) -> bool {
        let before = self.list.len();
        self.list.retain(|timer| timer.state() != State::Ringing);
        self.list.len() != before
    }

    /// Looks at the clock. Returns whether something has begun to ring.
    pub fn update(&mut self, now: u64) -> bool {
        self.list
            .retain(|timer| timer.removed.is_none_or(|at| now.abs_diff(at) < UNDO_FOR));
        let mut rings = false;
        for timer in &mut self.list {
            let due = timer.state() == State::Running
                && timer.kind != Kind::Stopwatch
                && timer.mark <= now;
            if due {
                timer.rang = Some(now);
                timer.missed = now - timer.mark > LATE;
                rings = true;
            }
        }
        rings
    }

    /// Whether it is time for the sound, once for every time.
    pub fn chime(&mut self, now: u64) -> bool {
        let heard = |timer: &Timer| {
            let rang = timer.rang.filter(|_| !timer.missed);
            // Once is enough for whoever has been told to leave the user alone
            let heard_for = match timer.kind {
                Kind::Focus => CHIME_EVERY,
                _ => HEARD_FOR,
            };
            rang.is_some_and(|rang| now.abs_diff(rang) < heard_for)
        };
        if !self.there().any(heard) {
            self.chimed = None;
            return false;
        }
        let due = self.chimed.is_none_or(|at| now.abs_diff(at) >= CHIME_EVERY);
        if due {
            self.chimed = Some(now);
        }
        due
    }

    /// The last one that rings.
    pub fn ringing(&self) -> Option<u64> {
        let ringing = self
            .there()
            .filter_map(|timer| Some((timer.rang?, timer.id)));
        ringing.max().map(|(_, id)| id)
    }

    /// What Peeko says about that one, and since when it rings.
    pub fn line(&self, offset: Offset) -> Option<(u64, Text)> {
        let ringing = self.there().filter_map(|timer| Some((timer.rang?, timer)));
        let (rang, timer) = ringing.max_by_key(|(rang, timer)| (*rang, timer.id))?;
        Some((rang, timer.line(offset)))
    }

    /// Milliseconds until something looks different.
    pub fn next_look(&self, now: u64) -> u64 {
        let next = self
            .list
            .iter()
            .map(|timer| match (timer.kind, timer.state()) {
                (_, State::Ringing | State::Removed) => SECOND,
                (_, State::Paused) => LOOK_EVERY,
                (Kind::Countdown | Kind::Focus, _) => (timer.length(now).max(1) - 1) % SECOND + 1,
                (Kind::Alarm, _) => timer.length(now).max(1),
                (Kind::Stopwatch, _) => SECOND - timer.length(now) % SECOND,
            });
        next.min().unwrap_or(LOOK_EVERY).min(LOOK_EVERY)
    }

    pub fn cards(&self, now: u64, offset: Offset) -> Vec<Card> {
        self.list.iter().map(|t| t.card(now, offset)).collect()
    }

    /// Whether something stands at the edge while Peeko hides. An alarm only does when it rings:
    /// it may be days away.
    pub fn is_at_edge(&self) -> bool {
        let shown = |timer: &Timer| timer.kind != Kind::Alarm || timer.rang.is_some();
        self.there().any(shown)
    }

    /// One line for each, for an AI.
    pub fn describe(&self, now: u64, offset: Offset) -> Vec<String> {
        self.there().map(|t| t.describe(now, offset)).collect()
    }

    pub fn to_text(&self) -> String {
        let line = |timer: &Timer| {
            let held = timer.held.map_or("-".into(), |held| held.to_string());
            let (laps, last, began) = timer.laps;
            format!(
                "{} {} {} {held} {laps} {last} {began} {}\n",
                timer.kind.name(),
                timer.mark,
                timer.total,
                timer.name
            )
        };
        self.there().map(line).collect()
    }

    /// Lines that make no sense are left out.
    pub fn parse(text: &str) -> Self {
        let mut timers = Self::default();
        for timer in text.lines().filter_map(read) {
            // Fails only when somebody has written too many into the file
            let _ = timers.add(timer);
        }
        timers
    }
}

fn read(line: &str) -> Option<Timer> {
    let mut parts = line.splitn(8, ' ');
    let mut next = || parts.next();
    let kind = next()?;
    let kind = Kind::ALL.into_iter().find(|k| k.name() == kind)?;
    // Nothing may be so large that adding to it fails
    let number = |text: &str| text.parse().ok().filter(|&n: &u64| n < 1 << 53);
    let (mark, total) = (number(next()?)?, number(next()?)?);
    let held = match next()? {
        "-" => None,
        held => Some(number(held)?),
    };
    let laps = (number(next()?)?, number(next()?)?, number(next()?)?);
    Some(Timer {
        total,
        held,
        laps,
        ..Timer::new(kind, next().unwrap_or_default(), mark)
    })
}

fn millis(seconds: i64) -> Result<u64, Problem> {
    let seconds = u64::try_from(seconds).ok().filter(|&s| s > 0);
    let length = seconds.ok_or(Problem::Unknown)?.saturating_mul(SECOND);
    (length <= LONGEST)
        .then_some(length)
        .ok_or(Problem::TooLong)
}

pub(crate) fn clock_minutes(time: &str) -> Option<i64> {
    let (hours, minutes) = time.trim().split_once(':')?;
    let (hours, minutes): (u8, u8) = (hours.parse().ok()?, minutes.parse().ok()?);
    (hours < 24 && minutes < 60).then(|| i64::from(hours) * 60 + i64::from(minutes))
}

impl Timer {
    fn pause(&mut self, now: u64) -> Result<(), Problem> {
        if self.kind == Kind::Alarm || self.rang.is_some() {
            return Err(Problem::Unknown);
        }
        self.held = Some(self.length(now));
        Ok(())
    }

    fn resume(&mut self, now: u64) -> Result<(), Problem> {
        if self.kind == Kind::Alarm || self.rang.is_some() {
            return Err(Problem::Unknown);
        }
        if let Some(held) = self.held.take() {
            self.mark = match self.kind {
                Kind::Stopwatch => now.saturating_sub(held),
                _ => now + held,
            };
        }
        Ok(())
    }

    /// Also one that has just ended.
    fn extend(&mut self, more: u64, now: u64) -> Result<(), Problem> {
        if !matches!(self.kind, Kind::Countdown | Kind::Focus) {
            return Err(Problem::Unknown);
        }
        let left = self.length(now) + more;
        if left > LONGEST {
            return Err(Problem::TooLong);
        }
        if self.held.is_some() {
            self.held = Some(left);
        }
        self.mark = now + left;
        self.total = if self.rang.take().is_some() {
            more
        } else {
            (self.total + more).max(left)
        };
        Ok(())
    }

    fn lap(&mut self, now: u64) -> Result<(), Problem> {
        if self.kind != Kind::Stopwatch || self.held.is_some() {
            return Err(Problem::Unknown);
        }
        let length = self.length(now);
        let (count, _, began) = self.laps;
        self.laps = (count + 1, length.saturating_sub(began), length);
        Ok(())
    }
}

/// What there is to press on a card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// Pause or go on.
    Hold,
    Remove,
    Undo,
    /// One more minute, or five to focus.
    More,
    Lap,
    /// Ring again in five minutes.
    Snooze,
    Done,
}

impl Button {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "hold" => Button::Hold,
            "remove" => Button::Remove,
            "undo" => Button::Undo,
            "more" => Button::More,
            "lap" => Button::Lap,
            "snooze" => Button::Snooze,
            "done" => Button::Done,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::{Language, Words};

    /// 2026-12-24 07:41:00 UTC, 10:41 in Istanbul
    const NOW: u64 = 1_798_098_060_000;

    fn istanbul(_: u64) -> i64 {
        3 * 3600
    }

    /// Clocks go forward on 2027-03-28 at 01:00 UTC.
    fn berlin(at: u64) -> i64 {
        if at < 1_806_195_600_000 { 3600 } else { 7200 }
    }

    fn countdown(seconds: i64, name: &str) -> Wish {
        let name = name.into();
        Wish::Countdown { seconds, name }
    }

    fn alarm(date: &str, time: &str) -> Wish {
        Wish::Alarm {
            date: date.into(),
            time: time.into(),
            name: String::new(),
        }
    }

    fn set(wishes: &[Wish]) -> Timers {
        let mut timers = Timers::default();
        timers.fulfil(wishes, NOW, &istanbul).unwrap();
        timers
    }

    fn clock(timers: &Timers, now: u64) -> String {
        timers.cards(now, &istanbul)[0].clock.clone()
    }

    fn said(text: &Text) -> String {
        Words::new(Language::English).say(text)
    }

    #[test]
    fn counts_down_and_rings_once() {
        let mut timers = set(&[countdown(300, "")]);
        assert_eq!(clock(&timers, NOW), "5:00");
        assert_eq!(clock(&timers, NOW + 1), "5:00");
        assert_eq!(clock(&timers, NOW + 1000), "4:59");
        assert_eq!(timers.next_look(NOW), 1000);
        assert_eq!(timers.next_look(NOW + 250), 750);
        assert!(!timers.update(NOW + 299_999));
        assert_eq!(clock(&timers, NOW + 299_999), "0:01");
        assert!(timers.update(NOW + 300_000));
        assert!(!timers.update(NOW + 301_000), "only once");
        assert_eq!(
            timers.cards(NOW + 301_000, &istanbul)[0].state,
            State::Ringing
        );
        let (_, line) = timers.line(&istanbul).unwrap();
        assert_eq!(said(&line), "Time's up after 5 minutes!");
        assert!(timers.press(1, Button::Done, NOW + 302_000));
        assert!(timers.is_empty());
    }

    #[test]
    fn one_can_focus_once_at_a_time() {
        let mut timers = Timers::default();
        assert!(!timers.end_focus(NOW));
        timers.focus(25, NOW).unwrap();
        assert!(timers.is_focused() && timers.is_at_edge());
        assert_eq!(timers.focus(50, NOW), Err(Problem::Focusing));
        assert!(timers.press(1, Button::More, NOW));
        assert_eq!(clock(&timers, NOW), "30:00");
        assert!(timers.press(1, Button::Hold, NOW));
        assert!(!timers.is_focused(), "a pause is a pause");
        assert_eq!(timers.focus_button(), "end");
        assert_eq!(timers.focus(50, NOW), Err(Problem::Focusing));
        assert!(timers.press(1, Button::Hold, NOW));

        assert!(timers.update(NOW + 30 * MINUTE));
        assert!(!timers.is_focused());
        assert!(timers.press(1, Button::Snooze, NOW + 30 * MINUTE));
        assert!(timers.is_focused(), "goes on for a while");
        assert!(timers.update(NOW + 35 * MINUTE));
        assert!(timers.end_focus(NOW + 35 * MINUTE));
        assert!(timers.is_empty(), "nothing to bring back");
    }

    #[test]
    fn an_ai_can_begin_a_focus() {
        let focus = |minutes| Wish::Focus { minutes };
        let ask = |timers: &mut Timers, wishes: &[Wish], now| timers.fulfil(wishes, now, &istanbul);
        let mut timers = set(&[focus(50)]);
        assert!(timers.is_focused());
        assert_eq!(clock(&timers, NOW), "50:00");
        assert_eq!(
            timers.describe(NOW, &istanbul),
            ["timer 1, focus: 50:00 left"]
        );
        let before = timers.clone();
        assert_eq!(ask(&mut timers, &[focus(25)], NOW), Err(Problem::Focusing));
        assert_eq!(timers, before);
        // Another length: the old one goes first
        ask(&mut timers, &[Wish::Remove(1), focus(90)], NOW).unwrap();
        assert_eq!(timers.cards(NOW, &istanbul).len(), 1);
        assert_eq!(clock(&timers, NOW), "1:30:00");
        // One more round while the end of the last one still rings
        let end = NOW + 90 * MINUTE;
        assert!(timers.update(end) && timers.is_focus_over());
        ask(&mut timers, &[focus(25)], end).unwrap();
        assert!(timers.is_focused() && timers.ringing().is_none());
        assert_eq!(timers.cards(end, &istanbul).len(), 1);

        let refused = |minutes| ask(&mut Timers::default(), &[focus(minutes)], NOW).unwrap_err();
        assert_eq!(refused(181), Problem::LongFocus);
        assert_eq!(refused(i64::MAX), Problem::LongFocus);
        for minutes in [0, -25, i64::MIN] {
            assert_eq!(refused(minutes), Problem::Unknown);
        }
    }

    #[test]
    fn a_focus_ends_with_one_sound_and_offers_a_break() {
        let mut timers = Timers::default();
        timers.focus(25, NOW).unwrap();
        assert!(!timers.is_focus_over() && !timers.offers_break(1));
        let end = NOW + 25 * MINUTE;
        timers.update(end);
        assert!(timers.is_focus_over() && timers.offers_break(1));
        let sounds = (0..240).filter(|i| timers.chime(end + i * 250)).count();
        assert_eq!(sounds, 1);

        let mut timers = Timers::default();
        timers.focus(25, NOW).unwrap();
        timers.update(NOW + DAY);
        assert!(timers.is_focus_over() && !timers.offers_break(1), "missed");
    }

    #[test]
    fn a_focus_that_was_ended_does_not_come_back_beside_a_new_one() {
        let mut timers = Timers::default();
        timers.focus(25, NOW).unwrap();
        assert!(timers.end_focus(NOW) && !timers.is_focused());
        assert!(timers.press(1, Button::Undo, NOW) && timers.is_focused());
        assert!(timers.end_focus(NOW));
        timers.focus(50, NOW).unwrap();
        assert!(!timers.press(1, Button::Undo, NOW));
        assert_eq!(timers.cards(NOW, &istanbul).len(), 1);
    }

    #[test]
    fn a_focus_needs_a_card_and_outlives_a_restart() {
        let mut timers = set(&[const {
            Wish::Stopwatch {
                name: String::new(),
            }
        }; MOST]);
        assert_eq!(timers.focus_button(), "full");
        assert_eq!(timers.focus(25, NOW), Err(Problem::Full));
        timers.press(1, Button::Remove, NOW);
        assert_eq!(timers.focus_button(), "begin");
        timers.focus(25, NOW).unwrap();
        let mut again = Timers::parse(&timers.to_text());
        assert!(again.is_focused());
        assert!(again.update(NOW + HOUR));
        let (_, line) = again.line(&istanbul).unwrap();
        assert_eq!(said(&line), "The focus ended at 11:06. I was away.");
    }

    #[test]
    fn the_sound_comes_again_but_not_forever() {
        let mut timers = set(&[countdown(1, "")]);
        assert!(!timers.chime(NOW));
        timers.update(NOW + 1000);
        let mut at = Vec::new();
        for second in 1..120 {
            if timers.chime(NOW + second * 1000) {
                at.push(second);
            }
        }
        assert_eq!((at[0], at[1], at.len()), (1, 5, 15), "{at:?}");
        assert!(timers.line(&istanbul).is_some(), "still on the card");
    }

    #[test]
    fn a_pause_holds_the_time() {
        let mut timers = set(&[countdown(300, "Tea")]);
        assert!(timers.press(1, Button::Hold, NOW + 60_000));
        assert!(!timers.update(NOW + DAY));
        assert_eq!(clock(&timers, NOW + DAY), "4:00");
        assert!(timers.press(1, Button::More, NOW + DAY));
        assert_eq!(clock(&timers, NOW + DAY), "5:00");
        assert!(timers.press(1, Button::Hold, NOW + DAY));
        assert_eq!(clock(&timers, NOW + DAY + 1000), "4:59");
        assert!(timers.update(NOW + DAY + 300_000));
        let (_, line) = timers.line(&istanbul).unwrap();
        assert!(said(&line).contains("Tea"));
    }

    #[test]
    fn a_stopwatch_counts_laps_and_pauses() {
        let mut timers = set(&[Wish::Stopwatch { name: "".into() }]);
        let card = &timers.cards(NOW + 161_640, &istanbul)[0];
        assert_eq!((&*card.clock, &*card.tenths), ("2:41", ".6"));
        assert!(timers.press(1, Button::Lap, NOW + 58_000));
        assert!(timers.press(1, Button::Lap, NOW + 100_000));
        let note = timers.cards(NOW + 100_000, &istanbul)[0].note.clone();
        assert_eq!(said(&note.unwrap()), "lap 2 · 0:42");
        assert!(timers.press(1, Button::Hold, NOW + 120_000));
        assert!(!timers.press(1, Button::Lap, NOW + 130_000));
        assert!(timers.press(1, Button::Hold, NOW + DAY));
        assert_eq!(clock(&timers, NOW + DAY + 5000), "2:05");
        assert!(!timers.update(NOW + 2 * DAY), "it never rings");
        assert_eq!(timers.cards(NOW + 2 * DAY, &istanbul)[0].tenths, "");
    }

    #[test]
    fn an_alarm_goes_by_the_clock_of_the_user() {
        let mut timers = set(&[alarm("2026-12-25", "07:30")]);
        let card = &timers.cards(NOW, &istanbul)[0];
        assert_eq!(card.clock, "07:30");
        assert_eq!(said(card.note.as_ref().unwrap()), "tomorrow, 20 h 49 min");
        let rings = NOW + (20 * 60 + 49) * MINUTE;
        assert!(!timers.update(rings - 1));
        assert!(timers.update(rings));
        assert_eq!(
            said(&timers.line(&istanbul).unwrap().1),
            "It's 07:30! Your alarm rings."
        );
        let note = |date, time| {
            said(
                set(&[alarm(date, time)]).cards(NOW, &istanbul)[0]
                    .note
                    .as_ref()
                    .unwrap(),
            )
        };
        assert_eq!(note("2026-12-24", "10:42"), "today, 1 min");
        assert_eq!(note("2026-12-24", "12:41"), "today, 2 h");
        assert_eq!(note("2026-12-27", "00:00"), "in 3 days");
    }

    #[test]
    fn an_alarm_from_the_panel_rings_today_or_tomorrow() {
        // It is 10:41
        let next = |minutes| next_time(minutes, NOW, &istanbul).unwrap();
        assert_eq!(next(10 * 60 + 42), (NOW + MINUTE, false));
        assert_eq!(next(10 * 60 + 41), (NOW + DAY, true), "not at once");
        assert_eq!(next(0), (NOW + 13 * HOUR + 19 * MINUTE, true));
        let mut timers = Timers::default();
        for _ in 0..MOST {
            assert!(!timers.is_full());
            timers.alarm(7 * 60, NOW, &istanbul).unwrap();
        }
        assert!(timers.is_full());
        assert_eq!(timers.alarm(7 * 60, NOW, &istanbul), Err(Problem::Full));
        assert!(timers.press(1, Button::Remove, NOW) && !timers.is_full());
        // The night the clocks go forward: 07:00 is 9 hours after 21:00
        let evening = 1_806_195_600_000 - 5 * HOUR;
        let next = next_time(7 * 60, evening, &berlin).unwrap();
        assert_eq!(next, (evening + 9 * HOUR, true));
    }

    #[test]
    fn one_that_comes_again_rings_even_without_room() {
        let mut timers = set(&[const {
            Wish::Countdown {
                seconds: 86_400,
                name: String::new(),
            }
        }; MOST]);
        timers.recur(1, "", NOW);
        assert!(timers.update(NOW + 1000) && timers.chime(NOW + 1000));
        assert_eq!(timers.ringing(), Some(5));
        // Later, but not another day
        assert!(timers.press(5, Button::Snooze, NOW + 2000));
        assert!(timers.update(NOW + 2000 + SNOOZE));
        // Nobody has answered until the next day
        timers.recur(1, "", NOW + DAY);
        assert!(timers.update(NOW + DAY));
        assert_eq!(timers.cards(NOW + DAY, &istanbul).len(), MOST + 1);
        assert!(timers.press(6, Button::Done, NOW + DAY));
        assert!(timers.ringing().is_none_or(|id| id < 5));

        let mut late = Timers::default();
        late.recur(1, "", NOW - HOUR);
        assert!(late.update(NOW) && !late.chime(NOW), "missed quietly");
    }

    #[test]
    fn summer_time_does_not_move_an_alarm() {
        let mut timers = Timers::default();
        let days = [alarm("2027-03-27", "07:00"), alarm("2027-03-28", "07:00")];
        timers.fulfil(&days, NOW, &berlin).unwrap();
        assert_eq!(timers.list[1].mark - timers.list[0].mark, 23 * HOUR);
        assert!(
            timers
                .cards(NOW, &berlin)
                .iter()
                .all(|c| c.clock == "07:00")
        );
    }

    #[test]
    fn turns_nonsense_away() {
        let refused = |wish: Wish| {
            Timers::default()
                .fulfil(&[wish], NOW, &istanbul)
                .unwrap_err()
        };
        for seconds in [0, -5, i64::MIN] {
            assert_eq!(refused(countdown(seconds, "")), Problem::Unknown);
        }
        assert_eq!(refused(countdown(86_401, "")), Problem::TooLong);
        assert_eq!(refused(countdown(i64::MAX, "")), Problem::TooLong);
        assert_eq!(refused(alarm("2026-12-24", "10:41")), Problem::Past);
        assert_eq!(refused(alarm("1969-01-01", "10:41")), Problem::Past);
        assert_eq!(refused(alarm("2028-01-01", "10:41")), Problem::TooFar);
        for (date, time) in [
            ("tomorrow", "07:30"),
            ("2026-13-01", "07:30"),
            ("2027-02-29", "07:30"),
            ("2026-12-25", "24:00"),
            ("2026-12-25", "7"),
            ("2026-12-25", "-7:30"),
        ] {
            assert_eq!(
                refused(alarm(date, time)),
                Problem::Unknown,
                "{date} {time}"
            );
        }
        for wish in [Wish::Pause(1), Wish::Remove(-1), Wish::Lap(0)] {
            assert_eq!(refused(wish), Problem::Unknown);
        }
        let mut timers = set(&[alarm("2026-12-25", "07:30")]);
        for wish in [
            Wish::Pause(1),
            Wish::Lap(1),
            Wish::Extend {
                timer: 1,
                seconds: 60,
            },
        ] {
            assert_eq!(
                timers.fulfil(&[wish], NOW, &istanbul),
                Err(Problem::Unknown)
            );
        }
    }

    #[test]
    fn all_wishes_come_true_or_none() {
        let mut timers = set(&[countdown(60, "")]);
        let before = timers.clone();
        let wishes = [countdown(5, ""), Wish::Pause(1), Wish::Remove(7)];
        assert_eq!(
            timers.fulfil(&wishes, NOW, &istanbul),
            Err(Problem::Unknown)
        );
        assert_eq!(timers, before);
        let five: Vec<_> = (0..5).map(|_| countdown(5, "")).collect();
        assert_eq!(
            Timers::default().fulfil(&five, NOW, &istanbul),
            Err(Problem::Full)
        );
    }

    #[test]
    fn a_deleted_one_can_be_brought_back_for_a_moment() {
        let mut timers = set(&[countdown(300, "")]);
        assert!(timers.press(1, Button::Remove, NOW));
        assert!(!timers.press(1, Button::More, NOW));
        assert!(!timers.is_at_edge());
        assert!(timers.describe(NOW, &istanbul).is_empty());
        timers.update(NOW + 5000);
        assert!(timers.press(1, Button::Undo, NOW + 5000));
        assert_eq!(clock(&timers, NOW + 5000), "4:55");
        assert!(timers.press(1, Button::Remove, NOW + 6000));
        timers.update(NOW + 12_000);
        assert!(timers.is_empty());
    }

    #[test]
    fn a_deleted_one_stands_still_until_it_is_brought_back() {
        let stopwatch = Wish::Stopwatch {
            name: String::new(),
        };
        let mut timers = set(&[countdown(300, ""), stopwatch]);
        timers.focus(25, NOW).unwrap();
        for id in 1..=3 {
            assert!(timers.press(id, Button::Remove, NOW + 10_300));
        }
        let before = timers.cards(NOW + 10_300, &istanbul);
        assert_eq!(timers.cards(NOW + 15_900, &istanbul), before);
        let shown = |card: &Card| card.clock.clone() + &card.tenths;
        assert_eq!(shown(&before[1]), "0:10.3");
        // Whoever only slipped has lost nothing
        assert!(timers.press(2, Button::Undo, NOW + 16_000));
        assert_eq!(shown(&timers.cards(NOW + 16_000, &istanbul)[1]), "0:16.0");
    }

    #[test]
    fn deleted_ones_make_room() {
        let mut timers = set(&[countdown(9, ""), countdown(9, "")]);
        timers
            .fulfil(&[countdown(9, ""), countdown(9, "")], NOW, &istanbul)
            .unwrap();
        timers.press(2, Button::Remove, NOW);
        timers.fulfil(&[countdown(9, "")], NOW, &istanbul).unwrap();
        assert_eq!(timers.cards(NOW, &istanbul).len(), MOST);
        assert!(!timers.press(2, Button::Undo, NOW));
    }

    #[test]
    fn what_was_slept_through_is_missed_quietly() {
        for (wish, line) in [
            (
                countdown(300, "Tea"),
                "The countdown ended at 10:46. I was away.",
            ),
            (
                alarm("2026-12-24", "10:46"),
                "I missed the alarm at 10:46. I was away.",
            ),
        ] {
            let saved = set(&[wish]).to_text();
            let mut timers = Timers::parse(&saved);
            assert!(timers.update(NOW + HOUR));
            assert!(!timers.chime(NOW + HOUR));
            assert_eq!(said(&timers.line(&istanbul).unwrap().1), line);
        }
    }

    #[test]
    fn rings_again_later() {
        let mut timers = set(&[alarm("2026-12-24", "10:42")]);
        let rings = NOW + MINUTE;
        assert!(!timers.press(1, Button::Snooze, NOW));
        timers.update(rings);
        assert!(timers.press(1, Button::Snooze, rings + 2000));
        assert_eq!(clock(&timers, rings), "10:47");
        assert!(!timers.update(rings + 3000));
        assert!(timers.update(rings + 2000 + SNOOZE));
        assert!(timers.answer_all() && timers.is_empty());

        let mut timers = set(&[countdown(60, "")]);
        timers.update(rings);
        let more = Wish::Extend {
            timer: 1,
            seconds: 120,
        };
        timers.fulfil(&[more], rings, &istanbul).unwrap();
        let card = &timers.cards(rings, &istanbul)[0];
        assert_eq!(
            (&*card.clock, card.rest, card.state),
            ("2:00", 10, State::Running)
        );
    }

    #[test]
    fn an_alarm_stands_at_the_edge_only_while_it_rings() {
        let mut timers = set(&[alarm("2026-12-24", "10:42")]);
        assert!(!timers.is_at_edge());
        timers.update(NOW + MINUTE);
        assert!(timers.is_at_edge());
        assert!(set(&[countdown(5, "")]).is_at_edge());
    }

    #[test]
    fn says_how_long_it_really_was() {
        let line = |seconds| {
            let mut timers = set(&[countdown(seconds, "")]);
            timers.update(NOW + seconds as u64 * SECOND);
            said(&timers.line(&istanbul).unwrap().1)
        };
        for (seconds, length) in [
            (1, "1 second"),
            (10, "10 seconds"),
            (60, "1 minute"),
            (90, "1 minute 30 seconds"),
            (3600, "1 h"),
            (3900, "1 h 5 min"),
        ] {
            assert_eq!(line(seconds), format!("Time's up after {length}!"));
        }
    }

    #[test]
    fn answers_one_after_the_other() {
        let mut timers = set(&[10, 15, 20].map(|seconds| countdown(seconds, "")));
        for at in [10, 15, 20] {
            assert!(timers.update(NOW + at * SECOND));
        }
        let mut order = Vec::new();
        while let Some(id) = timers.ringing() {
            order.push(id);
            assert!(timers.press(id, Button::Done, NOW + 30 * SECOND));
        }
        assert_eq!(order, [3, 2, 1]);
    }

    #[test]
    fn survives_being_written_down() {
        let mut timers = set(&[
            countdown(300, "Çay  ve\nkek"),
            alarm("2026-12-25", "07:30"),
            Wish::Stopwatch { name: "".into() },
        ]);
        timers.press(3, Button::Lap, NOW + 9000);
        timers.press(3, Button::Hold, NOW + 10_000);
        let read = Timers::parse(&timers.to_text());
        assert_eq!(read, timers);
        assert_eq!(said(&read.cards(NOW, &istanbul)[0].title), "Çay ve kek");
        let damaged = "countdown\nalarm x 0 - 0 0 0 \nnap 1 1 - 0 0 0 \n\u{0}\n\
                       countdown 99999999999999999999 1 - 0 0 0 \nalarm 5 0 - 0 0 0";
        assert_eq!(Timers::parse(damaged).list.len(), 1);
    }

    #[test]
    fn an_ai_reads_what_is_there() {
        assert_eq!(
            written_moment(NOW, &istanbul),
            "Thursday, 2026-12-24, 10:41"
        );
        let evening = |at: u64| written_moment(at, &|_| -11 * 3600);
        assert_eq!(evening(NOW), "Wednesday, 2026-12-23, 20:41");
        assert_eq!(month(NOW, &istanbul), (2026, 12));
        assert_eq!(days(today(NOW, &istanbul)), local(NOW, &istanbul).0);
        let new_year = moment((2027, 1, 1), 0, &istanbul).unwrap();
        assert_eq!(today(new_year, &istanbul), (2027, 1, 1));
        assert_eq!(today(new_year - 1, &istanbul), (2026, 12, 31));
        let timers = set(&[countdown(300, "a \"b\""), alarm("2026-12-25", "07:30")]);
        assert_eq!(
            timers.describe(NOW, &istanbul),
            [
                "timer 1, countdown \"a 'b'\": 5:00 left",
                "timer 2, alarm: rings on Friday, 2026-12-25, 07:30"
            ]
        );
    }

    #[test]
    fn the_calendar_agrees_in_both_directions() {
        for day in (0..60_000).step_by(13) {
            let (year, month, date) = civil(day);
            assert_eq!(days((year as u16, month as u8, date as u8)), day);
        }
    }
}
