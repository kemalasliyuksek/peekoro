//! Does in the background with the computer what was asked for in a chat, and ends Do Not Disturb
//! when its time is over.

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, SystemTime};

use peekoro_core::control::{Deed, Refusal};
use peekoro_system::control::{self, Quiet};

/// So that the user can read the answer before the screen is covered.
const READ: Duration = Duration::from_secs(2);
/// The clock goes on while the computer sleeps, and waiting does not.
const LOOKS: Duration = Duration::from_secs(30);

struct Job {
    number: u64,
    deeds: Vec<Deed>,
    /// For the desktop, why it is to be quiet.
    reason: String,
}

/// Stops when dropped, and Do Not Disturb with it.
pub struct Steward(Sender<Job>);

impl Steward {
    /// Reports what was not done, with the number of the question.
    pub fn start(report: impl Fn(u64, Refusal) + Send + 'static) -> Self {
        let (jobs, inbox) = mpsc::channel::<Job>();
        thread::spawn(move || {
            let mut quiet: Option<Quiet> = None;
            let mut until: Option<SystemTime> = None;
            loop {
                let next = match until {
                    Some(end) => {
                        let left = end.duration_since(SystemTime::now()).unwrap_or_default();
                        if left.is_zero() {
                            (quiet, until) = (None, None);
                            continue;
                        }
                        inbox.recv_timeout(left.min(LOOKS))
                    }
                    None => inbox.recv().map_err(|_| RecvTimeoutError::Disconnected),
                };
                let job = match next {
                    Ok(job) => job,
                    Err(RecvTimeoutError::Timeout) => continue,
                    Err(RecvTimeoutError::Disconnected) => return,
                };
                for deed in job.deeds {
                    let done = match deed {
                        Deed::Lock => {
                            thread::sleep(READ);
                            control::lock()
                        }
                        Deed::Capture => {
                            thread::sleep(READ);
                            control::capture()
                        }
                        Deed::Brightness(level) => control::brighten(level),
                        Deed::Volume(level) => peekoro_music::turn_computer(level),
                        Deed::Mute(on) => peekoro_music::mute_computer(on),
                        Deed::Quiet(minutes) => Quiet::begin(&job.reason).map(|new| {
                            quiet = Some(new);
                            let length = u64::try_from(minutes).unwrap_or(0) * 60;
                            until = (length > 0)
                                .then(|| SystemTime::now() + Duration::from_secs(length));
                        }),
                        Deed::EndQuiet => {
                            until = None;
                            Quiet::end(quiet.take())
                        }
                    };
                    if let Err(refusal) = done {
                        if let Refusal::Cannot(error) = &refusal {
                            eprintln!("peekoro: not done with the computer: {error}");
                        }
                        report(job.number, refusal);
                        break;
                    }
                }
            }
        });
        Self(jobs)
    }

    pub fn perform(&self, number: u64, deeds: Vec<Deed>, reason: String) {
        // Fails only when the thread is gone
        let _ = self.0.send(Job {
            number,
            deeds,
            reason,
        });
    }
}
