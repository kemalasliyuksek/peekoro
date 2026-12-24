import QtQuick
import dev.peekoro.app
import "window"

// The time that is left while Peeko hides. Comes straight out of the side of the screen, and is
// gone again before Peeko comes out.
MouseArea {
    id: tag

    required property PetView pet
    readonly property real p: pet.pixel
    /// Where the screen ends.
    required property real edge
    readonly property real cell: Math.round(p * Screen.devicePixelRatio * 2 / 3) / Screen.devicePixelRatio
    readonly property bool shown: pet.tagShown
    /// Where it stands once it is out. A part of it stays behind the edge.
    readonly property rect place: Qt.rect(edge - width + 4 * p, y, width - 4 * p, height)
    property real out: shown ? 1 : 0

    width: Math.ceil((time.width + 11 * p) / p) * p
    height: 13 * p
    x: edge - Math.round(out * (width / p - 4)) * p
    visible: out > 0
    enabled: shown
    cursorShape: Qt.PointingHandCursor
    onClicked: pet.invite()

    Accessible.role: Accessible.Button
    Accessible.name: pet.tag
    Accessible.onPressAction: pet.invite()

    // A little faster than Peeko waits for it
    Behavior on out {
        NumberAnimation {
            duration: tag.shown ? 350 : 260
            easing.type: tag.shown ? Easing.OutCubic : Easing.InQuad
        }
    }

    Stepped {
        anchors.fill: parent
        step: tag.p
        steps: 2
        thick: tag.p
        tint: App.fill
        rim: tag.pet.tagRings ? App.bar : App.line
    }
    Digits {
        id: time

        x: 4 * tag.p
        y: Math.round((tag.height - height) / 2 * Screen.devicePixelRatio) / Screen.devicePixelRatio
        cell: tag.cell
        time: tag.pet.tag
        tint: tag.pet.tagRings ? App.bar : App.ink
    }
}
