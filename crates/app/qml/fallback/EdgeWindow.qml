import QtQuick

// Placeholder until Windows and macOS get their own: a plain window in the right place.
Window {
    property int topMargin: 0

    flags: Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.WindowDoesNotAcceptFocus | Qt.Tool
    color: "transparent"
    x: Screen.virtualX + Screen.width - width
    y: Screen.virtualY + topMargin
}
