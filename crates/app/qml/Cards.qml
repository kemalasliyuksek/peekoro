import QtQuick
import dev.peekoro.app
import "window"

// Countdowns, alarms and stopwatches, what plays, and last the apps of an answer or those that use the computer
// the most: cards that hang on cords below the panel, one below the other. Where the screen ends too soon they hang to the left of it, two
// timers in a column. The apps stay below if they fit there.
Item {
    id: cards

    required property PetView pet
    readonly property real p: pet.pixel
    readonly property real ratio: Screen.devicePixelRatio
    readonly property real fine: Math.round(p * ratio / 2) / ratio
    /// The panel they hang on, and where it ends.
    required property rect board
    /// Where its lower edge is or is about to be, so that they move at once and not on the way.
    required property real edge
    onEdgeChanged: if (open && edge > board.y + board.height) decide()
    /// How far down there is room.
    required property real floor
    /// The panel is there, so they may come.
    required property bool open
    /// The answer can be seen that the apps belong to.
    required property bool chatting

    readonly property real wide: 83 * p
    readonly property real tall: 22 * p
    readonly property real gap: 7 * p
    /// Once they hang on one side they stay there until Peeko goes.
    property bool beside: false
    /// The room for all timers, so that the pointer reaches them.
    readonly property rect place: {
        let place = Qt.rect(0, 0, 0, 0);
        for (let i = 0; open && i < shown.count; i++) {
            if (shown.get(i).apps)
                continue;
            const at = spot(i);
            if (place.width === 0)
                place = Qt.rect(at.x, at.y, wide, shown.get(i).tall);
            const x = Math.min(place.x, at.x);
            const right = Math.max(place.x + place.width, at.x + wide);
            place = Qt.rect(x, place.y, right - x, Math.max(place.y + place.height, at.y + shown.get(i).tall) - place.y);
        }
        return place;
    }
    /// The same for the apps, which can be somewhere else.
    readonly property rect appPlace: {
        for (let i = shown.count - 1; open && i >= 0; i--) {
            if (shown.get(i).apps) {
                const at = spot(i);
                return Qt.rect(at.x, at.y, wide, shown.get(i).tall);
            }
        }
        return Qt.rect(0, 0, 0, 0);
    }

    readonly property var timers: pet.timerCards.map(line => {
        const [id, kind, state, title, clock, tenths, rest, note, offers] = line.split("\t");
        return {
            id,
            kind,
            state,
            title,
            clock,
            tenths,
            rest: Number(rest),
            note,
            pauses: offers === "break"
        };
    })
    readonly property var apps: {
        if (pet.appCard.length === 0)
            return null;
        const [first, ...lines] = pet.appCard;
        const [id, kind, more, state] = first.split("\t");
        const measured = ["cpu", "ram", "gpu", "igpu"].includes(kind);
        if (!chatting && !measured)
            return null;
        const rows = lines.map(line => {
            const [name, picture, usable, amount, share] = line.split("\t");
            return {
                name,
                picture,
                usable: usable === "true",
                amount,
                share: Number(share)
            };
        });
        return {
            id,
            kind,
            state: state ?? "",
            title: ({
                which: App.words.apps_which,
                sources: App.words.web_sources,
                cpu: App.words.use_cpu,
                ram: App.words.use_ram,
                gpu: App.words.use_gpu,
                igpu: App.words.use_igpu
            })[kind] ?? App.words.apps_open,
            clock: "",
            tenths: "",
            rest: 0,
            note: "",
            rows,
            measured,
            more
        };
    }
    readonly property var music: {
        if (pet.musicCard.length === 0)
            return null;
        const [state, title, artist, holds, skips, goesBack, length, position, at, rate, volume, muted, audible, cover, live] = pet.musicCard;
        return {
            id: "music",
            kind: "music",
            state,
            title,
            artist,
            holds: holds === "true",
            skips: skips === "true",
            goesBack: goesBack === "true",
            length: Number(length),
            position: Number(position),
            at: Number(at),
            rate: Number(rate),
            volume: Number(volume),
            muted: muted === "true",
            audible: audible === "true",
            cover,
            live: live === "true",
            clock: "",
            tenths: "",
            rest: 0,
            note: ""
        };
    }
    readonly property var all: [...timers, ...(music ? [music] : []), ...(apps ? [apps] : [])]
    onAllChanged: follow()
    onOpenChanged: {
        if (open)
            decide();
        follow();
    }

    function whole(length) {
        return Math.round(length / p) * p;
    }

    function tallOf(card) {
        if (card.kind === "music")
            return (card.length > 0 ? 45 : 36) * p;
        return card.rows ? (15 + 8 * card.rows.length + (card.more ? 7 : 0)) * p : tall;
    }

    /// The room it needs. Who uses the most can become more, and must not have to move for it.
    function roomOf(card) {
        return card.measured ? (["cpu", "ram"].includes(card.kind) ? 63 : 70) * p : tallOf(card);
    }

    function decide() {
        const need = all.reduce((sum, card) => sum + roomOf(card) + gap, 0);
        if (need > floor - edge)
            beside = true;
        else if (shown.count === 0)
            beside = false;
    }

    /// Where a card belongs.
    function spot(index) {
        if (!beside) {
            let y = board.y + board.height + gap;
            for (let i = 0; i < Math.min(index, shown.count); i++)
                y += shown.get(i).tall + gap;
            return Qt.point(board.x + 14 * p, y);
        }
        const card = shown.get(index);
        if (!card?.apps)
            return Qt.point(board.x - (Math.floor(index / 2) + 1) * (wide + gap), board.y + (index % 2 ? shown.get(index - 1).tall + gap : 0));
        if (fitsBelow(card.room))
            return Qt.point(board.x + 14 * p, board.y + board.height + gap);
        // A column of their own, and higher up if they are too many. On a narrow screen they cover timers.
        const x = board.x - (Math.ceil(index / 2) + 1) * (wide + gap);
        return Qt.point(Math.max(p, x), Math.min(board.y, whole(floor - card.room - 2 * p)));
    }

    function fitsBelow(height) {
        return edge + gap + height <= floor;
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
            for (let i = 0; i < shown.count; i++) {
                if (shown.get(i).card !== card)
                    continue;
                known = true;
                // Who uses the most can become more or fewer
                const wants = all.find(one => one.id === card);
                shown.setProperty(i, "room", roomOf(wants));
                // It keeps its size until it knows more
                const now = wants.state === "looking" ? shown.get(i).tall : tallOf(wants);
                if (shown.get(i).tall !== now) {
                    if (now > shown.get(i).tall)
                        decide();
                    shown.setProperty(i, "tall", now);
                }
            }
            if (!known) {
                decide();
                const wants = all.find(one => one.id === card);
                shown.append({
                    card: card,
                    tall: tallOf(wants),
                    room: roomOf(wants),
                    apps: apps?.id === card,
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

    /// What hangs on the card of a track: its cover, how far it is, and what can be done with it.
    component Playing: Item {
        id: playing

        required property var now
        /// The words and the cover fade with this when another track starts.
        required property real told
        required property bool shown
        signal pressed(string name, real value)

        readonly property bool paused: now.state === "paused"
        readonly property real length: now.length ?? 0
        readonly property bool live: now.live ?? false
        /// Keeps the last one while it fades.
        property real lasts: 1
        property real clock: Date.now()
        readonly property real position: Math.min(lasts, (now.position ?? 0) + (paused ? 0 : Math.max(0, clock - (now.at ?? clock)) * (now.rate ?? 1)))

        onNowChanged: {
            clock = Date.now();
            // The binding of length may not have followed yet
            if (now.length > 0)
                lasts = now.length;
        }
        Component.onCompleted: if (length > 0) lasts = length

        function written(time) {
            const all = Math.floor(time / 1000);
            const two = number => String(number).padStart(2, "0");
            const [hours, minutes, seconds] = [Math.floor(all / 3600), Math.floor(all / 60) % 60, all % 60];
            return hours > 0 ? hours + ":" + two(minutes) + ":" + two(seconds) : minutes + ":" + two(seconds);
        }

        Timer {
            interval: 500
            repeat: true
            running: playing.shown && !playing.paused && playing.length > 0
            onTriggered: playing.clock = Date.now()
        }
        Rectangle {
            x: 5 * cards.p
            y: 5 * cards.p
            width: 18 * cards.p
            height: width
            color: App.empty
            clip: true

            PixelPicture {
                x: Math.round((parent.width - width) / 2 * cards.ratio) / cards.ratio
                y: x
                cell: cards.p
                opacity: 1 - cover.opacity
                picture: ["..#######", "..#######", "..#.....#", "..#.....#", "..#.....#", ".##....##", "###...###", "###...###", ".#.....#."]
            }
            Image {
                id: cover

                property real there: status === Image.Ready ? 1 : 0

                anchors.fill: parent
                asynchronous: true
                cache: false
                fillMode: Image.PreserveAspectCrop
                // Large ones are made small while they are read
                sourceSize.height: Math.ceil(height * cards.ratio)
                source: playing.now.cover ?? ""
                opacity: there * playing.told

                Behavior on there {
                    NumberAnimation {
                        duration: 140
                    }
                }
            }
        }
        Caption {
            x: 26 * cards.p
            y: 7 * cards.p
            width: 78 * cards.p - x
            elide: Text.ElideRight
            color: App.ink
            opacity: playing.told
            text: playing.now.title
        }
        Caption {
            x: 26 * cards.p
            y: 14 * cards.p
            width: 78 * cards.p - x
            elide: Text.ElideRight
            font.weight: Font.Normal
            opacity: playing.told
            text: playing.now.artist ?? ""
        }
        Item {
            y: 24 * cards.p
            width: parent.width
            height: 9 * cards.p
            enabled: playing.length > 0 && !playing.live
            opacity: enabled ? 1 : 0

            Behavior on opacity {
                NumberAnimation {
                    duration: 140
                }
            }
            Moment {
                x: 5 * cards.p
                width: total.implicitWidth
                text: playing.written(place.held >= 0 ? place.held * playing.lasts : playing.position)
            }
            Track {
                id: place

                x: 6 * cards.p + total.implicitWidth
                width: total.x - cards.p - x
                name: App.words.track_place
                value: playing.position / playing.lasts
                onChosen: value => playing.pressed("seek", value * playing.lasts)
            }
            Moment {
                id: total

                x: 78 * cards.p - implicitWidth
                text: playing.written(playing.lasts)
            }
        }
        // A stream that goes on has no end to show
        Item {
            y: 24 * cards.p
            height: 9 * cards.p
            opacity: playing.live ? 1 : 0

            Behavior on opacity {
                NumberAnimation {
                    duration: 140
                }
            }
            Rectangle {
                x: 5 * cards.p
                y: 3 * cards.p
                width: 3 * cards.p
                height: width
                color: App.bar
            }
            Moment {
                x: 10 * cards.p
                text: App.words.live
            }
        }
        Row {
            x: 3 * cards.p
            y: parent.height - 13 * cards.p

            move: Transition {
                NumberAnimation {
                    property: "x"
                    duration: 140
                }
            }

            Sign {
                visible: playing.now.goesBack ?? false
                name: App.words.previous
                picture: ["##......#", "##....###", "##...####", "##.######", "#########", "##.######", "##...####", "##....###", "##......#"]
                onClicked: playing.pressed("previous", 0)
            }
            Sign {
                visible: playing.length > 0
                name: App.words.ten_back
                picture: ["...........", ".....#..##.", "....##.#..#", ".....#.#..#", "###..#.#..#", ".....#.#..#", ".....#.#..#", ".....#..##.", "..........."]
                onClicked: playing.pressed("back", 0)
            }
            Sign {
                visible: playing.now.holds ?? false
                name: playing.paused ? App.words.resume : App.words.pause
                picture: playing.paused ? ["#......", "###....", "####...", "######.", "#######", "######.", "####...", "###....", "#......"] : ["###.###", "###.###", "###.###", "###.###", "###.###", "###.###", "###.###", "###.###", "###.###"]
                onClicked: playing.pressed("hold", 0)
            }
            Sign {
                visible: opacity > 0
                enabled: playing.length > 0 && !playing.live
                opacity: enabled ? 1 : 0

                Behavior on opacity {
                    NumberAnimation {
                        duration: 140
                    }
                }
                name: App.words.ten_ahead
                picture: ["...........", ".....#..##.", "....##.#..#", ".#...#.#..#", "###..#.#..#", ".#...#.#..#", ".....#.#..#", ".....#..##.", "..........."]
                onClicked: playing.pressed("ahead", 0)
            }
            Sign {
                visible: playing.now.skips ?? false
                name: App.words.next
                picture: ["#......##", "###....##", "####...##", "######.##", "#########", "######.##", "####...##", "###....##", "#......##"]
                onClicked: playing.pressed("next", 0)
            }
        }
        Item {
            y: parent.height - 13 * cards.p
            width: parent.width
            height: 10 * cards.p
            // Most can only be changed while something plays
            enabled: playing.now.audible ?? false
            opacity: enabled ? 1 : (playing.now.volume ?? -1) >= 0 ? 0.35 : 0

            Behavior on opacity {
                NumberAnimation {
                    duration: 140
                }
            }
            Sign {
                x: 50 * cards.p
                name: playing.now.muted ? App.words.unmute : App.words.mute
                picture: playing.now.muted ? ["....#....", "...##....", "####.....", "#####.#.#", "#####..#.", "#####.#.#", "####.....", "...##....", "....#...."] : ["....#....", "...##..#.", "####....#", "#####.#.#", "#####.#.#", "#####.#.#", "####....#", "...##..#.", "....#...."]
                onClicked: playing.pressed("mute", playing.now.muted ? 0 : 1)
            }
            Track {
                x: 59 * cards.p
                y: cards.p
                width: 19 * cards.p
                live: true
                name: App.words.volume
                opacity: playing.now.muted ? 0.35 : 1
                value: Math.max(0, playing.now.volume ?? 0) / 100
                onChosen: value => playing.pressed("volume", value * 100)
                onWheel: wheel => step(wheel.angleDelta.y > 0 ? 0.05 : -0.05)

                Behavior on opacity {
                    NumberAnimation {
                        duration: 140
                    }
                }
            }
        }
    }

    component Moment: Caption {
        height: 9 * cards.p
        font.pixelSize: 12
        font.weight: Font.Normal
        font.features: ({
                "tnum": 1
            })
    }

    /// A bar to pull or click on, from 0 to 1.
    component Track: MouseArea {
        id: track

        required property string name
        required property real value
        /// Tells every step on the way, not only the last one.
        property bool live: false
        /// What the user wants, until the player has done it.
        property real held: -1
        readonly property real shown: held >= 0 ? held : value
        signal chosen(real value)

        function pull() {
            held = Math.min(1, Math.max(0, (mouseX - cards.p) / (width - 2 * cards.p)));
        }
        function step(by) {
            held = Math.min(1, Math.max(0, shown + by));
            chosen(held);
            settled.restart();
        }

        height: 9 * cards.p
        hoverEnabled: true
        preventStealing: true
        cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
        onPressed: {
            settled.stop();
            pull();
        }
        onPositionChanged: {
            if (!pressed)
                return;
            pull();
            if (live && !pace.running)
                pace.start();
        }
        onReleased: {
            pace.stop();
            chosen(held);
            settled.restart();
        }
        onCanceled: held = -1

        Accessible.role: Accessible.Slider
        Accessible.name: name
        Accessible.onIncreaseAction: step(0.05)
        Accessible.onDecreaseAction: step(-0.05)

        Timer {
            id: pace

            interval: 80
            onTriggered: track.chosen(track.held)
        }
        Timer {
            id: settled

            interval: 700
            onTriggered: track.held = -1
        }
        Rectangle {
            id: groove

            x: cards.p
            y: 4 * cards.p
            width: track.width - 2 * cards.p
            height: cards.p
            color: App.empty

            Rectangle {
                width: knob.x
                height: parent.height
                color: App.bar
            }
            Rectangle {
                id: knob

                x: cards.whole(track.shown * (groove.width - width))
                y: -cards.p
                width: 2 * cards.p
                height: 3 * cards.p
                color: track.containsMouse || track.pressed ? App.ink : App.bar
            }
        }
    }

    Repeater {
        id: hanging

        model: shown

        Item {
            id: one

            required property int index
            required property string card
            required property bool over
            required property real tall
            required property real room
            required property bool apps
            required property int late
            /// Keeps the last it knew while it leaves.
            property var now: ({
                    kind: "countdown",
                    state: "running",
                    title: "",
                    clock: "",
                    tenths: "",
                    rest: 0,
                    note: "",
                    rows: null,
                    measured: false,
                    more: ""
                })
            readonly property var fresh: cards.all.find(other => other.id === card)
            onFreshChanged: renew()
            onNowChanged: if (now.measured) sort()
            Component.onCompleted: {
                if (fresh)
                    now = fresh;
                arriving.start();
            }

            readonly property bool music: card === "music"
            readonly property bool ringing: now.state === "ringing"
            readonly property bool removed: now.state === "removed"
            readonly property bool paused: now.state === "paused"
            readonly property bool counts: ["countdown", "focus"].includes(now.kind) && !ringing && !removed
            readonly property bool usable: !over && hang > 0.9 && cards.open
            /// The first of a column beside the panel hangs on its side, all others on what is above.
            readonly property bool sideways: cards.beside && (apps ? !cards.fitsBelow(room) : index % 2 === 0)
            readonly property point home: cards.spot(index)
            /// What it hangs on. Nothing if that is the panel.
            readonly property Item holder: {
                const above = !sideways ? (cards.beside && apps ? -1 : index - 1) : apps ? 2 * Math.ceil(index / 2) - 2 : index - 2;
                return above >= 0 && above < shown.count ? hanging.itemAt(above) : null;
            }
            /// Where the cords end there right now: its side or its lower edge. Something on its way
            /// behind the panel does not hold anything any more.
            readonly property real hook: sideways ? Math.min(cards.board.x, holder?.x ?? cards.board.x) : Math.max(cards.beside && holder ? 0 : cards.board.y + cards.board.height, holder ? holder.y + holder.height : 0)
            property real homeX: home.x
            property real homeY: home.y
            /// 0 is behind what it hangs on, 1 is where it belongs. Falls a little too far first.
            property real hang: 0
            property real sway: 0

            /// Follows its rows, so that they are seen to change places.
            property real grown: tall

            Behavior on grown {
                enabled: one.hang > 0
                NumberAnimation {
                    duration: 250
                    easing.type: Easing.InOutQuad
                }
            }

            function press(button) {
                cards.pet.pressTimer(card, button);
            }

            /// What is new while it turns has to wait until it has.
            function renew() {
                if (!fresh || turning.running || changing.running)
                    return;
                if (fresh.measured && now.measured && fresh.kind !== now.kind)
                    turning.start();
                else if (music && now.kind === "music" && (fresh.title !== now.title || fresh.artist !== now.artist || fresh.cover !== now.cover))
                    changing.start();
                else
                    now = fresh;
            }

            ListModel {
                id: users
            }

            function sort() {
                now.rows.forEach((row, place) => {
                    let from = place;
                    while (from < users.count && users.get(from).name !== row.name)
                        from++;
                    if (from === users.count)
                        users.insert(place, row);
                    else if (from !== place)
                        users.move(from, place, 1);
                    users.set(place, row);
                });
                if (users.count > now.rows.length)
                    users.remove(now.rows.length, users.count - now.rows.length);
            }

            /// The words of a track, which fade when another one starts.
            property real told: 1

            SequentialAnimation {
                id: changing

                onFinished: one.renew()

                NumberAnimation {
                    target: one
                    property: "told"
                    to: 0
                    duration: 120
                }
                ScriptAction {
                    script: if (one.fresh) one.now = one.fresh
                }
                NumberAnimation {
                    target: one
                    property: "told"
                    to: 1
                    duration: 140
                }
            }

            // From the CPU to the memory or back
            SequentialAnimation {
                id: turning

                onFinished: one.renew()

                NumberAnimation {
                    target: inside
                    property: "opacity"
                    to: 0
                    duration: 120
                }
                ScriptAction {
                    script: {
                        users.clear();
                        if (one.fresh)
                            one.now = one.fresh;
                    }
                }
                NumberAnimation {
                    target: inside
                    property: "opacity"
                    to: 1
                    duration: 140
                }
            }

            // The upper ones cover the lower ones that come out behind them
            z: apps && sideways && cards.whole(home.x) === cards.p ? 1 : -index
            width: cards.wide
            height: cards.whole(grown)
            x: cards.whole(homeX + (sideways ? (1 - hang) * (cards.wide + cards.gap) : 0) + sway * cards.p)
            y: cards.whole(homeY - (sideways ? 0 : (1 - hang) * (grown + cards.gap)))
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

            // Apps can be taller than what they come out from behind of, and must not show above it
            Item {
                id: curtain

                readonly property real rail: one.sideways ? -4 * cards.p : one.hook - cards.p - one.y

                // One that is out already slides to its new place in full
                clip: one.apps && one.hang !== 1
                x: -4 * cards.p
                y: rail
                width: (one.sideways ? one.hook + cards.p - one.x : cards.wide + 4 * cards.p) + 4 * cards.p
                height: Math.max(0, one.height + 4 * cards.p - rail)

                Item {
                    x: -curtain.x
                    y: -curtain.y
                    width: one.width
                    height: one.height

                    // The cords, in steps of whole pixels
                    Repeater {
                        model: 2
                        Item {
                            id: cord

                            required property int index
                            readonly property real reach: one.sideways ? one.hook - one.x - cards.wide : one.y - one.hook
                            readonly property int steps: Math.max(0, Math.round(reach / cards.p) + 2)
                            /// Where it leaves the card, along the side.
                            readonly property real knot: one.sideways ? cards.board.y - one.home.y + (5 + index * 11) * cards.p : (10 + index * 62) * cards.p
                            /// While the cards change places, the end can miss what it hangs on. It must never dangle.
                            readonly property bool tied: {
                                if (reach < 0)
                                    return false;
                                if (!one.holder)
                                    return true;
                                const end = knot + (one.sideways ? one.y - one.holder.y : one.x - one.holder.x);
                                return end >= 2 * cards.p && end <= (one.sideways ? one.holder.height : cards.wide) - 3 * cards.p;
                            }

                            visible: tied
                            onTiedChanged: if (tied) tying.restart()

                            NumberAnimation {
                                id: tying

                                target: cord
                                property: "opacity"
                                from: 0
                                to: 1
                                duration: 120
                            }

                            Repeater {
                                model: cord.steps
                                Rectangle {
                                    required property int index
                                    /// From the card to what it hangs on.
                                    readonly property real part: index / Math.max(1, cord.steps - 1)

                                    x: one.sideways ? cards.wide + (index - 1) * cards.p : cord.knot - cards.whole(one.sway * cards.p * part)
                                    y: one.sideways ? cord.knot : -index * cards.p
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
                        rim: one.ringing ? Qt.tint(App.bar, Qt.alpha(App.ring, 0.275 * (1 - Math.cos(rocking.time)))) : App.line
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
                                    "focus": [".........", "###...###", "#..#.#..#", "#oo.#.oo#", "#...#...#", "#oo.#.oo#", "#...#...#", "###.#.###", "...###..."],
                                    "alarm": ["....#....", "..#####..", ".#######.", ".#######.", ".#######.", ".#######.", "#########", "....o....", "....o...."],
                                    "open": ["#########", "#.......#", "#########", "#.......#", "#.......#", "#.......#", "#.......#", "#.......#", "#########"],
                                    "which": ["#########", "#.......#", "#########", "#.......#", "#.......#", "#.......#", "#.......#", "#.......#", "#########"],
                                    "sources": ["#########", "#.......#", "#########", "#.......#", "#.......#", "#.......#", "#.......#", "#.......#", "#########"],
                                    "cpu": ["......###", "......#.#", "...####.#", "...#..#.#", "...#..#.#", "####..#.#", "#..#..#.#", "#..#..#.#", "#########"],
                                    "ram": ["......###", "......#.#", "...####.#", "...#..#.#", "...#..#.#", "####..#.#", "#..#..#.#", "#..#..#.#", "#########"],
                                    "gpu": ["......###", "......#.#", "...####.#", "...#..#.#", "...#..#.#", "####..#.#", "#..#..#.#", "#..#..#.#", "#########"],
                                    "igpu": ["......###", "......#.#", "...####.#", "...#..#.#", "...#..#.#", "####..#.#", "#..#..#.#", "#..#..#.#", "#########"],
                                    "stopwatch": ["...###...", "....#..#.", "..#####..", ".#..o..#.", "#...o...#", "#...oo..#", "#.......#", ".#.....#.", "..#####.."]
                                })[one.now.kind] ?? ["."]
                        }
                        Caption {
                            x: icon.x + icon.width + 2 * cards.p
                            y: 3 * cards.p + Math.round((9 * cards.fine - height) / 2)
                            width: (one.ringing ? 79 : 63) * cards.p - x
                            visible: !one.music
                            elide: Text.ElideRight
                            opacity: one.now.measured ? inside.opacity : 1
                            text: one.now.title
                        }
                        Sign {
                            visible: !one.music && !one.apps && !one.ringing && !one.removed && one.now.kind !== "alarm"
                            x: 63 * cards.p
                            name: one.paused ? App.words.resume : App.words.pause
                            picture: one.paused ? ["#......", "###....", "####...", "######.", "#######", "######.", "####...", "###....", "#......"] : ["###.###", "###.###", "###.###", "###.###", "###.###", "###.###", "###.###", "###.###", "###.###"]
                            onClicked: one.press("hold")
                        }
                        Sign {
                            visible: !one.ringing && !one.removed && !one.music
                            x: 72 * cards.p
                            name: one.apps ? App.words.close : App.words.delete
                            picture: ["##.....##", "###...###", ".###.###.", "..#####..", "...###...", "..#####..", ".###.###.", "###...###", "##.....##"]
                            onClicked: one.apps ? cards.pet.pressApp(-1) : one.press("remove")
                        }
                        Loader {
                            anchors.fill: parent
                            active: one.music
                            sourceComponent: Playing {
                                now: one.now
                                told: one.told
                                shown: cards.open && !one.over
                                onPressed: (name, value) => cards.pet.pressMusic(name, value)
                            }
                        }
                        ListView {
                            id: inside

                            visible: one.now.measured ?? false
                            x: 3 * cards.p
                            y: 11 * cards.p
                            width: 77 * cards.p
                            height: Math.max(0, one.height - 14 * cards.p)
                            clip: true
                            interactive: false
                            model: users
                            move: Transition {
                                NumberAnimation {
                                    property: "y"
                                    duration: 250
                                    easing.type: Easing.InOutQuad
                                }
                            }
                            // One that was still fading in when it had to move must not stay pale
                            displaced: Transition {
                                NumberAnimation {
                                    property: "y"
                                    duration: 250
                                    easing.type: Easing.InOutQuad
                                }
                                NumberAnimation {
                                    property: "opacity"
                                    to: 1
                                    duration: 200
                                }
                            }
                            add: Transition {
                                enabled: !turning.running
                                NumberAnimation {
                                    property: "opacity"
                                    from: 0
                                    to: 1
                                    duration: 200
                                }
                            }
                            remove: Transition {
                                enabled: !turning.running
                                NumberAnimation {
                                    property: "opacity"
                                    to: 0
                                    duration: 200
                                }
                            }

                            delegate: Item {
                                id: user

                                required property string name
                                required property string picture
                                required property string amount
                                required property real share

                                width: 77 * cards.p
                                height: 8 * cards.p

                                Accessible.role: Accessible.StaticText
                                Accessible.name: name + " " + amount

                                Rectangle {
                                    property real part: user.share

                                    y: cards.p
                                    width: Math.max(cards.p, cards.whole(parent.width * part / 100))
                                    height: 6 * cards.p
                                    color: App.empty
                                    opacity: 0.75

                                    Behavior on part {
                                        NumberAnimation {
                                            duration: 250
                                            easing.type: Easing.InOutQuad
                                        }
                                    }
                                }
                                Image {
                                    x: 2 * cards.p
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: 18
                                    height: 18
                                    source: user.picture
                                }
                                PixelPicture {
                                    visible: user.picture === ""
                                    x: 2 * cards.p + Math.round((18 - width) / 2 * cards.ratio) / cards.ratio
                                    y: Math.round((parent.height - height) / 2 * cards.ratio) / cards.ratio
                                    cell: cards.fine
                                    picture: ["...###...", ".#.###.#.", ".#######.", "###...###", "###...###", "###...###", ".#######.", ".#.###.#.", "...###..."]
                                }
                                Caption {
                                    x: 2 * cards.p + 26
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: much.x - x - 2 * cards.p
                                    elide: Text.ElideRight
                                    color: App.ink
                                    text: user.name
                                }
                                Caption {
                                    id: much

                                    anchors.right: parent.right
                                    anchors.rightMargin: 2 * cards.p
                                    anchors.verticalCenter: parent.verticalCenter
                                    color: App.ink
                                    font.features: ({
                                            "tnum": 1
                                        })
                                    text: user.amount
                                }
                            }
                        }
                        Repeater {
                            model: one.now.measured ? [] : one.now.rows ?? []

                            MouseArea {
                                id: app

                                required property var modelData
                                required property int index

                                x: 3 * cards.p
                                y: (11 + index * 8) * cards.p
                                width: 77 * cards.p
                                height: 8 * cards.p
                                enabled: modelData.usable
                                hoverEnabled: true
                                cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                                onClicked: cards.pet.pressApp(index)

                                Accessible.role: enabled ? Accessible.Button : Accessible.StaticText
                                Accessible.name: modelData.name
                                Accessible.onPressAction: if (enabled) clicked(null)

                                Rectangle {
                                    anchors.fill: parent
                                    color: App.bar
                                    opacity: app.pressed ? 0.35 : app.containsMouse ? 0.18 : 0

                                    Behavior on opacity {
                                        NumberAnimation {
                                            duration: 120
                                        }
                                    }
                                }
                                Image {
                                    x: 2 * cards.p
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: 18
                                    height: 18
                                    source: app.modelData.picture
                                }
                                Caption {
                                    x: 2 * cards.p + 26
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: parent.width - x - 2 * cards.p
                                    elide: Text.ElideRight
                                    color: App.ink
                                    text: app.modelData.name
                                }
                            }
                        }
                        Caption {
                            id: note

                            readonly property string wanted: one.now.more ?? ""
                            property real seen: 1

                            onWantedChanged: noting.restart()

                            SequentialAnimation {
                                id: noting

                                NumberAnimation {
                                    target: note
                                    property: "seen"
                                    to: 0
                                    duration: note.text === "" || turning.running ? 0 : 120
                                }
                                ScriptAction {
                                    script: note.text = note.wanted
                                }
                                NumberAnimation {
                                    target: note
                                    property: "seen"
                                    to: 1
                                    duration: 140
                                }
                            }

                            visible: one.apps && text !== ""
                            x: 5 * cards.p + 26
                            y: (11 + 8 * (one.now.rows?.length ?? 0)) * cards.p
                            opacity: seen * (one.now.measured ? inside.opacity : 1)
                            font.weight: Font.Normal

                            // Together with the rows above
                            Behavior on y {
                                enabled: (one.now.measured ?? false) && !turning.running
                                NumberAnimation {
                                    duration: 250
                                    easing.type: Easing.InOutQuad
                                }
                            }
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

                            visible: one.counts && from + width < buttons.x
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
                                visible: one.counts
                                text: one.now.kind === "focus" ? App.words.snooze : App.words.add_minute
                                onPushed: one.press("more")
                            }
                            Pill {
                                visible: one.now.kind === "stopwatch" && one.now.state === "running"
                                text: App.words.lap
                                onPushed: one.press("lap")
                            }
                            Pill {
                                visible: one.ringing
                                text: one.now.kind === "focus" ? App.words.focus_more : App.words.snooze
                                onPushed: one.press("snooze")
                            }
                            Pill {
                                visible: one.ringing
                                text: one.now.pauses ? App.words.focus_break : App.words.done
                                strong: true
                                onPushed: one.press("done")
                            }
                        }
                    }
                }
            }
        }
    }
}
