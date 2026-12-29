//! What is new and worth coming out for: an AI agent waits, a limit runs low or starts anew, a long
//! job is done, the disk is nearly full, an exchange rate changed a lot.

use std::mem;

use crate::acts::Act;
use crate::agents::{Limit, SESSION, Service, Session, State, WEEK};
use crate::disk::Disk;
use crate::rates::{Date, Jump};
use crate::settings::Settings;
use crate::words::Text;

/// A state has to last this many seconds. Some questions answer themselves, and an agent often
/// goes on right after it seems done.
const SETTLED: u64 = 4;
/// After less work than this, whoever asks something in plain words is most likely still being
/// read.
const TALK: u64 = 20;
/// How long the user can read it before the next piece of news has its turn.
const TELL_FOR: u64 = 30;
/// After this long, nobody wants to hear about it any more.
const OLD: u64 = 60 * 60;
/// Peeko tells these once, and somebody may be away for a while. The rates come once a day, and the
/// weather may have the word for hours.
const OLD_ONCE: u64 = 12 * 60 * 60;
/// Percent of a limit worth a warning.
const STAGES: [u8; 2] = [80, 95];
/// Longer names of folders are cut,
const NAME: usize = 20;
/// and so are those of limits, which stand in longer sentences.
const LIMIT_NAME: usize = 14;

/// The most important first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Topic {
    Disk,
    Waits,
    Limit,
    Done,
    /// Only this one comes after the weather.
    Rate,
}

/// What waits until the user has time for it.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Hold {
    #[default]
    Nothing,
    /// Everything but an agent that waits.
    News,
    All,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Story {
    id: u64,
    topic: Topic,
    /// The session or the limit it is about.
    about: String,
    /// Whose limit it is, if it is about one.
    service: Option<Service>,
    act: Act,
    line: Text,
    born: u64,
    /// Since when the user can read it.
    told: Option<u64>,
    called: bool,
}

impl Story {
    pub fn line(&self) -> &Text {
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
    /// The last day whose rates were news.
    rate_day: Option<Date>,
    /// There is little room on the disk, and that was news.
    short: bool,
    /// The weather has something to say.
    weather: bool,
    hold: Hold,
    /// Something was held back until now.
    released: bool,
    /// When it was looked at last.
    seen: Option<u64>,
}

fn stage(percent: u8) -> usize {
    STAGES.iter().filter(|&&stage| percent >= stage).count()
}

pub(crate) fn short(name: &str, most: usize) -> String {
    if name.chars().count() <= most {
        return name.into();
    }
    let start: String = name.chars().take(most - 3).collect();
    format!("{start}...")
}

/// `id` says it about a limit.
fn about(id: &'static str, limit: &Limit) -> Text {
    let kind = match (limit.service, limit.name.as_str()) {
        (Service::Claude, SESSION) => "session",
        (Service::Claude, WEEK) => "week",
        (Service::Gemini, SESSION) => "gemini_session",
        (Service::Gemini, WEEK) => "gemini_week",
        _ => "other",
    };
    Text::new(id)
        .name("limit", kind)
        .name("name", short(&limit.name, LIMIT_NAME))
}

impl Reporter {
    pub fn meet(&mut self, sessions: &[Session], now: u64) {
        let mut before = mem::take(&mut self.jobs);
        let mut same = Vec::new();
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
                } else {
                    same.push(session.id.clone());
                }
                job.session = session.clone();
                job
            })
            .collect();
        // Whoever answered it or gave it new work knows
        self.stories.retain(|story| {
            matches!(story.topic, Topic::Disk | Topic::Limit | Topic::Rate)
                || same.contains(&story.about)
        });
    }

    pub fn measure(&mut self, limits: &[Limit], now: u64) {
        for limit in limits {
            let same = |l: &Limit| l.service == limit.service && l.name == limit.name;
            let known = self.limits.iter().position(same);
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
                .retain(|story| story.service != Some(limit.service) || story.about != limit.name);
            if is > was {
                let line = about("say-limit-low", limit).number("percent", limit.percent);
                self.warn(limit, Act::Hungry, line, now);
            } else if is == 0 && was == STAGES.len() {
                let line = about("say-limit-anew", limit);
                self.warn(limit, Act::Fed, line, now);
            }
        }
    }

    /// That there is little room is news once, until the user has made some.
    pub fn stock(&mut self, disk: Disk, now: u64) {
        if self.short && disk.has_room() {
            self.short = false;
            self.stories.retain(|story| story.topic != Topic::Disk);
        } else if !self.short && disk.is_short() {
            self.short = true;
            let line = Text::new("say-disk").text("room", disk.room());
            self.add(Topic::Disk, "", Act::Surprise, line, now);
        }
    }

    /// Whether little room was news, also before the last start.
    pub fn is_short(&self) -> bool {
        self.short
    }

    pub fn remember_short(&mut self, short: bool) {
        self.short = short;
    }

    /// The rates of a day are news once. Later on they may still be corrected.
    pub fn trade(&mut self, jump: Option<Jump>, now: u64) {
        let Some(jump) = jump else {
            self.stories.retain(|story| story.topic != Topic::Rate);
            return;
        };
        if self.rate_day.is_none_or(|last| jump.day > last) {
            self.stories.retain(|story| story.topic != Topic::Rate);
            self.rate_day = Some(jump.day);
            self.add(Topic::Rate, "", jump.act, jump.line, now);
        } else if self.rate_day == Some(jump.day)
            && let Some(story) = self.stories.iter_mut().find(|s| s.topic == Topic::Rate)
        {
            story.act = jump.act;
            story.line = jump.line;
        }
    }

    /// The last day whose rates were news, also before the last start.
    pub fn rate_day(&self) -> Option<Date> {
        self.rate_day
    }

    pub fn remember(&mut self, day: Option<Date>) {
        self.rate_day = day;
    }

    /// While the weather has something to say, the rates wait.
    pub fn let_weather_first(&mut self, weather: bool) {
        self.weather = weather;
    }

    /// What is held back does not grow old meanwhile. Later on Peeko comes out once for all of it.
    pub fn hold(&mut self, hold: Hold) {
        self.released = hold == Hold::Nothing && (self.released || self.hold != Hold::Nothing);
        self.hold = hold;
    }

    fn is_held(&self, topic: Topic) -> bool {
        match self.hold {
            Hold::Nothing => false,
            Hold::News => topic != Topic::Waits,
            Hold::All => true,
        }
    }

    /// Everything about Claude Code.
    pub fn forget_agents(&mut self) {
        self.jobs.clear();
        self.stories
            .retain(|story| !matches!(story.topic, Topic::Waits | Topic::Done));
        self.forget_limits(Service::Claude);
    }

    pub fn forget_limits(&mut self, service: Service) {
        self.limits.retain(|limit| limit.service != service);
        self.stories.retain(|story| story.service != Some(service));
    }

    fn warn(&mut self, limit: &Limit, act: Act, line: Text, now: u64) {
        self.add(Topic::Limit, &limit.name, act, line, now);
        if let Some(story) = self.stories.last_mut() {
            story.service = Some(limit.service);
        }
    }

    fn has_turn(&self, story: &Story) -> bool {
        !self.is_held(story.topic) && (story.topic != Topic::Rate || !self.weather)
    }

    /// `heard` is whether the user can read the news right now, `out` whether Peeko is there.
    pub fn update(&mut self, settings: &Settings, out: bool, heard: bool, now: u64) {
        let passed = now.saturating_sub(self.seen.replace(now).unwrap_or(now));
        let mut stories = mem::take(&mut self.stories);
        for story in stories.iter_mut().filter(|s| self.is_held(s.topic)) {
            story.born = (story.born + passed).min(now);
        }
        self.stories = stories;
        let done_after = settings.tells_done.after().map(|least| least.as_secs());
        let mut fresh = Vec::new();
        for job in &mut self.jobs {
            if job.reported || now.saturating_sub(job.since) < SETTLED {
                continue;
            }
            job.reported = true;
            let name = short(&job.session.folder, NAME);
            let waits = match job.session.state {
                State::Waiting => true,
                // Without a word about waiting it is at least done
                _ => job.session.waits() && job.worked >= TALK && settings.tells_waiting,
            };
            match job.session.state {
                _ if waits => fresh.push((
                    Topic::Waits,
                    job.session.id.clone(),
                    Act::Ask,
                    Text::new("say-waits").name("name", name),
                )),
                State::Idle if done_after.is_some_and(|least| job.worked >= least) => fresh.push((
                    Topic::Done,
                    job.session.id.clone(),
                    Act::Done,
                    Text::new("say-done").name("name", name),
                )),
                _ => {}
            }
        }
        for (topic, about, act, line) in fresh {
            self.add(topic, &about, act, line, now);
        }
        self.stories.retain(|story| {
            let wanted = match story.topic {
                Topic::Disk => true,
                Topic::Waits => settings.tells_waiting,
                Topic::Limit => settings.tells_limits,
                Topic::Done => done_after.is_some(),
                Topic::Rate => settings.tells_rates,
            };
            let old = match story.topic {
                Topic::Disk | Topic::Rate => OLD_ONCE,
                _ => OLD,
            };
            // Someone who waits stays worth a word
            let over = story.is_over(now) || story.told.is_some() && !out;
            wanted && (story.topic == Topic::Waits || !over && now.saturating_sub(story.born) < old)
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
            .filter(|story| self.has_turn(story))
            .min_by_key(|story| (story.is_over(now), story.topic, story.id))
    }

    /// Whether all there is has been told, so that a tip may have its turn. An agent can wait for
    /// hours, and while Peeko hides it is enough that it came out for that once.
    pub fn is_told(&self, out: bool, now: u64) -> bool {
        self.current(now).is_none_or(|story| {
            let shown = !out && story.called && now.saturating_sub(story.born) >= TELL_FOR;
            story.topic == Topic::Waits && (story.is_over(now) || shown)
        })
    }

    /// Something to come out for, once for every story.
    pub fn call(&mut self) -> Option<Act> {
        let at_once = mem::take(&mut self.released);
        let new = self.stories.iter().enumerate();
        let new = new.filter(|(_, story)| !story.called && self.has_turn(story));
        let mut new: Vec<_> = new.map(|(i, s)| ((s.topic, s.id), i)).collect();
        new.sort_unstable();
        let (_, first) = *new.first()?;
        new.truncate(if at_once { new.len() } else { 1 });
        for (_, i) in new {
            self.stories[i].called = true;
        }
        Some(self.stories[first].act)
    }

    /// Whether Peeko came out for the rates, so that they need not be told again after a restart.
    pub fn has_called_rates(&self) -> bool {
        let mut stories = self.stories.iter();
        stories.any(|story| story.topic == Topic::Rate && story.called)
    }

    fn add(&mut self, topic: Topic, about: &str, act: Act, line: Text, now: u64) {
        self.count += 1;
        self.stories.push(Story {
            id: self.count,
            topic,
            about: about.into(),
            service: None,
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
    use std::slice;

    use super::*;
    use crate::settings::Setting;
    use crate::words::{Language, Words};
    use State::*;

    const NOW: u64 = 1_800_000_000;

    fn session(id: &str, state: State) -> Session {
        Session {
            id: id.into(),
            folder: id.into(),
            state,
            asks: false,
        }
    }

    fn limit(percent: u8) -> Limit {
        Limit {
            service: Service::Claude,
            name: SESSION.into(),
            percent,
            resets: None,
        }
    }

    /// One session that goes through states, each for some seconds. What it was called out for.
    fn life(states: &[(State, u64)]) -> Vec<Act> {
        live(states, false, &Settings::default())
    }

    /// `asks` is whether its replies end with a question.
    fn live(states: &[(State, u64)], asks: bool, settings: &Settings) -> Vec<Act> {
        let mut reporter = Reporter::default();
        let (mut now, mut calls) = (NOW, Vec::new());
        for &(state, seconds) in states {
            let asks = asks && state == Idle;
            reporter.meet(
                &[Session {
                    asks,
                    ..session("a", state)
                }],
                now,
            );
            for _ in 0..seconds {
                now += 1;
                reporter.update(settings, false, false, now);
                calls.extend(reporter.call());
            }
        }
        calls
    }

    fn line(reporter: &Reporter, now: u64) -> String {
        let story = reporter.current(now);
        story.map_or_else(String::new, |story| {
            Words::new(Language::English).say(story.line())
        })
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
        assert_eq!(life(&[(Working, 29), (Idle, 10)]), []);
        assert_eq!(life(&[(Working, 30), (Idle, 10)]), [Act::Done]);
        assert_eq!(life(&[(Working, 500)]), []);
        let small = [(Working, 20), (Idle, 10), (Working, 20), (Idle, 10)];
        assert_eq!(life(&small), [], "two small jobs");
        let gap = [(Working, 20), (Idle, 2), (Working, 20), (Idle, 10)];
        assert_eq!(life(&gap), [Act::Done], "one job with a gap");
        let picky = Settings::parse("tells_done = \"long\"");
        let job = |seconds| live(&[(Working, seconds), (Idle, 10)], false, &picky);
        assert_eq!((job(299), job(300)), (vec![], vec![Act::Done]));
    }

    #[test]
    fn a_question_in_plain_words_waits_too() {
        let settings = Settings::default();
        let job = |seconds| live(&[(Working, seconds), (Idle, 900)], true, &settings);
        assert_eq!(job(19), [], "still being read");
        assert_eq!(job(20), [Act::Ask]);
        assert_eq!(job(500), [Act::Ask], "and is not done as well");
        assert_eq!(live(&[(Idle, 500)], true, &settings), [], "an old one");
        let answered = [(Waiting, 10), (Working, 25), (Idle, 10), (Working, 9)];
        assert_eq!(live(&answered, true, &settings), [Act::Ask, Act::Ask]);

        let mut quiet = settings;
        quiet.step(Setting::TellsWaiting, true);
        let long = [(Working, 60), (Idle, 10)];
        assert_eq!(live(&long, true, &quiet), [Act::Done]);
    }

    #[test]
    fn a_question_is_told_until_it_is_answered() {
        let settings = Settings::default();
        let asking = Session {
            asks: true,
            ..session("a", Idle)
        };
        let mut reporter = Reporter::default();
        reporter.meet(&[session("a", Working)], NOW);
        reporter.meet(&[session("a", Idle)], NOW + 60);
        // The reply is written down a moment later
        reporter.meet(slice::from_ref(&asking), NOW + 62);
        for later in [70, 200, 5000] {
            reporter.meet(slice::from_ref(&asking), NOW + later);
            reporter.update(&settings, true, true, NOW + later);
            assert_eq!(line(&reporter, NOW + later), "a waits for your answer.");
        }
        reporter.meet(&[session("a", Working)], NOW + 5001);
        assert_eq!(line(&reporter, NOW + 5001), "");
    }

    #[test]
    fn news_waits_for_the_end_of_a_focus_and_comes_at_once() {
        let settings = Settings::default();
        let mut reporter = Reporter::default();
        reporter.meet(&[session("a", Working), session("b", Working)], NOW);
        reporter.measure(&[limit(70)], NOW);
        reporter.hold(Hold::News);
        reporter.meet(&[session("a", Idle), session("b", Idle)], NOW + 60);
        reporter.measure(&[limit(85)], NOW + 60);
        let end = NOW + 3 * OLD;
        for now in (NOW + 60..end).step_by(5) {
            reporter.update(&settings, false, false, now);
            assert_eq!((reporter.call(), line(&reporter, now)), (None, "".into()));
        }
        reporter.hold(Hold::Nothing);
        reporter.update(&settings, false, false, end);
        assert_eq!(reporter.call(), Some(Act::Hungry));
        assert_eq!(reporter.call(), None, "once for all of them");
        // All of them can still be read, one after the other
        let mut lines = Vec::new();
        for now in end..end + 3 * TELL_FOR {
            reporter.update(&settings, true, true, now);
            lines.push(line(&reporter, now));
        }
        lines.dedup();
        assert_eq!(lines.len(), 3, "{lines:?}");
        reporter.meet(&[session("a", Working)], end + 200);
        reporter.meet(&[session("a", Idle)], end + 300);
        reporter.update(&settings, false, false, end + 310);
        assert_eq!(reporter.call(), Some(Act::Done), "as ever");
    }

    #[test]
    fn held_news_grows_old_only_afterwards() {
        let settings = Settings::default();
        let mut reporter = Reporter::default();
        reporter.meet(&[session("a", Working)], NOW);
        reporter.meet(&[session("a", Idle)], NOW + 60);
        reporter.update(&settings, false, false, NOW + 64);
        reporter.hold(Hold::All);
        reporter.update(&settings, false, false, NOW + 2 * OLD);
        reporter.hold(Hold::Nothing);
        reporter.update(&settings, false, false, NOW + 3 * OLD - 10);
        assert!(reporter.current(NOW + 3 * OLD - 10).is_some());
        reporter.update(&settings, false, false, NOW + 3 * OLD + 10);
        assert!(reporter.current(NOW + 3 * OLD + 10).is_none());
    }

    #[test]
    fn an_agent_that_waits_may_interrupt_a_focus() {
        for (hold, act) in [(Hold::News, Some(Act::Ask)), (Hold::All, None)] {
            let mut reporter = Reporter::default();
            reporter.hold(hold);
            reporter.meet(&[session("a", Waiting)], NOW);
            reporter.update(&Settings::default(), false, false, NOW + 5);
            assert_eq!(reporter.call(), act);
            assert_eq!(reporter.current(NOW + 5).is_some(), act.is_some());
            reporter.hold(Hold::Nothing);
            assert_eq!(reporter.call().is_some(), act.is_none(), "but only once");
        }
    }

    #[test]
    fn waiting_is_no_work() {
        let slow = [(Working, 15), (Waiting, 900), (Working, 10), (Idle, 10)];
        assert_eq!(life(&slow), [Act::Ask]);
        let long = [(Working, 15), (Waiting, 900), (Working, 15), (Idle, 10)];
        assert_eq!(life(&long), [Act::Ask, Act::Done]);
    }

    #[test]
    fn warns_at_every_stage_and_tells_when_a_used_up_limit_starts_anew() {
        let mut reporter = Reporter::default();
        let mut seen = |percent| {
            reporter.measure(&[limit(percent)], NOW);
            let call = reporter.call();
            (call, line(&reporter, NOW))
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
    fn limits_of_the_same_name_are_kept_apart() {
        let gemini = |percent| Limit {
            service: Service::Gemini,
            ..limit(percent)
        };
        let lines = |reporter: &Reporter| -> Vec<_> {
            let words = Words::new(Language::English);
            let lines = reporter.stories.iter().map(|story| words.say(&story.line));
            lines.collect()
        };
        let mut reporter = Reporter::default();
        reporter.measure(&[limit(10)], NOW);
        reporter.measure(&[gemini(85)], NOW);
        assert_eq!(lines(&reporter), [""; 0], "the first look is no news");
        reporter.measure(&[limit(81)], NOW);
        reporter.measure(&[gemini(96)], NOW);
        let (claude, google) = (
            "Careful, the 5-hour limit is 81% used.",
            "Careful, the 5-hour Gemini limit is 96% used.",
        );
        assert_eq!(lines(&reporter), [claude, google]);

        reporter.forget_agents();
        assert_eq!(lines(&reporter), [google]);
        reporter.measure(&[gemini(2)], NOW);
        let anew = "Dig in, the 5-hour Gemini limit starts anew!";
        assert_eq!(lines(&reporter), [anew]);
        reporter.forget_limits(Service::Gemini);
        assert_eq!(lines(&reporter), [""; 0]);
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
            let line = line(&reporter, now + second);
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
    fn an_agent_that_waits_for_hours_leaves_room_for_a_tip() {
        let settings = Settings::default();
        let mut reporter = Reporter::default();
        assert!(reporter.is_told(true, NOW));
        reporter.meet(&[session("a", Waiting)], NOW);
        reporter.update(&settings, false, false, NOW + 10);
        assert!(
            !reporter.is_told(false, NOW + 100),
            "Peeko has not come out for it"
        );
        assert_eq!(reporter.call(), Some(Act::Ask));
        assert!(!reporter.is_told(false, NOW + 9 + TELL_FOR));
        assert!(reporter.is_told(false, NOW + 10 + TELL_FOR));
        let read = NOW + 200;
        reporter.update(&settings, true, true, read);
        assert!(!reporter.is_told(true, read + TELL_FOR - 1));
        assert!(reporter.is_told(true, read + TELL_FOR));
        assert_ne!(line(&reporter, read + TELL_FOR), "", "it still waits");
        // Other news comes first again
        reporter.measure(&[limit(50)], read);
        reporter.measure(&[limit(82)], read + 40);
        assert!(!reporter.is_told(true, read + 40));
        assert!(reporter.call().is_some());
        assert!(!reporter.is_told(false, read + 400));
    }

    #[test]
    fn says_nothing_the_user_has_switched_off() {
        for (setting, act) in [
            (Setting::TellsWaiting, Act::Ask),
            (Setting::TellsLimits, Act::Hungry),
            (Setting::TellsDone, Act::Done),
        ] {
            let mut settings = Settings::default();
            settings.step(setting, false);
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

    fn jump(day: u8, act: Act) -> Option<Jump> {
        Some(Jump {
            day: (2026, 12, day),
            act,
            line: Text::Exactly(format!("{act:?} on {day}")),
        })
    }

    #[test]
    fn the_rates_of_a_day_are_news_once() {
        let mut reporter = Reporter::default();
        reporter.trade(None, NOW);
        assert_eq!(reporter.call(), None);
        reporter.trade(jump(23, Act::Rise), NOW);
        assert_eq!(reporter.call(), Some(Act::Rise));
        reporter.trade(jump(23, Act::Sink), NOW);
        assert_eq!(line(&reporter, NOW), "Sink on 23", "corrected");
        assert_eq!(reporter.call(), None);
        reporter.trade(None, NOW);
        assert_eq!(line(&reporter, NOW), "", "no longer chosen");
        reporter.trade(jump(23, Act::Sink), NOW);
        assert_eq!(line(&reporter, NOW), "");
        reporter.trade(jump(24, Act::Sink), NOW);
        assert_eq!(reporter.call(), Some(Act::Sink));

        reporter.trade(jump(23, Act::Rise), NOW);
        assert_eq!(line(&reporter, NOW), "Sink on 24", "old news");

        let mut restarted = Reporter::default();
        restarted.remember(reporter.rate_day());
        restarted.trade(jump(24, Act::Sink), NOW);
        assert_eq!(restarted.call(), None);
    }

    #[test]
    fn little_room_is_news_once_until_there_is_some_again() {
        const GIB: u64 = 1 << 30;
        let disk = |free: u64| Disk {
            used: (952 - free) * GIB,
            free: free * GIB,
        };
        let settings = Settings::default();
        let mut reporter = Reporter::default();
        reporter.stock(disk(143), NOW);
        assert_eq!((reporter.call(), reporter.is_short()), (None, false));
        reporter.stock(disk(18), NOW);
        reporter.meet(&[session("a", Waiting)], NOW);
        reporter.forget_agents();
        assert_eq!(
            (reporter.call(), reporter.is_short()),
            (Some(Act::Surprise), true)
        );
        assert_eq!(
            line(&reporter, NOW),
            "The disk is almost full, only 18 GB left."
        );
        reporter.update(&settings, true, true, NOW + 1);
        reporter.update(&settings, true, true, NOW + 1 + TELL_FOR);
        assert_eq!(line(&reporter, NOW + 1 + TELL_FOR), "", "read");
        for free in [17, 21, 18] {
            reporter.stock(disk(free), NOW + 100);
            assert_eq!(reporter.call(), None, "{free}");
        }

        let mut restarted = Reporter::default();
        restarted.remember_short(reporter.is_short());
        restarted.stock(disk(10), NOW);
        assert_eq!(restarted.call(), None);
        restarted.stock(disk(30), NOW);
        restarted.stock(disk(10), NOW);
        assert_eq!(restarted.call(), Some(Act::Surprise));
        restarted.stock(disk(30), NOW);
        assert_eq!(line(&restarted, NOW), "", "there is room again");
    }

    #[test]
    fn rates_come_last_and_let_the_weather_speak_first() {
        let settings = Settings::default();
        let mut reporter = Reporter::default();
        reporter.trade(jump(23, Act::Rise), NOW);
        reporter.meet(&[session("a", Waiting)], NOW);
        reporter.update(&settings, false, false, NOW + 10);
        assert_eq!(line(&reporter, NOW + 10), "a waits for your answer.");
        reporter.meet(&[session("a", Working)], NOW + 11);
        reporter.let_weather_first(true);
        reporter.update(&settings, true, true, NOW + 7000);
        assert_eq!(line(&reporter, NOW + 7000), "");
        assert_eq!(reporter.call(), None);
        reporter.let_weather_first(false);
        assert_eq!(line(&reporter, NOW + 7000), "Rise on 23");
        assert_eq!(reporter.call(), Some(Act::Rise));
        reporter.forget_agents();
        assert_eq!(line(&reporter, NOW + 7000), "Rise on 23");
        reporter.update(&settings, true, true, NOW + 7000);
        reporter.update(&settings, true, true, NOW + 7000 + TELL_FOR);
        assert_eq!(line(&reporter, NOW + 7000 + TELL_FOR), "", "read");
    }

    #[test]
    fn rates_can_be_switched_off() {
        let mut settings = Settings::default();
        settings.step(Setting::TellsRates, true);
        let mut reporter = Reporter::default();
        reporter.trade(jump(23, Act::Rise), NOW);
        reporter.update(&settings, false, false, NOW);
        assert_eq!(reporter.call(), None);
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
