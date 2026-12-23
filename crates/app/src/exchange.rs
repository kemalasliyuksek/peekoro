//! Keeps the exchange rates up to date in the background.

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, SystemTime};

use peekoro_core::rates::Rates;

/// Most central banks publish once a day.
const EVERY: Duration = Duration::from_secs(6 * 60 * 60);
const AGAIN: Duration = Duration::from_secs(10 * 60);
/// How often to look at the clock, which also counts the time in which the computer slept.
const GLANCE: Duration = Duration::from_secs(60);

/// Stops when dropped, after what it is just asking for.
pub struct Exchange(Sender<bool>);

impl Exchange {
    /// Reports nothing when the rates cannot be found out.
    pub fn start(wanted: bool, report: impl Fn(Option<Rates>) + Send + 'static) -> Self {
        let (wishes, inbox) = mpsc::channel();
        thread::spawn(move || {
            let mut wanted = wanted;
            // Survives being switched off and on, so that this asks nothing twice
            let mut asked: Option<(SystemTime, Duration)> = None;
            loop {
                let due = asked.is_none_or(|(at, pause)| {
                    // A clock that was set back is no reason to wait longer
                    at.elapsed().map_or(true, |elapsed| elapsed >= pause)
                });
                if wanted && due {
                    let answer = peekoro_rates::rates();
                    let pause = if answer.is_ok() { EVERY } else { AGAIN };
                    asked = Some((SystemTime::now(), pause));
                    if let Err(error) = &answer {
                        eprintln!("peekoro: no exchange rates: {error}");
                    }
                    report(answer.ok());
                }
                match inbox.recv_timeout(GLANCE) {
                    Ok(wish) => wanted = wish,
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        });
        Self(wishes)
    }

    pub fn want(&self, wanted: bool) {
        // Fails only when the thread is gone
        let _ = self.0.send(wanted);
    }
}
