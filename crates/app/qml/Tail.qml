import QtQuick

// Points from a side of a bubble at the one who speaks. Its middle is at `y`.
Item {
    id: tail

    required property real p
    property bool mirrored: false
    /// Its height in every column, from the bubble outwards.
    property var rows: [7, 5, 3, 1]
    property color tint: App.fill
    property color rim: App.line

    Repeater {
        model: tail.rows
        Item {
            id: part

            required property int modelData
            required property int index

            x: (tail.mirrored ? -index : index - 1) * tail.p
            y: -(modelData + 1) / 2 * tail.p
            Rectangle {
                width: tail.p
                height: (part.modelData + 2) * tail.p
                color: tail.rim
            }
            Rectangle {
                y: tail.p
                width: tail.p
                height: part.modelData * tail.p
                color: tail.tint
            }
        }
    }
}
