import QtQuick
import dev.peekoro.app

// A setting with the control that suits it.
Line {
    id: line

    required property string key
    /// toggle, pick, faces, slide, blocks or dropdown
    required property string kind
    property Option option: Option {
        key: line.key
    }

    name: option.name

    Loader {
        sourceComponent: ({
                toggle: toggle,
                pick: pick,
                faces: faces,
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
