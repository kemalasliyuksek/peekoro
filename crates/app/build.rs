use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    // How a window sits on the screen edge is the platform's business; the rest is shared.
    let edge_window = if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        "qml/linux/EdgeWindow.qml"
    } else {
        "qml/fallback/EdgeWindow.qml"
    };
    println!("cargo::rerun-if-changed=cpp/window.h");
    println!("cargo::rerun-if-changed=assets");
    println!("cargo::rerun-if-changed=qml/window");
    let mut qml = files("qml/window", ".qml");
    qml.extend(
        [
            "qml/Main.qml",
            "qml/Asking.qml",
            "qml/Cards.qml",
            "qml/Coat.qml",
            "qml/Colours.qml",
            "qml/Digits.qml",
            "qml/EdgeTimes.qml",
            "qml/Panel.qml",
            "qml/Pill.qml",
            "qml/PixelPicture.qml",
            "qml/Speech.qml",
            "qml/Tray.qml",
            "qml/Said.qml",
            "qml/Tail.qml",
            "qml/Whisper.qml",
            "qml/Worn.qml",
            edge_window,
        ]
        .map(String::from),
    );
    let mut qml: Vec<QmlFile> = qml.into_iter().map(QmlFile::from).collect();
    qml.push(QmlFile::from("qml/App.qml").singleton(true));
    CxxQtBuilder::new_qml_module(QmlModule::new("dev.peekoro.app").qml_files(qml))
        .qt_module("Quick")
        .qt_module("Network")
        .qt_module("Widgets")
        .files(["src/view.rs"])
        .include_dir("cpp")
        .qrc_resources(pictures("assets"))
        .build();
}

/// Those of the app itself, those of every theme and those of everything Peeko wears.
fn pictures(folder: &str) -> Vec<String> {
    let mut folders: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.path().is_dir())
        .map(|entry| format!("{folder}/{}", entry.file_name().display()))
        .collect();
    folders.sort();
    let inside = folders.iter().flat_map(|folder| pictures(folder));
    files(folder, ".png").into_iter().chain(inside).collect()
}

fn files(folder: &str, ending: &str) -> Vec<String> {
    let mut files: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| format!("{folder}/{}", entry.unwrap().file_name().display()))
        .filter(|file| file.ends_with(ending))
        .collect();
    files.sort();
    files
}
