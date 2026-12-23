import QtQuick
import dev.peekoro.app

QtObject {
    id: root

    readonly property PetView pet: PetView {}
    readonly property int stageHeight: Math.ceil(pet.stageHeight * pet.pixel)
    readonly property int topMargin: pet.topMargin(stage.Screen.height, stageHeight)

    readonly property Timer clock: Timer {
        interval: 16
        repeat: true
        running: root.pet.ticking
        onTriggered: root.pet.tick(root.stage)
    }

    readonly property Timer tapping: Timer {
        interval: 120000
        repeat: true
        running: root.pet.hintShown
        onTriggered: {
            interval = 90000 + Math.random() * 180000;
            root.pet.tap();
        }
    }

    // The paw tips that show where the pet lives. Clicks go through them.
    readonly property EdgeWindow hint: EdgeWindow {
        flags: Qt.FramelessWindowHint | Qt.WindowDoesNotAcceptFocus | Qt.WindowTransparentForInput
        width: Math.ceil(root.pet.hintWidth * root.pet.pixel)
        height: root.stageHeight
        topMargin: root.topMargin
        visible: root.pet.hintShown
        // The exact scale is known only once the window is on a screen, and it can change later
        onFrameSwapped: root.pet.measure(root.hint)

        Item {
            anchors.right: parent.right
            width: root.pet.hintWidth * root.pet.pixel
            height: parent.height
            clip: true

            Image {
                source: "../assets/hint.png"
                smooth: false
                x: -root.pet.hintFrame * parent.width
                width: implicitWidth * root.pet.pixel
                height: implicitHeight * root.pet.pixel
            }
        }
    }

    readonly property EdgeWindow trigger: EdgeWindow {
        width: 1
        height: root.stageHeight
        topMargin: root.topMargin
        visible: root.pet.triggerShown

        HoverHandler {
            // Hiding the window from inside its own event would pull it from under Qt
            onHoveredChanged: if (hovered) Qt.callLater(root.pet.touchEdge)
        }
    }

    readonly property EdgeWindow stage: EdgeWindow {
        width: Math.ceil(root.pet.stageWidth * root.pet.pixel)
        height: root.stageHeight
        topMargin: root.topMargin
        visible: root.pet.petShown

        Item {
            id: sprite

            readonly property real pixel: root.pet.pixel

            x: parent.width - (root.pet.stageWidth - root.pet.spriteX) * pixel
            y: root.pet.spriteY * pixel
            width: root.pet.spriteWidth * pixel
            height: root.pet.spriteHeight * pixel
            clip: true
            transform: Scale {
                origin.x: sprite.width / 2
                xScale: root.pet.mirrored ? -1 : 1
            }

            Repeater {
                // All sheets stay loaded, so switching never shows an empty frame
                model: ["peek", "walk", "idle"]

                Image {
                    required property string modelData

                    source: "../assets/" + modelData + ".png"
                    visible: root.pet.sheet === modelData
                    smooth: false
                    x: -root.pet.frame * sprite.width
                    width: implicitWidth * sprite.pixel
                    height: implicitHeight * sprite.pixel
                }
            }
        }

        MouseArea {
            anchors.fill: parent
            hoverEnabled: true
            onContainsMouseChanged: root.pet.setHovered(containsMouse)
            onClicked: root.pet.click()
        }
    }
}
