//! What is new about AI agents and worth coming out for: someone waits, a limit runs low or starts
//! anew, a long job is done.

use std::mem;

use crate::acts::Act;
use crate::agents::{Limit, Session, State};
use crate::settings::Settings;

/// A state has to last this many seconds. Some questions answer themselves, and an agent often
/// goes on right after it seems done.
const SETTLED: u64 = 4;
/// Shorter jobs are not worth a word.
const LONG_JOB: u64 = 2 * 60;
/// How long the user can read it before the next piece of news has its turn.
const TELL_FOR: u64 = 30;
/// After this long, nobody wants to hear about it any more.
const OLD: u64 = 60 * 60;
/// Percent of a limit worth a warning.
const STAGES: [u8; 2] = [80, 95];
/// Longer names of folders are cut.
const NAME: usize = 20;

/// The most important first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Topic {
    Waits,
    Limit,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Story {
    id: u64,
    topic: Topic,
    /// The session or the limit it is about.
    about: String,
    act: Act,
    line: String,
    born: u64,
    /// Since when the user can read it.
    told: Option<u64>,
    called: bool,
}

impl Story {
    pub fn line(&self) -> &str {
        &self.line
    }

    /// What Peeko does about it, and a number that no other story has.
    pub fn act(&self) -> (u64, Act) {
        (self.id, self.act)
    }

    fn is_over(&self, now: u64) -> bool {
        self.told.is_some_and(|at| now.abs_diff(at) >= TELL_FOR)
    }
}

/// What is remembered of a session.
#[derive(Debug)]
struct Job {
    session: Session,
    since: u64,
    /// Seconds of work, without the time it waited for the user.
    worked: u64,
    /// What there is to say about its state has been said.
    reported: bool,
}

/// Compares what agents do with what they did before.
#[derive(Debug, Default)]
pub struct Reporter {
    jobs: Vec<Job>,
    limits: Vec<Limit>,
    stories: Vec<Story>,
    count: u64,
}

fn stage(percent: u8) -> usize {
    STAGES.iter().filter(|&&stage| percent >= stage).count()
}

fn short(folder: &str) -> String {
    if folder.chars().count() <= NAME {
        return folder.into();
    }
    let start: String = folder.chars().take(NAME - 3).collect();
    format!("{start}...")
}

fn title(limit: &str) -> String {
    match limit {
        "5 hours" => "the 5-hour limit".into(),
        "Week" => "the weekly limit".into(),
        other => format!("the {} limit", short(other)),
    }
}

impl Reporter {
    pub fn meet(&mut self, sessions: &[Session], now: u64) {
        let mut before = mem::take(&mut self.jobs);
        self.jobs = sessions
            .iter()
            .map(|session| {
                let known = before.iter().position(|job| job.session.id == session.id);
                let Some(mut job) = known.map(|i| before.swap_remove(i)) else {
                    return Job {
                        session: session.clone(),
                        since: now,
                        worked: 0,
                        reported: false,
                    };
                };
                if job.session.state != session.state {
                    let lasted = now.saturating_sub(job.since);
                    match job.session.state {
                        State::Working => job.worked += lasted,
                        // A short rest does not end a job
                        State::Idle if job.reported || lasted >= SETTLED => job.worked = 0,
                        _ => {}
                    }
                    job.since = now;
                    job.reported = false;
                }
                job.session = session.clone();
                job
            })
            .collect();
        let state = |id: &str| {
            let job = self.jobs.iter().find(|job| job.session.id == id);
            job.map(|job| job.session.state)
        };
        self.stories.retain(|story| match story.topic {
            Topic::Waits => state(&story.about) == Some(State::Waiting),
            // Whoever gave it new work knows
            Topic::Done => state(&story.about) == Some(State::Idle),
            Topic::Limit => true,
        });
    }

    pub fn measure(&mut self, limits: &[Limit], now: u64) {
        for limit in limits {
            let known = self.limits.iter().position(|l| l.name == limit.name);
            let Some(known) = known else {
                // Where it stands at the start is no news
                self.limits.push(limit.clone());
                continue;
            };
            let before = mem::replace(&mut self.limits[known], limit.clone()).percent;
            let (was, is) = (stage(before), stage(limit.percent));
            if was == is {
                continue;
            }
            self.stories
                .retain(|story| story.topic != Topic::Limit || story.about != limit.name);
            let name = title(&limit.name);
            if is > was {
                let line = format!("Careful, {name} is {}% used.", limit.percent);
                self.add(Topic::Limit, &limit.name, Act::Hungry, line, now);
            } else if is == 0 && was == STAGES.len() {
                let line = format!("Dig in, {name} starts anew!");
                self.add(Topic::Limit, &limit.name, Act::Fed, line, now);
            }
        }
    }

    /// `heard` is whether the user can read the news right now, `out` whether Peeko is there.
    pub fn update(&mut self, settings: &Settings, out: bool, heard: bool, now: u64) {
        let mut fresh = Vec::new();
        for job in &mut self.jobs {
            if job.reported || now.saturating_sub(job.since) < SETTLED {
                continue;
            }
            job.reported = true;
            let name = short(&job.session.folder);
            match job.session.state {
                State::Waiting => fresh.push((
                    Topic::Waits,
                    job.session.id.clone(),
                    Act::Ask,
                    format!("{name} waits for your answer."),
                )),
                State::Idle if job.worked >= LONG_JOB => fresh.push((
                    Topic::Done,
                    job.session.id.clone(),
                    Act::Done,
                    format!("{name} is done. Come and see!"),
                )),
                _ => {}
            }
        }
        for (topic, about, act, line) in fresh {
            self.add(topic, &about, act, line, now);
        }
        self.stories.retain(|story| {
            let wanted = match story.topic {
                Topic::Waits => settings.tells_waiting,
                Topic::Limit => settings.tells_limits,
                Topic::Done => settings.tells_done,
            };
            // Someone who waits stays worth a word
            let over = story.is_over(now) || story.told.is_some() && !out;
            wanted && (story.topic == Topic::Waits || !over && now.saturating_sub(story.born) < OLD)
        });
        let current = self.current(now).map(|story| story.id);
        if heard && let Some(story) = self.stories.iter_mut().find(|s| Some(s.id) == current) {
            story.told.get_or_insert(now);
        }
    }

    /// What to tell first.
    pub fn current(&self, now: u64) -> Option<&Story> {
        self.stories
            .iter()
            .min_by_key(|story| (story.is_over(now), story.topic, story.id))
    }

    /// Something to come out for, once for every story.
    pub fn call(&mut self) -> Option<Act> {
        let new = self.stories.iter_mut().filter(|story| !story.called);
        let story = new.min_by_key(|story| (story.topic, story.id))?;
        story.called = true;
        Some(story.act)
    }

    fn add(&mut self, topic: Topic, about: &str, act: Act, line: String, now: u64) {
        self.count += 1;
        self.stories.push(Story {
            id: self.count,
            topic,
            about: about.into(),
            act,
            line,
            born: now,
            told: None,
            called: false,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Setting;
    use State::*;

    const NOW: u64 = 1_800_000_000;

    fn session(id: &str, state: State) -> Session {
        Session {
            id: id.into(),
            folder: id.into(),
            state,
        }
    }

    fn limit(percent: u8) -> Limit {
        Limit {
            name: "5 hours".into(),
            percent,
            resets: None,
        }
    }

    /// One session that goes through states, each for some seconds. What it was called out for.
    fn life(states: &[(State, u64)]) -> Vec<Act> {
        let mut reporter = Reporter::default();
        let (mut now, mut calls) = (NOW, Vec::new());
        for &(state, seconds) in states {
            reporter.meet(&[session("a", state)], now);
            for _ in 0..seconds {
                now += 1;
                reporter.update(&Settings::default(), false, false, now);
                calls.extend(reporter.call());
            }
        }
        calls
    }

    fn line(reporter: &Reporter, now: u64) -> &str {
        reporter.current(now).map_or("", Story::line)
    }

    #[test]
    fn tells_once_that_someone_waits() {
        assert_eq!(life(&[(Working, 10), (Waiting, 300)]), [Act::Ask]);
        assert_eq!(life(&[(Waiting, 10)]), [Act::Ask], "from the start");
        assert_eq!(life(&[(Working, 10), (Waiting, 2), (Working, 9)]), []);
        let twice = [(Waiting, 10), (Working, 10), (Waiting, 10)];
        assert_eq!(life(&twice), [Act::Ask, Act::Ask]);
    }

    #[test]
    fn only_long_jobs_are_worth_a_word() {
        assert_eq!(life(&[(Idle, 500)]), []);
        assert_eq!(life(&[(Working, 119), (Idle, 10)]), []);
        assert_eq!(life(&[(Working, 120), (Idle, 10)]), [Act::Done]);
        assert_eq!(life(&[(Working, 500)]), []);
        let small = [(Working, 70), (Idle, 10), (Working, 70), (Idle, 10)];
        assert_eq!(life(&small), [], "two small jobs");
        let gap = [(Working, 70), (Idle, 2), (Working, 70), (Idle, 10)];
        assert_eq!(life(&gap), [Act::Done], "one job with a gap");
    }

    #[test]
    fn waiting_is_no_work() {
        let slow = [(Working, 60), (Waiting, 900), (Working, 30), (Idle, 10)];
        assert_eq!(life(&slow), [Act::Ask]);
        let long = [(Working, 60), (Waiting, 900), (Working, 60), (Idle, 10)];
        assert_eq!(life(&long), [Act::Ask, Act::Done]);
    }

    #[test]
    fn warns_at_every_stage_and_tells_when_a_used_up_limit_starts_anew() {
        let mut reporter = Reporter::default();
        let mut seen = |percent| {
            reporter.measure(&[limit(percent)], NOW);
            let call = reporter.call();
            (call, line(&reporter, NOW).to_owned())
        };
        let nothing = (None, String::new());
        assert_eq!(seen(70), nothing);
        let warned = (
            Some(Act::Hungry),
            "Careful, the 5-hour limit is 81% used.".into(),
        );
        assert_eq!(seen(81), warned);
        assert_eq!(seen(90).0, None);
        let warned = (
            Some(Act::Hungry),
            "Careful, the 5-hour limit is 96% used.".into(),
        );
        assert_eq!(seen(96), warned);
        assert_eq!(seen(100).0, None);
        let anew = "Dig in, the 5-hour limit starts anew!".into();
        assert_eq!(seen(2), (Some(Act::Fed), anew));
        assert_eq!(seen(85).0, Some(Act::Hungry));
        assert_eq!(seen(1), nothing, "was not used up");
    }

    #[test]
    fn where_limits_stand_at_the_start_is_no_news() {
        let mut reporter = Reporter::default();
        reporter.measure(&[limit(97)], NOW);
        assert_eq!(reporter.call(), None);
        reporter.measure(&[], NOW);
        reporter.measure(&[limit(97)], NOW);
        assert_eq!(reporter.call(), None, "after a gap neither");
    }

    #[test]
    fn everything_gets_its_turn_and_who_waits_stays() {
        let settings = Settings::default();
        let mut reporter = Reporter::default();
        let both = |state| [session("a", state), session("b", Working)];
        reporter.meet(&both(Working), NOW);
        reporter.measure(&[limit(50)], NOW);
        reporter.meet(&[session("a", Idle), session("b", Waiting)], NOW + 200);
        reporter.measure(&[limit(82)], NOW + 200);
        let now = NOW + 210;
        reporter.update(&settings, false, false, now);
        let calls: Vec<_> = std::iter::from_fn(|| reporter.call()).collect();
        assert_eq!(calls, [Act::Ask, Act::Hungry, Act::Done]);

        let mut lines = Vec::new();
        for second in 0..200 {
            reporter.update(&settings, true, true, now + second);
            let line = line(&reporter, now + second).to_owned();
            if lines.last() != Some(&line) {
                lines.push(line);
            }
        }
        let waits = "b waits for your answer.";
        let limit = "Careful, the 5-hour limit is 82% used.";
        assert_eq!(lines, [waits, limit, "a is done. Come and see!", waits]);

        reporter.meet(&[session("a", Idle), session("b", Working)], now + 200);
        assert_eq!(line(&reporter, now + 200), "");
    }

    #[test]
    fn news_waits_for_the_user_but_not_forever() {
        let settings = Settings::default();
        let mut reporter = Reporter::default();
        reporter.meet(&[session("a", Working)], NOW);
        reporter.meet(&[session("a", Idle)], NOW + 200);
        reporter.update(&settings, false, false, NOW + 210);
        reporter.update(&settings, false, false, NOW + 1800);
        assert_ne!(line(&reporter, NOW + 1800), "");
        let mut old = NOW + 210 + OLD;
        reporter.update(&settings, false, false, old);
        assert_eq!(line(&reporter, old), "");

        reporter.meet(&[session("a", Working)], old);
        old += 200;
        reporter.meet(&[session("a", Idle)], old);
        reporter.update(&settings, true, true, old + 5);
        reporter.update(&settings, true, true, old + 6);
        assert_ne!(line(&reporter, old + 6), "");
        reporter.update(&settings, false, false, old + 7);
        assert_eq!(line(&reporter, old + 7), "", "read, and Peeko has left");
    }

    #[test]
    fn says_nothing_the_user_has_switched_off() {
        for (setting, act) in [
            (Setting::TellsWaiting, Act::Ask),
            (Setting::TellsLimits, Act::Hungry),
            (Setting::TellsDone, Act::Done),
        ] {
            let mut settings = Settings::default();
            settings.step(setting, true);
            let mut reporter = Reporter::default();
            reporter.meet(&[session("a", Working), session("b", Working)], NOW);
            reporter.measure(&[limit(50)], NOW);
            reporter.meet(&[session("a", Idle), session("b", Waiting)], NOW + 200);
            reporter.measure(&[limit(82)], NOW + 200);
            reporter.update(&settings, false, false, NOW + 210);
            let calls: Vec<_> = std::iter::from_fn(|| reporter.call()).collect();
            assert_eq!(calls.len(), 2);
            assert!(!calls.contains(&act));
        }
    }

    #[test]
    fn long_names_fit_the_bubble() {
        let mut reporter = Reporter::default();
        let name = "ağ-a-very-long-project-folder-name-here";
        reporter.meet(&[session(name, Waiting)], NOW);
        reporter.update(&Settings::default(), false, false, NOW + 10);
        let line = line(&reporter, NOW + 10);
        assert_eq!(line, "ağ-a-very-long-pr... waits for your answer.");
        assert!(line.chars().count() <= 48);
    }
}
