//! What plays on the computer. The titles are only shown: they are never written down, logged or
//! told to Claude.

/// How long the card of something paused stays, in seconds.
const STAYS: u64 = 10 * 60;
/// More than any card has room for. A page can call itself anything.
const LONGEST: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Playing,
    Paused,
    Stopped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// Pauses, or goes on.
    Hold,
    Next,
}

impl Button {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "hold" => Some(Button::Hold),
            "next" => Some(Button::Next),
            _ => None,
        }
    }
}

/// An app that plays something, or a page in a browser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    /// What the system knows it by.
    pub id: String,
    pub name: String,
    pub state: State,
    /// Empty if the player does not say.
    pub title: String,
    pub artist: String,
    pub holds: bool,
    pub skips: bool,
}

impl Player {
    /// The two lines of its card.
    pub fn lines(&self) -> (String, String) {
        let [name, title, artist] = [&self.name, &self.title, &self.artist].map(|text| tidy(text));
        if title.is_empty() {
            (name, artist)
        } else if artist.is_empty() {
            (title, name)
        } else {
            (title, artist)
        }
    }
}

fn tidy(text: &str) -> String {
    let text = text.replace(char::is_control, " ");
    text.trim().chars().take(LONGEST).collect()
}

#[derive(Debug)]
struct Known {
    player: Player,
    /// Counts up with every change of a state, so that the latest is known.
    turn: u64,
    /// When it was paused. Nothing if it was so all along, since that can be days ago.
    paused: Option<u64>,
}

#[derive(Debug, Default)]
pub struct Music {
    known: Vec<Known>,
    turns: u64,
}

impl Music {
    /// Takes in all players there are, at a time in seconds.
    pub fn hear(&mut self, players: Vec<Player>, now: u64) {
        let mut before = std::mem::take(&mut self.known);
        for player in players {
            let old = before.iter().position(|old| old.player.id == player.id);
            let old = old.map(|old| before.swap_remove(old));
            let known = match old {
                Some(old) if old.player.state == player.state => Known { player, ..old },
                old => {
                    self.turns += 1;
                    let played = old.is_some_and(|old| old.player.state == State::Playing);
                    let paused = played && player.state == State::Paused;
                    Known {
                        player,
                        turn: self.turns,
                        paused: paused.then_some(now),
                    }
                }
            };
            self.known.push(known);
        }
    }

    /// The one that has started last, or else was paused last and not long ago.
    pub fn current(&self, now: u64) -> Option<&Player> {
        let latest = |wanted: &dyn Fn(&Known) -> bool| {
            let fitting = self.known.iter().filter(|known| wanted(known));
            fitting.max_by_key(|known| known.turn)
        };
        let found = latest(&|known| known.player.state == State::Playing).or_else(|| {
            latest(&|known| {
                let paused = known.paused.filter(|_| known.player.state == State::Paused);
                paused.is_some_and(|at| now.saturating_sub(at) < STAYS)
            })
        });
        found.map(|known| &known.player)
    }

    pub fn is_playing(&self) -> bool {
        let mut players = self.known.iter();
        players.any(|known| known.player.state == State::Playing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(id: &str, state: State) -> Player {
        Player {
            id: id.to_owned(),
            name: id.to_uppercase(),
            state,
            title: "Title".to_owned(),
            artist: "Artist".to_owned(),
            holds: true,
            skips: true,
        }
    }

    fn current(music: &Music, now: u64) -> Option<&str> {
        music.current(now).map(|player| &*player.id)
    }

    use State::*;

    #[test]
    fn the_one_that_started_last_counts() {
        let mut music = Music::default();
        music.hear(vec![player("a", Playing), player("b", Paused)], 0);
        assert_eq!(current(&music, 0), Some("a"));
        music.hear(vec![player("a", Playing), player("b", Playing)], 1);
        assert_eq!(current(&music, 1), Some("b"));
        // In another order, and with another title
        let mut other = player("a", Playing);
        other.title = "Other".to_owned();
        music.hear(vec![player("b", Playing), other], 2);
        assert_eq!(current(&music, 2), Some("b"));
        music.hear(vec![player("a", Playing), player("b", Paused)], 3);
        assert_eq!(current(&music, 3), Some("a"));
        assert!(music.is_playing());
    }

    #[test]
    fn a_paused_one_stays_for_a_while() {
        let mut music = Music::default();
        music.hear(vec![player("a", Playing)], 100);
        music.hear(vec![player("a", Paused)], 200);
        assert!(!music.is_playing());
        music.hear(vec![player("a", Paused)], 500);
        assert_eq!(current(&music, 200 + STAYS - 1), Some("a"));
        assert_eq!(current(&music, 200 + STAYS), None);
        music.hear(vec![player("a", Playing)], 5000);
        assert_eq!(current(&music, 5000), Some("a"));
    }

    #[test]
    fn what_was_paused_all_along_stopped_or_is_gone_is_not_shown() {
        let mut music = Music::default();
        assert_eq!(current(&music, 0), None);
        music.hear(vec![player("a", Paused)], 0);
        assert_eq!(current(&music, 0), None);
        music.hear(vec![player("a", Playing)], 1);
        music.hear(vec![player("a", Stopped)], 2);
        assert_eq!(current(&music, 2), None);
        music.hear(vec![player("a", Playing)], 3);
        music.hear(vec![], 4);
        assert_eq!(current(&music, 4), None);
    }

    #[test]
    fn the_card_always_has_a_first_line() {
        let mut player = player("a", Playing);
        let lines = |player: &Player| {
            let (first, second) = player.lines();
            [first, second]
        };
        assert_eq!(lines(&player), ["Title", "Artist"]);
        player.artist.clear();
        assert_eq!(lines(&player), ["Title", "A"]);
        player.title = " \n".to_owned();
        assert_eq!(lines(&player), ["A", ""]);
        player.title = format!("One\tline\n{}", "x".repeat(900));
        let title = player.lines().0;
        assert!(title.starts_with("One line x") && title.chars().count() == LONGEST);
    }
}
