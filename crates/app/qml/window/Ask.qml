import QtQuick
import dev.peekoro.app

// A button that asks once more before it does something.
Item {
    id: ask

    required property string text
    required property string sure
    /// A cross instead of the words
    property bool small: false
    property bool asking: false
    signal confirmed

    implicitWidth: Math.max(first.width, second.width)
    implicitHeight: 34

    onVisibleChanged: asking = false
    onAskingChanged: {
        // A double click must not answer the question
        if (asking)
            thinking.restart();
    }

    Timer {
        id: thinking

        interval: 400
    }
    Push {
        id: first

        anchors.right: parent.right
        width: ask.small ? 34 : implicitWidth
        text: ask.small ? "" : ask.text
        plain: ask.small
        enabled: !ask.asking
        opacity: ask.asking ? 0 : 1
        visible: opacity > 0
        onClicked: ask.asking = true
        Accessible.name: ask.text

        Behavior on opacity {
            NumberAnimation {
                duration: 120
            }
        }
        Picture {
            visible: ask.small
            anchors.centerIn: parent
            rows: ["#...#", ".#.#.", "..#..", ".#.#.", "#...#"]
            tint: first.hovered ? App.strong : App.note
        }
    }
    Row {
        id: second

        anchors.right: parent.right
        spacing: 16
        enabled: ask.asking
        opacity: ask.asking ? 1 : 0
        visible: opacity > 0

        Behavior on opacity {
            NumberAnimation {
                duration: 120
            }
        }
        Push {
            plain: true
            text: App.words.cancel
            onClicked: ask.asking = false
        }
        Push {
            sure: true
            text: ask.sure
            onClicked: {
                if (thinking.running)
                    return;
                ask.asking = false;
                ask.confirmed();
            }
        }
    }
}
