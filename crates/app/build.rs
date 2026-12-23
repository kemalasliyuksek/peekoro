use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    // How a window sits on the screen edge is the platform's business; the rest is shared.
    let edge_window = if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        "qml/linux/EdgeWindow.qml"
    } else {
        "qml/fallback/EdgeWindow.qml"
    };
    println!("cargo::rerun-if-changed=cpp/window.h");
    CxxQtBuilder::new_qml_module(QmlModule::new("dev.peekoro.app").qml_files([
        "qml/Main.qml",
        "qml/Bubble.qml",
        edge_window,
    ]))
    .qt_module("Quick")
    .qt_module("Network")
    .files(["src/view.rs"])
    .include_dir("cpp")
    .qrc_resources([
        "assets/peek.png",
        "assets/hint.png",
        "assets/walk.png",
        "assets/idle.png",
        "assets/hot.png",
        "assets/warm.png",
        "assets/cool.png",
    ])
    .build();
}
