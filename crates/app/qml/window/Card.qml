import QtQuick
import dev.peekoro.app

Item {
    id: card

    property string title: ""
    default property alias rows: column.data

    width: parent?.width ?? 0
    height: column.y + column.height

    Phrase {
        visible: card.title !== ""
        x: 2
        text: card.title
        color: App.note
        font.pixelSize: 12
        font.weight: Font.Bold
    }
    Stepped {
        y: column.y
        width: parent.width
        height: column.height
        steps: 2
        rim: App.empty
    }
    Column {
        id: column

        y: card.title ? 24 : 0
        width: parent.width
    }
}
