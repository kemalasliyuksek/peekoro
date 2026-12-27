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
    view::ffi::listen(view::open_window);
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/dev/peekoro/app/qml/Main.qml"));
    }
    view::ffi::run();
}
