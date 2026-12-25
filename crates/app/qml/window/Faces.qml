import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

// All themes next to each other, each as Peeko's face in its colours.
Item {
    id: faces

    required property Option option
    /// The one below the pointer or the keyboard. Its name is shown instead of the chosen one.
    property int near: -1

    implicitWidth: name.width + 12 + row.width
    implicitHeight: 44

    Phrase {
        id: name

        width: 84
        height: parent.height
        horizontalAlignment: Text.AlignRight
        verticalAlignment: Text.AlignVCenter
        text: faces.option.choices[faces.near >= 0 ? faces.near : faces.option.chosen] ?? ""
        color: App.note
        font.pixelSize: 13
        font.weight: Font.DemiBold
    }
    Stepped {
        x: row.x + faces.option.chosen * 54
        width: 54
        height: 44
        steps: 2
        tint: App.picked
        rim: App.strong

        Behavior on x {
            enabled: faces.visible
            NumberAnimation {
                duration: 120
                easing.type: Easing.InOutQuad
            }
        }
    }
    Row {
        id: row

        x: name.width + 12

        Repeater {
            // In the order of the setting
            model: Object.keys(App.themes)
            T.AbstractButton {
                id: face

                required property int index
                required property string modelData

                implicitWidth: 54
                implicitHeight: 44
                onClicked: faces.option.choose(index)
                onHoveredChanged: point(hovered)
                onVisualFocusChanged: point(visualFocus)
                Accessible.role: Accessible.RadioButton
                Accessible.name: faces.option.name + ": " + (faces.option.choices[index] ?? "")
                Accessible.checked: index === faces.option.chosen

                function point(here) {
                    if (here)
                        faces.near = index;
                    else if (faces.near === index)
                        faces.near = -1;
                }

                HoverHandler {
                    cursorShape: Qt.PointingHandCursor
                }
                Focus {
                    anchors.margins: 0
                    shown: face.visualFocus
                }
                Image {
                    anchors.centerIn: parent
                    source: "../../assets/" + face.modelData + "/face-44.png"
                    width: 44
                    height: 44
                    smooth: false
                }
            }
        }
    }
}
