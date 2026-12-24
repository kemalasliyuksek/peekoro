import QtQuick
import dev.peekoro.app
import "window"

// Countdowns and stopwatches while Peeko hides, one below the other. They come straight out of the
// side of the screen, and are gone again before Peeko comes out all the way.
Item {
    id: times

    required property PetView pet
    /// All that there is, as `Cards` reads it.
    required property var all
    readonly property real p: pet.pixel
    readonly property real cell: Math.round(p * Screen.devicePixelRatio * 2 / 3) / Screen.devicePixelRatio
    readonly property real tall: 13 * p
    readonly property real pitch: 14 * p
    readonly property var wanted: all.filter(one => one.state !== "removed" && (one.kind !== "alarm" || one.state === "ringing"))
    /// Counts what was built, because itemAt tells nobody about it.
    property int built: 0
    readonly property real widest: {
        let most = 0;
        for (let i = 0; built >= 0 && i < shown.count; i++)
            most = Math.max(most, repeater.itemAt(i)?.width ?? 0);
        return most;
    }
    /// For all of them together, without what stays behind the edge.
    readonly property rect place: Qt.rect(width - widest + 4 * p, y, Math.max(0, widest - 4 * p), shown.count * pitch)

    onWantedChanged: follow()
    Component.onCompleted: follow()

    ListModel {
        id: shown
    }

    function follow() {
        const ids = wanted.map(one => one.id);
        for (let i = 0; i < shown.count; i++)
            shown.setProperty(i, "over", !ids.includes(shown.get(i).card));
        for (const id of ids) {
            let known = false;
            for (let i = 0; i < shown.count; i++)
                known = known || shown.get(i).card === id;
            if (!known)
                shown.append({
                    card: id,
                    over: false
                });
        }
    }

    function drop(card) {
        for (let i = 0; i < shown.count; i++) {
            if (shown.get(i).card === card)
                shown.remove(i);
        }
    }

    Repeater {
        id: repeater

        model: shown
        onItemAdded: times.built++
        onItemRemoved: times.built++

        MouseArea {
            id: tag

            required property int index
            required property string card
            required property bool over
            /// Keeps the last it knew while it leaves.
            property var now: ({
                    clock: "",
                    state: "running"
                })
            readonly property var fresh: times.wanted.find(one => one.id === card)
            readonly property bool rings: now.state === "ringing"
            readonly property bool there: times.pet.tagShown && !over
            property bool begun: false
            property real out: begun && there ? 1 : 0

            onFreshChanged: if (fresh) now = fresh
            Component.onCompleted: {
                if (fresh)
                    now = fresh;
                begun = true;
            }

            width: Math.ceil((time.width + 11 * times.p) / times.p) * times.p
            height: times.tall
            x: times.width - Math.round(out * (width / times.p - 4)) * times.p
            y: Math.round(row / times.p) * times.p
            property real row: index * times.pitch
            visible: out > 0
            enabled: there
            cursorShape: Qt.PointingHandCursor
            onClicked: times.pet.invite()
            onOutChanged: if (over && out === 0) Qt.callLater(times.drop, card)
            onOverChanged: if (over && out === 0) Qt.callLater(times.drop, card)

            Accessible.role: Accessible.Button
            Accessible.name: now.clock
            Accessible.onPressAction: times.pet.invite()

            // A little faster than Peeko waits for it
            Behavior on out {
                NumberAnimation {
                    duration: tag.there ? 350 : 260
                    easing.type: tag.there ? Easing.OutCubic : Easing.InQuad
                }
            }
            Behavior on row {
                NumberAnimation {
                    duration: 250
                    easing.type: Easing.InOutQuad
                }
            }

            Stepped {
                anchors.fill: parent
                step: times.p
                steps: 2
                thick: times.p
                tint: App.fill
                rim: tag.rings ? App.bar : App.line
            }
            Digits {
                id: time

                x: 4 * times.p
                y: Math.round((tag.height - height) / 2 * Screen.devicePixelRatio) / Screen.devicePixelRatio
                cell: times.cell
                time: tag.now.clock
                tint: tag.rings ? App.bar : tag.now.state === "paused" ? App.soft : App.ink
            }
        }
    }
}
