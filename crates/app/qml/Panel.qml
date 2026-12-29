import QtQuick
import dev.peekoro.app

// The board Peeko stands on, with the readings and all else there is to look at or to press.
// What Peeko says is in Speech.qml. Built from sprite-sized pixels.
Item {
    id: panel

    required property PetView pet
    readonly property real p: pet.pixel
    /// For small pictures, still whole pixels on the screen.
    readonly property real fine: Math.round(p * Screen.devicePixelRatio * 2 / 3) / Screen.devicePixelRatio
    readonly property var words: App.words
    readonly property color fill: App.fill
    readonly property color line: App.line
    readonly property color ink: App.ink
    readonly property color soft: App.soft
    readonly property color empty: App.empty
    readonly property color bar: App.bar
    readonly property color alarm: App.alarm

    width: 111 * p
    height: Math.ceil(tall / p) * p

    /// The user wants a section of the window.
    signal wanted(string section)
    /// The user wants to talk, or no longer.
    signal chatPushed
    property bool chatting: false

    /// Takes what is typed for a dial, because this window never has the keyboard.
    required property TextInput digits
    /// The dial whose number is being typed.
    property string entering: ""

    function enter(dial) {
        settle();
        digits.text = "";
        entering = dial;
    }
    /// Without what was typed.
    function leave() {
        entering = "";
    }
    /// With it.
    function settle() {
        const dial = entering;
        entering = "";
        if (dial !== "" && digits.text !== "")
            pet.enterDial(dial, digits.text);
    }
    /// A time of day goes on by itself once a number cannot become longer: 745 is 07:45.
    function typed() {
        const text = digits.text;
        if (entering === "hour") {
            if (text.endsWith(":") || text.length > 1 || text > "2") {
                digits.text = text.replace(":", "");
                enter("minute");
            }
        } else if (entering === "minute" && (text.length > 1 || text > "5"))
            settle();
    }

    /// The height it has or is about to have.
    readonly property real goal: Math.ceil(content.room / p) * p
    /// Turns to the page it opens with next time. The last one is never the weather, which is the
    /// tallest, unless the user wants that.
    function turnBack() {
        if (visible || pet.held)
            return;
        if (pet.opensWith !== "")
            pages.wanted = pet.opensWith;
        else if (pages.wanted === "weather")
            pages.wanted = "computer";
    }

    Component.onCompleted: turnBack()
    onVisibleChanged: {
        turnBack();
        if (visible && pages.current === "agents")
            pet.lookAtAgents();
    }

    property real tall: content.room
    /// Fully there. What changes from now on is seen.
    readonly property bool open: opacity === 1 && content.opacity === 1
    /// What is on show. Follows the pet through a short fade, never at once.
    property bool settingsShown: false
    Behavior on tall {
        // Qt lays the rows out only once the bubble is visible. It opens at its size, not growing.
        enabled: panel.opacity === 1
        NumberAnimation {
            duration: 160
            easing.type: Easing.InOutQuad
        }
    }
    Connections {
        target: panel.pet
        function onTalkingChanged() {
            panel.settle();
        }
        function onOpensWithChanged() {
            panel.turnBack();
        }
        function onSettingsOpenChanged() {
            turning.restart();
        }
        function onLanguageChosen() {
            turning.restart();
        }
    }
    SequentialAnimation {
        id: turning

        NumberAnimation {
            target: content
            property: "opacity"
            to: 0
            duration: 90
        }
        ScriptAction {
            script: {
                panel.pet.speak();
                panel.settingsShown = panel.pet.settingsOpen;
            }
        }
        PauseAnimation {
            duration: 120
        }
        NumberAnimation {
            target: content
            property: "opacity"
            to: 1
            duration: 90
        }
    }

    component Label: Text {
        color: panel.ink
        font.pixelSize: 13
        font.features: ({
                "tnum": 1
            })
    }

    component Reading: Row {
        id: reading

        required property string name
        required property int value
        property int temperature: -1
        property bool alarming: false
        property string instead: ""
        /// Stands where the temperature would.
        property string note: temperature >= 0 ? temperature + "°C" : ""
        /// Longer ones than a temperature need smaller letters.
        property int noteSize: 13
        /// What a click shows who uses the most of. Nothing if there is nothing to show.
        property string part: ""
        readonly property bool pressable: part !== "" && panel.pet.measures
        readonly property bool lit: pressable && (over.containsMouse || panel.pet.watched === part)

        visible: value >= 0 || instead !== ""
        spacing: 8
        height: 17

        Label {
            width: 50
            text: reading.name
            elide: Text.ElideRight
            color: reading.lit ? panel.bar : panel.soft
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter

            Accessible.role: reading.pressable ? Accessible.Button : Accessible.StaticText
            Accessible.name: text
            Accessible.onPressAction: if (reading.pressable) panel.pet.watch(reading.part)

            Behavior on color {
                enabled: App.settled
                ColorAnimation {
                    duration: 120
                }
            }
            MouseArea {
                id: over

                // The whole row, up to the ones above and below
                y: -parent.y - 2
                width: 299
                height: reading.height + 5
                enabled: reading.pressable && panel.pet.talking
                hoverEnabled: true
                cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                onClicked: panel.pet.watch(reading.part)
            }
        }
        Row {
            spacing: 3
            anchors.verticalCenter: parent.verticalCenter
            Repeater {
                id: blocks

                model: 17
                Rectangle {
                    required property int index

                    width: 6
                    height: 9
                    // Something is never shown as nothing
                    color: index >= Math.max(reading.value > 0 ? 1 : 0, Math.round(reading.value * blocks.count / 100)) ? panel.empty : reading.alarming ? panel.alarm : panel.bar
                }
            }
        }
        Label {
            // A word needs more room than a number, and there is no temperature next to it
            width: reading.instead !== "" ? 84 : 38
            horizontalAlignment: Text.AlignRight
            text: reading.instead || panel.words.percent.arg(reading.value)
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Label {
            visible: reading.instead === ""
            width: 38
            horizontalAlignment: Text.AlignRight
            text: reading.note
            font.pixelSize: reading.noteSize
            color: reading.alarming ? panel.alarm : panel.soft
            font.weight: reading.alarming ? Font.DemiBold : Font.Normal
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    /// What has no most, so a bar would have to make one up. Stands in the same columns as a
    /// `Reading`: its name, something as wide as the bar, a number and a unit.
    component Plain: Item {
        id: plain

        required property string name
        property string number: ""
        property string unit: ""
        default property alias picture: place.data

        width: 299
        height: 17

        Label {
            width: 50
            text: plain.name
            elide: Text.ElideRight
            color: panel.soft
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Item {
            id: place

            x: 58
            width: 150
            height: parent.height
        }
        Label {
            // Ends where the percent do
            x: 254 - width
            text: plain.number
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Label {
            anchors.right: parent.right
            text: plain.unit
            color: panel.soft
            anchors.verticalCenter: parent.verticalCenter
        }
    }
    /// Turns as long as the real one does, and faster when that does. Three blades without a bend:
    /// four bent ones look like a swastika in some of the pictures.
    component Fan: PixelPicture {
        id: rotor

        /// Turns per minute.
        required property real speed
        /// A third of a turn, clockwise.
        readonly property var turn: [["...###...", "...###...", "...###...", "....#....", ".#######.", "####.####", "####.####", ".##...##.", "........."],
            [".....##..", "....####.", "....####.", "###.###..", "#####....", "###.###..", "....####.", "....####.", ".....##.."],
            [".........", ".##...##.", "####.####", "####.####", ".#######.", "....#....", "...###...", "...###...", "...###..."],
            ["..##.....", ".####....", ".####....", "..###.###", "....#####", "..###.###", ".####....", ".####....", "..##....."]]
        property real turned: 0

        cell: panel.fine
        picture: turn[Math.floor(turned)]
        tint: speed > 0 ? panel.bar : panel.soft

        Behavior on tint {
            enabled: App.settled
            ColorAnimation {
                duration: 120
            }
        }
        Connections {
            target: spin
            function onTriggered() {
                rotor.turned = (rotor.turned + spin.pace * Math.min(1, rotor.speed / 5000)) % rotor.turn.length;
            }
        }
    }
    // One for all fans, or each would have the panel drawn anew at another time. Far slower than the
    // real ones, which nobody could see turning.
    Timer {
        id: spin

        /// They run down once Peeko sleeps and nobody is there, and up again.
        property real pace: 1

        interval: 120
        repeat: true
        running: panel.open && pages.current === "computer" && panel.pet.fans.some(speed => speed !== "0") && (pace > 0 || !panel.pet.atRest)
        onTriggered: pace = Math.max(0, Math.min(1, pace + (panel.pet.atRest ? -0.06 : 0.12)))
    }
    /// One way of the network, with its last seconds on the grid of the bars.
    component Way: Plain {
        id: way

        required property int index
        /// Out of a tray or into it, next to the name.
        required property var sign
        readonly property var parts: (panel.pet.network[index] ?? "\t\t").split("\t")

        number: parts[1]
        unit: parts[2]

        PixelPicture {
            // Ends where the names do
            x: -8 - width
            anchors.verticalCenter: parent.verticalCenter
            cell: panel.fine
            picture: way.sign
            tint: panel.soft
        }
        Repeater {
            id: seconds

            model: 17
            Item {
                id: second

                required property int index
                /// The newest is on the right.
                readonly property int level: Number(way.parts[0][index - seconds.count + way.parts[0].length] ?? 0)

                x: index * 9
                y: 4
                width: 6
                height: 9

                Rectangle {
                    anchors.fill: parent
                    color: panel.empty
                }
                Rectangle {
                    y: 9 - height
                    width: 6
                    height: second.level * 3
                    color: second.index === seconds.count - 1 ? panel.bar : Qt.tint(panel.fill, Qt.alpha(panel.bar, 0.45))
                }
            }
        }
    }

    component PixelButton: MouseArea {
        id: button

        required property string name
        required property var picture
        property real cell: panel.p
        property real pictureX: 0
        property real pictureY: 0
        property bool lit: false
        /// Its colour below the pointer.
        property color pointed: panel.bar
        signal pushed

        hoverEnabled: true
        enabled: panel.pet.talking
        cursorShape: Qt.PointingHandCursor
        onClicked: pushed()

        Accessible.role: Accessible.Button
        Accessible.name: name
        Accessible.onPressAction: pushed()

        PixelPicture {
            x: button.pictureX * panel.p
            y: button.pictureY * panel.p
            picture: button.picture
            cell: button.cell
            tint: button.lit ? panel.bar : button.containsMouse ? button.pointed : panel.soft
        }
    }

    component Track: Stepped {
        id: track

        required property bool on

        width: 11 * panel.p
        height: 5 * panel.p
        step: panel.p
        thick: panel.p
        tint: on ? panel.bar : panel.empty

        Behavior on tint {
            enabled: App.settled
            ColorAnimation {
                duration: 120
            }
        }
        Rectangle {
            x: (track.on ? 7 : 1) * panel.p
            y: panel.p
            width: 3 * panel.p
            height: width
            color: track.on ? panel.fill : panel.soft

            Behavior on x {
                NumberAnimation {
                    duration: 120
                }
            }
        }
    }

    /// A setting that is changed often enough to have a place here.
    component Quick: Row {
        id: quick

        required property string key
        property Option option: Option {
            key: quick.key
        }
        property bool toggles: false
        height: 21

        function step(up) {
            panel.pet.stepSetting(option.index, up);
        }

        Label {
            width: 140
            text: quick.option.name
            color: panel.soft
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        MouseArea {
            visible: quick.toggles
            width: 159
            height: parent.height
            enabled: panel.pet.talking
            cursorShape: Qt.PointingHandCursor
            onClicked: quick.step(true)

            Accessible.role: Accessible.CheckBox
            Accessible.name: quick.option.name
            Accessible.checked: quick.option.chosen === 1
            Accessible.onPressAction: quick.step(true)

            Track {
                anchors.centerIn: parent
                on: quick.option.chosen === 1
            }
        }
        Arrow {
            visible: !quick.toggles
            what: quick.option.name
            up: false
            onStepped: quick.step(false)
        }
        Label {
            visible: !quick.toggles
            width: 103
            height: parent.height
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
            text: panel.pet.settingValues[quick.option.index]
            font.weight: Font.DemiBold
        }
        Arrow {
            visible: !quick.toggles
            what: quick.option.name
            up: true
            onStepped: quick.step(true)
        }
    }

    component Arrow: PixelButton {
        id: arrow

        /// What it changes.
        required property string what
        required property bool up
        /// `held` while it stays down.
        signal stepped(bool held)

        width: 28
        height: 21
        anchors.verticalCenter: parent.verticalCenter
        name: what + (up ? ": next" : ": previous")
        picture: up ? ["#..", ".#.", "..#", ".#.", "#.."] : ["..#", ".#.", "#..", ".#.", "..#"]
        pictureX: 3
        pictureY: 1
        onPushed: if (!repeating.used)
            stepped(false)
        onPressed: repeating.used = false

        Timer {
            id: repeating

            /// Has already changed the value during this press.
            property bool used: false
            interval: used ? 90 : 400
            repeat: true
            running: arrow.pressed
            onTriggered: {
                used = true;
                arrow.stepped(true);
            }
        }
    }

    /// A value of the tools between two arrows. The wheel turns it too.
    component Dial: MouseArea {
        id: dial

        required property string dial
        required property string what
        required property string value
        /// Stands behind a number while it is typed.
        property string unit: ""
        /// For the value, and for each arrow.
        property real room: 83
        property real reach: 28
        property real wheeled: 0
        readonly property bool entered: panel.entering === dial.dial

        width: room + 2 * reach
        height: 21
        acceptedButtons: Qt.NoButton
        opacity: enabled ? 1 : 0.4
        onWheel: wheel => {
            // A touchpad sends many small ones
            wheeled += wheel.angleDelta.y;
            if (dial.entered)
                panel.leave();
            for (; Math.abs(wheeled) >= 120; wheeled -= 120 * Math.sign(wheeled))
                panel.pet.turnDial(dial.dial, wheeled > 0, false);
        }

        Behavior on opacity {
            NumberAnimation {
                duration: 120
            }
        }
        Arrow {
            width: dial.reach
            pictureX: (dial.reach / panel.p - 3) / 2
            what: dial.what
            up: false
            onStepped: held => panel.pet.turnDial(dial.dial, false, held)
        }
        Stepped {
            x: dial.reach - 1
            width: dial.room + 2
            height: parent.height
            step: panel.fine
            tint: panel.empty
            opacity: dial.entered ? 1 : writing.containsMouse ? 0.5 : 0

            Behavior on opacity {
                NumberAnimation {
                    duration: 120
                }
            }
        }
        Label {
            id: number

            /// What was there stays until the first digit.
            readonly property bool fresh: dial.entered && panel.digits.text !== ""

            x: dial.reach + (dial.room - width) / 2
            height: parent.height
            verticalAlignment: Text.AlignVCenter
            text: fresh ? panel.digits.text : dial.value
            opacity: dial.entered && !fresh ? 0.4 : 1
            font.weight: Font.DemiBold
        }
        Rectangle {
            // Where the next digit goes. It does not blink: that would draw the panel all the time
            x: number.fresh ? number.x + number.width : number.x - width
            y: 4
            width: panel.fine
            height: 13
            visible: dial.entered
            color: panel.bar
        }
        Label {
            x: number.x + number.width + 5
            height: parent.height
            verticalAlignment: Text.AlignVCenter
            visible: number.fresh && !panel.digits.text.includes(":")
            text: dial.unit
            opacity: 0.4
            font.weight: Font.DemiBold
        }
        MouseArea {
            id: writing

            x: dial.reach
            width: dial.room
            height: parent.height
            enabled: panel.pet.talking
            hoverEnabled: true
            cursorShape: Qt.IBeamCursor
            onClicked: panel.enter(dial.dial)

            Accessible.role: Accessible.EditableText
            Accessible.name: dial.what + " " + dial.value
            Accessible.onPressAction: panel.enter(dial.dial)
        }
        Arrow {
            x: dial.reach + dial.room
            width: dial.reach
            pictureX: (dial.reach / panel.p - 3) / 2
            what: dial.what
            up: true
            onStepped: held => panel.pet.turnDial(dial.dial, true, held)
        }
    }

    /// One of the tools: its name, what it is set to, and the button that starts it.
    component Tool: Item {
        id: tool

        required property string name
        /// The words that can stand behind the name, and which one does. A click asks for the next
        /// one. What is in the middle makes room for the longest, and does not move with them.
        property var notes: ({})
        property string note: ""
        /// Stands there if it is none of them.
        property string other: ""
        signal notePushed
        readonly property real squeeze: Math.max(0, Math.ceil(title.width + 5 + Math.max(0, ...Object.values(notes).map(word => letters.advanceWidth(word)))) - 97)
        property string action: panel.words.start
        property bool usable: !panel.pet.timersFull
        default property alias parts: middle.data
        signal pushed

        width: 299
        height: 21

        Label {
            id: title

            height: parent.height
            verticalAlignment: Text.AlignVCenter
            text: tool.name
            color: panel.soft
            font.weight: Font.DemiBold
        }
        Tab {
            x: title.width + 5
            height: parent.height
            visible: text !== ""
            text: tool.notes[tool.note] ?? tool.other
            calm: panel.ink
            font.underline: hovered
            onPushed: tool.notePushed()
        }
        Row {
            id: middle

            // The right end stays below that of the other rows
            x: 95 + (139 - width + tool.squeeze) / 2
        }
        FontMetrics {
            id: letters

            font: title.font
        }
        Pill {
            anchors.right: parent.right
            width: 60
            text: tool.action
            enabled: panel.pet.talking && tool.usable && !resting.running
            opacity: tool.usable ? 1 : 0.4
            onPushed: {
                resting.restart();
                tool.pushed();
            }

            Behavior on opacity {
                NumberAnimation {
                    duration: 120
                }
            }
            // A double click would start two
            Timer {
                id: resting

                interval: 500
            }
        }
    }

    /// The seven days, to pick those on which an alarm comes again.
    component Week: Item {
        id: week

        property bool shown: false

        width: 299
        height: shown ? 22 : 0
        enabled: shown && panel.pet.talking

        // Not the week itself, whose opacity belongs to the column it stands in
        Row {
            id: days

            spacing: 4
            opacity: week.shown ? 1 : 0
            visible: opacity > 0

            Behavior on opacity {
                NumberAnimation {
                    duration: 120
                }
            }
            Repeater {
                model: 7
                Pill {
                    required property int index
                    readonly property bool picked: panel.pet.dials[5].includes(index)

                    // A key ends on a whole pixel of the screen, which may be a little further
                    width: (week.width - 1 - 6 * days.spacing) / 7
                    text: Qt.locale(panel.words.locale).dayName((index + 1) % 7, Locale.ShortFormat)
                    strong: picked
                    onPushed: panel.pet.toggleDay(index)

                    Accessible.role: Accessible.CheckBox
                    Accessible.checked: picked
                }
            }
        }
    }

    /// An alarm that comes again.
    component Again: Item {
        id: again

        required property int index
        required property var words
        readonly property string line: panel.pet.alarms[index] ?? ""
        readonly property bool there: line !== ""
        /// Keeps the last it knew while it fades.
        property var told: ["", "", "", "", ""]
        /// Several days that have no word of their own are too long to be written out.
        readonly property string days: words[told[2]] ?? told[2].split(" ").map((day, _, all) => Qt.locale(panel.words.locale).dayName(Number(day), all.length > 1 ? Locale.ShortFormat : Locale.LongFormat)).join(" ")
        readonly property bool removed: told[3] === "removed"
        readonly property bool on: told[3] === "on"

        onLineChanged: read()
        Component.onCompleted: read()

        function read() {
            // `there` may not have followed yet
            if (line !== "")
                told = line.split("\t");
        }

        width: 299
        height: there ? 21 : 0
        opacity: there ? 1 : 0
        enabled: there && panel.pet.talking

        Behavior on opacity {
            NumberAnimation {
                duration: 120
            }
        }
        Row {
            height: 21
            spacing: 8
            opacity: again.removed ? 0.5 : 1

            Behavior on opacity {
                NumberAnimation {
                    duration: 120
                }
            }
            Label {
                height: parent.height
                verticalAlignment: Text.AlignVCenter
                text: again.told[1]
                color: again.on ? panel.ink : panel.soft
                font.weight: Font.DemiBold

                Behavior on color {
                    enabled: App.settled
                    ColorAnimation {
                        duration: 120
                    }
                }
            }
            Label {
                height: parent.height
                verticalAlignment: Text.AlignVCenter
                text: again.days
                color: panel.soft
                font.weight: Font.DemiBold
            }
            Label {
                // Up to the switch
                width: Math.max(0, 206 - x)
                height: parent.height
                visible: width > 20
                verticalAlignment: Text.AlignVCenter
                text: again.told[4]
                color: panel.soft
                elide: Text.ElideRight
            }
        }
        MouseArea {
            x: 206
            width: 60
            height: 21
            visible: !again.removed
            cursorShape: Qt.PointingHandCursor
            onClicked: panel.pet.pressAlarm(again.told[0], "switch")

            Accessible.role: Accessible.CheckBox
            Accessible.name: [again.told[1], again.days, again.told[4]].join(" ")
            Accessible.checked: again.on
            Accessible.onPressAction: panel.pet.pressAlarm(again.told[0], "switch")

            Track {
                anchors.centerIn: parent
                on: again.on
            }
        }
        PixelButton {
            anchors.right: parent.right
            width: 9 * cell
            height: 21
            visible: !again.removed
            name: panel.words.delete
            cell: panel.fine
            pictureY: (height - 9 * cell) / 2 / panel.p
            picture: ["##.....##", "###...###", ".###.###.", "..#####..", "...###...", "..#####..", ".###.###.", "###...###", "##.....##"]
            onPushed: panel.pet.pressAlarm(again.told[0], "remove")
        }
        Row {
            anchors.right: parent.right
            spacing: 6
            visible: again.removed

            Label {
                height: 21
                verticalAlignment: Text.AlignVCenter
                text: panel.words.deleted
                color: panel.soft
            }
            Pill {
                text: panel.words.undo
                onPushed: panel.pet.pressAlarm(again.told[0], "undo")
            }
        }
    }

    component Clock: Item {
        id: clock

        property date now: new Date()

        width: 299
        height: 9 * panel.p

        Digits {
            id: hands

            anchors.verticalCenter: parent.verticalCenter
            time: Qt.formatTime(clock.now, "HH:mm")
        }
        Label {
            anchors.right: parent.right
            height: parent.height
            verticalAlignment: Text.AlignVCenter
            text: Qt.locale(panel.words.locale).toString(clock.now, panel.words.date)
            color: panel.soft
        }
        // The words only change with the minute, so nothing is drawn in between. After the
        // computer has slept it is right again soon.
        Timer {
            interval: Math.min(5000, 60010 - clock.now.getTime() % 60000)
            repeat: true
            triggeredOnStart: true
            running: panel.visible && pages.current === "tools" && !panel.settingsShown
            onTriggered: clock.now = new Date()
        }
    }

    component Tab: Label {
        id: tab

        /// Its colour while nobody points at it.
        property color calm: panel.soft
        readonly property bool hovered: area.containsMouse
        signal pushed

        color: hovered ? panel.bar : calm
        font.weight: Font.DemiBold
        height: 17
        verticalAlignment: Text.AlignVCenter

        Accessible.role: Accessible.Button
        Accessible.name: text
        Accessible.onPressAction: pushed()

        MouseArea {
            id: area

            anchors.fill: parent
            anchors.margins: -4
            enabled: panel.pet.talking
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: tab.pushed()
        }
    }

    component PageTab: HeadButton {
        id: leaf

        required property string page
        /// Its page has something to show.
        property bool on: true
        readonly property int rank: panel.pet.tabs.indexOf(page)

        // No gaps, or the name would flicker on the way from one to the next
        width: 9 * panel.p
        x: tabs.shown.filter(tab => tab.rank < rank).length * width
        visible: on
        lit: pages.current === page
        // Only the open one has the strong colour
        pointed: panel.ink
        onPushed: pages.wanted = page

        Behavior on x {
            enabled: panel.open
            NumberAnimation {
                duration: 160
                easing.type: Easing.InOutQuad
            }
        }
    }
    component Link: Tab {
        required property string target

        font.pixelSize: 11
        font.weight: Font.Normal
        font.underline: true
        onPushed: Qt.openUrlExternally(target)
        Accessible.role: Accessible.Link
    }

    component Sky: PixelPicture {
        id: heaven

        required property string sky

        picture: ({
                "clear": ["...y...", ".y...y.", "..yyy..", "y.yyy.y", "..yyy..", ".y...y.", "...y..."],
                "night": ["..yyy..", ".yy....", "yy.....", "yy.....", "yy....y", ".yyyyy.", "..yyy.."],
                "cloudy": [".......", "..##...", ".####..", ".#####.", "#######", "#######", "......."],
                "fog": [".......", "#####..", ".......", ".######", ".......", "#####..", "......."],
                "rain": ["..###..", ".#####.", "#######", ".......", "b..b..b", ".......", ".b..b.."],
                "snow": ["..###..", ".#####.", "#######", ".......", ".w...w.", "www.www", ".w...w."],
                "storm": ["..###..", ".#####.", "#######", "...yy..", "..yy...", "...yy..", "...y..."]
            })[sky] ?? ["......."]
        Accessible.role: Accessible.Graphic
        Accessible.name: sky
    }

    /// How likely rain or snow is, with a drop in front of it.
    component Chance: Row {
        id: chance

        required property int percent
        readonly property color shade: percent >= 50 ? App.wet : panel.soft

        spacing: 2

        PixelPicture {
            anchors.verticalCenter: parent.verticalCenter
            // As fine as the screen can show it evenly
            cell: Math.max(1, Math.floor(Screen.devicePixelRatio)) / Screen.devicePixelRatio
            picture: ["..#..", ".###.", ".###.", "#####", "#####", ".###."]
            tint: chance.shade
        }
        Label {
            text: panel.words.percent.arg(chance.percent)
            color: chance.shade
            font.pixelSize: 11
        }
    }

    component Rule: Item {
        width: 299
        height: panel.fine + 4

        Rectangle {
            y: 2
            width: parent.width
            height: panel.fine
            color: panel.empty
        }
    }

    component Outlook: Item {
        width: 299
        height: 48

        Sky {
            id: now

            y: 3
            cell: 2 * panel.p
            sky: panel.pet.sky
        }
        Label {
            id: degrees

            x: 54
            anchors.verticalCenter: now.verticalCenter
            text: panel.pet.outsideTemp + "°"
            font.pixelSize: 38
            font.weight: Font.DemiBold
        }
        Column {
            x: Math.max(114, degrees.x + degrees.width + 12)
            anchors.verticalCenter: now.verticalCenter
            spacing: 1

            Label {
                width: 299 - parent.x
                text: panel.pet.placeName
                elide: Text.ElideRight
                font.weight: Font.DemiBold
            }
            Label {
                width: 299 - parent.x
                text: panel.pet.outside
                elide: Text.ElideRight
                color: panel.soft
            }
        }
    }

    component Hour: Column {
        id: hour

        required property int index
        readonly property var parts: (panel.pet.weatherHours[index] ?? "\t\t\t").split("\t")

        width: 299 / 8
        spacing: 3

        Label {
            anchors.horizontalCenter: parent.horizontalCenter
            text: hour.parts[0]
            color: panel.soft
            font.pixelSize: 11
        }
        Sky {
            anchors.horizontalCenter: parent.horizontalCenter
            cell: panel.fine
            sky: hour.parts[1]
        }
        Label {
            anchors.horizontalCenter: parent.horizontalCenter
            text: hour.parts[2] + "°"
            font.weight: Font.DemiBold
        }
        Chance {
            anchors.horizontalCenter: parent.horizontalCenter
            percent: Number(hour.parts[3])
        }
    }

    component Fact: Item {
        id: fact

        required property int index
        readonly property var parts: (panel.pet.weatherFacts[index] ?? "\t").split("\t")

        width: 143
        height: 17

        Label {
            text: fact.parts[0]
            color: panel.soft
            font.weight: Font.DemiBold
        }
        Label {
            anchors.right: parent.right
            text: fact.parts[1]
        }
    }

    /// The bar shows where its temperatures lie between the coldest and the warmest of the week.
    component Day: Item {
        id: day

        required property int index
        readonly property var parts: (panel.pet.weatherDays[index] ?? "0\t\t-1\t\t\t0\t0").split("\t")

        width: 299
        height: 17

        Label {
            width: 50
            text: day.index === 0 ? panel.words.today : Qt.locale(panel.words.locale).dayName(Number(day.parts[0]), Locale.ShortFormat)
            elide: Text.ElideRight
            color: panel.soft
            font.weight: Font.DemiBold
        }
        Sky {
            x: 54
            anchors.verticalCenter: parent.verticalCenter
            cell: panel.fine
            sky: day.parts[1]
        }
        Chance {
            x: 111 - width
            anchors.verticalCenter: parent.verticalCenter
            visible: percent >= 0
            percent: Number(day.parts[2])
        }
        Label {
            x: 113
            width: 35
            horizontalAlignment: Text.AlignRight
            text: day.parts[3] + "°"
            color: panel.soft
        }
        Row {
            x: 156
            anchors.verticalCenter: parent.verticalCenter
            spacing: 3

            Repeater {
                model: panel.pet.weatherBlocks
                Rectangle {
                    required property int index

                    width: 6
                    height: 9
                    color: index >= Number(day.parts[5]) && index < Number(day.parts[6]) ? panel.bar : panel.empty
                }
            }
        }
        Label {
            anchors.right: parent.right
            text: day.parts[4] + "°"
            font.weight: Font.DemiBold
        }
    }

    component Agent: Row {
        id: agent

        required property int index
        readonly property bool waiting: panel.pet.agentStates[index] === "waiting"

        height: 17

        Label {
            width: 207
            text: panel.pet.agentFolders[agent.index] ?? ""
            elide: Text.ElideRight
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Label {
            width: 92
            horizontalAlignment: Text.AlignRight
            text: agent.waiting ? panel.words.waits : panel.words.works
            color: agent.waiting ? panel.alarm : panel.soft
            font.weight: agent.waiting ? Font.DemiBold : Font.Normal
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    /// One of the two columns on either side of the price.
    component Side: Item {
        required property string name
        readonly property bool shown: panel.pet.pieces.includes(name)

        height: 17
        opacity: shown ? 1 : 0

        Behavior on x {
            enabled: panel.open
            NumberAnimation {
                duration: 160
                easing.type: Easing.InOutQuad
            }
        }
        Behavior on opacity {
            enabled: panel.open
            NumberAnimation {
                duration: 120
            }
        }
    }
    component Rate: Item {
        id: rate

        required property int index
        readonly property string change: panel.pet.rateChanges[index] ?? ""
        readonly property string graph: panel.pet.rateGraphs[index] ?? ""

        /// The graph comes before the change.
        readonly property bool usual: panel.pet.pieces.findIndex(name => name.endsWith("graph")) < panel.pet.pieces.findIndex(name => name.endsWith("change"))

        width: 299
        height: 17

        Label {
            width: 62
            text: panel.pet.rateNames[rate.index] ?? ""
            color: panel.soft
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Side {
            name: "graph"
            x: rate.usual ? 70 : 299 - width
            y: 1
            width: 7 * 12 - 3

            Repeater {
                // A missing day leaves a gap at the beginning
                model: rate.graph.length
                Rectangle {
                    required property int index
                    readonly property int level: Number(rate.graph[index] ?? 0)

                    x: (7 - rate.graph.length + index) * 12
                    y: (4 - level) * 3
                    width: 9
                    // A line, since full bars would make a small fall look like a crash
                    height: 3
                    color: index === rate.graph.length - 1 ? panel.bar : Qt.tint(panel.fill, Qt.alpha(panel.bar, 0.45))
                }
            }
        }
        Label {
            x: rate.usual ? 159 : 142
            width: 68
            horizontalAlignment: Text.AlignRight
            text: panel.pet.ratePrices[rate.index] ?? ""
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter

            Behavior on x {
                enabled: panel.open
                NumberAnimation {
                    duration: 160
                    easing.type: Easing.InOutQuad
                }
            }
        }
        Side {
            name: "change"
            x: rate.usual ? 299 - width : 70
            width: 64

            Label {
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                text: rate.change
                color: panel.soft
            }
        }
    }

    /// The time today or tomorrow, the day if it is further away.
    function moment(seconds) {
        if (seconds === "")
            return "";
        const at = new Date(seconds * 1000);
        const soon = at - Date.now() < 20 * 3600 * 1000;
        return at.toLocaleString(Qt.locale(panel.words.locale), soon ? "HH:mm" : "ddd");
    }

    // Stepped corners: the outline first, then the same shape one pixel smaller
    Repeater {
        model: [0, 1]
        Item {
            id: shell

            required property int modelData
            readonly property color shade: modelData === 0 ? panel.line : panel.fill

            x: modelData * panel.p
            y: modelData * panel.p
            width: panel.width - 2 * x
            height: panel.height - 2 * y

            Repeater {
                model: 3
                Rectangle {
                    required property int index

                    x: index * panel.p
                    y: (2 - index) * panel.p
                    width: shell.width - 2 * x
                    height: shell.height - 2 * y
                    color: shell.shade
                }
            }
        }
    }
    Column {
        id: content

        readonly property real room: height + 24

        // Holds on to the top while the bubble grows or shrinks around it
        y: 12 + (Math.ceil(room / panel.p) * panel.p - room) / 2
        anchors.horizontalCenter: parent.horizontalCenter
        width: 299
        spacing: 5
        // Together with `tall`, so that the words never run ahead of the bubble
        move: Transition {
            enabled: panel.open
            NumberAnimation {
                property: "y"
                duration: 160
                easing.type: Easing.InOutQuad
            }
        }

        Item {
            width: parent.width
            // The buttons are next to it
            height: 17

            Item {
                id: tabs

                readonly property var leaves: [first, second, third, fourth, fifth]
                readonly property var shown: leaves.filter(tab => tab.on)
                /// The one whose name is there: below the pointer, or else the open one.
                readonly property PageTab named: shown.find(tab => tab.containsMouse) ?? shown.find(tab => tab.lit) ?? null

                visible: !panel.settingsShown
                // At the height of the other buttons, and the first picture begins where the line below does
                x: Math.round((content.x - first.pictureX * panel.p) * first.ratio) / first.ratio - content.x
                y: -content.y

                PageTab {
                    id: first

                    page: "computer"
                    name: panel.words.computer
                    picture: ["###########", "##.......##", "##.......##", "##.......##", "##.......##", "###########", "....###....", "..#######.."]
                }
                // The robot fish
                PageTab {
                    id: second

                    page: "agents"
                    on: panel.pet.agentsShown
                    name: panel.words.agents
                    picture: ["....##.....", "....#......", "..######..#", ".########.#", "##..#######", "##..#######", ".########.#", "..######..#"]
                    onPushed: panel.pet.lookAtAgents()
                }
                PageTab {
                    id: third

                    page: "rates"
                    on: panel.pet.ratesShown
                    name: panel.words.rates
                    picture: ["..#####..", ".#######.", "###...###", "##..#..##", "##..#..##", "##..#..##", "###...###", ".#######.", "..#####.."]
                }
                PageTab {
                    id: fourth

                    page: "weather"
                    on: panel.pet.sky !== ""
                    name: panel.words.weather
                    picture: ["...###.....", "..#####....", "..#####.##.", ".##########", "###########", "###########", "###########", ".#########."]
                }
                // An alarm clock, or it would look like the coin
                PageTab {
                    id: fifth

                    page: "tools"
                    name: panel.words.tools
                    picture: ["##.......##", "#..#####..#", "..##...##..", ".##..#..##.", ".##..#..##.", ".##..##.##.", ".##.....##.", "..##...##..", "...#####...", "..#.....#.."]
                }
            }
            Repeater {
                model: tabs.leaves
                Label {
                    required property PageTab modelData

                    x: tabs.x + tabs.shown.length * modelData.width + 4
                    // Level with the pictures
                    y: -1
                    width: heads.x - content.x - 11 - x
                    height: parent.height
                    horizontalAlignment: Text.AlignRight
                    verticalAlignment: Text.AlignVCenter
                    elide: Text.ElideRight
                    visible: !panel.settingsShown && opacity > 0
                    opacity: tabs.named === modelData ? 1 : 0
                    text: modelData.name
                    color: modelData.lit ? panel.bar : panel.soft
                    font.weight: Font.DemiBold
                    // The button says it already
                    Accessible.ignored: true

                    Behavior on opacity {
                        enabled: panel.open
                        NumberAnimation {
                            duration: 120
                        }
                    }
                }
            }
            Label {
                visible: panel.settingsShown
                height: parent.height
                verticalAlignment: Text.AlignVCenter
                text: panel.words.settings
                color: panel.bar
                font.weight: Font.DemiBold
            }
        }
        Item {
            width: parent.width
            height: panel.fine + 2

            Rectangle {
                width: parent.width
                height: panel.fine
                color: panel.empty
            }
        }
        Item {
            id: pages

            property string wanted: "computer"
            readonly property string current: wanted === "agents" && panel.pet.agentsShown || wanted === "rates" && panel.pet.ratesShown || wanted === "weather" && panel.pet.sky !== "" || wanted === "tools" ? wanted : "computer"

            visible: !panel.settingsShown
            width: parent.width
            height: current === "tools" ? tools.height : current === "weather" ? weather.height : current === "agents" ? others.height : current === "rates" ? money.height : computer.height

            Item {
                // On a scale like 1.25 the last letter of a row reaches a pixel further
                width: parent.width + 2 * panel.p
                // The panel is still growing or shrinking around the pages
                height: Math.max(0, panel.height - content.y - pages.y - 3 * panel.p)
                clip: true

                Page {
                    id: computer

                    current: pages.current === "computer"

                    Pieces {
                        id: parts

                        Piece {
                            name: "cpu"

                            Reading {
                                name: "CPU"
                                part: "cpu"
                                value: panel.pet.cpu
                                temperature: panel.pet.cpuTemp
                                alarming: panel.pet.cpuHot
                            }
                        }
                        Piece {
                            name: "igpu"

                            Reading {
                                name: "iGPU"
                                part: "igpu"
                                value: panel.pet.integrated
                                temperature: panel.pet.integratedTemp
                            }
                        }
                        Piece {
                            name: "gpu"

                            Reading {
                                name: panel.pet.gpuLabel
                                // Looking would wake it
                                part: panel.pet.gpuAsleep ? "" : "gpu"
                                value: panel.pet.gpu
                                temperature: panel.pet.gpuTemp
                                alarming: panel.pet.gpuHot
                                instead: panel.pet.gpuAsleep ? panel.words.asleep : ""
                            }
                        }
                        Piece {
                            name: "ram"

                            Reading {
                                name: "RAM"
                                part: "ram"
                                value: panel.pet.ram
                            }
                        }
                        Piece {
                            name: "disk"

                            Reading {
                                name: panel.words.disk
                                value: panel.pet.disk
                                alarming: panel.pet.diskShort
                                note: panel.pet.diskRoom
                                noteSize: 11
                            }
                        }
                        Piece {
                            name: "battery"

                            Reading {
                                name: panel.words.battery
                                value: panel.pet.battery
                            }
                        }
                        Piece {
                            name: "network"

                            Way {
                                index: 0
                                name: panel.words.network
                                sign: ["...#...", "...#...", ".#####.", "..###..", "...#...", "#.....#", "#######"]
                                visible: panel.pet.network.length > 0
                            }
                            Way {
                                index: 1
                                name: panel.words.network
                                sign: ["...#...", "..###..", ".#####.", "...#...", "...#...", "#.....#", "#######"]
                                visible: panel.pet.network.length > 0
                            }
                        }
                        Piece {
                            name: "fans"

                            Plain {
                                name: panel.words.fans
                                unit: panel.words.rpm
                                visible: panel.pet.fans.length > 0

                                Repeater {
                                    id: fans

                                    /// The last one ends where the percent do.
                                    readonly property real room: 196

                                    model: panel.pet.fans.length
                                    Row {
                                        id: fan

                                        required property int index

                                        x: fans.count > 1 ? index * (fans.room - width) / (fans.count - 1) : 0
                                        spacing: 4
                                        anchors.verticalCenter: parent.verticalCenter

                                        Fan {
                                            anchors.verticalCenter: parent.verticalCenter
                                            visible: fans.count <= 3
                                            speed: Number(panel.pet.fans[fan.index] ?? 0)
                                        }
                                        Label {
                                            // Four digits, so that nothing moves when it slows down
                                            width: Math.max(30, implicitWidth)
                                            horizontalAlignment: Text.AlignRight
                                            text: panel.pet.fans[fan.index] ?? ""
                                            font.weight: Font.DemiBold
                                            anchors.verticalCenter: parent.verticalCenter
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Nothing {
                        visible: parts.height === 0
                    }
                }
                Page {
                    id: others

                    current: pages.current === "agents"

                    Pieces {
                        id: tasks

                        Piece {
                            name: "sessions"

                            Repeater {
                                model: panel.pet.agentFolders.length
                                Agent {}
                            }
                            Label {
                                visible: text !== ""
                                height: 17
                                verticalAlignment: Text.AlignVCenter
                                text: panel.pet.agentsNote
                                color: panel.soft
                            }
                        }
                        Piece {
                            name: "limits"

                            Repeater {
                                model: panel.pet.limitNames.length
                                Reading {
                                    required property int index

                                    name: panel.pet.limitNames[index] ?? ""
                                    value: Number(panel.pet.limitValues[index] ?? -1)
                                    alarming: value >= 90
                                    note: panel.moment(panel.pet.limitResets[index] ?? "")
                                }
                            }
                        }
                        Piece {
                            name: "gemini"

                            Row {
                                visible: panel.pet.geminiShown
                                height: 17
                                spacing: 8

                                Label {
                                    height: 17
                                    verticalAlignment: Text.AlignVCenter
                                    text: "Gemini"
                                    font.weight: Font.DemiBold
                                }
                                Label {
                                    height: 17
                                    verticalAlignment: Text.AlignVCenter
                                    text: panel.pet.geminiNote
                                    color: panel.soft
                                }
                            }
                            Repeater {
                                model: panel.pet.geminiNames.length
                                Reading {
                                    required property int index

                                    name: panel.pet.geminiNames[index] ?? ""
                                    value: Number(panel.pet.geminiValues[index] ?? -1)
                                    alarming: value >= 90
                                    note: panel.moment(panel.pet.geminiResets[index] ?? "")
                                }
                            }
                        }
                    }
                    Nothing {
                        visible: tasks.height === 0
                    }
                }
                Page {
                    id: money

                    current: pages.current === "rates"

                    Repeater {
                        model: panel.pet.rateNames.length
                        Rate {}
                    }
                    Row {
                        height: 17
                        spacing: 4

                        Label {
                            height: 17
                            verticalAlignment: Text.AlignVCenter
                            text: panel.pet.ratesNote
                            color: panel.soft
                            font.pixelSize: 11
                        }
                        Label {
                            visible: source.visible
                            height: 17
                            verticalAlignment: Text.AlignVCenter
                            text: panel.words.data_by
                            color: panel.soft
                            font.pixelSize: 11
                        }
                        Link {
                            id: source

                            visible: panel.pet.rateNames.length > 0
                            text: "Frankfurter"
                            target: "https://frankfurter.dev/"
                        }
                    }
                    Label {
                        readonly property bool graph: panel.pet.pieces.includes("graph")
                        readonly property bool change: panel.pet.pieces.includes("change")

                        visible: source.visible && (graph || change)
                        height: 17
                        verticalAlignment: Text.AlignVCenter
                        text: graph && change ? panel.words.graph_about : graph ? panel.words.graph_only : panel.words.change_only
                        color: panel.soft
                        font.pixelSize: 11
                    }
                }
                Page {
                    id: weather

                    current: pages.current === "weather"

                    Outlook {}
                    Pieces {
                        Piece {
                            name: "hours"

                            Rule {}
                            Row {
                                Repeater {
                                    model: panel.pet.weatherHours.length
                                    Hour {}
                                }
                            }
                        }
                        Piece {
                            name: "facts"

                            Rule {}
                            Grid {
                                columns: 2
                                columnSpacing: 13
                                rowSpacing: 5

                                Repeater {
                                    model: panel.pet.weatherFacts.length
                                    Fact {}
                                }
                            }
                        }
                        Piece {
                            name: "days"

                            Rule {}
                            Repeater {
                                model: panel.pet.weatherDays.length
                                Day {}
                            }
                        }
                    }
                    Row {
                        topPadding: 5
                        spacing: 4

                        Label {
                            height: 17
                            verticalAlignment: Text.AlignVCenter
                            text: panel.words.data_by_start
                            color: panel.soft
                            font.pixelSize: 11
                        }
                        Link {
                            // Its licence asks for a link next to the data
                            text: "Open-Meteo"
                            target: "https://open-meteo.com/"
                        }
                    }
                }
                Page {
                    id: tools

                    current: pages.current === "tools"

                    Pieces {
                        id: kit

                        Piece {
                            name: "clock"

                            Clock {}
                        }
                        Piece {
                            name: "focus"

                            Tool {
                                readonly property bool runs: panel.pet.focusButton === "end"

                                name: panel.words.focus
                                action: runs ? panel.words.focus_end : panel.words.start
                                usable: runs || !panel.pet.timersFull
                                onPushed: runs ? panel.pet.endFocus() : panel.pet.startTool("focus")

                                Dial {
                                    dial: "focus"
                                    what: panel.words.focus
                                    value: panel.pet.dials[0]
                                    unit: panel.words.minutes
                                    enabled: panel.pet.focusButton === "begin"
                                }
                            }
                        }
                        Piece {
                            name: "countdown"

                            Tool {
                                name: panel.words.countdown
                                onPushed: panel.pet.startTool("countdown")

                                Dial {
                                    dial: "countdown"
                                    what: panel.words.countdown
                                    value: panel.pet.dials[1]
                                    unit: panel.words.minutes
                                    enabled: !panel.pet.timersFull
                                }
                            }
                        }
                        Piece {
                            name: "alarm"

                            Tool {
                                id: waking

                                name: panel.words.alarm
                                readonly property bool repeats: !["today", "tomorrow"].includes(note)

                                notes: ({
                                        today: panel.words.today_alarm,
                                        tomorrow: panel.words.tomorrow,
                                        daily: panel.words.daily,
                                        weekdays: panel.words.weekdays,
                                        weekend: panel.words.weekend
                                    })
                                // Those that have no word together: two by name, more only counted
                                readonly property var picked: panel.pet.dials[4].split(" ")
                                readonly property string some: picked.length > 2 ? picked.length + " " + panel.words.days : picked.map(day => Qt.locale(panel.words.locale).dayName(Number(day), Locale.ShortFormat)).join(" ")

                                note: panel.pet.dials[4]
                                other: repeats ? some : ""
                                usable: repeats ? !panel.pet.alarmsFull : !panel.pet.timersFull
                                onNotePushed: panel.pet.turnDial("days", true, false)
                                action: panel.words.set_alarm
                                onPushed: panel.pet.startTool("alarm")

                                Dial {
                                    dial: "hour"
                                    what: panel.words.alarm_hour
                                    value: panel.pet.dials[2]
                                    enabled: waking.usable
                                    room: 20
                                    reach: 17
                                }
                                Label {
                                    // Keeps the arrows on both sides apart
                                    width: 20 - waking.squeeze
                                    height: 21
                                    horizontalAlignment: Text.AlignHCenter
                                    verticalAlignment: Text.AlignVCenter
                                    text: ":"
                                    font.weight: Font.DemiBold
                                }
                                Dial {
                                    dial: "minute"
                                    what: panel.words.alarm_minute
                                    value: panel.pet.dials[3]
                                    enabled: waking.usable
                                    room: 20
                                    reach: 17
                                }
                            }
                            Week {
                                shown: waking.repeats
                            }
                        }
                        Piece {
                            name: "stopwatch"

                            Tool {
                                name: panel.words.stopwatch
                                onPushed: panel.pet.startTool("stopwatch")
                            }
                        }
                        Piece {
                            name: "repeats"

                            Rule {
                                visible: panel.pet.alarms.some(alarm => alarm !== "")
                            }
                            Column {
                                spacing: content.spacing
                                move: Transition {
                                    enabled: panel.open
                                    NumberAnimation {
                                        property: "y"
                                        duration: 160
                                        easing.type: Easing.InOutQuad
                                    }
                                }

                                Repeater {
                                    model: 3
                                    Again {
                                        words: waking.notes
                                    }
                                }
                            }
                        }
                    }
                    Nothing {
                        visible: kit.height === 0
                    }
                    Label {
                        readonly property bool crowded: panel.pet.timersFull || waking.repeats && !waking.usable

                        // Takes no room while there is nothing to say
                        height: crowded ? 17 : 0
                        opacity: crowded ? 1 : 0
                        verticalAlignment: Text.AlignVCenter
                        text: panel.pet.timersFull || !waking.repeats ? panel.words.tools_full : panel.words.alarms_full
                        color: panel.soft

                        Behavior on opacity {
                            NumberAnimation {
                                duration: 120
                            }
                        }
                    }
                }
            }
        }
        Column {
            visible: panel.settingsShown
            spacing: parent.spacing + 2

            Quick {
                key: "position"
            }
            Quick {
                key: "energy"
            }
            Quick {
                key: "watches_claude"
                toggles: true
            }
            Quick {
                key: "chats"
                toggles: true
            }
            Row {
                topPadding: 5
                spacing: 9

                PixelPicture {
                    anchors.verticalCenter: all.verticalCenter
                    cell: panel.fine
                    picture: ["#########", "#########", "#.......#", "#.......#", "#.......#", "#########"]
                    tint: panel.bar
                }
                Tab {
                    id: all

                    text: panel.words.all_settings
                    calm: panel.bar
                    font.underline: hovered
                    onPushed: panel.wanted("")
                }
            }
        }
    }

    /// What comes later fades in.
    component Rows: Column {
        spacing: content.spacing
        add: Transition {
            enabled: panel.open
            SequentialAnimation {
                PropertyAction {
                    property: "opacity"
                    value: 0
                }
                PauseAnimation {
                    duration: 120
                }
                NumberAnimation {
                    property: "opacity"
                    to: 1
                    duration: 120
                }
            }
        }
    }
    component Page: Rows {
        id: page

        required property bool current

        move: Transition {
            enabled: panel.open
            NumberAnimation {
                property: "y"
                duration: 160
                easing.type: Easing.InOutQuad
            }
        }
        enabled: current
        opacity: current ? 1 : 0

        Behavior on opacity {
            NumberAnimation {
                duration: 120
            }
        }
    }
    /// Pieces of a page, in the order the user has given them.
    component Pieces: Item {
        id: pieces

        /// What those above `rank` take up, with the gaps below them.
        function above(rank) {
            let sum = 0;
            for (const piece of children)
                sum += piece.rank < rank ? piece.room : 0;
            return sum;
        }

        width: 299
        height: Math.max(0, above(Infinity) - content.spacing)
    }
    component Piece: Rows {
        id: piece

        required property string name
        readonly property int rank: panel.pet.pieces.findIndex(other => other === name || other === "-" + name)
        readonly property bool shown: panel.pet.pieces[rank] === name
        readonly property real room: shown && height > 0 ? height + content.spacing : 0

        y: (parent as Pieces)?.above(rank) ?? 0
        enabled: shown
        opacity: shown ? 1 : 0
        visible: opacity > 0

        Behavior on y {
            enabled: panel.open
            NumberAnimation {
                duration: 160
                easing.type: Easing.InOutQuad
            }
        }
        Behavior on opacity {
            enabled: panel.open
            NumberAnimation {
                duration: 120
            }
        }
    }
    /// Instead of a page that has nothing left.
    component Nothing: Label {
        height: 17
        verticalAlignment: Text.AlignVCenter
        text: panel.words.nothing_here
        color: panel.soft
    }

    /// The buttons at the top. All have the same size and the same pixels, which are finer than
    /// Peeko's but still whole ones on the screen.
    component HeadButton: PixelButton {
        readonly property real ratio: Screen.devicePixelRatio

        function middle(room, cells) {
            return Math.round((room - cells * cell) / 2 * ratio) / ratio / panel.p;
        }

        width: 9 * panel.p
        height: 13 * panel.p
        cell: Math.round(panel.p * ratio / 2) / ratio
        pictureX: middle(width, picture[0].length)
        pictureY: middle(height, picture.length)
    }

    Row {
        id: heads

        // The last picture ends where the line below does
        x: Math.round((content.x + content.width - width + last.spare) * last.ratio) / last.ratio
        layoutDirection: Qt.RightToLeft

        HeadButton {
            id: last

            /// Beside its picture.
            readonly property real spare: width - pictureX * panel.p - picture[0].length * cell

            name: panel.words.close
            picture: ["##.....##", "###...###", ".###.###.", "..#####..", "...###...", "..#####..", ".###.###.", "###...###", "##.....##"]
            onPushed: panel.pet.close()
        }
        HeadButton {
            visible: !panel.settingsShown
            name: panel.words.settings
            picture: ["....###....", ".##.###.##.", ".#########.", "..##...##..", "###.....###", "###.....###", "###.....###", "..##...##..", ".#########.", ".##.###.##.", "....###...."]
            onPushed: panel.pet.toggleSettings()
        }
        HeadButton {
            visible: panel.settingsShown
            name: panel.words.back
            picture: ["....##.....", "...##......", "..##.......", ".##########", "###########", ".##########", "..##.......", "...##......", "....##....."]
            onPushed: panel.pet.toggleSettings()
        }
        HeadButton {
            visible: panel.pet.chatShown && !panel.settingsShown
            name: panel.words.chat
            picture: [".#########.", "###########", "##.......##", "##.#.#.#.##", "##.......##", "###########", ".#########.", "..###......", "..##......."]
            lit: panel.chatting
            onPushed: panel.chatPushed()
        }
    }

    // Whatever is clicked first gets the number that is still being typed
    MouseArea {
        anchors.fill: parent
        enabled: panel.entering !== ""
        onPressed: mouse => {
            panel.settle();
            mouse.accepted = false;
        }
    }
}
