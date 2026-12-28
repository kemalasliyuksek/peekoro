import QtQuick
import QtQuick.Window
import dev.peekoro.app
import "window"

// A small button with a text on it: a key made of pixels, which goes down when it is pressed.
MouseArea {
    id: pill

    required property string text
    property bool strong: false
    signal pushed

    readonly property real ratio: Screen.devicePixelRatio
    /// Half a pixel of Peeko, but whole ones of the screen.
    readonly property real cell: Math.round(App.pet.pixel * ratio / 2) / ratio
    readonly property color face: strong ? App.strong : App.empty
    readonly property color glow: strong ? App.chosen : App.bar
    property real lit: pressed ? 0.3 : containsMouse ? 0.18 : 0
    property real down: pressed ? 1 : 0

    width: Math.ceil((name.implicitWidth + 18) * ratio) / ratio
    height: Math.round(21 * ratio) / ratio
    hoverEnabled: true
    cursorShape: Qt.PointingHandCursor
    onClicked: pushed()

    // Fades as a whole, or the edge would show through
    layer.enabled: opacity > 0 && opacity < 1
    layer.textureMirroring: ShaderEffectSource.NoMirroring
    transform: Upright {
        item: pill
    }

    Accessible.role: Accessible.Button
    Accessible.name: text
    Accessible.onPressAction: pushed()

    Behavior on lit {
        NumberAnimation {
            duration: 120
        }
    }
    Behavior on down {
        NumberAnimation {
            duration: 60
        }
    }

    // The side of the key, seen below its face
    Stepped {
        y: pill.cell
        width: parent.width
        height: parent.height - y
        step: pill.cell
        tint: App.mix(pill.face, pill.strong ? App.fill : App.bar, 0.45)
    }
    Stepped {
        y: Math.round(pill.down) * pill.cell
        width: parent.width
        height: parent.height - pill.cell
        step: pill.cell
        tint: App.mix(pill.face, pill.glow, pill.lit)

        Text {
            id: name

            anchors.centerIn: parent
            text: pill.text
            font.pixelSize: 12
            font.weight: Font.DemiBold
            color: pill.strong ? App.chosen : App.ink
        }
    }
}
