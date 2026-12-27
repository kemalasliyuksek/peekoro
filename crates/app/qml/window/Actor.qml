import QtQuick
import dev.peekoro.app

// Peeko in the window. It acts something out once and then stands there.
Item {
    id: actor

    property real pixel: 3
    property bool playing: true
    property list<string> outfit: App.pet.worn
    property string sheet: "idle"
    property int frame: 0
    /// What comes after the sheet it plays now.
    property var next: []
    /// Somebody waits for something else.
    property var wanted: null

    // Where something comes in from the side the sheets are wider (Sheet::size in pet.rs)
    readonly property int wide: ["work", "toss", "talk_paw", "ponder", "think", "found"].includes(sheet) ? 54 : 52

    width: 54 * pixel
    height: 46 * pixel

    function perform(sheets) {
        wanted = sheets;
    }

    Item {
        width: actor.wide * actor.pixel
        height: parent.height
        clip: true

        Repeater {
            id: coats

            readonly property int frames: Math.max(1, (itemAt(App.front) as Coat)?.wide / actor.wide || 1)

            model: 2
            Coat {
                id: coat

                readonly property real wide: image.implicitWidth

                ground: 41 * actor.pixel

                Image {
                    id: image

                    source: coat.colour ? "../../assets/" + coat.colour + "/calm-" + actor.sheet + ".png" : ""
                    smooth: false
                    x: -actor.frame * actor.wide * actor.pixel
                    width: implicitWidth * actor.pixel
                    height: implicitHeight * actor.pixel
                }
            }
        }
        Repeater {
            model: 3
            Worn {
                outfit: actor.outfit
                sheet: "calm-" + actor.sheet
                frame: actor.frame
                wide: actor.wide * actor.pixel
                pixel: actor.pixel
            }
        }
    }
    Timer {
        // All sheets begin and end alike, so it only ever changes there, but hurries to get there
        interval: actor.wanted ? 16 : 100
        repeat: true
        running: actor.playing
        onTriggered: {
            const frame = actor.frame + (actor.wanted ? 2 : 1);
            if (frame < coats.frames) {
                actor.frame = frame;
                return;
            }
            if (actor.next.length === 0 && actor.wanted) {
                actor.next = actor.wanted;
                actor.wanted = null;
            }
            actor.frame = 0;
            actor.sheet = actor.next[0] ?? "idle";
            actor.next = actor.next.slice(1);
        }
    }
}
