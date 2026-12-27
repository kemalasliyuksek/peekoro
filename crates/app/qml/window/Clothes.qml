import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

// All things for one place next to each other. Peeko above puts on what is chosen.
Item {
    id: clothes

    required property Option option
    /// The names of their folders, in the order of the choices.
    required property list<string> things
    /// The one below the pointer or the keyboard. Its name is shown instead of the chosen one.
    property int near: -1
    readonly property string said: option.choices[near >= 0 ? near : option.chosen] ?? ""

    /// Those Peeko has, by their places among the choices. The others are in the showcase.
    readonly property var owned: things.map((thing, index) => index).filter(index => !App.pet.unsold.includes(things[index]))
    readonly property int across: 5
    readonly property real step: 82

    implicitWidth: Math.min(owned.length, across) * step - 6
    implicitHeight: Math.ceil(owned.length / across) * 66 - 6

    // It ends on the right, so a new one pushes the others to the left
    Behavior on implicitWidth {
        enabled: clothes.visible
        NumberAnimation {
            duration: 120
            easing.type: Easing.InOutQuad
        }
    }

    function along(spot) {
        return spot % across * step;
    }

    function below(spot) {
        return Math.floor(spot / across) * 66;
    }

    Stepped {
        readonly property int spot: Math.max(0, clothes.owned.indexOf(clothes.option.chosen))

        x: clothes.along(spot)
        y: clothes.below(spot)
        width: 76
        height: 60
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
        Behavior on y {
            enabled: clothes.visible
            NumberAnimation {
                duration: 120
                easing.type: Easing.InOutQuad
            }
        }
    }
    Item {
        Repeater {
            model: clothes.things
            T.AbstractButton {
                id: piece

                required property int index
                required property string modelData
                readonly property bool has: clothes.owned.includes(index)
                /// Where it stands, or will once it was bought.
                readonly property int spot: clothes.owned.filter(other => other < index).length

                x: clothes.along(spot)
                y: clothes.below(spot)
                implicitWidth: 76
                implicitHeight: 60
                visible: opacity > 0
                opacity: has ? 1 : 0
                enabled: has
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
                Thing {
                    name: piece.modelData
                }

                Behavior on x {
                    enabled: clothes.visible
                    NumberAnimation {
                        duration: 120
                        easing.type: Easing.InOutQuad
                    }
                }
                Behavior on y {
                    enabled: clothes.visible
                    NumberAnimation {
                        duration: 120
                        easing.type: Easing.InOutQuad
                    }
                }
                Behavior on opacity {
                    enabled: clothes.visible
                    SequentialAnimation {
                        // Until there is room for it
                        PauseAnimation {
                            duration: 120
                        }
                        NumberAnimation {
                            duration: 160
                        }
                    }
                }
            }
        }
    }
}
