//! Asks Claude and the system's password store in the background.

use std::sync::mpsc::{self, Sender};
use std::thread;

use peekoro_chat::{Error, Key, Spent, answer, key};
use peekoro_core::chat::{Question, Reply, Trouble};

enum Job {
    Look,
    Save(Key),
    Forget,
    Ask(u64, Question),
}

pub enum Report {
    /// Whether there is a key.
    Key(Result<bool, Trouble>),
    /// With the number of the question and what was paid for it.
    Answer(u64, Result<Reply, Trouble>, Spent),
}

/// Stops when dropped, after what it is just asking for, and forgets the key.
pub struct Conversation(Sender<Job>);

impl Conversation {
    pub fn start(report: impl Fn(Report) + Send + 'static) -> Self {
        let (jobs, inbox) = mpsc::channel();
        thread::spawn(move || {
            // Asking the store every time could ask the user to unlock it every time
            let mut known: Option<Key> = None;
            for job in inbox {
                report(match job {
                    Job::Look => Report::Key(match find(&mut known) {
                        Ok(_) => Ok(true),
                        Err(Trouble::NoKey) => Ok(false),
                        Err(trouble) => Err(trouble),
                    }),
                    Job::Save(new) => {
                        let saved = key::save(&new).map_err(told);
                        if saved.is_ok() {
                            known = Some(new);
                        }
                        Report::Key(saved.map(|()| true))
                    }
                    Job::Forget => {
                        let forgotten = key::forget().map_err(told);
                        if forgotten.is_ok() {
                            known = None;
                        }
                        Report::Key(forgotten.map(|()| false))
                    }
                    Job::Ask(number, question) => {
                        let (reply, spent) = match find(&mut known) {
                            Ok(key) => {
                                let (reply, spent) = answer(&key, &question);
                                (reply.map_err(told), spent)
                            }
                            Err(trouble) => (Err(trouble), Spent::default()),
                        };
                        Report::Answer(number, reply, spent)
                    }
                });
            }
        });
        Self(jobs)
    }

    fn send(&self, job: Job) {
        // Fails only when the thread is gone
        let _ = self.0.send(job);
    }

    pub fn look(&self) {
        self.send(Job::Look);
    }

    pub fn save(&self, key: Key) {
        self.send(Job::Save(key));
    }

    pub fn forget(&self) {
        self.send(Job::Forget);
    }

    pub fn ask(&self, number: u64, question: Question) {
        self.send(Job::Ask(number, question));
    }
}

fn find(known: &mut Option<Key>) -> Result<Key, Trouble> {
    if let Some(key) = known {
        return Ok(key.clone());
    }
    let key = key::load().map_err(told)?;
    Ok(known.insert(key).clone())
}

fn told(error: Error) -> Trouble {
    if error.trouble != Trouble::NoKey {
        eprintln!("peekoro: no chat: {error}");
    }
    error.trouble
}
