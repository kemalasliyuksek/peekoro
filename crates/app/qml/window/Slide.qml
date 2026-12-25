import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

T.Slider {
    id: slide

    required property Option option
    /// A block for every step instead of a line.
    property bool blocks: false

    implicitWidth: 290
    implicitHeight: 28
    rightPadding: 90
    from: 0
    to: option.choices.length - 1
    stepSize: 1
    snapMode: T.Slider.SnapAlways
    value: option.chosen
    onMoved: option.choose(value)
    Accessible.name: option.name

    HoverHandler {
        cursorShape: Qt.PointingHandCursor
    }
    background: Item {
        Focus {
            anchors.rightMargin: 82
            shown: slide.visualFocus
        }
        Rectangle {
            visible: !slide.blocks
            y: 11
            width: slide.availableWidth
            height: 6
            color: App.track

            Rectangle {
                width: handle.x + 9
                height: 6
                color: App.strong
            }
        }
        Row {
            visible: slide.blocks
            y: 6
            spacing: 6

            Repeater {
                model: slide.blocks ? slide.to : 0
                Rectangle {
                    required property int index

                    width: (slide.availableWidth + 6) / slide.to - 6
                    height: 16
                    color: index < slide.option.chosen ? App.strong : App.track

                    Behavior on color {
                        enabled: App.settled
                        ColorAnimation {
                            duration: 120
                        }
                    }
                }
            }
        }
        Phrase {
            anchors.right: parent.right
            height: parent.height
            verticalAlignment: Text.AlignVCenter
            text: slide.option.choices[slide.option.chosen] ?? ""
            font.weight: Font.DemiBold
        }
    }
    handle: Stepped {
        id: handle

        visible: !slide.blocks
        x: slide.visualPosition * (slide.availableWidth - width)
        y: 5
        width: 18
        height: 18
        tint: App.card
        rim: App.strong

        Behavior on x {
            NumberAnimation {
                duration: 80
            }
        }
    }
}
