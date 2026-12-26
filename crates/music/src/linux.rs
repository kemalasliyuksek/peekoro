//! Players on Linux: <https://specifications.freedesktop.org/mpris-spec/latest/>

use std::collections::HashMap;
use std::time::Duration;

use peekoro_core::music::{Button, Player, State};
use zbus::blocking::connection::Builder;
use zbus::blocking::{Connection, MessageIterator};
use zbus::message::Type;
use zbus::zvariant::OwnedValue;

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
const RULES: [&str; 2] = [
    "type='signal',interface='org.freedesktop.DBus.Properties',member='PropertiesChanged',\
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

    pub fn read(&self) -> Vec<Player> {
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
        let players = players.filter_map(|id| {
            let state = self.properties(&id, PLAYER)?;
            let about = self.properties(&id, ABOUT).unwrap_or_default();
            Some(player(id, &about, &state))
        });
        players.collect()
    }

    fn properties(&self, player: &str, interface: &str) -> Option<Properties> {
        let answer = self
            .0
            .call_method(Some(player), PATH, PROPERTIES, "GetAll", &interface);
        answer.ok()?.body().deserialize().ok()
    }

    /// Whether it worked shows when the player says that it has changed.
    pub fn press(&self, player: &str, button: Button) {
        let method = match button {
            Button::Hold => "PlayPause",
            Button::Next => "Next",
        };
        let _ = self
            .0
            .call_method(Some(player), PATH, Some(PLAYER), method, &());
    }

    pub fn close(self) {
        let _ = self.0.close();
    }
}

fn player(id: String, about: &Properties, state: &Properties) -> Player {
    let track = state.get("Metadata").cloned();
    let track = track.and_then(|track| Properties::try_from(track).ok());
    let track = track.unwrap_or_default();
    let allows = |name| state.get(name).and_then(|value| bool::try_from(value).ok());
    let controlled = allows("CanControl") != Some(false);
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

/// Artists are a list, but some players send one text.
fn text(from: &Properties, name: &str) -> String {
    let Some(value) = from.get(name) else {
        return String::new();
    };
    if let Ok(text) = <&str>::try_from(value) {
        return text.to_owned();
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
            ("mpris:length", Value::from(5_i64)),
        ]);
        let state = properties([
            ("PlaybackStatus", "Playing".into()),
            ("Metadata", track.into()),
            ("CanControl", true.into()),
            ("CanPause", true.into()),
            ("CanPlay", false.into()),
            ("CanGoNext", false.into()),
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
        };
        assert_eq!(player(expected.id.clone(), &about, &state), expected);
    }

    #[test]
    fn makes_do_with_what_is_missing_or_wrong() {
        let id = "org.mpris.MediaPlayer2.vlc.instance7";
        let empty = Properties::new();
        let nothing = player(id.to_owned(), &empty, &empty);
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
        let odd = player(id.to_owned(), &empty, &state);
        assert_eq!((&*odd.title, &*odd.artist), ("", "Only one"));
        assert!(!odd.holds && !odd.skips, "it may not be controlled");
    }
}
