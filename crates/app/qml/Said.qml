import QtQuick
import dev.peekoro.app

// What Peeko says. With a section of the window that belongs to it, a click leads there.
Text {
    id: said

    property string section: ""
    readonly property bool leads: section !== "" && enabled
    signal pushed

    // An AI may write anything
    textFormat: Text.PlainText
    wrapMode: Text.Wrap
    font.weight: Font.Bold
    color: leads && pointer.hovered ? App.bar : App.ink

    Accessible.role: leads ? Accessible.Link : Accessible.StaticText
    Accessible.name: text
    Accessible.onPressAction: if (leads) pushed()

    Behavior on color {
        enabled: App.settled
        ColorAnimation {
            duration: 120
        }
    }
    HoverHandler {
        id: pointer

        enabled: said.leads
        cursorShape: Qt.PointingHandCursor
    }
    MouseArea {
        anchors.fill: parent
        enabled: said.leads
        onClicked: said.pushed()
    }
}
