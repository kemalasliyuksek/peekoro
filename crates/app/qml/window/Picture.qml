import QtQuick
import dev.peekoro.app

// One string per row, # is a pixel.
Item {
    id: picture

    required property var rows
    property real cell: 2
    property color tint: App.note

    width: rows[0].length * cell
    height: rows.length * cell

    Repeater {
        model: picture.rows.length * picture.rows[0].length
        Rectangle {
            required property int index
            readonly property int column: index % picture.rows[0].length
            readonly property int row: Math.floor(index / picture.rows[0].length)

            visible: picture.rows[row][column] === "#"
            x: column * picture.cell
            y: row * picture.cell
            width: picture.cell
            height: picture.cell
            color: picture.tint
        }
    }
}
