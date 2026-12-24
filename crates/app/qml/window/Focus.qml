import QtQuick
import dev.peekoro.app

// Shows where the keyboard is.
Rectangle {
    property bool shown: false

    anchors.fill: parent
    anchors.margins: -4
    color: "transparent"
    border.width: 2
    border.color: App.ink
    opacity: shown ? 1 : 0

    Behavior on opacity {
        NumberAnimation {
            duration: 80
        }
    }
}
