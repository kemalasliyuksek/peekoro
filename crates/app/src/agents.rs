//! Watches the AI agents in the background.

use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use peekoro_agents::antigravity::Antigravity;
use peekoro_agents::{Error, claude};
use peekoro_core::agents::{Limit, Session, State};

/// How often to look whether anything has changed.
const GLANCE: Duration = Duration::from_secs(2);
/// An agent that crashed changes nothing, so it is asked about anyway while it seems busy.
const SESSIONS_EVERY: Duration = Duration::from_secs(30);
const LIMITS_EVERY: Duration = Duration::from_secs(5 * 60);
/// When someone wants to see them.
const LIMITS_FRESH: Duration = Duration::from_secs(60);
/// Its conversations are many files, and nothing about them is urgent.
const TRACE_EVERY: Duration = Duration::from_secs(30);

pub enum Report {
    Sessions(Vec<Session>),
    Limits(Vec<Limit>),
    /// Neither can be found out.
    Missing,
    /// The limits for Gemini, or why there are none.
    Gemini(Result<Vec<Limit>, Silence>),
}

/// Why Antigravity tells nothing.
pub enum Silence {
    Missing,
    Failed,
}

enum Wish {
    Watch(bool),
    Look,
}

/// Stops when dropped, after what it is just asking for.
pub struct Agents(Sender<Wish>);

/// When it was done last. The clock on the wall also counts the time in which the computer slept.
#[derive(Default)]
struct Last(Option<SystemTime>);

impl Last {
    fn is_over(&self, pause: Duration) -> bool {
        self.0.is_none_or(|at| {
            // A clock that was set back is no reason to wait longer
            at.elapsed().map_or(true, |elapsed| elapsed >= pause)
        })
    }

    fn now(&mut self) {
        self.0 = Some(SystemTime::now());
    }
}

fn next_reset(limits: &[Limit]) -> Option<SystemTime> {
    let next = limits.iter().filter_map(|limit| limit.resets).min()?;
    Some(UNIX_EPOCH + Duration::from_secs(next))
}

/// Looks at one of them whenever it is time.
trait Watcher {
    /// `looking` is whether someone wants to see the limits.
    fn glance(&mut self, looking: bool, report: &impl Fn(Report));
}

#[derive(Default)]
struct Claude {
    trace: Option<(usize, SystemTime)>,
    asked_sessions: Last,
    /// The last reply is sometimes written down just after the work has ended.
    ask_again: bool,
    asked_limits: Last,
    busy: bool,
    /// Work has ended, so the limits have changed once more since they were asked for.
    owes_limits: bool,
    /// When the next of the limits starts anew.
    reset: Option<SystemTime>,
}

impl Watcher for Claude {
    fn glance(&mut self, looking: bool, report: &impl Fn(Report)) {
        let trace = claude::trace();
        let changed = trace != self.trace || self.asked_sessions.0.is_none();
        if changed || self.ask_again || self.busy && self.asked_sessions.is_over(SESSIONS_EVERY) {
            self.trace = trace;
            self.ask_again = changed;
            self.asked_sessions.now();
            match claude::sessions() {
                Ok(sessions) => {
                    let busy = sessions.iter().any(|s| s.state != State::Idle);
                    self.owes_limits |= self.busy && !busy;
                    self.busy = busy;
                    report(Report::Sessions(sessions));
                }
                Err(error) => {
                    self.busy = false;
                    self.complain("sessions", error, report);
                }
            }
        }
        let reset = self.reset.is_some_and(|reset| SystemTime::now() >= reset);
        let soon = looking || reset || self.owes_limits;
        let pause = if soon { LIMITS_FRESH } else { LIMITS_EVERY };
        let wanted = soon || self.busy || self.asked_limits.0.is_none();
        if wanted && self.asked_limits.is_over(pause) {
            self.asked_limits.now();
            self.owes_limits = false;
            match claude::limits() {
                Ok(limits) => {
                    self.reset = next_reset(&limits);
                    report(Report::Limits(limits));
                }
                Err(error) => {
                    self.reset = None;
                    self.complain("limits", error, report);
                }
            }
        }
    }
}

impl Claude {
    fn complain(&self, what: &str, error: Error, report: &impl Fn(Report)) {
        eprintln!("peekoro: no {what} of Claude Code: {error}");
        if matches!(error, Error::Missing) {
            report(Report::Missing);
        }
    }
}

struct Gemini {
    antigravity: Antigravity,
    traced: Last,
    trace: Option<SystemTime>,
    asked: Last,
    /// Somebody has worked with it since, or it could not be reached.
    owed: bool,
    reset: Option<SystemTime>,
}

impl Gemini {
    fn new(folder: PathBuf) -> Self {
        Self {
            antigravity: Antigravity::new(folder),
            traced: Last::default(),
            trace: None,
            asked: Last::default(),
            owed: true,
            reset: None,
        }
    }
}

impl Watcher for Gemini {
    fn glance(&mut self, looking: bool, report: &impl Fn(Report)) {
        if self.traced.is_over(TRACE_EVERY) {
            self.traced.now();
            let trace = self.antigravity.trace();
            self.owed |= trace != self.trace;
            self.trace = trace;
        }
        let reset = self.reset.is_some_and(|reset| SystemTime::now() >= reset);
        let soon = looking || reset;
        let pause = if soon { LIMITS_FRESH } else { LIMITS_EVERY };
        if !(soon || self.owed) || !self.asked.is_over(pause) {
            return;
        }
        self.asked.now();
        let limits = self.antigravity.limits();
        self.owed = matches!(limits, Err(Error::Failed(_)));
        self.reset = limits.as_ref().ok().and_then(|limits| next_reset(limits));
        report(Report::Gemini(limits.map_err(|error| {
            eprintln!("peekoro: no limits of Antigravity: {error}");
            match error {
                Error::Missing => Silence::Missing,
                _ => Silence::Failed,
            }
        })));
    }
}

impl Agents {
    pub fn claude(watching: bool, report: impl Fn(Report) + Send + 'static) -> Self {
        Self::start(watching, Claude::default, report)
    }

    /// `folder` is for what belongs to Peeko's questions.
    pub fn gemini(
        folder: PathBuf,
        watching: bool,
        report: impl Fn(Report) + Send + 'static,
    ) -> Self {
        Self::start(watching, move || Gemini::new(folder.clone()), report)
    }

    fn start<W: Watcher>(
        watching: bool,
        fresh: impl Fn() -> W + Send + 'static,
        report: impl Fn(Report) + Send + 'static,
    ) -> Self {
        let (wishes, inbox) = mpsc::channel();
        thread::spawn(move || {
            let mut watch = watching.then(&fresh);
            let mut looking = false;
            loop {
                if let Some(watch) = &mut watch {
                    watch.glance(looking, &report);
                }
                looking = false;
                let wish = if watch.is_some() {
                    inbox.recv_timeout(GLANCE)
                } else {
                    inbox.recv().map_err(|_| RecvTimeoutError::Disconnected)
                };
                match wish {
                    Ok(Wish::Watch(on)) => watch = on.then(&fresh),
                    Ok(Wish::Look) => looking = true,
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        });
        Self(wishes)
    }

    pub fn watch(&self, on: bool) {
        // Fails only when the thread is gone
        let _ = self.0.send(Wish::Watch(on));
    }

    /// Someone looks at the page about them.
    pub fn look(&self) {
        let _ = self.0.send(Wish::Look);
    }
}
