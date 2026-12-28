//! Alarms that ring again and again on certain days. When one is due it becomes an ordinary alarm in
//! `timers`, which rings, can wait five minutes and goes away. The one here stays and waits for its
//! next day.

use std::slice;

use crate::timers::{
    DAY, LOOK_EVERY, Offset, Problem, Timers, UNDO_FOR, Wish, clock_minutes, local, moment_of_day,
    quoted, tidy, written_minutes,
};

/// There is no room for more on the page with the tools.
pub const MOST: usize = 3;

/// The days as an AI names them.
pub const NAMES: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];

/// An AI tells everything that runs apart by one number, so those of the alarms here begin where
/// those of the timers never come.
const FIRST: i64 = 10_000;

/// Days of the week, Monday first, each one bit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Days(u8);

impl Days {
    pub const DAILY: Days = Days(0b111_1111);
    pub const WEEKDAYS: Days = Days(0b001_1111);
    pub const WEEKEND: Days = Days(0b110_0000);

    /// `day` counts from 1970, which began on a Thursday.
    fn has(self, day: i64) -> bool {
        self.0 >> (day + 3).rem_euclid(7) & 1 == 1
    }

    /// Nothing without any day, or with one that does not exist.
    fn from_names(names: &[String]) -> Option<Self> {
        let mut days = 0;
        for name in names {
            days |= 1 << NAMES.iter().position(|known| known == name)?;
        }
        (days > 0).then_some(Self(days))
    }

    /// As `NAMES` has them, with commas. Nothing if one does not exist or there is none.
    pub fn parse(text: &str) -> Option<Self> {
        let names: Vec<_> = text.split(',').map(String::from).collect();
        Self::from_names(&names)
    }

    pub fn to_text(self) -> String {
        let names: Vec<_> = self.each().map(|day| NAMES[day]).collect();
        names.join(",")
    }

    /// With this day, 0 for Monday, or without it if it was there. Nothing if none is left.
    pub fn toggled(days: Option<Self>, day: usize) -> Option<Self> {
        let days = days.map_or(0, |days| days.0) ^ (1 << (day % 7));
        (days > 0).then_some(Self(days))
    }

    /// The days from Monday on, with 0 for Monday.
    pub fn each(self) -> impl Iterator<Item = usize> {
        (0..7).filter(move |day| self.0 >> day & 1 == 1)
    }

    /// For QML. Days that have no name together are numbers such as `1 4`, with 0 for Sunday.
    pub fn name(self) -> String {
        match self {
            Days::DAILY => "daily".into(),
            Days::WEEKDAYS => "weekdays".into(),
            Days::WEEKEND => "weekend".into(),
            _ => {
                let days: Vec<_> = self.each().map(|day| ((day + 1) % 7).to_string()).collect();
                days.join(" ")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Alarm {
    id: u64,
    /// Since midnight, by the user's clock.
    minutes: i64,
    days: Days,
    name: String,
    on: bool,
    /// When it rings next. It is written down, so that one that was missed is noticed.
    next: u64,
    removed: Option<u64>,
}

/// The first time after `now` when a clock shows these minutes on one of the days.
fn following(minutes: i64, days: Days, now: u64, offset: Offset) -> u64 {
    let today = local(now, offset).0;
    (today..today + 9)
        .filter(|day| days.has(*day))
        .filter_map(|day| moment_of_day(day, minutes, offset))
        .find(|at| *at > now)
        // Only without any day, which `parse` and `set` turn away
        .unwrap_or(u64::MAX)
}

impl Alarm {
    fn rings(&self) -> bool {
        self.on && self.removed.is_none()
    }

    fn wait(&mut self, now: u64, offset: Offset) {
        self.next = following(self.minutes, self.days, now, offset);
    }

    /// When it was due last, if it has been since the last look. However long nobody was there, it
    /// is only one.
    fn due(&mut self, now: u64, offset: Offset) -> Option<u64> {
        if !self.rings() {
            return None;
        }
        let mut due = None;
        if self.next <= now {
            let mut at = self.next.max(now.saturating_sub(8 * DAY));
            if at > self.next {
                at = following(self.minutes, self.days, at, offset);
            }
            while at <= now {
                due = Some(at);
                at = following(self.minutes, self.days, at, offset);
            }
        }
        // Also when it was not due: somebody may have set the clock or travelled
        self.wait(now, offset);
        due
    }
}

/// What there is to press on a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    Switch,
    Remove,
    Undo,
}

impl Press {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "switch" => Press::Switch,
            "remove" => Press::Remove,
            "undo" => Press::Undo,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Alarms {
    /// Each keeps its place, so that no row jumps when another one goes.
    places: [Option<Alarm>; MOST],
    count: u64,
}

impl Alarms {
    fn there(&self) -> impl Iterator<Item = &Alarm> {
        self.places.iter().flatten()
    }

    /// Whether the clock has to be looked at for them.
    pub fn is_idle(&self) -> bool {
        self.there()
            .all(|alarm| !alarm.on && alarm.removed.is_none())
    }

    pub fn is_full(&self) -> bool {
        self.there().filter(|a| a.removed.is_none()).count() >= MOST
    }

    /// Returns whether there was room. The same one again is only switched on, and keeps its name
    /// unless there is a new one.
    pub fn set(&mut self, minutes: i64, days: Days, name: &str, now: u64, offset: Offset) -> bool {
        let name = tidy(name);
        let same = |alarm: &&mut Alarm| (alarm.minutes, alarm.days) == (minutes, days);
        if let Some(alarm) = self.places.iter_mut().flatten().find(same) {
            alarm.on = true;
            alarm.removed = None;
            if !name.is_empty() {
                alarm.name = name;
            }
            alarm.wait(now, offset);
            return true;
        }
        let free = self.places.iter().position(Option::is_none);
        let gone = |place: &Option<Alarm>| place.as_ref().is_some_and(|a| a.removed.is_some());
        let Some(place) = free.or_else(|| self.places.iter().position(gone)) else {
            return false;
        };
        self.count += 1;
        self.places[place] = Some(Alarm {
            id: self.count,
            minutes,
            days,
            name,
            on: true,
            next: following(minutes, days, now, offset),
            removed: None,
        });
        true
    }

    /// Returns whether anything has changed.
    pub fn press(&mut self, id: u64, press: Press, now: u64, offset: Offset) -> bool {
        let Some(alarm) = self.places.iter_mut().flatten().find(|a| a.id == id) else {
            return false;
        };
        match (press, alarm.removed) {
            (Press::Switch, None) => alarm.on = !alarm.on,
            (Press::Remove, None) => alarm.removed = Some(now),
            (Press::Undo, Some(_)) => alarm.removed = None,
            _ => return false,
        }
        alarm.wait(now, offset);
        true
    }

    /// Does what an AI wants of an alarm here. Returns whether the wish was for one at all.
    fn grant(&mut self, wish: &Wish, now: u64, offset: Offset) -> Result<bool, Problem> {
        let (timer, press) = match wish {
            Wish::Repeat { days, time, name } => {
                let days = Days::from_names(days).ok_or(Problem::Unknown)?;
                let minutes = clock_minutes(time).ok_or(Problem::Unknown)?;
                return if self.set(minutes, days, name, now, offset) {
                    Ok(true)
                } else {
                    Err(Problem::ManyRepeats)
                };
            }
            Wish::Remove(timer) => (*timer, Press::Remove),
            Wish::Pause(timer) | Wish::Resume(timer) => (*timer, Press::Switch),
            _ => return Ok(false),
        };
        let Some(id) = timer.checked_sub(FIRST).filter(|id| *id > 0) else {
            return Ok(false);
        };
        let there = |alarm: &&Alarm| alarm.id == id as u64 && alarm.removed.is_none();
        let on = self.there().find(there).ok_or(Problem::Unknown)?.on;
        let already = matches!(
            (wish, on),
            (Wish::Pause(_), false) | (Wish::Resume(_), true)
        );
        if !already {
            self.press(id as u64, press, now, offset);
        }
        Ok(true)
    }

    /// A line for each, for an AI.
    pub fn describe(&self) -> Vec<String> {
        let there = self.there().filter(|alarm| alarm.removed.is_none());
        let line = |alarm: &Alarm| {
            let days: Vec<_> = alarm.days.each().map(|day| NAMES[day]).collect();
            format!(
                "timer {}, repeat{}: rings at {} on {}{}",
                FIRST + alarm.id as i64,
                quoted(&alarm.name),
                written_minutes(alarm.minutes),
                days.join(", "),
                if alarm.on { "" } else { ", paused" }
            )
        };
        there.map(line).collect()
    }

    /// What the user calls it.
    pub fn name(&self, id: u64) -> &str {
        let alarm = self.there().find(|alarm| alarm.id == id);
        alarm.map_or("", |alarm| &alarm.name)
    }

    /// Looks at the clock. Returns which are due and since when. Whenever there are any, all have
    /// to be written down again.
    pub fn update(&mut self, now: u64, offset: Offset) -> Vec<(u64, u64)> {
        for place in &mut self.places {
            let removed = place.as_ref().and_then(|alarm| alarm.removed);
            if removed.is_some_and(|at| now.abs_diff(at) >= UNDO_FOR) {
                *place = None;
            }
        }
        let all = self.places.iter_mut().flatten();
        all.filter_map(|alarm| Some((alarm.id, alarm.due(now, offset)?)))
            .collect()
    }

    /// Milliseconds until something looks different.
    pub fn next_look(&self, now: u64) -> u64 {
        let next = self.there().filter_map(|alarm| match alarm.removed {
            Some(_) => Some(1000),
            None => alarm.on.then(|| alarm.next.saturating_sub(now).max(1)),
        });
        next.min().unwrap_or(LOOK_EVERY).min(LOOK_EVERY)
    }

    /// One line for each place, empty if nobody has it. With tabs in between: number, time, days,
    /// `on`, `off` or `removed`, and its name.
    pub fn rows(&self) -> impl Iterator<Item = String> {
        self.places.iter().map(|place| {
            let Some(alarm) = place else {
                return String::new();
            };
            let state = match (alarm.removed, alarm.on) {
                (Some(_), _) => "removed",
                (None, true) => "on",
                (None, false) => "off",
            };
            let time = written_minutes(alarm.minutes);
            let (days, name) = (alarm.days.name(), &alarm.name);
            format!("{}\t{time}\t{days}\t{state}\t{name}", alarm.id)
        })
    }

    pub fn to_text(&self) -> String {
        let there = self.there().filter(|alarm| alarm.removed.is_none());
        let line = |alarm: &Alarm| {
            let on = if alarm.on { "on" } else { "off" };
            let (minutes, days) = (alarm.minutes, alarm.days.0);
            format!("{minutes} {days} {on} {} {}\n", alarm.next, alarm.name)
        };
        there.map(line).collect()
    }

    /// Lines that make no sense are left out.
    pub fn parse(text: &str) -> Self {
        let mut alarms = Self::default();
        let read = text.lines().filter_map(|line| {
            let mut parts = line.splitn(5, ' ');
            let mut part = || parts.next();
            let (minutes, days, on, next) = (part()?, part()?, part()?, part()?);
            Some(Alarm {
                id: 0,
                minutes: minutes.parse().ok().filter(|m| (0..24 * 60).contains(m))?,
                days: Days(days.parse().ok().filter(|d| (1..128).contains(d))?),
                // 0.44 has written none
                name: tidy(part().unwrap_or_default()),
                on: on == "on",
                // Nothing may be so large that adding to it fails
                next: next.parse().ok().filter(|&n: &u64| n < 1 << 53)?,
                removed: None,
            })
        });
        for (place, alarm) in alarms.places.iter_mut().zip(read) {
            alarms.count += 1;
            *place = Some(Alarm {
                id: alarms.count,
                ..alarm
            });
        }
        alarms
    }
}

/// Does everything an AI wants of the timers and the alarms here, or nothing of it.
pub fn fulfil(
    timers: &mut Timers,
    alarms: &mut Alarms,
    wishes: &[Wish],
    now: u64,
    offset: Offset,
) -> Result<(), Problem> {
    let (mut new_timers, mut new_alarms) = (timers.clone(), alarms.clone());
    for wish in wishes {
        if !new_alarms.grant(wish, now, offset)? {
            new_timers.fulfil(slice::from_ref(wish), now, offset)?;
        }
    }
    (*timers, *alarms) = (new_timers, new_alarms);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: u64 = 60_000;
    const HOUR: u64 = 60 * MINUTE;
    /// Thursday, 2026-12-24, 10:41 in Istanbul
    const NOW: u64 = 1_798_098_060_000;
    const LUNCH: i64 = 12 * 60 + 30;
    /// From `NOW` to the next 12:30
    const TO_LUNCH: u64 = 109 * MINUTE;

    fn istanbul(_: u64) -> i64 {
        3 * 3600
    }

    /// Clocks go forward on Sunday, 2027-03-28 at 01:00 UTC.
    fn berlin(at: u64) -> i64 {
        if at < 1_806_195_600_000 { 3600 } else { 7200 }
    }

    fn set(minutes: i64, days: Days) -> Alarms {
        let mut alarms = Alarms::default();
        assert!(alarms.set(minutes, days, "", NOW, &istanbul));
        alarms
    }

    /// Days after `NOW` on which it rings, in two weeks.
    fn rings(days: Days) -> Vec<u64> {
        let mut alarms = set(LUNCH, days);
        let lunch = NOW + TO_LUNCH;
        let due = |day: &u64| {
            assert!(alarms.update(lunch + day * DAY - 1, &istanbul).is_empty());
            let due = alarms.update(lunch + day * DAY, &istanbul);
            assert!(
                alarms
                    .update(lunch + day * DAY + 1000, &istanbul)
                    .is_empty()
            );
            due == [(1, lunch + day * DAY)]
        };
        (0..14).filter(due).collect()
    }

    #[test]
    fn rings_once_on_each_of_its_days() {
        assert_eq!(rings(Days::DAILY).len(), 14);
        // It is a Thursday
        assert_eq!(rings(Days::WEEKDAYS), [0, 1, 4, 5, 6, 7, 8, 11, 12, 13]);
        assert_eq!(rings(Days::WEEKEND), [2, 3, 9, 10]);
        assert_eq!(rings(Days(0b1000)), [0, 7], "only Thursdays");
    }

    #[test]
    fn one_for_a_time_that_is_over_waits_for_the_next_day() {
        let mut alarms = set(10 * 60 + 41, Days::DAILY);
        assert!(alarms.update(NOW + MINUTE, &istanbul).is_empty());
        assert_eq!(alarms.update(NOW + DAY, &istanbul), [(1, NOW + DAY)]);
    }

    #[test]
    fn however_many_were_missed_it_is_told_once() {
        let saved = set(LUNCH, Days::WEEKDAYS).to_text();
        for (away, last) in [(1, 0), (4, 1), (30, 29), (3650, 3648)] {
            let mut alarms = Alarms::parse(&saved);
            let back = NOW + away * DAY;
            let due = alarms.update(back, &istanbul);
            assert_eq!(due, [(1, NOW + TO_LUNCH + last * DAY)], "{away} days");
            assert!(alarms.update(back + 1000, &istanbul).is_empty());
            // Written down after that, it is not told again after a restart
            let mut again = Alarms::parse(&alarms.to_text());
            assert!(again.update(back + 2000, &istanbul).is_empty());
        }
    }

    #[test]
    fn summer_time_does_not_move_it() {
        let mut alarms = Alarms::default();
        // Saturday, 2027-03-27, 21:00 in Berlin
        let evening = 1_806_195_600_000 - 5 * HOUR;
        alarms.set(7 * 60, Days::DAILY, "", evening, &berlin);
        let sunday = evening + 9 * HOUR;
        assert_eq!(alarms.update(sunday, &berlin), [(1, sunday)]);
        assert_eq!(alarms.update(sunday + DAY, &berlin), [(1, sunday + DAY)]);
    }

    #[test]
    fn follows_a_clock_that_was_set_back() {
        let mut alarms = set(LUNCH, Days::DAILY);
        let lunch = NOW + TO_LUNCH;
        assert_eq!(alarms.update(lunch + 3 * DAY, &istanbul).len(), 1);
        assert!(alarms.update(lunch - HOUR, &istanbul).is_empty());
        assert_eq!(alarms.update(lunch, &istanbul), [(1, lunch)]);
    }

    #[test]
    fn one_that_is_off_keeps_quiet_and_misses_nothing() {
        let mut alarms = set(LUNCH, Days::DAILY);
        assert!(alarms.press(1, Press::Switch, NOW, &istanbul) && alarms.is_idle());
        assert!(alarms.update(NOW + DAY, &istanbul).is_empty());
        let back = NOW + 5 * DAY;
        assert!(alarms.press(1, Press::Switch, back, &istanbul) && !alarms.is_idle());
        assert!(alarms.update(back, &istanbul).is_empty());
        assert_eq!(alarms.update(back + TO_LUNCH, &istanbul).len(), 1);
    }

    #[test]
    fn a_deleted_one_can_be_brought_back_for_a_moment() {
        let mut alarms = set(LUNCH, Days::DAILY);
        alarms.set(LUNCH, Days::WEEKEND, "", NOW, &istanbul);
        assert!(alarms.press(1, Press::Remove, NOW, &istanbul));
        assert!(!alarms.press(1, Press::Switch, NOW, &istanbul));
        assert_eq!(alarms.to_text().lines().count(), 1);
        alarms.update(NOW + 5000, &istanbul);
        assert!(alarms.press(1, Press::Undo, NOW + 5000, &istanbul));
        assert!(alarms.press(1, Press::Remove, NOW + 5000, &istanbul));
        alarms.update(NOW + 11_000, &istanbul);
        assert!(!alarms.press(1, Press::Undo, NOW + 11_000, &istanbul));
        let rows: Vec<_> = alarms.rows().collect();
        assert_eq!(rows, ["", "2\t12:30\tweekend\ton\t", ""], "keeps its place");
    }

    #[test]
    fn there_is_room_for_three_and_none_twice() {
        let mut alarms = set(LUNCH, Days::DAILY);
        alarms.press(1, Press::Switch, NOW, &istanbul);
        assert!(alarms.set(LUNCH, Days::DAILY, "", NOW, &istanbul));
        assert_eq!(alarms.rows().next().unwrap(), "1\t12:30\tdaily\ton\t");
        assert!(alarms.set(0, Days::DAILY, "", NOW, &istanbul) && !alarms.is_full());
        assert!(alarms.set(1, Days::DAILY, "", NOW, &istanbul) && alarms.is_full());
        assert!(!alarms.set(2, Days::DAILY, "", NOW, &istanbul));
        assert!(alarms.press(2, Press::Remove, NOW, &istanbul));
        assert!(alarms.set(2, Days::DAILY, "", NOW, &istanbul));
        assert!(!alarms.press(2, Press::Undo, NOW, &istanbul));
    }

    fn wish(days: &[&str], time: &str, name: &str) -> Wish {
        Wish::Repeat {
            days: days.iter().map(ToString::to_string).collect(),
            time: time.into(),
            name: name.into(),
        }
    }

    #[test]
    fn an_ai_sets_and_changes_them_together_with_timers() {
        let (mut timers, mut alarms) = (Timers::default(), Alarms::default());
        let mut ask = |wishes: &[Wish]| {
            let done = fulfil(&mut timers, &mut alarms, wishes, NOW, &istanbul);
            let lines = [timers.describe(NOW, &istanbul), alarms.describe()].concat();
            (done, lines, alarms.rows().next().unwrap())
        };
        let tea = Wish::Countdown {
            seconds: 300,
            name: "".into(),
        };
        let (done, lines, row) = ask(&[wish(&["tue", "sun"], "14:00", "Çöp \"at\""), tea]);
        assert_eq!(done, Ok(()));
        let countdown = "timer 1, countdown: 5:00 left";
        let trash = "timer 10001, repeat \"Çöp 'at'\": rings at 14:00 on tue, sun";
        assert_eq!(lines, [countdown, trash]);
        assert_eq!(row, "1\t14:00\t2 0\ton\tÇöp \"at\"");

        let paused = format!("{trash}, paused");
        for (change, expected) in [
            (Wish::Pause(10_001), &*paused),
            (Wish::Pause(10_001), &*paused),
            (Wish::Resume(10_001), trash),
            (Wish::Resume(10_001), trash),
        ] {
            let (done, lines, _) = ask(&[change]);
            assert_eq!((done, &*lines[1]), (Ok(()), expected));
        }
        // All or nothing, also across both
        for wrong in [
            Wish::Remove(10_002),
            Wish::Lap(10_001),
            wish(&[], "14:00", ""),
            wish(&["tuesday"], "14:00", ""),
            wish(&["tue"], "24:00", ""),
        ] {
            let (done, lines, _) = ask(&[Wish::Remove(1), Wish::Remove(10_001), wrong]);
            assert_eq!(done, Err(Problem::Unknown));
            assert_eq!(lines, [countdown, trash]);
        }
        // Moved to another time
        let (done, lines, _) = ask(&[Wish::Remove(10_001), wish(&["mon"], "9:05", "")]);
        assert_eq!(done, Ok(()));
        assert_eq!(lines[1], "timer 10002, repeat: rings at 09:05 on mon");
        let many = ["10:00", "11:00", "12:00"].map(|time| wish(&["mon"], time, ""));
        assert_eq!(ask(&many).0, Err(Problem::ManyRepeats));
    }

    #[test]
    fn the_same_one_again_takes_only_a_new_name() {
        let mut alarms = Alarms::default();
        for (name, expected) in [("Ilaç", "Ilaç"), ("", "Ilaç"), ("Su", "Su")] {
            assert!(alarms.set(LUNCH, Days::DAILY, name, NOW, &istanbul));
            assert_eq!(alarms.name(1), expected);
        }
    }

    #[test]
    fn days_are_picked_one_by_one() {
        let pick = |days, picked: &[usize]| picked.iter().fold(days, |d, i| Days::toggled(d, *i));
        assert_eq!(pick(None, &[0, 1, 2, 3, 4]), Some(Days::WEEKDAYS));
        assert_eq!(pick(Some(Days::WEEKDAYS), &[5, 6]), Some(Days::DAILY));
        assert_eq!(pick(Some(Days::WEEKEND), &[5, 6]), None);
        let some = pick(None, &[1, 6]).unwrap();
        assert_eq!(
            (some.name(), some.to_text()),
            ("2 0".into(), "tue,sun".into())
        );
        assert_eq!(Days::parse("tue,sun"), Some(some));
        for wrong in ["", "tue,", "tue sun", "2"] {
            assert_eq!(Days::parse(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn survives_being_written_down() {
        let mut alarms = set(LUNCH, Days::DAILY);
        alarms.set(0, Days::WEEKEND, "Öğle  uykusu", NOW, &istanbul);
        alarms.press(2, Press::Switch, NOW, &istanbul);
        assert_eq!(Alarms::parse(&alarms.to_text()), alarms);
        assert_eq!(alarms.name(2), "Öğle uykusu");
        let damaged = "450\n1440 127 on 5\n-1 127 on 5\n450 0 on 5\n450 128 on 5\n\
                       450 31 on 99999999999999999\n450 31 on\n\u{0}\n450 31 on 5";
        assert_eq!(Alarms::parse(damaged).there().count(), 1);
        assert_eq!(Alarms::parse(&"450 31 on 5\n".repeat(9)).there().count(), 3);
    }
}
