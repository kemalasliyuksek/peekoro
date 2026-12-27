//! Asks the players of the computer what they play, and pauses them or goes on to the next track.
//! Another system only has to offer the same functions.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod sound;
#[cfg(target_os = "linux")]
pub use linux::{Players, Signals};
#[cfg(target_os = "linux")]
pub use sound::{mute_computer, turn_computer};

/// Whether it can be done on this system yet.
pub const SUPPORTED: bool = cfg!(target_os = "linux");

#[cfg(not(target_os = "linux"))]
mod nowhere {
    use std::io;
    use std::iter::Empty;

    use peekoro_core::control::{Level, Refusal};
    use peekoro_core::music::{Player, Press};

    pub type Signals = Empty<()>;
    pub struct Players;

    impl Players {
        pub fn connect() -> io::Result<(Self, Signals)> {
            Err(io::ErrorKind::Unsupported.into())
        }

        pub fn read(&self, _closely: bool) -> Vec<Player> {
            Vec::new()
        }

        pub fn press(&self, _player: &Player, _press: Press) {}

        pub fn close(self) {}
    }

    pub fn turn_computer(_: Level) -> Result<(), Refusal> {
        Err(Refusal::Cannot("unknown on this system".into()))
    }

    pub fn mute_computer(_: bool) -> Result<(), Refusal> {
        Err(Refusal::Cannot("unknown on this system".into()))
    }
}
#[cfg(not(target_os = "linux"))]
pub use nowhere::{Players, Signals, mute_computer, turn_computer};
