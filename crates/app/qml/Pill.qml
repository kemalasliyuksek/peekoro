import QtQuick
import dev.peekoro.app

// A small button with a text on it
MouseArea {
    id: pill

    required property string text
    property bool strong: false
    signal pushed

    width: name.implicitWidth + 16
    height: 21
    hoverEnabled: true
    cursorShape: Qt.PointingHandCursor
    onClicked: pushed()

    Accessible.role: Accessible.Button
    Accessible.name: text
    Accessible.onPressAction: pushed()

    Rectangle {
        anchors.fill: parent
        color: pill.strong ? App.strong : App.empty

        Rectangle {
            anchors.fill: parent
            color: pill.strong ? App.chosen : App.bar
            opacity: pill.pressed ? 0.35 : pill.containsMouse ? 0.18 : 0

            Behavior on opacity {
                NumberAnimation {
                    duration: 120
                }
            }
        }
    }
    Text {
        id: name

        anchors.centerIn: parent
        text: pill.text
        font.pixelSize: 12
        font.weight: Font.DemiBold
        color: pill.strong ? App.chosen : App.ink
    }
}
