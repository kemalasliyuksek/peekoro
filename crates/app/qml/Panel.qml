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

    /// Whether the user is writing in the chat. The keys arrive at `input`, which lives in a window
    /// that can have the focus.
    property bool typing: false
    /// How much a question takes.
    readonly property int longest: 500
    /// What has been written in the chat and not been sent.
    property string draft: ""
    required property TextInput input
    /// The user wants a section of the window.
    signal wanted(string section)

    property real tall: content.room
    /// Fully there. What changes from now on is seen.
    readonly property bool open: opacity === 1 && content.opacity === 1
    /// What is on show. Follows the pet through a short fade, never at once.
    property bool settingsShown: false
    /// The question Peeko answers in the chat.
    property string asked: ""
    /// What that answer has done to the notes about the user.
    property string change: ""
    readonly property bool lookingAtChat: !settingsShown && pages.current === "chat"
    onLookingAtChatChanged: {
        stopTyping();
        pet.lookAtChat(lookingAtChat);
        ask();
    }

    function hear() {
        asked = pet.chatQuestion;
        change = pet.chatChange;
    }

    function ask() {
        if (open && lookingAtChat || changing.running)
            changing.restart();
        else
            hear();
    }

    SequentialAnimation {
        id: changing

        NumberAnimation {
            target: question
            property: "opacity"
            to: 0
            duration: 90
        }
        ScriptAction {
            script: panel.hear()
        }
        NumberAnimation {
            target: question
            property: "opacity"
            to: 1
            duration: 120
        }
    }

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
        function onSettingsOpenChanged() {
            turning.restart();
        }
        function onLanguageChosen() {
            turning.restart();
        }
        function onChatQuestionChanged() {
            panel.ask();
        }
        function onChatChangeChanged() {
            panel.ask();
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

        visible: value >= 0 || instead !== ""
        spacing: 8
        height: 17

        Label {
            width: 50
            text: reading.name
            elide: Text.ElideRight
            color: panel.soft
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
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
            width: 38
            horizontalAlignment: Text.AlignRight
            text: reading.instead || panel.words.percent.arg(reading.value)
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Label {
            width: 38
            horizontalAlignment: Text.AlignRight
            text: reading.note
            color: reading.alarming ? panel.alarm : panel.soft
            font.weight: reading.alarming ? Font.DemiBold : Font.Normal
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    component PixelPicture: Item {
        id: drawing

        /// One string per row. # is a pixel, other letters have a colour of their own.
        required property var picture
        property real cell: panel.p
        property color tint: panel.soft
        readonly property var colours: ({
                "#": tint,
                "y": "#f2b84b",
                "b": "#6f9fe8",
                "w": App.snow
            })

        width: picture[0].length * cell
        height: picture.length * cell

        Repeater {
            model: drawing.picture.length * drawing.picture[0].length
            Rectangle {
                required property int index
                readonly property int column: index % drawing.picture[0].length
                readonly property int row: Math.floor(index / drawing.picture[0].length)
                readonly property string letter: drawing.picture[row]?.[column] ?? "."

                visible: letter !== "."
                x: column * drawing.cell
                y: row * drawing.cell
                width: drawing.cell
                height: drawing.cell
                color: drawing.colours[letter] ?? "transparent"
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
            tint: button.containsMouse || button.lit ? panel.bar : panel.soft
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

            Stepped {
                id: track

                readonly property bool on: quick.option.chosen === 1

                anchors.centerIn: parent
                width: 11 * panel.p
                height: 5 * panel.p
                step: panel.p
                thick: panel.p
                tint: on ? panel.bar : panel.empty

                Behavior on tint {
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
        }
        Arrow {
            visible: !quick.toggles
            quick: quick
            up: false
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
            quick: quick
            up: true
        }
    }

    component Arrow: PixelButton {
        id: arrow

        required property Quick quick
        required property bool up

        width: 28
        height: 21
        anchors.verticalCenter: parent.verticalCenter
        name: quick.option.name + (up ? ": next" : ": previous")
        picture: up ? ["#..", ".#.", "..#", ".#.", "#.."] : ["..#", ".#.", "#..", ".#.", "..#"]
        pictureX: 3
        pictureY: 1
        onPushed: if (!repeating.used)
            quick.step(up)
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
                arrow.quick.step(arrow.up);
            }
        }
    }

    component Tab: Label {
        id: tab

        property bool current: false
        /// Its colour while nobody points at it.
        property color calm: panel.soft
        readonly property bool hovered: area.containsMouse
        signal pushed

        color: current || hovered ? panel.bar : calm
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

    component Link: Tab {
        required property string target

        font.pixelSize: 11
        font.weight: Font.Normal
        font.underline: true
        onPushed: Qt.openUrlExternally(target)
        Accessible.role: Accessible.Link
    }

    component Outside: Row {
        spacing: 8
        height: 17
        visible: panel.pet.sky !== ""

        Link {
            // Open-Meteo asks for a link next to its data. The settings name it.
            width: 50
            height: implicitHeight
            text: panel.words.outside
            target: "https://open-meteo.com/"
            // Looks like the names of the other rows
            color: panel.soft
            font.pixelSize: 13
            font.weight: Font.DemiBold
            font.underline: false
            anchors.verticalCenter: parent.verticalCenter
            Accessible.description: "Open-Meteo"
        }
        PixelPicture {
            cell: Math.round(panel.p * Screen.devicePixelRatio / 2) / Screen.devicePixelRatio
            anchors.verticalCenter: parent.verticalCenter
            picture: ({
                    "clear": ["...y...", ".y...y.", "..yyy..", "y.yyy.y", "..yyy..", ".y...y.", "...y..."],
                    "night": ["..yyy..", ".yy....", "yy.....", "yy.....", "yy....y", ".yyyyy.", "..yyy.."],
                    "cloudy": [".......", "..##...", ".####..", ".#####.", "#######", "#######", "......."],
                    "fog": [".......", "#####..", ".......", ".######", ".......", "#####..", "......."],
                    "rain": ["..###..", ".#####.", "#######", ".......", "b..b..b", ".......", ".b..b.."],
                    "snow": ["..###..", ".#####.", "#######", ".......", "w..w..w", ".......", ".w..w.."],
                    "storm": ["..###..", ".#####.", "#######", "...yy..", "..yy...", "...yy..", "...y..."]
                })[panel.pet.sky] ?? ["......."]
            Accessible.role: Accessible.Graphic
            Accessible.name: panel.pet.sky
        }
        Label {
            text: panel.pet.outside
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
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

    component Rate: Row {
        id: rate

        required property int index
        readonly property string change: panel.pet.rateChanges[index] ?? ""
        readonly property string graph: panel.pet.rateGraphs[index] ?? ""

        height: 17
        spacing: 8

        Label {
            width: 62
            text: panel.pet.rateNames[rate.index] ?? ""
            color: panel.soft
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Item {
            width: 7 * 12 - 3
            height: 15
            anchors.verticalCenter: parent.verticalCenter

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
            width: 68
            horizontalAlignment: Text.AlignRight
            text: panel.pet.ratePrices[rate.index] ?? ""
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Label {
            width: 64
            horizontalAlignment: Text.AlignRight
            text: rate.change
            color: panel.soft
            anchors.verticalCenter: parent.verticalCenter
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

    component Field: Rectangle {
        id: field

        required property string name
        /// Stands there while nobody writes.
        property string value: ""
        property string hint: ""
        readonly property bool typing: panel.typing
        readonly property string content: typing ? panel.input.displayText : value
        signal sent

        height: 21
        color: panel.empty

        Item {
            id: room

            x: 6
            width: parent.width - 12 - 24
            height: parent.height
            clip: true

            Label {
                id: written

                // Follows the caret through a long text
                x: field.typing ? Math.min(0, room.width - 3 - before.advanceWidth) : 0
                width: field.typing ? implicitWidth : room.width
                elide: field.typing ? Text.ElideNone : Text.ElideRight
                anchors.verticalCenter: parent.verticalCenter
                text: field.content || (field.typing ? "" : field.hint)
                color: field.content ? panel.ink : panel.soft
                font.weight: Font.DemiBold
            }
            TextMetrics {
                id: before

                font: written.font
                text: field.typing ? panel.input.displayText.slice(0, panel.input.cursorPosition) : ""
            }
            Rectangle {
                id: caret

                visible: field.typing
                x: written.x + before.advanceWidth
                y: 4
                width: 2
                height: 13
                color: panel.bar

                SequentialAnimation on opacity {
                    running: caret.visible
                    loops: Animation.Infinite
                    PropertyAction {
                        value: 1
                    }
                    PauseAnimation {
                        duration: 530
                    }
                    PropertyAction {
                        value: 0
                    }
                    PauseAnimation {
                        duration: 530
                    }
                }
            }
        }
        MouseArea {
            anchors.fill: parent
            enabled: panel.pet.talking && field.enabled
            cursorShape: Qt.IBeamCursor
            onClicked: panel.startTyping()

            Accessible.role: Accessible.EditableText
            Accessible.name: field.name
        }
        PixelButton {
            anchors.right: parent.right
            width: 9 * panel.p
            height: parent.height
            name: panel.words.send
            picture: ["..#..", "...#.", "#####", "...#.", "..#.."]
            pictureX: 2
            pictureY: 1
            lit: field.content !== ""
            onPushed: field.sent()
        }
    }

    component Hint: Row {
        id: hint

        required property string text
        signal pushed

        height: 17
        spacing: 6

        PixelPicture {
            anchors.verticalCenter: parent.verticalCenter
            picture: ["#..", ".#.", "..#", ".#.", "#.."]
            cell: panel.fine
            tint: panel.bar
        }
        Tab {
            text: hint.text
            calm: panel.ink
            onPushed: hint.pushed()
        }
    }

    /// Fades in and out in its place.
    component Fading: Column {
        property bool shown: false

        spacing: content.spacing
        enabled: shown
        opacity: shown ? 1 : 0
        visible: opacity > 0

        Behavior on opacity {
            NumberAnimation {
                duration: 120
            }
        }
    }

    function startTyping() {
        typing = true;
        // Unlike clear(), this also empties what Ctrl+Z would bring back
        input.text = draft;
    }

    function stopTyping() {
        if (!typing)
            return;
        draft = input.text;
        input.text = "";
        typing = false;
    }

    function send() {
        if (pet.ask(typing ? input.text : draft)) {
            draft = "";
            if (typing)
                input.text = "";
        }
    }

    Connections {
        target: panel.input
        function onAccepted() {
            panel.send();
        }
    }
    Connections {
        target: panel.pet
        function onTalkingChanged() {
            if (!panel.pet.talking)
                panel.stopTyping();
        }
    }
    onVisibleChanged: {
        // Next time Peeko may have something to say
        if (!visible && pages.wanted === "chat")
            pages.wanted = "computer";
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

            Row {
                visible: !panel.settingsShown
                spacing: 11

                Tab {
                    text: panel.words.computer
                    current: pages.current === "computer"
                    onPushed: pages.wanted = "computer"
                }
                Tab {
                    visible: panel.pet.agentsShown
                    text: panel.words.agents
                    current: pages.current === "agents"
                    onPushed: {
                        pages.wanted = "agents";
                        panel.pet.lookAtAgents();
                    }
                }
                Tab {
                    visible: panel.pet.ratesShown
                    text: panel.words.rates
                    current: pages.current === "rates"
                    onPushed: pages.wanted = "rates"
                }
                Tab {
                    visible: panel.pet.chatShown
                    text: panel.words.chat
                    current: pages.current === "chat"
                    onPushed: pages.wanted = "chat"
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
            readonly property string current: wanted === "agents" && panel.pet.agentsShown || wanted === "rates" && panel.pet.ratesShown || wanted === "chat" && panel.pet.chatShown ? wanted : "computer"

            visible: !panel.settingsShown
            width: parent.width
            // All are equally tall, so the tabs stay under the pointer
            height: Math.max(computer.height, panel.pet.agentsShown ? others.height : 0, panel.pet.ratesShown ? money.height : 0, panel.pet.chatShown ? chat.most : 0)
            Page {
                id: computer

                current: pages.current === "computer"

                Reading {
                    name: "CPU"
                    value: panel.pet.cpu
                    temperature: panel.pet.cpuTemp
                    alarming: panel.pet.cpuHot
                }
                Reading {
                    name: "iGPU"
                    value: panel.pet.integrated
                    temperature: panel.pet.integratedTemp
                }
                Reading {
                    name: panel.pet.gpuLabel
                    value: panel.pet.gpu
                    temperature: panel.pet.gpuTemp
                    alarming: panel.pet.gpuHot
                    instead: panel.pet.gpuAsleep ? panel.words.asleep : ""
                }
                Reading {
                    name: "RAM"
                    value: panel.pet.ram
                }
                Reading {
                    name: panel.words.battery
                    value: panel.pet.battery
                }
                Outside {}
            }
            Page {
                id: others

                current: pages.current === "agents"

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
            Page {
                id: chat

                /// With what a missing key means, which is the longest.
                readonly property real most: 86 + spacing + 21
                readonly property string offer: panel.pet.chatOffer
                readonly property bool keyless: offer === "add_key"

                // The place to write stays at the bottom
                y: pages.height - height
                current: pages.current === "chat"

                Item {
                    width: parent.width
                    height: 86

                    Item {
                        id: question

                        width: parent.width
                        height: Math.max(17, asking.height)
                        // Right above the place to write, or above what there is to press
                        y: parent.height - height - (chat.offer === "" ? 0 : 22)
                        visible: panel.asked !== "" && !chat.keyless

                        Behavior on y {
                            enabled: panel.open && question.opacity === 1
                            NumberAnimation {
                                duration: 120
                            }
                        }

                        Label {
                            id: asking

                            width: parent.width - (mark.visible ? mark.width + 10 : 0)
                            text: panel.words.you + " " + panel.asked.replace(/\s+/g, " ")
                            textFormat: Text.PlainText
                            wrapMode: Text.Wrap
                            maximumLineCount: chat.offer === "" ? 4 : 3
                            elide: Text.ElideRight
                            color: panel.soft
                        }
                        Row {
                            id: mark

                            anchors.right: parent.right
                            visible: panel.change !== ""
                            spacing: 5

                            PixelPicture {
                                anchors.verticalCenter: parent.verticalCenter
                                cell: panel.fine
                                // A bookmark, empty once something is forgotten
                                picture: panel.change === "noted" ? ["#####", "#####", "#####", "#####", "#####", "##.##", "#...#"] : ["#####", "#...#", "#...#", "#...#", "#.#.#", "##.##", "#...#"]
                                tint: panel.bar
                            }
                            Tab {
                                text: panel.change === "noted" ? panel.words.noted : panel.words.forgotten
                                calm: panel.bar
                                font.underline: hovered
                                onPushed: panel.wanted("memory")
                            }
                        }
                    }

                    Fading {
                        anchors.bottom: parent.bottom
                        shown: chat.offer === "hints" && !(panel.typing ? panel.input.displayText : panel.draft)

                        Hint {
                            text: panel.words.hint_computer
                            onPushed: panel.pet.ask(text)
                        }
                        Hint {
                            visible: panel.pet.sky !== ""
                            text: panel.words.hint_outside
                            onPushed: panel.pet.ask(text)
                        }
                        Hint {
                            text: panel.words.hint_day
                            onPushed: panel.pet.ask(text)
                        }
                    }
                    Fading {
                        anchors.bottom: parent.bottom
                        shown: chat.offer === "retry"

                        Hint {
                            text: panel.words.retry
                            onPushed: panel.pet.askAgain()
                        }
                    }
                    Fading {
                        anchors.bottom: parent.bottom
                        shown: chat.offer === "new_key"

                        Hint {
                            text: panel.words.new_key
                            onPushed: panel.wanted("chat")
                        }
                    }
                    Fading {
                        anchors.bottom: parent.bottom
                        shown: chat.keyless

                        Label {
                            width: content.width
                            wrapMode: Text.WordWrap
                            text: panel.words.key_about
                            color: panel.soft
                        }
                        Hint {
                            text: panel.words.add_key
                            onPushed: panel.wanted("chat")
                        }
                    }
                }
                Field {
                    width: content.width
                    name: panel.words.write
                    hint: name
                    value: panel.draft
                    enabled: !chat.keyless
                    opacity: chat.keyless ? 0 : 1
                    onSent: panel.send()

                    Behavior on opacity {
                        NumberAnimation {
                            duration: 120
                        }
                    }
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
                    visible: source.visible
                    height: 17
                    verticalAlignment: Text.AlignVCenter
                    text: panel.words.graph_about
                    color: panel.soft
                    font.pixelSize: 11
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

    component Page: Column {
        id: page

        required property bool current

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
        enabled: current
        opacity: current ? 1 : 0

        Behavior on opacity {
            NumberAnimation {
                duration: 120
            }
        }
    }

    PixelButton {
        id: closeButton

        anchors.right: parent.right
        width: 12 * panel.p
        height: 13 * panel.p
        name: panel.words.close
        picture: ["#...#", ".#.#.", "..#..", ".#.#.", "#...#"]
        pictureX: 3
        pictureY: 4
        onPushed: panel.pet.close()
    }
    component HeadButton: PixelButton {
        anchors.right: closeButton.left
        width: 10 * panel.p
        height: 13 * panel.p
        onPushed: panel.pet.toggleSettings()
    }
    HeadButton {
        visible: !panel.settingsShown
        name: panel.words.settings
        // Teeth need finer pixels than the rest, still whole ones on the screen
        cell: Math.round(panel.p * Screen.devicePixelRatio / 2) / Screen.devicePixelRatio
        picture: [".....###.....", ".##..###..##.", ".###########.", "..###...###..", "..##.....##..", "###.......###", "###.......###", "###.......###", "..##.....##..", "..###...###..", ".###########.", ".##..###..##.", ".....###....."]
        pictureX: 1
        // Level with the middle of the close button
        pictureY: Math.round(6.5 * (panel.p - cell) * Screen.devicePixelRatio) / Screen.devicePixelRatio / panel.p
    }
    HeadButton {
        visible: panel.settingsShown
        name: panel.words.back
        picture: ["..#...", ".#....", "######", ".#....", "..#..."]
        pictureX: 2
        pictureY: 4
    }
}
