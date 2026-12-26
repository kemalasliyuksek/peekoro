//! Listens in the background to what the players say. Asks nothing while they are quiet.

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use peekoro_core::music::{Button, Player};
use peekoro_music::Players;

/// A new track is announced in several parts. They are read once it is quiet, or after a while.
const QUIET: Duration = Duration::from_millis(100);
const LONGEST: Duration = Duration::from_secs(1);

enum Wish {
    Look,
    Press(String, Button),
    End,
    Lost,
}

/// Stops when dropped.
pub struct Listening(Sender<Wish>);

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
            let mut told = players.read();
            report(told.clone());
            while let Ok(first) = inbox.recv() {
                let until = Instant::now() + LONGEST;
                let mut wish = first;
                loop {
                    match wish {
                        Wish::Look => {}
                        Wish::Press(player, button) => players.press(&player, button),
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
                // Browsers announce the same several times
                let now = players.read();
                if now != told {
                    told = now;
                    report(told.clone());
                }
            }
        });
        Self(wishes)
    }

    pub fn press(&self, player: String, button: Button) {
        // Fails only when the thread is gone
        let _ = self.0.send(Wish::Press(player, button));
    }
}

impl Drop for Listening {
    fn drop(&mut self) {
        let _ = self.0.send(Wish::End);
    }
}
