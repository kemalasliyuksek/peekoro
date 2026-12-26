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
    /// It never reaches above this, if there is room below.
    required property real ceiling
    /// Where Peeko begins.
    required property real edge
    /// Comes after what the pet says.
    property string more: ""
    onMoreChanged: tell()
    property string said: ""
    /// Where in the window those words lead, if anywhere.
    property string section: ""
    /// Fully there. What changes from now on is seen.
    readonly property bool open: opacity === 1 && line.opacity === 1
    /// The user wants a section of the window.
    signal wanted(string section)

    function hear() {
        said = more === "" ? pet.line : pet.line + " " + more;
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

    /// Its lower side, unless it has to begin at the very top.
    readonly property real lowest: Math.min(floor, faceY + 10 * p)
    /// How much lower it stands to leave room above.
    property real sunk: 0
    /// The size may have to change.
    signal changed
    onSaidChanged: changed()

    Text {
        id: ruler

        visible: false
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        font.weight: line.font.weight
        font.features: line.font.features
    }

    // Long answers get smaller letters
    function lettersFor(text) {
        return text.length > 160 ? 13 : 15;
    }

    /// Its height if a line may be `most` long. Few words need no long lines.
    function tallAt(most) {
        // Not by bindings, which would still have the words before
        ruler.font.pixelSize = lettersFor(said);
        ruler.text = said;
        ruler.width = said.length > 60 ? most : most - 20 * p;
        // The tail needs a straight side between the corners, even next to a single line
        return Math.ceil(Math.max(19 * p, ruler.contentHeight + 7 * p) / p) * p;
    }

    function fit(most) {
        tall = tallAt(most);
        wide = Math.min(Math.ceil(ruler.implicitWidth), ruler.width) + 10 * p;
    }

    property real wide: 0
    property real tall: 0

    Behavior on wide {
        // Not while it opens, which would show it growing
        enabled: speech.opacity === 1
        NumberAnimation {
            duration: 160
            easing.type: Easing.InOutQuad
        }
    }
    Behavior on sunk {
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
    y: Math.min(floor - height, Math.max(ceiling + 3 * p, lowest + sunk - height))
    opacity: pet.talking && !pet.held ? 1 : 0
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
        y: Math.round(Math.max(9 * p, Math.min(speech.height - 10 * p, speech.faceY - speech.y)) / p) * p
        p: speech.p
    }
    Said {
        id: line

        x: 5 * speech.p
        // Said has a little room below its letters
        y: (speech.height - height) / 2 + 1
        // Follows the bubble while that grows
        width: speech.width - 10 * speech.p
        text: speech.said
        section: speech.section
        enabled: speech.pet.talking
        font.pixelSize: speech.lettersFor(text)
        font.features: ({
                "tnum": 1
            })
        onPushed: speech.wanted(section)
    }
}
