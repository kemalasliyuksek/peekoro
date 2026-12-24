import QtQuick
import dev.peekoro.app
import "window"

// What Peeko says while it stands outside. As large as the words need, and it grows upwards.
Item {
    id: speech

    required property PetView pet
    readonly property real p: pet.pixel
    /// Height of Peeko's mouth, which the tail points at.
    required property real faceY
    /// It never reaches below this.
    required property real floor
    /// Where Peeko begins.
    required property real edge
    property string said: ""
    /// Where in the window those words lead, if anywhere.
    property string section: ""
    /// Fully there. What changes from now on is seen.
    readonly property bool open: opacity === 1 && line.opacity === 1
    /// The user wants a section of the window.
    signal wanted(string section)

    function hear() {
        said = pet.line;
        section = pet.tipSection;
    }

    function tell() {
        if (open || changing.running)
            changing.restart();
        else
            hear();
    }

    Component.onCompleted: hear()
    Connections {
        target: speech.pet
        function onLineChanged() {
            speech.tell();
        }
    }

    SequentialAnimation {
        id: changing

        NumberAnimation {
            target: line
            property: "opacity"
            to: 0
            duration: 90
        }
        ScriptAction {
            script: speech.hear()
        }
        // Until the bubble has the size of the new words
        PauseAnimation {
            duration: 140
        }
        NumberAnimation {
            target: line
            property: "opacity"
            to: 1
            duration: 120
        }
    }

    property real wide: line.width + 10 * p
    // The tail needs a straight side between the corners, even next to a single line
    property real tall: Math.max(17 * p, line.height + 7 * p)

    Behavior on wide {
        // Not while it opens, which would show it growing
        enabled: speech.opacity === 1
        NumberAnimation {
            duration: 160
            easing.type: Easing.InOutQuad
        }
    }
    Behavior on tall {
        enabled: speech.opacity === 1
        NumberAnimation {
            duration: 160
            easing.type: Easing.InOutQuad
        }
    }

    width: Math.ceil(wide / p) * p
    height: Math.ceil(tall / p) * p
    x: edge - width
    y: Math.min(floor - height, Math.max(3 * p, faceY + 8 * p - height))
    opacity: pet.talking ? 1 : 0
    visible: opacity > 0

    Behavior on opacity {
        NumberAnimation {
            duration: 120
        }
    }

    Stepped {
        anchors.fill: parent
        step: speech.p
        steps: 2
        thick: speech.p
        tint: App.fill
        rim: App.line
    }
    Tail {
        x: parent.width
        // Next to the corners there is no straight side to sit on
        y: Math.round(Math.max(7 * p, Math.min(speech.height - 7 * p, speech.faceY - speech.y)) / p) * p
        p: speech.p
    }
    Said {
        id: line

        x: 5 * speech.p
        // Said has a little room below its letters
        y: (speech.height - height) / 2 + 1
        // Long answers get more room, and smaller letters
        width: Math.min(implicitWidth, (text.length > 60 ? 90 : 70) * speech.p)
        text: speech.said
        section: speech.section
        enabled: speech.pet.talking
        font.pixelSize: text.length > 160 ? 13 : 15
        font.features: ({
                "tnum": 1
            })
        onPushed: speech.wanted(section)
    }
}
