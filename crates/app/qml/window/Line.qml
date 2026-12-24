import QtQuick
import dev.peekoro.app

// A row of a card: what it is about on the left, what changes it on the right.
Item {
    id: line

    property string name
    property string about: ""
    property bool live: true
    /// A line below separates it from the next one.
    property bool last: false
    default property alias control: place.data

    width: parent?.width ?? 0
    height: about ? 62 : 52
    enabled: live
    opacity: live ? 1 : 0.4
    // Fades as a whole, or overlapping parts would show
    layer.enabled: opacity < 1
    layer.textureMirroring: ShaderEffectSource.NoMirroring
    transform: Upright {
        item: line
    }

    Behavior on opacity {
        NumberAnimation {
            duration: 160
        }
    }
    Column {
        x: 18
        width: place.x - x - 16
        anchors.verticalCenter: parent.verticalCenter
        spacing: 3

        Phrase {
            width: parent.width
            text: line.name
            elide: Text.ElideRight
            font.weight: Font.DemiBold
        }
        Phrase {
            visible: text !== ""
            width: parent.width
            text: line.about
            elide: Text.ElideRight
            color: App.note
            font.pixelSize: 12
        }
    }
    Item {
        id: place

        anchors.right: parent.right
        anchors.rightMargin: 18
        anchors.verticalCenter: parent.verticalCenter
        width: childrenRect.width
        height: childrenRect.height
    }
    Rectangle {
        visible: !line.last
        x: 18
        anchors.bottom: parent.bottom
        width: parent.width - 36
        height: 1
        color: App.empty
    }
}
