import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

T.Switch {
    id: toggle

    required property Option option

    implicitWidth: 44
    implicitHeight: 24
    checked: option.chosen === 1
    onToggled: option.choose(checked ? 1 : 0)
    Accessible.name: option.name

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
            ColorAnimation {
                duration: 120
            }
        }
        Behavior on rim {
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
