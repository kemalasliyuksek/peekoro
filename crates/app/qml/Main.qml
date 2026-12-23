import QtQuick
import dev.peekoro.app

QtObject {
    id: root

    readonly property PetView pet: PetView {}
    property bool ready: false
    readonly property int stageHeight: Math.ceil(pet.stageHeight * pet.pixel)
    readonly property int topMargin: pet.topMargin(stage.Screen.height, stageHeight)

    readonly property string home: Qt.application.screens.length > 0 ? Qt.application.screens[0].name : ""

    onHomeChanged: reopen()

    Component.onCompleted: open()

    function open() {
        const screen = Qt.application.screens[0];
        if (!screen)
            return;
        stage.screen = screen;
        trigger.screen = screen;
        // Sets the click shape before the window appears
        pet.tick(stage);
        ready = true;
    }

    // A window stays on the monitor it was opened on and closes when that goes away
    function reopen() {
        ready = false;
        opening.restart();
    }

    readonly property Timer opening: Timer {
        interval: 500
        onTriggered: root.open()
    }

    readonly property Timer clock: Timer {
        // Standing still only needs its ten frames a second
        interval: root.pet.talking ? 50 : 16
        repeat: true
        running: root.pet.ticking
        onTriggered: root.pet.tick(root.stage)
    }

    readonly property Timer tapping: Timer {
        // Starts anew with the mood, which decides how often
        readonly property string mood: root.pet.mood
        onMoodChanged: rest()
        Component.onCompleted: rest()
        repeat: true
        running: !root.pet.petShown
        onTriggered: {
            root.pet.tap();
            rest();
        }

        function rest() {
            interval = root.pet.nextTap(Math.random());
        }
    }

    readonly property EdgeWindow trigger: EdgeWindow {
        width: 1
        height: root.stageHeight
        topMargin: root.topMargin
        visible: root.ready && root.pet.triggerShown
        onClosing: root.reopen()

        HoverHandler {
            // Hiding the window from inside its own event would pull it from under Qt
            onHoveredChanged: if (hovered) Qt.callLater(root.pet.touchEdge, root.stage)
        }
    }

    // Always on the screen, holding just the paw tips while the pet hides. Opening a window for
    // each visit would let the desktop fade and scale it.
    readonly property EdgeWindow stage: EdgeWindow {
        // Room for the bubble is always there: resizing would blink. Clicks go through it.
        width: Math.ceil((root.pet.stageWidth + 100) * root.pet.pixel)
        height: root.stageHeight
        topMargin: root.topMargin
        visible: root.ready
        onClosing: root.reopen()
        onFrameSwapped: root.pet.painted(root.stage)

        MouseArea {
            anchors.fill: parent
            hoverEnabled: true
            onContainsMouseChanged: root.pet.setHovered(containsMouse)
            onClicked: mouse => {
                // Clicks on the bubble are not meant for Peeko
                if (!root.pet.talking || mouse.x > bubble.x + bubble.width)
                    root.pet.click();
            }
        }

        Bubble {
            id: bubble

            pet: root.pet
            faceY: 38 * root.pet.pixel
            x: parent.width - (root.pet.stageWidth + 99) * root.pet.pixel
            opacity: root.pet.talking ? 1 : 0
            visible: opacity > 0

            Behavior on opacity {
                NumberAnimation {
                    duration: 120
                }
            }
            Binding {
                target: root.pet
                property: "bubble"
                value: Qt.rect(bubble.x, bubble.y, bubble.width, bubble.height)
            }
        }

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
                model: root.pet.sheets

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
    }
}
