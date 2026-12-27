//! What plays on the computer. The titles are only shown: they are never written down, logged or
//! told to Claude.

use crate::words::Text;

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
    /// These leave alone what is paused, or plays, already.
    Pause,
    Play,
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

/// What the user can ask for in a chat. Whoever passes it on does not learn what plays, or whether
/// anything does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    Pause,
    Play,
    Next,
    Previous,
    Quieter,
    Louder,
    Mute,
    Unmute,
    /// In percent.
    Volume(i64),
}

/// By the names an AI knows. `Volume` has a number and an action of its own.
pub const ORDERS: &[(&str, Order)] = &[
    ("pause", Order::Pause),
    ("play", Order::Play),
    ("next", Order::Next),
    ("previous", Order::Previous),
    ("quieter", Order::Quieter),
    ("louder", Order::Louder),
    ("mute", Order::Mute),
    ("unmute", Order::Unmute),
];
/// Quieter and louder, in percent.
const NOTCH: u8 = 20;
/// Nobody asks for more at once, and a mistake could skip a whole list.
const MOST_ORDERS: usize = 5;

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

/// Nothing lasts for a week. Some browsers write a number like this for a stream without an end.
const ENDLESS: u64 = 7 * 24 * 60 * 60 * 1000;
/// An end that moves away by this much while it plays on is none. Less can be a guess that got better.
const GROWN: u64 = 60_000;
/// Before this, the length can still be that of the advertisement or of the track before.
const SETTLED: u64 = 60_000;
/// Between two looks a stream may stop to load for so long.
const HICCUP: u64 = 10_000;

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
    /// Has no end, whatever the length says. `Music` finds out.
    pub live: bool,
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

/// Whether it is a stream that goes on, and the length to compare with next time. YouTube gives such
/// a stream an end some hours ahead and moves it on, so the first look cannot tell.
fn lives(player: &Player, old: Option<&Known>) -> (bool, u64) {
    let Some(place) = player.place else {
        return (false, 0);
    };
    if place.length >= ENDLESS {
        return (true, place.length);
    }
    let old = old.filter(|old| old.player.title == player.title);
    let Some((old, before)) = old.and_then(|old| Some((old, old.player.place?))) else {
        return (false, place.length);
    };
    let expected = before.position.saturating_add(match old.player.state {
        State::Playing => (place.at.saturating_sub(before.at) as f64 * before.rate) as u64,
        _ => 0,
    });
    let goes_on = place.position >= SETTLED && expected.abs_diff(place.position) < HICCUP;
    let first = if goes_on || place.length == before.length {
        old.first
    } else {
        place.length
    };
    let live = old.player.live || goes_on && place.length >= first.saturating_add(GROWN);
    (live, first)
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
    /// The length it had at first.
    first: u64,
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
            let (live, first) = lives(&player, old.as_ref());
            player.live = live;
            if let Some(old) = &old {
                keep(&mut player, &old.player);
            }
            let known = match old {
                Some(old) if old.player.state == player.state => Known {
                    player,
                    first,
                    ..old
                },
                old => {
                    self.turns += 1;
                    let played = old.is_some_and(|old| old.player.state == State::Playing);
                    let paused = played && player.state == State::Paused;
                    Known {
                        player,
                        turn: self.turns,
                        paused: paused.then_some(now),
                        first,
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

    /// What to press for all of these, and on which player. Nothing is pressed if one of them does not
    /// work, and it says why.
    pub fn obey(&self, orders: &[Order], now: u64) -> Result<(Player, Vec<Press>), Text> {
        if orders.len() > MOST_ORDERS {
            return Err(Text::new("say-music-many").number("n", MOST_ORDERS));
        }
        let paused = || {
            let paused = self
                .known
                .iter()
                .filter(|known| known.player.state == State::Paused);
            let latest = paused.max_by_key(|known| known.turn);
            latest
                .filter(|_| orders.contains(&Order::Play))
                .map(|known| &known.player)
        };
        let player = self.current(now).or_else(paused);
        let player = player.ok_or(Text::new("say-music-nothing"))?;
        let mut sound = player.sound.filter(|sound| sound.there);
        let mut presses = Vec::new();
        for order in orders {
            let allowed = match order {
                Order::Pause | Order::Play => player.holds,
                Order::Next => player.skips,
                Order::Previous => player.goes_back,
                _ => true,
            };
            if !allowed {
                return Err(Text::new("say-music-cannot"));
            }
            let press = match order {
                Order::Pause => Press::Pause,
                Order::Play => Press::Play,
                Order::Next => Press::Next,
                Order::Previous => Press::Previous,
                _ => {
                    let sound = sound.as_mut().ok_or(Text::new("say-music-volume"))?;
                    let volume = match order {
                        Order::Quieter => sound.volume.saturating_sub(NOTCH),
                        Order::Louder => sound.volume.saturating_add(NOTCH).min(100),
                        Order::Volume(percent) => (*percent).clamp(0, 100) as u8,
                        _ => sound.volume,
                    };
                    let muted = match order {
                        Order::Mute => true,
                        Order::Quieter => sound.muted,
                        _ => false,
                    };
                    if muted != sound.muted {
                        presses.push(Press::Mute(muted));
                    }
                    // Some apps are louder than 100 %, and louder must not turn them down
                    let turned = match order {
                        Order::Louder => volume > sound.volume,
                        _ => volume != sound.volume,
                    };
                    if turned {
                        presses.push(Press::Volume(volume));
                        sound.volume = volume;
                    }
                    sound.muted = muted;
                    continue;
                }
            };
            presses.push(press);
        }
        Ok((player.clone(), presses))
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
            live: false,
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

    fn told(music: &Music, orders: &[Order], now: u64) -> Result<Vec<Press>, Text> {
        music.obey(orders, now).map(|(_, presses)| presses)
    }

    fn sounding(volume: u8, muted: bool) -> Music {
        let mut loud = player("a", Playing);
        loud.sound = Some(Sound {
            volume,
            muted,
            there: true,
        });
        let mut music = Music::default();
        music.hear(vec![loud], 0);
        music
    }

    #[test]
    fn does_what_it_is_told_or_says_why_not() {
        let mut music = Music::default();
        let refused = |key| Err(Text::new(key));
        let nothing = refused("say-music-nothing");
        assert_eq!(told(&music, &[Order::Pause], 0), nothing);
        music.hear(vec![player("a", Playing), player("b", Paused)], 0);
        let (chosen, presses) = music.obey(&[Order::Pause], 0).unwrap();
        assert_eq!((&*chosen.id, presses), ("a", vec![Press::Pause]));
        let twice = [Order::Next, Order::Next];
        assert_eq!(told(&music, &twice, 0), Ok(vec![Press::Next, Press::Next]));
        // One that does not work keeps the others from being pressed
        let cannot = refused("say-music-cannot");
        assert_eq!(told(&music, &[Order::Next, Order::Previous], 0), cannot);
        assert_eq!(
            told(&music, &[Order::Quieter], 0),
            refused("say-music-volume")
        );
        let many = Text::new("say-music-many").number("n", MOST_ORDERS);
        assert_eq!(told(&music, &[Order::Next; 6], 0), Err(many));

        // Long after a pause it can still go on, but nothing else is meant then
        music.hear(vec![player("a", Paused)], 100);
        let late = 100 + STAYS;
        assert_eq!(told(&music, &[Order::Play], late), Ok(vec![Press::Play]));
        assert_eq!(told(&music, &[Order::Next], late), nothing);
    }

    #[test]
    fn turns_the_volume_from_where_it_is() {
        use Order::*;
        let cases: [(u8, bool, &[Order], &[Press]); 9] = [
            (50, false, &[Quieter], &[Press::Volume(30)]),
            (
                50,
                false,
                &[Quieter, Quieter],
                &[Press::Volume(30), Press::Volume(10)],
            ),
            (10, false, &[Quieter], &[Press::Volume(0)]),
            (90, false, &[Louder], &[Press::Volume(100)]),
            (130, false, &[Louder], &[]),
            (
                50,
                true,
                &[Louder],
                &[Press::Mute(false), Press::Volume(70)],
            ),
            (50, false, &[Mute], &[Press::Mute(true)]),
            (50, true, &[Mute], &[]),
            (
                50,
                true,
                &[Volume(-7)],
                &[Press::Mute(false), Press::Volume(0)],
            ),
        ];
        for (volume, muted, orders, presses) in cases {
            let music = sounding(volume, muted);
            assert_eq!(
                told(&music, orders, 0).unwrap(),
                presses,
                "{volume} {orders:?}"
            );
        }
        let far = told(&sounding(50, false), &[Volume(i64::MAX)], 0);
        assert_eq!(far, Ok(vec![Press::Volume(100)]));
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

    /// Whether it is live after each look, given the seconds since the start, position and length.
    fn live(looks: &[(u64, u64, u64)]) -> Vec<bool> {
        let mut music = Music::default();
        let look = |&(at, position, length): &(u64, u64, u64)| {
            let mut player = player("a", Playing);
            player.place = Some(Place {
                length: length * 1000,
                position: position * 1000,
                at: at * 1000,
                rate: 1.0,
            });
            music.hear(vec![player], at);
            music.current(at).unwrap().live
        };
        looks.iter().map(look).collect()
    }

    #[test]
    fn an_end_that_moves_away_is_a_stream() {
        let hour = 3600;
        let looks = [
            (0, 13 * hour, 14 * hour),
            (3000, 13 * hour + 3000, 14 * hour),
            (3500, 13 * hour + 3496, 15 * hour),
            (3600, 5 * hour, 15 * hour),
        ];
        assert_eq!(live(&looks), [false, false, true, true]);
        // A little every time
        let looks: Vec<_> = (0..20).map(|n| (n * 4, 500 + n * 4, 600 + n * 4)).collect();
        assert_eq!(live(&looks).iter().position(|&live| live), Some(15));
        assert_eq!(live(&[(0, 5, 9_007_199_254)]), [true]);
    }

    #[test]
    fn a_video_with_advertisements_is_no_stream() {
        // First one before it, then one in the middle, and a length that is guessed better
        let looks = [
            (0, 0, 20),
            (18, 18, 20),
            (21, 0, 1800),
            (621, 600, 1800),
            (623, 0, 15),
            (636, 13, 15),
            (640, 602, 1800),
            (700, 662, 1809),
            (720, 1500, 1809),
        ];
        assert_eq!(live(&looks), [false; 9]);
        // The new title came before the new length
        assert_eq!(
            live(&[(0, 0, 200), (2, 2, 3000), (90, 90, 3000)]),
            [false; 3]
        );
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
