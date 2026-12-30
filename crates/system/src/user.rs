//! Whether the user is at the computer. The compositor says when nobody has touched the keyboard,
//! the mouse or the screen for a while, and when somebody does again, but not what was pressed or
//! where. A video that plays does not count as somebody.

use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use wayland_client::globals::{GlobalList, GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_callback, wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop};
use wayland_protocols::ext::idle_notify::v1::client::{
    ext_idle_notification_v1::{self, ExtIdleNotificationV1},
    ext_idle_notifier_v1::ExtIdleNotifierV1,
};

/// The first version that can leave out what keeps the screen on, such as a video.
const VERSION: u32 = 2;

struct Listener(Box<dyn Fn(bool) + Send>);

type Connected = (Connection, GlobalList, EventQueue<Listener>);

fn connect() -> Result<Connected, Box<dyn Error>> {
    let connection = Connection::connect_to_env()?;
    let (globals, queue) = registry_queue_init(&connection)?;
    Ok((connection, globals, queue))
}

/// Whether there is a compositor that knows this protocol well enough.
pub(crate) fn offers(name: &str, version: u32) -> bool {
    connect().is_ok_and(|(_, globals, _)| {
        globals.contents().with_list(|list| {
            let mut list = list.iter();
            list.any(|global| global.interface == name && global.version >= version)
        })
    })
}

/// Whether the compositor can tell at all.
pub fn can_tell() -> bool {
    offers(ExtIdleNotifierV1::interface().name, VERSION)
}

/// Listens until it is dropped.
pub struct Watch {
    connection: Connection,
    handle: QueueHandle<Listener>,
    stopped: Arc<AtomicBool>,
}

impl Watch {
    /// Reports false once the user is away for so long, and true when they are back.
    pub fn start(
        after: Duration,
        report: impl Fn(bool) + Send + 'static,
    ) -> Result<Self, Box<dyn Error>> {
        let (connection, globals, mut queue) = connect()?;
        let handle = queue.handle();
        let seat: wl_seat::WlSeat = globals.bind(&handle, 1..=1, ())?;
        let notifier: ExtIdleNotifierV1 = globals.bind(&handle, VERSION..=VERSION, ())?;
        let after = after.as_millis().try_into()?;
        notifier.get_input_idle_notification(after, &seat, &handle, ());
        connection.flush()?;
        let stopped = Arc::new(AtomicBool::new(false));
        let stop = stopped.clone();
        thread::spawn(move || {
            let mut listener = Listener(Box::new(report));
            while !stop.load(Ordering::Acquire) {
                if let Err(error) = queue.blocking_dispatch(&mut listener) {
                    eprintln!("peekoro: nobody says any more who is there: {error}");
                    return;
                }
            }
        });
        Ok(Self {
            connection,
            handle,
            stopped,
        })
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Release);
        // The answer wakes the thread up
        self.connection.display().sync(&self.handle, ());
        let _ = self.connection.flush();
    }
}

impl Dispatch<ExtIdleNotificationV1, ()> for Listener {
    fn event(
        listener: &mut Self,
        _: &ExtIdleNotificationV1,
        event: ext_idle_notification_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            ext_idle_notification_v1::Event::Idled => (listener.0)(false),
            ext_idle_notification_v1::Event::Resumed => (listener.0)(true),
            _ => {}
        }
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Listener {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(Listener: ExtIdleNotifierV1);
delegate_noop!(Listener: ignore wl_seat::WlSeat);
delegate_noop!(Listener: ignore wl_callback::WlCallback);

/// Whether the user has asked not to be disturbed. Not every desktop can say so.
pub fn is_undisturbed() -> bool {
    let ask = || -> zbus::Result<bool> {
        let bus = zbus::blocking::Connection::session()?;
        let name = "org.freedesktop.Notifications";
        zbus::blocking::Proxy::new(&bus, name, "/org/freedesktop/Notifications", name)?
            .get_property("Inhibited")
    };
    ask().unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    /// Leave the keyboard and the mouse alone meanwhile.
    #[test]
    #[ignore = "asks the real desktop"]
    fn notices_that_nobody_is_there() {
        assert!(can_tell());
        let (send, inbox) = mpsc::channel();
        let watch = Watch::start(Duration::from_millis(300), move |here| {
            let _ = send.send(here);
        });
        let watch = watch.unwrap();
        assert_eq!(inbox.recv_timeout(Duration::from_secs(20)), Ok(false));
        drop(watch);
        // The thread ends and lets go of its end. The user may have come back before that.
        let ended = inbox.into_iter().count();
        assert!(ended < 5);
        println!("undisturbed: {}", is_undisturbed());
    }
}
