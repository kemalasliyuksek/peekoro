import QtQuick
import dev.peekoro.app
import "window"

// The small bubble for a few words while Peeko only looks around the edge. When something rings it
// also has the buttons for that.
Item {
    id: whisper

    required property real p
    /// Height of Peeko's face, which the tail points at.
    required property real faceY
    /// Where Peeko begins.
    required property real edge
    /// Keeps its words while it fades out.
    property string said: ""
    property string section: ""
    /// Has buttons.
    property bool asks: false
    /// One of them is for a break.
    property bool pauses: false
    readonly property bool shown: App.pet.whispering
    readonly property bool hovered: visible && pointer.hovered
    signal wanted(string section)

    onShownChanged: {
        if (shown) {
            changing.stop();
            content.opacity = 1;
            take();
        }
    }

    function take() {
        said = App.pet.whisper;
        section = App.pet.tipSection;
        asks = App.pet.calling !== "";
        pauses = App.pet.callingBreak;
    }

    Connections {
        target: App.pet
        // It has something else to say while it is there
        function onWhisperChanged() {
            if (whisper.shown && whisper.said !== App.pet.whisper)
                changing.restart();
        }
    }
    SequentialAnimation {
        id: changing

        NumberAnimation {
            target: content
            property: "opacity"
            to: 0
            duration: 120
        }
        ScriptAction {
            script: whisper.take()
        }
        PauseAnimation {
            duration: 150
        }
        NumberAnimation {
            target: content
            property: "opacity"
            to: 1
            duration: 120
        }
    }

    readonly property real wide: Math.max(text.width, asks ? answers.width : 0) + 10 * p
    readonly property real tall: text.height + (asks ? answers.height + 3 * p : 0) + 8 * p
    property real grownWide: wide
    property real grownTall: tall

    width: Math.ceil(grownWide / p) * p
    height: Math.ceil(grownTall / p) * p
    x: edge - width - (shown ? 4 : 1) * p
    y: Math.max(0, Math.min(parent.height - height, Math.round((faceY - height / 2) / p) * p))
    opacity: shown ? 1 : 0
    visible: opacity > 0

    Behavior on grownWide {
        enabled: changing.running
        NumberAnimation {
            duration: 150
            easing.type: Easing.InOutQuad
        }
    }
    Behavior on grownTall {
        enabled: changing.running
        NumberAnimation {
            duration: 150
            easing.type: Easing.InOutQuad
        }
    }
    Behavior on x {
        enabled: !changing.running
        NumberAnimation {
            duration: 180
            easing.type: Easing.OutQuad
        }
    }
    Behavior on opacity {
        NumberAnimation {
            duration: 150
        }
    }

    HoverHandler {
        id: pointer
    }
    Stepped {
        anchors.fill: parent
        step: whisper.p
        steps: 2
        thick: whisper.p
        tint: App.fill
        rim: App.line
    }
    Tail {
        x: parent.width
        y: Math.round((whisper.faceY - whisper.y) / p) * p
        p: whisper.p
    }
    // Clicks beside the buttons are not meant for Peeko, all others bring it out
    MouseArea {
        anchors.fill: parent
        acceptedButtons: whisper.asks ? Qt.LeftButton : Qt.NoButton
        cursorShape: whisper.asks ? Qt.ArrowCursor : Qt.PointingHandCursor
    }
    Item {
        id: content

        anchors.fill: parent

        Said {
            id: text

            x: 5 * whisper.p
            y: 4 * whisper.p
            width: Math.min(implicitWidth, 66 * whisper.p)
            text: whisper.said
            section: whisper.section
            enabled: whisper.shown
            font.pixelSize: 14
            onPushed: whisper.wanted(section)
        }
        Row {
            id: answers

            visible: whisper.asks
            enabled: whisper.shown && !changing.running
            anchors.right: parent.right
            anchors.rightMargin: 5 * whisper.p
            y: text.y + text.height + 3 * whisper.p
            spacing: 6

            Pill {
                text: whisper.pauses ? App.words.focus_more : App.words.snooze
                onPushed: App.pet.pressTimer(App.pet.calling, "snooze")
            }
            Pill {
                text: whisper.pauses ? App.words.focus_break : App.words.done
                strong: true
                onPushed: App.pet.pressTimer(App.pet.calling, "done")
            }
        }
    }
}
