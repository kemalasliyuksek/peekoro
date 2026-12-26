//! Hears in the background whether the user is at the computer. Only while they want to be
//! reminded of breaks. Also asks if they may be disturbed, by that or by a game at the edge.

use std::thread;
use std::time::Duration;

use peekoro_core::breaks::AWAY;
use peekoro_system::user::{self, Watch};

/// Stops when dropped.
pub struct Attendance {
    _watch: Option<Watch>,
}

impl Attendance {
    pub fn start(report: impl Fn(bool) + Send + 'static) -> Self {
        let watch = Watch::start(Duration::from_secs(AWAY), report);
        let watch = watch.inspect_err(|error| {
            eprintln!("peekoro: nobody says whether the user is there: {error}");
        });
        Self { _watch: watch.ok() }
    }
}

/// Finds out once whether the user does not want to be disturbed now.
pub fn ask(report: impl FnOnce(bool) + Send + 'static) {
    thread::spawn(move || report(user::is_undisturbed()));
}
