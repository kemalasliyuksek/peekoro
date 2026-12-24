import QtQuick

// Points from the right side of a bubble at Peeko. Its middle is at `y`.
Item {
    id: tail

    required property real p

    Repeater {
        model: [7, 5, 3, 1]
        Item {
            id: part

            required property int modelData
            required property int index

            x: (index - 1) * tail.p
            y: -(modelData + 1) / 2 * tail.p
            Rectangle {
                width: tail.p
                height: (part.modelData + 2) * tail.p
                color: App.line
            }
            Rectangle {
                y: tail.p
                width: tail.p
                height: part.modelData * tail.p
                color: App.fill
            }
        }
    }
}
