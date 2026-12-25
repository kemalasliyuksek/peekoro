import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

T.Switch {
    id: toggle

    required property string name
    required property bool value
    signal picked(bool value)

    implicitWidth: 44
    implicitHeight: 24
    checked: value
    onToggled: {
        picked(checked);
        // Shows what has become of it, even if that is nothing
        checked = Qt.binding(() => value);
    }
    Accessible.name: name

    HoverHandler {
        cursorShape: Qt.PointingHandCursor
    }
    Focus {
        shown: toggle.visualFocus
    }
    indicator: Stepped {
        width: 44
        height: 24
        steps: 2
        tint: toggle.checked ? App.strong : App.card
        rim: toggle.checked ? App.strong : App.frame

        Behavior on tint {
            enabled: App.settled
            ColorAnimation {
                duration: 120
            }
        }
        Behavior on rim {
            enabled: App.settled
            ColorAnimation {
                duration: 120
            }
        }
        Stepped {
            x: toggle.checked ? 24 : 4
            y: 4
            width: 16
            height: 16
            step: 2
            tint: toggle.checked ? App.chosen : App.frame

            Behavior on x {
                NumberAnimation {
                    duration: 120
                    easing.type: Easing.InOutQuad
                }
            }
        }
    }
}
