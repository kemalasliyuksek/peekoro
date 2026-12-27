import QtQuick
import dev.peekoro.app

// A setting with the control that suits it.
Line {
    id: line

    required property string key
    /// toggle, pick, faces, clothes, slide, blocks or dropdown
    required property string kind
    /// Only for clothes.
    property list<string> things
    property Option option: Option {
        key: line.key
    }

    name: option.name
    about: control.item?.said ?? ""
    height: kind === "clothes" ? (control.item?.implicitHeight ?? 60) + 20 : about ? 62 : 52

    Behavior on height {
        enabled: line.visible && line.kind === "clothes"
        NumberAnimation {
            duration: 160
            easing.type: Easing.InOutQuad
        }
    }

    Loader {
        id: control

        sourceComponent: ({
                toggle: toggle,
                pick: pick,
                faces: faces,
                clothes: clothes,
                slide: slide,
                blocks: blocks,
                dropdown: dropdown
            })[line.kind]
    }
    data: [
        Component {
            id: toggle

            Toggle {
                name: line.name
                value: line.option.chosen === 1
                onPicked: value => line.option.choose(value ? 1 : 0)
            }
        },
        Component {
            id: pick

            Pick {
                option: line.option
            }
        },
        Component {
            id: faces

            Faces {
                option: line.option
            }
        },
        Component {
            id: clothes

            Clothes {
                option: line.option
                things: line.things
            }
        },
        Component {
            id: slide

            Slide {
                option: line.option
            }
        },
        Component {
            id: blocks

            Slide {
                option: line.option
                blocks: true
            }
        },
        Component {
            id: dropdown

            Dropdown {
                option: line.option
            }
        }
    ]
}
