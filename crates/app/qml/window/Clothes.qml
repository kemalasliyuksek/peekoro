import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

// All things for one place next to each other, each on Peeko.
Item {
    id: clothes

    required property Option option
    /// The names of their folders, in the order of the choices.
    required property list<string> things
    /// The one below the pointer or the keyboard. Its name is shown instead of the chosen one.
    property int near: -1

    implicitWidth: name.width + 12 + row.width
    implicitHeight: 72

    Phrase {
        id: name

        width: 84
        height: parent.height
        horizontalAlignment: Text.AlignRight
        verticalAlignment: Text.AlignVCenter
        text: clothes.option.choices[clothes.near >= 0 ? clothes.near : clothes.option.chosen] ?? ""
        color: App.note
        font.pixelSize: 13
        font.weight: Font.DemiBold
    }
    Stepped {
        x: row.x + clothes.option.chosen * (76 + row.spacing)
        width: 76
        height: 72
        steps: 2
        tint: App.picked
        rim: App.strong

        Behavior on x {
            enabled: clothes.visible
            NumberAnimation {
                duration: 120
                easing.type: Easing.InOutQuad
            }
        }
    }
    Row {
        id: row

        x: name.width + 12
        spacing: 6

        Repeater {
            model: clothes.things
            T.AbstractButton {
                id: piece

                required property int index
                required property string modelData

                implicitWidth: 76
                implicitHeight: 72
                onClicked: clothes.option.choose(index)
                onHoveredChanged: point(hovered)
                onVisualFocusChanged: point(visualFocus)
                Accessible.role: Accessible.RadioButton
                Accessible.name: clothes.option.name + ": " + (clothes.option.choices[index] ?? "")
                Accessible.checked: index === clothes.option.chosen

                function point(here) {
                    if (here)
                        clothes.near = index;
                    else if (clothes.near === index)
                        clothes.near = -1;
                }

                HoverHandler {
                    cursorShape: Qt.PointingHandCursor
                }
                Focus {
                    anchors.margins: 0
                    shown: piece.visualFocus
                }
                // The head and the neck of the first picture of the sheet
                component Cut: Image {
                    x: 4
                    y: 4
                    width: 68
                    height: 64
                    sourceClipRect: Qt.rect(9, 8, 34, 32)
                    smooth: false
                }
                Repeater {
                    model: 2
                    Coat {
                        id: coat

                        Cut {
                            source: coat.colour ? "../../assets/" + coat.colour + "/calm-idle.png" : ""
                        }
                    }
                }
                Cut {
                    z: 2
                    source: piece.modelData ? "../../assets/worn/" + piece.modelData + "/calm-idle.png" : ""
                }
            }
        }
    }
}
