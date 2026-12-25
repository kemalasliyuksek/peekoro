import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

// All choices next to each other.
Item {
    id: pick

    required property Option option

    implicitWidth: row.width + 6
    implicitHeight: 32

    Stepped {
        anchors.fill: parent
        tint: App.well
    }
    Stepped {
        readonly property Item target: repeater.count > pick.option.chosen ? repeater.itemAt(pick.option.chosen) : null

        x: 3 + (target?.x ?? 0)
        y: 3
        width: target?.width ?? 0
        height: 26
        tint: App.strong

        Behavior on x {
            enabled: pick.visible
            NumberAnimation {
                duration: 120
                easing.type: Easing.InOutQuad
            }
        }
        Behavior on width {
            enabled: pick.visible
            NumberAnimation {
                duration: 120
                easing.type: Easing.InOutQuad
            }
        }
    }
    Row {
        id: row

        x: 3
        y: 3

        Repeater {
            id: repeater

            model: pick.option.choices
            T.AbstractButton {
                id: choice

                required property int index
                required property string modelData
                readonly property bool current: index === pick.option.chosen

                implicitWidth: label.implicitWidth + 26
                implicitHeight: 26
                text: modelData
                onClicked: pick.option.choose(index)
                Accessible.role: Accessible.RadioButton
                Accessible.name: pick.option.name + ": " + text
                Accessible.checked: current

                HoverHandler {
                    cursorShape: Qt.PointingHandCursor
                }
                Focus {
                    anchors.margins: 0
                    shown: choice.visualFocus
                }
                contentItem: Phrase {
                    id: label

                    text: choice.text
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                    font.pixelSize: 13
                    font.weight: Font.DemiBold
                    color: choice.current ? App.chosen : choice.hovered ? App.ink : App.note

                    Behavior on color {
                        enabled: App.settled
                        ColorAnimation {
                            duration: 120
                        }
                    }
                }
            }
        }
    }
}
