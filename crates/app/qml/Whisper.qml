import QtQuick
import dev.peekoro.app
import "window"

// The small bubble for a few words while Peeko only looks around the edge.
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
    readonly property bool shown: App.pet.whispering
    readonly property bool hovered: visible && pointer.hovered
    signal wanted(string section)

    onShownChanged: {
        if (shown) {
            said = App.pet.whisper;
            section = App.pet.tipSection;
        }
    }

    width: Math.ceil((text.width + 2 * text.x) / p) * p
    height: Math.ceil((text.height + 2 * text.y) / p) * p
    x: edge - width - (shown ? 4 : 1) * p
    y: Math.max(0, Math.min(parent.height - height, Math.round((faceY - height / 2) / p) * p))
    opacity: shown ? 1 : 0
    visible: opacity > 0

    Behavior on x {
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
}
