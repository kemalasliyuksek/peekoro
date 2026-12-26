//! Listens in the background to what the players say. Asks nothing while they are quiet.

use std::cell::Cell;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use peekoro_core::music::{Player, Press};
use peekoro_music::Players;

/// A new track is announced in several parts. They are read once it is quiet, or after a while.
const QUIET: Duration = Duration::from_millis(100);
const LONGEST: Duration = Duration::from_secs(1);
/// Nobody says when the volume changes, and not everybody when the user jumps to another place.
const WATCHED: Duration = Duration::from_secs(4);

enum Wish {
    Look,
    /// Whether the card can be seen.
    Watch(bool),
    Press(Box<Player>, Press),
    End,
    Lost,
}

/// Stops when dropped.
pub struct Listening {
    wishes: Sender<Wish>,
    watched: Cell<bool>,
}

impl Listening {
    /// Reports all players there are, after every change.
    pub fn start(report: impl Fn(Vec<Player>) + Send + 'static) -> Self {
        let (wishes, inbox) = mpsc::channel();
        let changes = wishes.clone();
        thread::spawn(move || {
            let (players, signals) = match Players::connect() {
                Ok(connected) => connected,
                Err(error) => {
                    eprintln!("peekoro: the players cannot be asked: {error}");
                    return;
                }
            };
            thread::spawn(move || {
                for () in signals {
                    if changes.send(Wish::Look).is_err() {
                        return;
                    }
                }
                let _ = changes.send(Wish::Lost);
            });
            let mut watched = false;
            report(players.read(watched));
            loop {
                let first = if watched {
                    match inbox.recv_timeout(WATCHED) {
                        Ok(wish) => wish,
                        Err(RecvTimeoutError::Timeout) => Wish::Look,
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                } else {
                    match inbox.recv() {
                        Ok(wish) => wish,
                        Err(_) => return,
                    }
                };
                let until = Instant::now() + LONGEST;
                let mut wish = first;
                loop {
                    match wish {
                        Wish::Look => {}
                        Wish::Watch(on) => watched = on,
                        Wish::Press(player, press) => players.press(&player, press),
                        Wish::End => return players.close(),
                        Wish::Lost => return report(Vec::new()),
                    }
                    let left = until.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        break;
                    }
                    match inbox.recv_timeout(QUIET.min(left)) {
                        Ok(next) => wish = next,
                        Err(RecvTimeoutError::Timeout) => break,
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
                report(players.read(watched));
            }
        });
        Self {
            wishes,
            watched: Cell::new(false),
        }
    }

    /// Whether the card can be seen. Only then the players are asked again and again.
    pub fn watch(&self, on: bool) {
        if self.watched.replace(on) != on {
            let _ = self.wishes.send(Wish::Watch(on));
        }
    }

    pub fn press(&self, player: Player, press: Press) {
        // Fails only when the thread is gone
        let _ = self.wishes.send(Wish::Press(Box::new(player), press));
    }
}

impl Drop for Listening {
    fn drop(&mut self) {
        let _ = self.wishes.send(Wish::End);
    }
}
