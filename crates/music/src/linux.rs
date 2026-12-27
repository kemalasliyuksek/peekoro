//! Players on Linux: <https://specifications.freedesktop.org/mpris-spec/latest/>

use std::collections::HashMap;
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use peekoro_core::music::{Place, Player, Press, State};
use zbus::blocking::connection::Builder;
use zbus::blocking::{Connection, MessageIterator};
use zbus::message::Type;
use zbus::zvariant::{ObjectPath, OwnedValue};

use crate::sound;

/// A player that hangs must not hold up the others for long.
const PATIENCE: Duration = Duration::from_secs(1);
const BUS: &str = "org.freedesktop.DBus";
const PROPERTIES: Option<&str> = Some("org.freedesktop.DBus.Properties");
const PREFIX: &str = "org.mpris.MediaPlayer2.";
/// Only repeats what the other players say.
const REPEATER: &str = "org.mpris.MediaPlayer2.playerctld";
const PATH: &str = "/org/mpris/MediaPlayer2";
const ABOUT: &str = "org.mpris.MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
/// A player changes, comes or goes.
const RULES: [&str; 3] = [
    "type='signal',interface='org.freedesktop.DBus.Properties',member='PropertiesChanged',\
     path='/org/mpris/MediaPlayer2'",
    "type='signal',interface='org.mpris.MediaPlayer2.Player',member='Seeked',\
     path='/org/mpris/MediaPlayer2'",
    "type='signal',sender='org.freedesktop.DBus',interface='org.freedesktop.DBus',\
     member='NameOwnerChanged',arg0namespace='org.mpris.MediaPlayer2'",
];

pub struct Players(Connection);

/// One for every change. Ends when the connection is closed.
pub struct Signals(MessageIterator);

impl Iterator for Signals {
    type Item = ();

    fn next(&mut self) -> Option<()> {
        loop {
            let message = self.0.next()?.ok()?;
            if message.message_type() == Type::Signal {
                return Some(());
            }
        }
    }
}

type Properties = HashMap<String, OwnedValue>;

impl Players {
    pub fn connect() -> zbus::Result<(Self, Signals)> {
        let bus = Builder::session()?.method_timeout(PATIENCE).build()?;
        let signals = Signals(MessageIterator::from(&bus));
        for rule in RULES {
            bus.call_method(
                Some(BUS),
                "/org/freedesktop/DBus",
                Some(BUS),
                "AddMatch",
                &rule,
            )?;
        }
        Ok((Self(bus), signals))
    }

    /// Closely also asks how loud they are.
    pub fn read(&self, closely: bool) -> Vec<Player> {
        let names = self.0.call_method(
            Some(BUS),
            "/org/freedesktop/DBus",
            Some(BUS),
            "ListNames",
            &(),
        );
        let names = names.and_then(|names| names.body().deserialize::<Vec<String>>());
        let names = names.unwrap_or_default().into_iter();
        let players = names.filter(|name| name.starts_with(PREFIX) && name != REPEATER);
        let streams = if closely {
            sound::streams()
        } else {
            Vec::new()
        };
        let players = players.filter_map(|id| {
            let state = self.properties(&id, PLAYER)?;
            let about = self.properties(&id, ABOUT).unwrap_or_default();
            let mut player = player(id, &about, &state, now());
            if !streams.is_empty() {
                let own = sound::of(&streams, self.process(&player.id), &player.name);
                player.sound = sound::heard(&own);
            }
            Some(player)
        });
        players.collect()
    }

    fn properties(&self, player: &str, interface: &str) -> Option<Properties> {
        let answer = self
            .0
            .call_method(Some(player), PATH, PROPERTIES, "GetAll", &interface);
        answer.ok()?.body().deserialize().ok()
    }

    fn process(&self, player: &str) -> Option<u32> {
        let answer = self.0.call_method(
            Some(BUS),
            "/org/freedesktop/DBus",
            Some(BUS),
            "GetConnectionUnixProcessID",
            &player,
        );
        answer.ok()?.body().deserialize().ok()
    }

    /// Whether it worked shows when the players are read again.
    pub fn press(&self, player: &Player, press: Press) {
        let to = Some(&*player.id);
        let plain = |method| self.0.call_method(to, PATH, Some(PLAYER), method, &());
        let _ = match press {
            Press::Hold => plain("PlayPause"),
            Press::Pause => plain("Pause"),
            Press::Play => plain("Play"),
            Press::Next => plain("Next"),
            Press::Previous => plain("Previous"),
            Press::Skip(seconds) => {
                let far = seconds * 1_000_000;
                self.0.call_method(to, PATH, Some(PLAYER), "Seek", &far)
            }
            Press::Seek(moment) => {
                // Needs the name of the track, so that it is not another one by now
                let Some(state) = self.properties(&player.id, PLAYER) else {
                    return;
                };
                let track = text(&track(&state), "mpris:trackid");
                let Ok(track) = ObjectPath::try_from(track) else {
                    return;
                };
                let moment = i64::try_from(moment.saturating_mul(1000)).unwrap_or(i64::MAX);
                let wanted = (track, moment);
                self.0
                    .call_method(to, PATH, Some(PLAYER), "SetPosition", &wanted)
            }
            Press::Volume(_) | Press::Mute(_) => {
                let streams = sound::streams();
                let own = sound::of(&streams, self.process(&player.id), &player.name);
                return sound::change(&own, press);
            }
        };
    }

    pub fn close(self) {
        let _ = self.0.close();
    }
}

fn now() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.map_or(0, |now| now.as_millis() as u64)
}

fn track(state: &Properties) -> Properties {
    let track = state.get("Metadata").cloned();
    let track = track.and_then(|track| Properties::try_from(track).ok());
    track.unwrap_or_default()
}

fn player(id: String, about: &Properties, state: &Properties, now: u64) -> Player {
    let track = track(state);
    let allows = |name| state.get(name).and_then(|value| bool::try_from(value).ok());
    let controlled = allows("CanControl") != Some(false);
    let place = || {
        let length = number(&track, "mpris:length").filter(|&length| length > 0)?;
        let rate = state.get("Rate").and_then(|rate| f64::try_from(rate).ok());
        Some(Place {
            length: length / 1000,
            position: number(state, "Position")? / 1000,
            at: now,
            rate: rate
                .filter(|rate| (0.1..=16.0).contains(rate))
                .unwrap_or(1.0),
        })
    };
    let place = (controlled && allows("CanSeek") == Some(true)).then(place);
    let goes_back = controlled && allows("CanGoPrevious") == Some(true);
    let state = match &*text(state, "PlaybackStatus") {
        "Playing" => State::Playing,
        "Paused" => State::Paused,
        _ => State::Stopped,
    };
    let can = match state {
        State::Playing => "CanPause",
        _ => "CanPlay",
    };
    Player {
        name: name(&id, text(about, "Identity")),
        state,
        title: text(&track, "xesam:title"),
        artist: text(&track, "xesam:artist"),
        holds: controlled && allows(can) == Some(true),
        skips: controlled && allows("CanGoNext") == Some(true),
        goes_back,
        place: place.flatten(),
        sound: None,
        picture: picture(text(&track, "mpris:artUrl")),
        live: false,
        id,
    }
}

fn name(id: &str, says: String) -> String {
    // Such as "vlc" in org.mpris.MediaPlayer2.vlc.instance7
    let own = id.strip_prefix(PREFIX).unwrap_or(id);
    match own.split('.').next().unwrap_or_default() {
        // Calls itself "Mozilla org.mozilla.firefox"
        "firefox" => "Firefox".to_owned(),
        own if says.is_empty() => own.to_owned(),
        _ => says,
    }
}

/// Some say that it is signed, others that it is not.
fn number(from: &Properties, name: &str) -> Option<u64> {
    let value = from.get(name)?;
    let signed = i64::try_from(value).ok();
    let signed = signed.map(|number| number.max(0) as u64);
    signed.or_else(|| u64::try_from(value).ok())
}

const LARGEST_PICTURE: u64 = 20 << 20;

/// Only files. For any other address Peeko would have to ask the internet, and tell somebody there
/// what the user listens to.
fn picture(address: String) -> String {
    let there = file(&address).is_some_and(|path| {
        // Anything else, such as a pipe, could keep the one who reads it waiting for ever
        fs::metadata(path).is_ok_and(|file| file.is_file() && file.len() <= LARGEST_PICTURE)
    });
    if there { address } else { String::new() }
}

fn file(address: &str) -> Option<PathBuf> {
    let path = address.strip_prefix("file://")?;
    let mut bytes = path.bytes();
    let mut plain = Vec::new();
    while let Some(byte) = bytes.next() {
        plain.push(match byte {
            b'%' => {
                let digit = |byte: u8| char::from(byte).to_digit(16);
                (digit(bytes.next()?)? * 16 + digit(bytes.next()?)?) as u8
            }
            byte => byte,
        });
    }
    let path = PathBuf::from(std::ffi::OsString::from_vec(plain));
    path.is_absolute().then_some(path)
}

/// Artists are a list, but some players send one text.
fn text(from: &Properties, name: &str) -> String {
    let Some(value) = from.get(name) else {
        return String::new();
    };
    if let Ok(text) = <&str>::try_from(value) {
        return text.to_owned();
    }
    if let Ok(path) = <&ObjectPath>::try_from(value) {
        return path.to_string();
    }
    let list = Vec::<String>::try_from(value.clone()).unwrap_or_default();
    list.join(", ")
}

#[cfg(test)]
mod tests {
    use zbus::zvariant::Value;

    use super::*;

    fn properties<const N: usize>(all: [(&str, Value<'_>); N]) -> Properties {
        let all = all.into_iter();
        all.map(|(name, value)| (name.to_owned(), value.try_into().unwrap()))
            .collect()
    }

    #[test]
    fn reads_what_a_player_says() {
        let track = HashMap::from([
            ("xesam:title", Value::from("Song")),
            ("xesam:artist", Value::from(vec!["One", "Two"])),
            ("mpris:length", Value::from(90_000_000_i64)),
        ]);
        let state = properties([
            ("PlaybackStatus", "Playing".into()),
            ("Metadata", track.into()),
            ("CanControl", true.into()),
            ("CanPause", true.into()),
            ("CanPlay", false.into()),
            ("CanGoNext", false.into()),
            ("CanGoPrevious", true.into()),
            ("CanSeek", true.into()),
            ("Position", 5_000_000_i64.into()),
        ]);
        let about = properties([("Identity", "Elisa".into())]);
        let expected = Player {
            id: "org.mpris.MediaPlayer2.elisa".to_owned(),
            name: "Elisa".to_owned(),
            state: State::Playing,
            title: "Song".to_owned(),
            artist: "One, Two".to_owned(),
            holds: true,
            skips: false,
            live: false,
            goes_back: true,
            place: Some(Place {
                length: 90_000,
                position: 5000,
                at: 7,
                rate: 1.0,
            }),
            sound: None,
            picture: String::new(),
        };
        assert_eq!(player(expected.id.clone(), &about, &state, 7), expected);
    }

    #[test]
    fn makes_do_with_what_is_missing_or_wrong() {
        let id = "org.mpris.MediaPlayer2.vlc.instance7";
        let empty = Properties::new();
        let nothing = player(id.to_owned(), &empty, &empty, 0);
        assert_eq!((&*nothing.name, nothing.state), ("vlc", State::Stopped));
        assert!(!nothing.holds && !nothing.skips);
        let firefox = name("org.mpris.MediaPlayer2.firefox.instance_1_11", "Odd".into());
        assert_eq!(firefox, "Firefox");
        let track = HashMap::from([
            ("xesam:title", Value::from(7)),
            ("xesam:artist", Value::from("Only one")),
        ]);
        let state = properties([
            ("PlaybackStatus", "Paused".into()),
            ("Metadata", track.into()),
            ("CanControl", false.into()),
            ("CanPlay", true.into()),
            ("CanGoNext", true.into()),
        ]);
        let odd = player(id.to_owned(), &empty, &state, 0);
        assert_eq!((&*odd.title, &*odd.artist), ("", "Only one"));
        assert!(!odd.holds && !odd.skips, "it may not be controlled");
    }

    #[test]
    fn only_pictures_on_this_computer_are_shown() {
        let folder = std::env::temp_dir().join(format!("peekoro picture {}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("a.png"), "x").unwrap();
        let folder_address = format!("file://{}", folder.display()).replace(' ', "%20");
        let address = format!("{folder_address}/a.png");
        assert_eq!(picture(address.clone()), address);
        for other in [
            "https://example.org/a.png".to_owned(),
            "file://host/a.png".to_owned(),
            "file:///dev/zero".to_owned(),
            "/etc/hostname".to_owned(),
            format!("{address}%2"),
            format!("{folder_address}/b.png"),
            folder_address,
            String::new(),
        ] {
            assert_eq!(picture(other.clone()), "", "{other}");
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
