import QtQuick
import dev.peekoro.app

// A small drawing made of the pixels Peeko is made of.
Item {
    id: drawing

    /// One string per row. # is a pixel, other letters have a colour of their own.
    required property var picture
    property real cell: App.pet.pixel
    property color tint: App.soft
    readonly property var colours: ({
            "#": tint,
            "o": App.bar,
            "y": "#f2b84b",
            "b": "#6f9fe8",
            "w": App.snow
        })

    width: picture[0].length * cell
    height: picture.length * cell

    Repeater {
        model: drawing.picture.length * drawing.picture[0].length
        Rectangle {
            required property int index
            readonly property int column: index % drawing.picture[0].length
            readonly property int row: Math.floor(index / drawing.picture[0].length)
            readonly property string letter: drawing.picture[row]?.[column] ?? "."

            visible: letter !== "."
            x: column * drawing.cell
            y: row * drawing.cell
            width: drawing.cell
            height: drawing.cell
            color: drawing.colours[letter] ?? "transparent"
        }
    }
}
