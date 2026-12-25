import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

T.ScrollBar {
    id: bar

    implicitWidth: 10
    padding: 2
    visible: size < 1
    contentItem: Rectangle {
        implicitWidth: 6
        color: bar.pressed || bar.hovered ? App.strong : App.track

        Behavior on color {
            enabled: App.settled
            ColorAnimation {
                duration: 120
            }
        }
    }
}
