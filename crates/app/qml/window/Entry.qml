import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

T.TextField {
    id: entry

    implicitWidth: 230
    implicitHeight: 34
    leftPadding: 14
    rightPadding: 14
    verticalAlignment: TextInput.AlignVCenter
    color: App.ink
    selectionColor: App.strong
    selectedTextColor: App.chosen
    font.pixelSize: 14
    font.weight: Font.DemiBold
    selectByMouse: true
    background: Stepped {
        tint: App.well
        rim: entry.activeFocus ? App.strong : App.frame

        Behavior on rim {
            enabled: App.settled
            ColorAnimation {
                duration: 120
            }
        }
    }

    Phrase {
        x: entry.leftPadding
        width: entry.width - 2 * x
        height: entry.height
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
        text: entry.placeholderText
        color: App.note
        visible: entry.length === 0 && !entry.preeditText
    }
}
