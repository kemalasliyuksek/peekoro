import QtQuick
import dev.peekoro.app

// A filled shape with stepped corners, like the bubble.
Item {
    id: shape

    property color tint: App.card
    property color rim: "transparent"
    /// Size of a step, and how many there are.
    property real step: 3
    property int steps: 1
    property real thick: step > 2 ? 2 : 1

    // Its parts overlap, which would show while it is half transparent
    layer.enabled: opacity > 0 && opacity < 1
    layer.textureMirroring: ShaderEffectSource.NoMirroring
    transform: Upright {
        item: shape
    }

    Repeater {
        model: 2
        Item {
            id: shade

            required property int index

            x: index * (shape.rim.a > 0 ? shape.thick : 0)
            y: x
            width: shape.width - 2 * x
            height: shape.height - 2 * y

            Repeater {
                model: shape.steps + 1
                Rectangle {
                    required property int index

                    x: index * shape.step
                    y: (shape.steps - index) * shape.step
                    width: shade.width - 2 * x
                    height: shade.height - 2 * y
                    color: shade.index === 0 ? shape.rim : shape.tint
                }
            }
        }
    }
}
