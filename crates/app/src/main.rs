mod agents;
mod attendance;
mod conversation;
mod exchange;
mod forecasts;
mod music;
mod readings;
mod sound;
mod startup;
mod steward;
mod storage;
mod view;

use cxx_qt_lib::{QQmlApplicationEngine, QString, QUrl};
use peekoro_core::startup::{ID, QUIET};
use peekoro_core::words::{Text, Words};

/// Elsewhere Peeko would be a window in the middle of the screen that nobody can use.
fn can_live_here() -> bool {
    !cfg!(target_os = "linux")
        || !view::ffi::has_screen()
        || (view::ffi::is_on_wayland() && peekoro_system::desktop::has_edge())
}

fn explain() {
    let (settings, _) = storage::load();
    let language = settings.language.unwrap_or_else(view::system_language);
    let words = Words::new(language);
    let say = |name| QString::from(&words.say(&Text::new(name)));
    view::ffi::tell(
        &QString::from("Peekoro"),
        &say("no-edge"),
        &say("page-close"),
    );
}

fn main() {
    let _application = view::ffi::new_application(
        &QString::from(ID),
        &QString::from(env!("CARGO_PKG_VERSION")),
    );
    let quiet = std::env::args().skip(1).any(|argument| argument == QUIET);
    if view::ffi::is_running_already(quiet) {
        return;
    }
    view::ffi::set_icon();
    if !can_live_here() {
        eprintln!("peekoro: this desktop keeps no window at the edge of the screen");
        // At every start of the computer it would be a nuisance
        if !quiet {
            explain();
        }
        std::process::exit(1);
    }
    view::ffi::listen(view::open_window);
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/dev/peekoro/app/qml/Main.qml"));
    }
    view::ffi::run();
}
