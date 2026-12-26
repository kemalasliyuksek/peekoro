import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

// Moves something one place up or down.
T.Button {
    id: arrow

    property bool up: false
    /// Nothing further that way. It can still be pressed, or the keyboard would lose its place.
    property bool atEnd: false

    implicitWidth: 28
    implicitHeight: 28
    Accessible.name: text

    HoverHandler {
        cursorShape: arrow.atEnd ? Qt.ArrowCursor : Qt.PointingHandCursor
    }
    Focus {
        anchors.margins: 0
        shown: arrow.visualFocus
    }
    contentItem: Item {
        Picture {
            anchors.centerIn: parent
            rows: arrow.up ? ["...#...", "..###..", ".##.##.", "##...##"] : ["##...##", ".##.##.", "..###..", "...#..."]
            tint: arrow.hovered && !arrow.atEnd ? App.strong : App.note
            opacity: arrow.atEnd ? 0.3 : 1

            Behavior on tint {
                enabled: App.settled
                ColorAnimation {
                    duration: 120
                }
            }
            Behavior on opacity {
                NumberAnimation {
                    duration: 120
                }
            }
        }
    }
}
