//! Does with the desktop what `peekoro_core::control` allows. KDE knows all of it, others some.

use std::collections::HashMap;
use std::thread;
use std::time::Duration;

use peekoro_core::control::{DARKEST, Level, Refusal};
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::Value;

use crate::user::is_undisturbed;

/// The desktop finds its icon and its name with it.
const APP: &str = "dev.peekoro.app";
const NOTIFICATIONS: &str = "org.freedesktop.Notifications";
/// How long the desktop may take to notice that nobody wants quiet any more.
const NOTICED: Duration = Duration::from_millis(400);

fn told(error: impl ToString) -> Refusal {
    Refusal::Cannot(error.to_string())
}

pub fn lock() -> Result<(), Refusal> {
    let bus = Connection::session().map_err(told)?;
    let name = "org.freedesktop.ScreenSaver";
    let saver = Proxy::new(&bus, name, "/ScreenSaver", name).map_err(told)?;
    saver.call("Lock", &()).map_err(told)
}

/// Lets the user choose a part of the screen.
pub fn capture() -> Result<(), Refusal> {
    let bus = Connection::session().map_err(told)?;
    let name = "org.kde.Spectacle";
    let spectacle = Proxy::new(&bus, name, "/", name).map_err(told)?;
    let without_pointer = 0i32;
    spectacle
        .call("RectangularRegion", &(without_pointer,))
        .map_err(told)
}

/// Every screen that lets itself be changed.
pub fn brighten(level: Level) -> Result<(), Refusal> {
    let bus = Connection::session().map_err(told)?;
    let name = "org.kde.ScreenBrightness";
    let path = "/org/kde/ScreenBrightness";
    let all = Proxy::new(&bus, name, path, name).map_err(told)?;
    let screens: Vec<String> = all.get_property("DisplaysDBusNames").map_err(told)?;
    if screens.is_empty() {
        return Err(told("no screen has a brightness"));
    }
    for screen in screens {
        let path = format!("{path}/{screen}");
        let screen = Proxy::new(&bus, name, path, "org.kde.ScreenBrightness.Display");
        let screen = screen.map_err(told)?;
        let most: i32 = screen.get_property("MaxBrightness").map_err(told)?;
        let now: i32 = screen.get_property("Brightness").map_err(told)?;
        if most <= 0 {
            continue;
        }
        let percent = (f64::from(now) / f64::from(most) * 100.0).round() as u8;
        let then = f64::from(level.from(percent, DARKEST)) / 100.0 * f64::from(most);
        // Without flags the desktop shows its own bar
        let change = (then.round() as i32, 0u32);
        let () = screen.call("SetBrightness", &change).map_err(told)?;
    }
    Ok(())
}

/// Do Not Disturb. Ends when dropped, and with the program too: the desktop watches for that.
pub struct Quiet {
    bus: Connection,
    cookie: u32,
}

impl Quiet {
    /// The desktop may show the reason.
    pub fn begin(reason: &str) -> Result<Self, Refusal> {
        let bus = Connection::session().map_err(told)?;
        let hints: HashMap<&str, Value> = HashMap::new();
        let cookie = notifications(&bus)
            .and_then(|desktop| desktop.call("Inhibit", &(APP, reason, hints)))
            .map_err(told)?;
        Ok(Self { bus, cookie })
    }

    /// Ends it, if there is one, and finds out whether there is still another one.
    pub fn end(quiet: Option<Self>) -> Result<(), Refusal> {
        if quiet.is_some() {
            drop(quiet);
            thread::sleep(NOTICED);
        }
        if is_undisturbed() {
            return Err(Refusal::NotMine);
        }
        Ok(())
    }
}

impl Drop for Quiet {
    fn drop(&mut self) {
        // The user may have ended it already, and then there is nothing to do
        let _ = notifications(&self.bus)
            .and_then(|desktop| desktop.call::<_, _, ()>("UnInhibit", &(self.cookie,)));
    }
}

fn notifications(bus: &Connection) -> zbus::Result<Proxy<'static>> {
    Proxy::new(
        bus,
        NOTIFICATIONS,
        "/org/freedesktop/Notifications",
        NOTIFICATIONS,
    )
}
