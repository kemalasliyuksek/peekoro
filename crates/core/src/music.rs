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

/// What the user does on the card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    /// Pauses, or goes on.
    Hold,
    Next,
    Previous,
    /// So many seconds ahead, or back.
    Skip(i64),
    /// To this moment, in milliseconds.
    Seek(u64),
    /// In percent.
    Volume(u8),
    Mute(bool),
}

/// The buttons that skip go this far, in seconds.
const SKIPS: i64 = 10;

impl Press {
    pub fn read(name: &str, value: f64) -> Option<Self> {
        if !value.is_finite() {
            return None;
        }
        Some(match name {
            "hold" => Press::Hold,
            "next" => Press::Next,
            "previous" => Press::Previous,
            "back" => Press::Skip(-SKIPS),
            "ahead" => Press::Skip(SKIPS),
            // Too large or negative ends at the limits
            "seek" => Press::Seek(value as u64),
            "volume" => Press::Volume(value.round().clamp(0.0, 100.0) as u8),
            "mute" => Press::Mute(value != 0.0),
            _ => return None,
        })
    }
}

/// How far it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// In milliseconds, like all of these.
    pub length: u64,
    pub position: u64,
    /// When it was there.
    pub at: u64,
    /// 2 plays twice as fast.
    pub rate: f64,
}

/// A clock that goes on by itself is off by less. Firefox counts in whole seconds, and now and then
/// one too many.
const DRIFT: u64 = 1500;

impl Place {
    fn then(&self, state: State, now: u64) -> u64 {
        let passed = match state {
            State::Playing => now.saturating_sub(self.at) as f64 * self.rate,
            _ => 0.0,
        };
        self.length.min(self.position.saturating_add(passed as u64))
    }
}

/// Of the app that plays, not of the computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sound {
    pub volume: u8,
    pub muted: bool,
    /// Many can only be changed while something plays.
    pub there: bool,
}

/// An app that plays something, or a page in a browser.
#[derive(Debug, Clone, PartialEq)]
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
    pub goes_back: bool,
    /// Nothing if it is unknown or cannot be changed, as on the radio.
    pub place: Option<Place>,
    pub sound: Option<Sound>,
    /// The address of a picture on this computer, or empty.
    pub picture: String,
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

/// What is only a little off or only gone for now stays as it was.
fn keep(player: &mut Player, old: &Player) {
    let same = (&player.title, player.state) == (&old.title, old.state);
    if let Some((new, old)) = player.place.as_mut().zip(old.place)
        && same
        && (new.length, new.rate) == (old.length, old.rate)
        && old.then(player.state, new.at).abs_diff(new.position) < DRIFT
    {
        *new = old;
    }
    if player.sound.is_none() {
        player.sound = old.sound.map(|sound| Sound {
            there: false,
            ..sound
        });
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
        for mut player in players {
            let old = before.iter().position(|old| old.player.id == player.id);
            let old = old.map(|old| before.swap_remove(old));
            if let Some(old) = &old {
                keep(&mut player, &old.player);
            }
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
            goes_back: false,
            place: None,
            sound: None,
            picture: String::new(),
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
    fn the_place_goes_on_by_itself_until_it_is_somewhere_else() {
        let mut music = Music::default();
        let mut hear = |state, position, at, title: &str| {
            let place = Place {
                length: 60_000,
                position,
                at,
                rate: 2.0,
            };
            let mut player = player("a", state);
            player.title = title.to_owned();
            player.place = Some(place);
            music.hear(vec![player], 0);
            let place = music.current(0).unwrap().place.unwrap();
            (place.position, place.at)
        };
        assert_eq!(hear(Playing, 1000, 100, "x"), (1000, 100));
        assert_eq!(hear(Playing, 11_300, 5100, "x"), (1000, 100), "as expected");
        assert_eq!(hear(Playing, 40_000, 5200, "x"), (40_000, 5200), "moved");
        assert_eq!(hear(Paused, 40_100, 5250, "x"), (40_100, 5250));
        assert_eq!(hear(Paused, 40_100, 99_000, "x"), (40_100, 5250));
        assert_eq!(hear(Paused, 40_100, 99_001, "y"), (40_100, 99_001));
    }

    #[test]
    fn the_sound_is_remembered_while_nothing_can_be_heard() {
        let mut music = Music::default();
        let sound = Sound {
            volume: 40,
            muted: false,
            there: true,
        };
        let mut playing = player("a", Playing);
        playing.sound = Some(sound);
        music.hear(vec![playing], 0);
        music.hear(vec![player("a", Paused)], 1);
        let gone = Sound {
            there: false,
            ..sound
        };
        assert_eq!(music.current(1).unwrap().sound, Some(gone));
    }

    #[test]
    fn what_comes_from_the_card_stays_within_its_limits() {
        assert_eq!(Press::read("volume", 900.0), Some(Press::Volume(100)));
        assert_eq!(Press::read("volume", -3.0), Some(Press::Volume(0)));
        assert_eq!(Press::read("seek", -3.0), Some(Press::Seek(0)));
        assert_eq!(Press::read("back", 0.0), Some(Press::Skip(-10)));
        assert_eq!(Press::read("mute", 1.0), Some(Press::Mute(true)));
        assert_eq!(Press::read("seek", f64::NAN), None);
        assert_eq!(Press::read("stop", 0.0), None);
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
