//! What the desktop has to be able to do before Peeko can live on it.

use crate::user::offers;

/// The protocol with which panels, docks and Peeko keep to an edge of the screen. X11 has no such
/// thing, and on Wayland it is up to the desktop: KDE has it, GNOME does not.
const EDGE: &str = "zwlr_layer_shell_v1";
/// The first one in which a window can take the keyboard only while it is used. Plasma 5 is older.
const VERSION: u32 = 4;

/// Whether a window can stay at the edge of the screen.
pub fn has_edge() -> bool {
    offers(EDGE, VERSION)
}
