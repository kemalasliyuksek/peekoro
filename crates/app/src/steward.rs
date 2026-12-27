//! Does in the background with the computer what was asked for in a chat, and ends Do Not Disturb
//! when its time is over.

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, SystemTime};

use peekoro_core::control::{Deed, Refusal};
use peekoro_system::control::{self, Quiet};

/// So that the user can read the answer before the screen is covered.
const READ: Duration = Duration::from_secs(2);
/// The clock goes on while the computer sleeps, and waiting does not.
const LOOKS: Duration = Duration::from_secs(30);

type Slot = Arc<Mutex<Option<Quiet>>>;

/// Do Not Disturb while the user focuses. It is apart from the one that was asked for in a chat,
/// which stays on when the focus is over.
#[derive(Default)]
pub struct Hush {
    held: Slot,
    wishes: Option<Sender<Option<String>>>,
}

impl Hush {
    /// Begins with a reason for the desktop, and ends without one.
    pub fn set(&mut self, reason: Option<String>) {
        let held = &self.held;
        let wishes = self.wishes.get_or_insert_with(|| {
            let (wishes, inbox) = mpsc::channel::<Option<String>>();
            let held = Arc::clone(held);
            thread::spawn(move || {
                for reason in inbox {
                    let quiet = reason.map(|reason| Quiet::begin(&reason)).transpose();
                    let quiet = quiet.unwrap_or_else(|refusal| {
                        eprintln!("peekoro: no quiet to focus: {refusal:?}");
                        None
                    });
                    *held.lock().unwrap_or_else(PoisonError::into_inner) = quiet;
                }
            });
            wishes
        });
        // Fails only when the thread is gone
        let _ = wishes.send(reason);
    }
}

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
    pub fn start(hush: &Hush, report: impl Fn(u64, Refusal) + Send + 'static) -> Self {
        let focus = Arc::clone(&hush.held);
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
                            // Whoever asks for the end means both
                            let mut focus = focus.lock().unwrap_or_else(PoisonError::into_inner);
                            Quiet::end(quiet.take().or(focus.take()))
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
