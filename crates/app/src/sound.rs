//! Plays the sound of an alarm. Qt's own module for sound would bring codecs and a media
//! player along, so a program of the system plays it, except on Windows, where the system does.

#[cfg(not(windows))]
use std::process::{Command, Stdio};
#[cfg(not(windows))]
use std::sync::OnceLock;
#[cfg(not(windows))]
use std::thread;

use peekoro_core::chime::wave;

#[cfg(windows)]
pub fn chime() {
    static WAVE: std::sync::LazyLock<Vec<u8>> = std::sync::LazyLock::new(wave);
    crate::view::ffi::play_sound(WAVE.as_slice());
}

#[cfg(not(windows))]
const PLAYERS: &[&[&str]] = if cfg!(target_os = "macos") {
    &[&["/usr/bin/afplay"]]
} else {
    &[&["pw-play"], &["paplay"], &["aplay", "-q"]]
};

#[cfg(not(windows))]
pub fn chime() {
    static FILE: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
    thread::spawn(|| {
        let file = FILE.get_or_init(|| {
            let saved = crate::storage::save_sound(&wave());
            saved
                .inspect_err(|error| eprintln!("peekoro: no sound: {error}"))
                .ok()
        });
        let Some(file) = file else {
            return;
        };
        let plays = |player: &&[&str]| {
            let mut command = Command::new(player[0]);
            command.args(&player[1..]).arg(file);
            command.stdin(Stdio::null()).stdout(Stdio::null());
            let status = command.stderr(Stdio::null()).status();
            status.is_ok_and(|status| status.success())
        };
        if !PLAYERS.iter().any(plays) {
            eprintln!("peekoro: nothing here can play a sound");
        }
    });
}
