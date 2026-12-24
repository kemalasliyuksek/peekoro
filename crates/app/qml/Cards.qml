import QtQuick
import dev.peekoro.app
import "window"

// Countdowns, alarms and stopwatches: cards that hang on cords below the panel, one below the
// other. Where the screen ends too soon they hang to the left of it, two in a column.
Item {
    id: cards

    required property PetView pet
    readonly property real p: pet.pixel
    readonly property real ratio: Screen.devicePixelRatio
    readonly property real fine: Math.round(p * ratio / 2) / ratio
    /// The panel they hang on, and where it ends.
    required property rect board
    /// How far down there is room.
    required property real floor
    /// The panel is there, so they may come.
    required property bool open

    readonly property real wide: 83 * p
    readonly property real tall: 22 * p
    readonly property real gap: 7 * p
    /// Once they hang on one side they stay there until Peeko goes.
    property bool beside: false
    /// The room for all of them, so that the pointer reaches them.
    readonly property rect place: {
        const count = open ? shown.count : 0;
        if (count === 0)
            return Qt.rect(0, 0, 0, 0);
        const across = beside ? Math.ceil(count / 2) : 1;
        const down = beside ? Math.min(2, count) : count;
        const at = spot(beside && count > 2 ? 2 : 0);
        return Qt.rect(at.x, at.y, across * wide + (across - 1) * gap, down * tall + (down - 1) * gap);
    }

    readonly property var all: pet.timerCards.map(line => {
        const [id, kind, state, title, clock, tenths, rest, note] = line.split("\t");
        return {
            id,
            kind,
            state,
            title,
            clock,
            tenths,
            rest: Number(rest),
            note
        };
    })
    onAllChanged: follow()
    onOpenChanged: {
        if (open)
            decide();
        follow();
    }

    function whole(length) {
        return Math.round(length / p) * p;
    }

    function decide() {
        const need = all.length * (tall + gap);
        if (need > floor - board.y - board.height)
            beside = true;
        else if (shown.count === 0)
            beside = false;
    }

    /// Where a card belongs.
    function spot(index) {
        if (!beside)
            return Qt.point(board.x + 14 * p, board.y + board.height + gap + index * (tall + gap));
        const column = Math.floor(index / 2);
        return Qt.point(board.x - (column + 1) * (wide + gap), board.y + (index % 2) * (tall + gap));
    }

    ListModel {
        id: shown
    }

    /// Cards that are new come one after the other, and those that are over leave.
    function follow() {
        const wanted = open ? all.map(card => card.id) : [];
        for (let i = 0; i < shown.count; i++) {
            const over = !wanted.includes(shown.get(i).card);
            if (shown.get(i).over !== over)
                shown.setProperty(i, "over", over);
        }
        let late = 0;
        for (const card of wanted) {
            let known = false;
            for (let i = 0; i < shown.count; i++)
                known = known || shown.get(i).card === card;
            if (!known) {
                if (shown.count > 0)
                    decide();
                shown.append({
                    card: card,
                    over: false,
                    late: late++
                });
            }
        }
    }

    function drop(card) {
        for (let i = 0; i < shown.count; i++) {
            if (shown.get(i).card === card)
                shown.remove(i);
        }
    }

    component Caption: Text {
        color: App.soft
        font.pixelSize: 13
        font.weight: Font.DemiBold
        textFormat: Text.PlainText
        height: 17
        verticalAlignment: Text.AlignVCenter
    }

    component Pill: MouseArea {
        id: pill

        required property string text
        property bool strong: false
        signal pushed

        width: name.implicitWidth + 16
        height: 21
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: pushed()

        Accessible.role: Accessible.Button
        Accessible.name: text
        Accessible.onPressAction: pushed()

        Rectangle {
            anchors.fill: parent
            color: pill.strong ? App.strong : App.empty

            Rectangle {
                anchors.fill: parent
                color: pill.strong ? App.chosen : App.bar
                opacity: pill.pressed ? 0.35 : pill.containsMouse ? 0.18 : 0

                Behavior on opacity {
                    NumberAnimation {
                        duration: 120
                    }
                }
            }
        }
        Text {
            id: name

            anchors.centerIn: parent
            text: pill.text
            font.pixelSize: 12
            font.weight: Font.DemiBold
            color: pill.strong ? App.chosen : App.ink
        }
    }

    component Sign: MouseArea {
        id: sign

        required property string name
        required property var picture

        width: 9 * cards.p
        height: 10 * cards.p
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor

        Accessible.role: Accessible.Button
        Accessible.name: name
        Accessible.onPressAction: clicked(null)

        PixelPicture {
            x: Math.round((sign.width - width) / 2 * cards.ratio) / cards.ratio
            y: 3 * cards.p
            cell: cards.fine
            picture: sign.picture
            tint: sign.containsMouse ? App.bar : App.soft
        }
    }

    Repeater {
        model: shown

        Item {
            id: one

            required property int index
            required property string card
            required property bool over
            required property int late
            /// Keeps the last it knew while it leaves.
            property var now: ({
                    kind: "countdown",
                    state: "running",
                    title: "",
                    clock: "",
                    tenths: "",
                    rest: 0,
                    note: ""
                })
            readonly property var fresh: cards.all.find(other => other.id === card)
            onFreshChanged: if (fresh) now = fresh
            Component.onCompleted: {
                if (fresh)
                    now = fresh;
                arriving.start();
            }

            readonly property bool ringing: now.state === "ringing"
            readonly property bool removed: now.state === "removed"
            readonly property bool paused: now.state === "paused"
            readonly property bool usable: !over && hang > 0.9 && cards.open
            /// The first of a column beside the panel hangs on its side, all others on what is above.
            readonly property bool sideways: cards.beside && index % 2 === 0
            readonly property point home: cards.spot(index)
            property real homeX: home.x
            property real homeY: home.y
            /// 0 is behind what it hangs on, 1 is where it belongs. Falls a little too far first.
            property real hang: 0
            property real sway: 0

            function press(button) {
                cards.pet.pressTimer(card, button);
            }

            // The upper ones cover the lower ones that come out behind them
            z: -index
            width: cards.wide
            height: cards.tall
            x: cards.whole(homeX + (sideways ? (1 - hang) * (cards.wide + cards.gap) : 0) + sway * cards.p)
            y: cards.whole(homeY - (sideways ? 0 : (1 - hang) * (cards.tall + cards.gap)))
            visible: hang > 0.02

            // One that is gone lets the others move up
            Behavior on homeX {
                enabled: one.hang === 1
                NumberAnimation {
                    duration: 250
                    easing.type: Easing.InOutQuad
                }
            }
            Behavior on homeY {
                enabled: one.hang === 1
                NumberAnimation {
                    duration: 250
                    easing.type: Easing.InOutQuad
                }
            }

            onOverChanged: {
                if (over) {
                    arriving.stop();
                    rocking.stop();
                    leaving.start();
                } else {
                    leaving.stop();
                    arriving.start();
                }
            }

            SequentialAnimation {
                id: arriving

                PauseAnimation {
                    duration: 80 + one.late * 160
                }
                NumberAnimation {
                    id: falling

                    property real time: 0

                    target: falling
                    property: "time"
                    from: 0
                    to: 4
                    duration: 4000
                }
            }
            Connections {
                target: falling
                function onTimeChanged() {
                    const t = falling.time;
                    one.hang = t >= 1.4 ? 1 : 1 - Math.exp(-5.5 * t) * Math.cos(9 * t);
                    if (!one.ringing)
                        one.sway = one.sideways || t >= 4 ? 0 : 3 * Math.exp(-1.5 * t) * Math.sin(5.2 * t);
                }
            }
            NumberAnimation {
                id: rocking

                property real time: 0

                target: rocking
                property: "time"
                from: 0
                to: 2 * Math.PI
                duration: 700
                loops: Animation.Infinite
                running: one.ringing && !one.over && cards.open
                onRunningChanged: if (!running) settling.start()
                onTimeChanged: if (running) one.sway = (one.sideways ? 0 : 2) * Math.sin(time)
            }
            NumberAnimation {
                id: settling

                target: one
                property: "sway"
                to: 0
                duration: 200
            }
            SequentialAnimation {
                id: leaving

                NumberAnimation {
                    target: one
                    property: "hang"
                    to: 0
                    duration: 350
                    easing.type: Easing.InOutQuad
                }
                ScriptAction {
                    script: cards.drop(one.card)
                }
            }

            // The cords, in steps of whole pixels
            Repeater {
                model: 2
                Item {
                    id: cord

                    required property int index
                    readonly property int steps: Math.max(0, Math.round(one.hang * cards.gap / cards.p) + 2)

                    Repeater {
                        model: cord.steps
                        Rectangle {
                            required property int index
                            /// From the card to what it hangs on.
                            readonly property real part: index / Math.max(1, cord.steps - 1)

                            x: one.sideways ? cards.wide + (index - 1) * cards.p : (10 + cord.index * 62) * cards.p - cards.whole(one.sway * cards.p * part)
                            y: one.sideways ? (5 + cord.index * 11) * cards.p : -index * cards.p
                            width: cards.p
                            height: cards.p
                            color: App.cord
                        }
                    }
                }
            }
            Stepped {
                anchors.fill: parent
                step: cards.p
                steps: 2
                thick: cards.p
                tint: App.fill
                rim: one.ringing ? Qt.tint(App.bar, Qt.alpha(App.dark ? "#ffffff" : "#6b1233", 0.275 * (1 - Math.cos(rocking.time)))) : App.line
            }
            // Clicks on a card are not meant for Peeko
            MouseArea {
                anchors.fill: parent
            }
            Item {
                anchors.fill: parent
                enabled: one.usable

                PixelPicture {
                    id: icon

                    x: 5 * cards.p
                    y: 3 * cards.p
                    cell: cards.fine
                    picture: ({
                            "countdown": ["#########", ".#.....#.", ".#ooooo#.", "..#ooo#..", "...#o#...", "..#.o.#..", ".#..o..#.", ".#.ooo.#.", "#########"],
                            "alarm": ["....#....", "..#####..", ".#######.", ".#######.", ".#######.", ".#######.", "#########", "....o....", "....o...."],
                            "stopwatch": ["...###...", "....#..#.", "..#####..", ".#..o..#.", "#...o...#", "#...oo..#", "#.......#", ".#.....#.", "..#####.."]
                        })[one.now.kind]
                }
                Caption {
                    x: icon.x + icon.width + 2 * cards.p
                    y: 3 * cards.p + Math.round((9 * cards.fine - height) / 2)
                    width: (one.ringing ? 79 : 63) * cards.p - x
                    elide: Text.ElideRight
                    text: one.now.title
                }
                Sign {
                    visible: !one.ringing && !one.removed && one.now.kind !== "alarm"
                    x: 63 * cards.p
                    name: one.paused ? App.words.resume : App.words.pause
                    picture: one.paused ? ["#......", "###....", "####...", "######.", "#######", "######.", "####...", "###....", "#......"] : ["###.###", "###.###", "###.###", "###.###", "###.###", "###.###", "###.###", "###.###", "###.###"]
                    onClicked: one.press("hold")
                }
                Sign {
                    visible: !one.ringing && !one.removed
                    x: 72 * cards.p
                    name: App.words.delete
                    picture: ["##.....##", "###...###", ".###.###.", "..#####..", "...###...", "..#####..", ".###.###.", "###...###", "##.....##"]
                    onClicked: one.press("remove")
                }
                Row {
                    id: clock

                    x: 5 * cards.p
                    y: 11 * cards.p
                    spacing: cards.p

                    Digits {
                        time: one.now.clock
                        tint: one.paused || one.removed ? App.soft : App.ink
                    }
                    Digits {
                        cell: Math.round(cards.p * cards.ratio * 2 / 3) / cards.ratio
                        anchors.bottom: parent.bottom
                        time: one.now.tenths
                        tint: App.soft
                    }
                }
                Row {
                    // An hour or more needs their place
                    readonly property real from: Math.max(29 * cards.p, clock.x + clock.width + 4 * cards.p)

                    visible: one.now.kind === "countdown" && !one.ringing && !one.removed && from + width < buttons.x
                    x: from
                    y: 13 * cards.p
                    spacing: 3

                    Repeater {
                        model: 10
                        Rectangle {
                            required property int index

                            width: 6
                            height: 9
                            color: index < one.now.rest ? App.bar : App.empty
                        }
                    }
                }
                Row {
                    id: buttons

                    anchors.right: parent.right
                    anchors.rightMargin: 13
                    y: 11 * cards.p
                    spacing: 6

                    Caption {
                        visible: text !== ""
                        height: 21
                        font.weight: Font.Normal
                        text: one.removed ? App.words.deleted : one.now.note
                    }
                    Pill {
                        visible: one.removed
                        text: App.words.undo
                        onPushed: one.press("undo")
                    }
                    Pill {
                        visible: one.now.kind === "countdown" && !one.ringing && !one.removed
                        text: App.words.add_minute
                        onPushed: one.press("more")
                    }
                    Pill {
                        visible: one.now.kind === "stopwatch" && one.now.state === "running"
                        text: App.words.lap
                        onPushed: one.press("lap")
                    }
                    Pill {
                        visible: one.ringing
                        text: App.words.snooze
                        onPushed: one.press("snooze")
                    }
                    Pill {
                        visible: one.ringing
                        text: App.words.done
                        strong: true
                        onPushed: one.press("done")
                    }
                }
            }
        }
    }
}
