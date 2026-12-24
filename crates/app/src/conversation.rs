//! Asks Claude and the system's password store in the background, and opens apps there.

use std::sync::mpsc::{self, Sender};
use std::thread;

use peekoro_chat::{Error, Key, Spent, answer, key, look_up};
use peekoro_core::apps::{App, Desk};
use peekoro_core::chat::{Question, Reply, Trouble};
use peekoro_core::research::{Finding, Inquiry};
use peekoro_core::words::Language;

enum Job {
    Look,
    Save(Key),
    Forget,
    /// With the language for the names of apps, if it may look at them.
    Ask(u64, Question, Option<Language>),
    LookUp(u64, Inquiry),
    Open(u64, Vec<App>),
    /// A window, and the name of its app.
    Raise(u64, String, String),
}

/// One at a time, so its size does not matter.
#[expect(clippy::large_enum_variant)]
pub enum Report {
    /// Whether there is a key.
    Key(Result<bool, Trouble>),
    /// With the number of the question, what was paid for it, and the apps if it is about them.
    Answer(u64, Result<Reply, Trouble>, Spent, Option<Desk>),
    /// The same for what it has looked up on the web.
    Found(u64, Result<Finding, Trouble>, Spent),
    /// This app did not open, which the question with that number was about.
    NotOpened(u64, App),
    /// The window of this app is closed by now.
    Gone(u64, String),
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
                    Job::Open(number, apps) => {
                        for app in apps {
                            if let Err(error) = peekoro_apps::launch(&app) {
                                eprintln!("peekoro: an app did not open: {error}");
                                report(Report::NotOpened(number, app));
                            }
                        }
                        continue;
                    }
                    Job::Raise(number, window, name) => {
                        if peekoro_apps::raise(&window) {
                            continue;
                        }
                        Report::Gone(number, name)
                    }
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
                    Job::LookUp(number, inquiry) => match find(&mut known) {
                        Ok(key) => {
                            let (finding, spent) = look_up(&key, &inquiry);
                            Report::Found(number, finding.map_err(told), spent)
                        }
                        Err(trouble) => Report::Found(number, Err(trouble), Spent::default()),
                    },
                    Job::Ask(number, question, apps) => {
                        let (reply, spent) = match find(&mut known) {
                            Ok(key) => {
                                let (reply, spent) = answer(&key, &question);
                                (reply.map_err(told), spent)
                            }
                            Err(trouble) => (Err(trouble), Spent::default()),
                        };
                        let errand = reply.as_ref().ok().map(|reply| &reply.apps);
                        let errand = errand.filter(|errand| !errand.is_empty());
                        let desk = errand.zip(apps).map(|(errand, language)| {
                            let installed = peekoro_apps::installed(language);
                            let list = errand.list.then(|| peekoro_apps::open(&installed));
                            Desk {
                                open: list.flatten(),
                                installed,
                            }
                        });
                        Report::Answer(number, reply, spent, desk)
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

    pub fn ask(&self, number: u64, question: Question, apps: Option<Language>) {
        self.send(Job::Ask(number, question, apps));
    }

    pub fn look_up(&self, number: u64, inquiry: Inquiry) {
        self.send(Job::LookUp(number, inquiry));
    }

    pub fn open(&self, number: u64, apps: Vec<App>) {
        self.send(Job::Open(number, apps));
    }

    pub fn raise(&self, number: u64, window: String, name: String) {
        self.send(Job::Raise(number, window, name));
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
