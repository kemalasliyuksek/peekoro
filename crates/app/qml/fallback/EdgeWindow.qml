import QtQuick

// Placeholder until Windows and macOS get their own: a plain window in the right place.
Window {
    property int topMargin: 0
    property bool takesFocus: false

    flags: Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.Tool | (takesFocus ? Qt.WindowTransparentForInput : Qt.WindowDoesNotAcceptFocus)
    color: "transparent"
    x: Screen.virtualX + Screen.width - width
    y: Screen.virtualY + topMargin
}
