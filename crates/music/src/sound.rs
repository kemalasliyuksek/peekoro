//! How loud an app is. Browsers do not let a player's volume be changed, so this asks the sound
//! server, through the `pactl` that both PipeWire and PulseAudio work with.

use std::collections::HashMap;
use std::fs;
use std::process::{Command, Stdio};

use peekoro_core::control::{Level, Refusal};
use peekoro_core::music::{Press, Sound};
use serde::Deserialize;

/// Something an app plays. A browser can have several.
#[derive(Debug, Clone, Deserialize)]
pub struct Stream {
    index: u32,
    mute: bool,
    volume: HashMap<String, Channel>,
    #[serde(default)]
    properties: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
struct Channel {
    value_percent: String,
}

impl Stream {
    fn percent(&self) -> u8 {
        let channels = self.volume.values();
        let channels = channels.filter_map(|channel| {
            let percent = channel.value_percent.trim().strip_suffix('%')?;
            percent.parse::<u32>().ok()
        });
        channels.max().unwrap_or(0).min(100) as u8
    }

    fn process(&self) -> Option<u32> {
        let process = self.properties.get("application.process.id")?;
        process.parse().ok()
    }
}

fn pactl(arguments: &[&str]) -> Option<Vec<u8>> {
    let mut command = Command::new("pactl");
    command.args(arguments).env("LC_ALL", "C");
    command.stdin(Stdio::null()).stderr(Stdio::null());
    let done = command.output().ok()?;
    done.status.success().then_some(done.stdout)
}

/// Everything that plays. Empty if there is no such sound server.
pub fn streams() -> Vec<Stream> {
    let list = pactl(&["--format=json", "list", "sink-inputs"]);
    let list = list.and_then(|list| serde_json::from_slice(&list).ok());
    list.unwrap_or_default()
}

/// More than any browser has between itself and the part of it that plays.
const DEEPEST: usize = 6;

fn parent(process: u32) -> Option<u32> {
    let stat = fs::read_to_string(format!("/proc/{process}/stat")).ok()?;
    // The name before it can have spaces and brackets
    let above = stat.rsplit_once(')')?.1.split_whitespace().nth(1)?;
    above.parse().ok()
}

fn belongs(stream: u32, player: u32, parent: impl Fn(u32) -> Option<u32>) -> bool {
    let above = std::iter::successors(Some(stream), |&process| parent(process));
    above.take(DEEPEST).any(|process| process == player)
}

/// Those of a player. Inside of a Flatpak processes have other numbers, so there the name counts.
pub fn of(streams: &[Stream], player: Option<u32>, name: &str) -> Vec<Stream> {
    let own = |stream: &&Stream| {
        let process = stream.process().zip(player);
        process.is_some_and(|(stream, player)| belongs(stream, player, parent))
    };
    let named = |stream: &&Stream| {
        let app = stream.properties.get("application.name");
        app.is_some_and(|app| app.to_lowercase() == name.to_lowercase())
    };
    let found: Vec<_> = streams.iter().filter(own).cloned().collect();
    if found.is_empty() {
        return streams.iter().filter(named).cloned().collect();
    }
    found
}

pub fn heard(streams: &[Stream]) -> Option<Sound> {
    let volume = streams.iter().map(Stream::percent).max()?;
    Some(Sound {
        volume,
        muted: streams.iter().all(|stream| stream.mute),
        there: true,
    })
}

pub fn change(streams: &[Stream], press: Press) {
    for stream in streams {
        let index = stream.index.to_string();
        match press {
            Press::Volume(percent) => {
                pactl(&["set-sink-input-volume", &index, &format!("{percent}%")]);
            }
            Press::Mute(on) => {
                pactl(&["set-sink-input-mute", &index, if on { "1" } else { "0" }]);
            }
            _ => {}
        }
    }
}

/// Where everything is heard that has no place of its own.
const COMPUTER: &str = "@DEFAULT_SINK@";

fn ask(arguments: &[&str]) -> Result<Vec<u8>, Refusal> {
    pactl(arguments).ok_or_else(|| Refusal::Cannot("no sound server".into()))
}

/// The loudest channel of what `pactl get-sink-volume` says.
fn loudest(told: &str) -> Option<u8> {
    let words = told.split_whitespace();
    let percents = words.filter_map(|word| word.strip_suffix('%')?.parse::<u32>().ok());
    percents.max().map(|percent| percent.min(255) as u8)
}

/// The volume of the computer, not of one app. Whoever asks for a volume wants to hear it.
pub fn turn_computer(level: Level) -> Result<(), Refusal> {
    let told = ask(&["get-sink-volume", COMPUTER])?;
    let now = loudest(&String::from_utf8_lossy(&told));
    let now = now.ok_or_else(|| Refusal::Cannot("no volume".into()))?;
    let then = level.from(now, 0);
    if then != now {
        ask(&["set-sink-volume", COMPUTER, &format!("{then}%")])?;
    }
    if level == Level::Down {
        return Ok(());
    }
    mute_computer(false)
}

pub fn mute_computer(on: bool) -> Result<(), Refusal> {
    ask(&["set-sink-mute", COMPUTER, if on { "1" } else { "0" }]).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"[
        {"index": 69, "state": "RUNNING", "mute": false, "volume": {
            "front-left": {"value": 26214, "value_percent": "40%", "db": "-23.88 dB"},
            "front-right": {"value": 32768, "value_percent": "50%", "db": "-18.06 dB"}},
         "properties": {"application.name": "Firefox", "application.process.id": "1"}},
        {"index": 70, "mute": true, "volume": {"mono": {"value_percent": "130%"}},
         "properties": {"application.name": "spotify"}}
    ]"#;

    #[test]
    fn reads_how_loud_the_computer_is() {
        let told = "Volume: front-left: 13107 /  20% / -41,94 dB,   front-right: 19661 /  30% / \
            -31,37 dB\n        balance 0,00";
        assert_eq!(loudest(told), Some(30));
        assert_eq!(loudest("Volume: (invalid)"), None);
    }

    #[test]
    fn reads_how_loud_an_app_is() {
        let streams: Vec<Stream> = serde_json::from_str(LIST).unwrap();
        let sound = |player, name| {
            let sound = heard(&of(&streams, player, name))?;
            Some((sound.volume, sound.muted))
        };
        assert_eq!(sound(Some(1), "Other"), Some((50, false)));
        assert_eq!(sound(Some(2), "Spotify"), Some((100, true)), "by its name");
        assert_eq!(sound(None, "Elisa"), None);
    }

    #[test]
    fn a_part_of_a_browser_belongs_to_it() {
        let above = HashMap::from([(30, 20), (20, 10), (10, 1)]);
        let parent = |process: u32| above.get(&process).copied();
        assert!(belongs(30, 10, parent) && belongs(10, 10, parent));
        assert!(!belongs(20, 30, parent) && !belongs(5, 10, parent));
        assert!(!belongs(5, 6, Some), "an end to what goes round");
        assert!(super::parent(std::process::id()).is_some_and(|above| above > 0));
    }
}
