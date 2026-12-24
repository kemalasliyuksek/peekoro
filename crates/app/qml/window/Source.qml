import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

// A link
T.AbstractButton {
    id: source

    required property string target

    implicitWidth: label.implicitWidth
    implicitHeight: label.implicitHeight
    onClicked: Qt.openUrlExternally(target)
    Accessible.role: Accessible.Link

    HoverHandler {
        cursorShape: Qt.PointingHandCursor
    }
    Focus {
        shown: source.visualFocus
    }
    contentItem: Phrase {
        id: label

        text: source.text
        color: App.strong
        font.pixelSize: 12
        font.weight: Font.DemiBold
        font.underline: source.hovered
    }
}
