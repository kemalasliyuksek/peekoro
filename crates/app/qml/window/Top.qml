import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

// Moves, resizes and closes a window that has no title bar and edges of the system.
Item {
    id: bar

    required property bool full
    readonly property var window: Window.window

    function toggle() {
        if (full)
            window.showNormal();
        else
            window.showMaximized();
    }

    component Edge: MouseArea {
        property int edges

        enabled: !bar.full
        cursorShape: {
            switch (edges) {
            case Qt.LeftEdge:
            case Qt.RightEdge:
                return Qt.SizeHorCursor;
            case Qt.TopEdge:
            case Qt.BottomEdge:
                return Qt.SizeVerCursor;
            case Qt.LeftEdge | Qt.TopEdge:
            case Qt.RightEdge | Qt.BottomEdge:
                return Qt.SizeFDiagCursor;
            default:
                return Qt.SizeBDiagCursor;
            }
        }
        onPressed: bar.window.startSystemResize(edges)
    }
    component Knob: T.AbstractButton {
        id: knob

        property var rows
        property bool ends: false

        width: 36
        height: 30
        focusPolicy: Qt.NoFocus
        Accessible.name: text

        HoverHandler {
            cursorShape: Qt.PointingHandCursor
        }
        background: Stepped {
            tint: knob.ends ? App.strong : App.picked
            opacity: knob.pressed ? 0.8 : knob.hovered ? 1 : 0

            Behavior on opacity {
                NumberAnimation {
                    duration: 120
                }
            }
        }
        contentItem: Item {
            Picture {
                anchors.centerIn: parent
                rows: knob.rows
                tint: !knob.hovered ? App.note : knob.ends ? App.chosen : App.ink

                Behavior on tint {
                    enabled: App.settled
                    ColorAnimation {
                        duration: 120
                    }
                }
            }
        }
    }

    Item {
        width: parent.width
        height: 40

        DragHandler {
            target: null
            onActiveChanged: if (active)
                bar.window.startSystemMove()
        }
        TapHandler {
            onDoubleTapped: bar.toggle()
        }
    }
    Edge {
        edges: Qt.TopEdge
        width: parent.width
        height: 5
    }
    Edge {
        edges: Qt.BottomEdge
        width: parent.width
        height: 5
        anchors.bottom: parent.bottom
    }
    Edge {
        edges: Qt.LeftEdge
        width: 5
        height: parent.height
    }
    Edge {
        edges: Qt.RightEdge
        width: 5
        height: parent.height
        anchors.right: parent.right
    }
    Edge {
        edges: Qt.LeftEdge | Qt.TopEdge
        width: 12
        height: 12
    }
    Edge {
        edges: Qt.RightEdge | Qt.TopEdge
        width: 12
        height: 12
        anchors.right: parent.right
    }
    Edge {
        edges: Qt.LeftEdge | Qt.BottomEdge
        width: 12
        height: 12
        anchors.bottom: parent.bottom
    }
    Edge {
        edges: Qt.RightEdge | Qt.BottomEdge
        width: 12
        height: 12
        anchors.right: parent.right
        anchors.bottom: parent.bottom
    }

    Row {
        anchors.right: parent.right
        anchors.rightMargin: 10
        y: 8
        spacing: 2

        Knob {
            text: App.words.minimize
            rows: [".......", ".......", ".......", ".......", ".......", "#######", "......."]
            onClicked: bar.window.showMinimized()
        }
        Knob {
            text: bar.full ? App.words.restore : App.words.maximize
            rows: bar.full ? ["..#####", "..#...#", "#####.#", "#...#.#", "#...###", "#...#..", "#####.."] : ["#######", "#.....#", "#.....#", "#.....#", "#.....#", "#.....#", "#######"]
            onClicked: bar.toggle()
        }
        Knob {
            text: App.words.close
            ends: true
            rows: ["#.....#", ".#...#.", "..#.#..", "...#...", "..#.#..", ".#...#.", "#.....#"]
            onClicked: bar.window.close()
        }
    }
}
