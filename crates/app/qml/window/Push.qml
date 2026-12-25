import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

T.Button {
    id: push

    /// Does what cannot be taken back.
    property bool sure: false
    /// Only words
    property bool plain: false

    implicitWidth: label.implicitWidth + (plain ? 0 : 30)
    implicitHeight: 34
    // Fades as a whole, or overlapping parts would show
    layer.enabled: opacity > 0 && opacity < 1
    layer.textureMirroring: ShaderEffectSource.NoMirroring
    transform: Upright {
        item: push
    }

    HoverHandler {
        cursorShape: Qt.PointingHandCursor
    }
    background: Stepped {
        visible: !push.plain
        tint: push.sure ? App.strong : push.hovered ? App.picked : App.card
        rim: push.sure ? App.strong : App.frame

        Behavior on tint {
            enabled: App.settled
            ColorAnimation {
                duration: 120
            }
        }
    }
    Focus {
        shown: push.visualFocus
    }
    contentItem: Phrase {
        id: label

        text: push.text
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        font.pixelSize: 13
        font.weight: Font.DemiBold
        font.underline: push.plain && push.hovered
        color: push.sure ? App.chosen : push.plain ? App.strong : App.ink
    }
}
