import QtQuick
import dev.peekoro.app

// What a page of the panel has, in the user's order. Each can be moved and hidden.
Card {
    id: order

    /// The names in `pieces` with what they are called here.
    required property var names
    readonly property var pieces: App.pet.pieces.filter(piece => bare(piece) in names)

    function bare(piece) {
        return piece.replace("-", "");
    }

    Item {
        width: parent.width
        height: lines.count * 46

        Repeater {
            id: lines

            // Always in the same order, so that a line slides to its new place
            model: Object.keys(order.names)
            Line {
                id: line

                required property string modelData
                readonly property int rank: order.pieces.findIndex(piece => order.bare(piece) === modelData)

                name: order.names[modelData]
                height: 46
                y: rank * 46
                last: true

                Behavior on y {
                    NumberAnimation {
                        duration: 160
                        easing.type: Easing.InOutQuad
                    }
                }
                Row {
                    spacing: 4

                    Arrow {
                        up: true
                        text: App.words.move_up.arg(line.name)
                        atEnd: line.rank === 0
                        onClicked: App.pet.shiftPiece(line.modelData, true)
                    }
                    Arrow {
                        text: App.words.move_down.arg(line.name)
                        atEnd: line.rank === lines.count - 1
                        onClicked: App.pet.shiftPiece(line.modelData, false)
                    }
                    Item {
                        width: 8
                        height: 1
                    }
                    Toggle {
                        anchors.verticalCenter: parent.verticalCenter
                        name: line.name
                        value: order.pieces[line.rank] === line.modelData
                        onPicked: value => App.pet.showPiece(line.modelData, value)
                    }
                }
            }
        }
        // They stay where they are while the lines move
        Repeater {
            model: lines.count - 1
            Rectangle {
                required property int index

                x: 18
                y: (index + 1) * 46 - 1
                width: parent.width - 36
                height: 1
                color: App.empty
            }
        }
    }
}
