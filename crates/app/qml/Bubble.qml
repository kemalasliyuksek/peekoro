import QtQuick
import dev.peekoro.app

// What Peeko says, with the readings below it. Built from sprite-sized pixels.
Item {
    id: bubble

    required property PetView pet
    /// Height of Peeko's face, which the tail points at.
    required property real faceY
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
    property string said: ""
    /// The question it answers with that.
    property string asked: ""
    /// What that answer has done to the notes about the user.
    property string change: ""
    /// Those words belong to the chat. The layout changes with them, while they cannot be seen.
    property bool chatting: false
    readonly property bool lookingAtChat: !settingsShown && pages.current === "chat"
    onLookingAtChatChanged: {
        stopTyping();
        pet.lookAtChat(lookingAtChat);
        // The question comes and goes with the page, even when the words stay the same
        tell();
    }

    function hear() {
        said = pet.line;
        chatting = lookingAtChat;
        asked = chatting ? pet.chatQuestion : "";
        change = chatting ? pet.chatChange : "";
    }

    function tell() {
        if (turning.running)
            return;
        if (open || changing.running)
            changing.restart();
        else
            hear();
    }

    SequentialAnimation {
        id: changing

        NumberAnimation {
            target: head
            property: "opacity"
            to: 0
            duration: 90
        }
        ScriptAction {
            script: bubble.hear()
        }
        NumberAnimation {
            target: head
            property: "opacity"
            to: 1
            duration: 120
        }
    }

    Behavior on tall {
        // Qt lays the rows out only once the bubble is visible. It opens at its size, not growing.
        enabled: bubble.opacity === 1
        NumberAnimation {
            duration: 160
            easing.type: Easing.InOutQuad
        }
    }
    Connections {
        target: bubble.pet
        function onSettingsOpenChanged() {
            turning.restart();
        }
        function onLanguageChosen() {
            turning.restart();
        }
        function onLineChanged() {
            bubble.tell();
        }
        function onChatQuestionChanged() {
            bubble.tell();
        }
        function onChatChangeChanged() {
            bubble.tell();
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
                bubble.pet.speak();
                bubble.settingsShown = bubble.pet.settingsOpen;
                bubble.hear();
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
        ScriptAction {
            script: bubble.hear()
        }
    }
    y: Math.max(0, Math.min(parent.height - height, Math.round((faceY - height / 2) / p) * p))

    component Label: Text {
        color: bubble.ink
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
            color: bubble.soft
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
                    color: index >= Math.max(reading.value > 0 ? 1 : 0, Math.round(reading.value * blocks.count / 100)) ? bubble.empty : reading.alarming ? bubble.alarm : bubble.bar
                }
            }
        }
        Label {
            width: 38
            horizontalAlignment: Text.AlignRight
            text: reading.instead || bubble.words.percent.arg(reading.value)
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Label {
            width: 38
            horizontalAlignment: Text.AlignRight
            text: reading.note
            color: reading.alarming ? bubble.alarm : bubble.soft
            font.weight: reading.alarming ? Font.DemiBold : Font.Normal
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    component PixelPicture: Item {
        id: drawing

        /// One string per row. # is a pixel, other letters have a colour of their own.
        required property var picture
        property real cell: bubble.p
        property color tint: bubble.soft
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
        property real cell: bubble.p
        property real pictureX: 0
        property real pictureY: 0
        property bool lit: false
        signal pushed

        hoverEnabled: true
        enabled: bubble.pet.talking
        cursorShape: Qt.PointingHandCursor
        onClicked: pushed()

        Accessible.role: Accessible.Button
        Accessible.name: name
        Accessible.onPressAction: pushed()

        PixelPicture {
            x: button.pictureX * bubble.p
            y: button.pictureY * bubble.p
            picture: button.picture
            cell: button.cell
            tint: button.containsMouse || button.lit ? bubble.bar : bubble.soft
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
            bubble.pet.stepSetting(option.index, up);
        }

        Label {
            width: 140
            text: quick.option.name
            color: bubble.soft
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        MouseArea {
            visible: quick.toggles
            width: 159
            height: parent.height
            enabled: bubble.pet.talking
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
                width: 11 * bubble.p
                height: 5 * bubble.p
                step: bubble.p
                thick: bubble.p
                tint: on ? bubble.bar : bubble.empty

                Behavior on tint {
                    ColorAnimation {
                        duration: 120
                    }
                }
                Rectangle {
                    x: (track.on ? 7 : 1) * bubble.p
                    y: bubble.p
                    width: 3 * bubble.p
                    height: width
                    color: track.on ? bubble.fill : bubble.soft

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
            text: bubble.pet.settingValues[quick.option.index]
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
        property color calm: bubble.soft
        readonly property bool hovered: area.containsMouse
        signal pushed

        color: current || hovered ? bubble.bar : calm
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
            enabled: bubble.pet.talking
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
        visible: bubble.pet.sky !== ""

        Link {
            // Open-Meteo asks for a link next to its data. The settings name it.
            width: 50
            height: implicitHeight
            text: bubble.words.outside
            target: "https://open-meteo.com/"
            // Looks like the names of the other rows
            color: bubble.soft
            font.pixelSize: 13
            font.weight: Font.DemiBold
            font.underline: false
            anchors.verticalCenter: parent.verticalCenter
            Accessible.description: "Open-Meteo"
        }
        PixelPicture {
            cell: Math.round(bubble.p * Screen.devicePixelRatio / 2) / Screen.devicePixelRatio
            anchors.verticalCenter: parent.verticalCenter
            picture: ({
                    "clear": ["...y...", ".y...y.", "..yyy..", "y.yyy.y", "..yyy..", ".y...y.", "...y..."],
                    "night": ["..yyy..", ".yy....", "yy.....", "yy.....", "yy....y", ".yyyyy.", "..yyy.."],
                    "cloudy": [".......", "..##...", ".####..", ".#####.", "#######", "#######", "......."],
                    "fog": [".......", "#####..", ".......", ".######", ".......", "#####..", "......."],
                    "rain": ["..###..", ".#####.", "#######", ".......", "b..b..b", ".......", ".b..b.."],
                    "snow": ["..###..", ".#####.", "#######", ".......", "w..w..w", ".......", ".w..w.."],
                    "storm": ["..###..", ".#####.", "#######", "...yy..", "..yy...", "...yy..", "...y..."]
                })[bubble.pet.sky] ?? ["......."]
            Accessible.role: Accessible.Graphic
            Accessible.name: bubble.pet.sky
        }
        Label {
            text: bubble.pet.outside
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    component Agent: Row {
        id: agent

        required property int index
        readonly property bool waiting: bubble.pet.agentStates[index] === "waiting"

        height: 17

        Label {
            width: 207
            text: bubble.pet.agentFolders[agent.index] ?? ""
            elide: Text.ElideRight
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Label {
            width: 92
            horizontalAlignment: Text.AlignRight
            text: agent.waiting ? bubble.words.waits : bubble.words.works
            color: agent.waiting ? bubble.alarm : bubble.soft
            font.weight: agent.waiting ? Font.DemiBold : Font.Normal
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    component Rate: Row {
        id: rate

        required property int index
        readonly property string change: bubble.pet.rateChanges[index] ?? ""
        readonly property string graph: bubble.pet.rateGraphs[index] ?? ""

        height: 17
        spacing: 8

        Label {
            width: 62
            text: bubble.pet.rateNames[rate.index] ?? ""
            color: bubble.soft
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
                    color: index === rate.graph.length - 1 ? bubble.bar : Qt.tint(bubble.fill, Qt.alpha(bubble.bar, 0.45))
                }
            }
        }
        Label {
            width: 68
            horizontalAlignment: Text.AlignRight
            text: bubble.pet.ratePrices[rate.index] ?? ""
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Label {
            width: 64
            horizontalAlignment: Text.AlignRight
            text: rate.change
            color: bubble.soft
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    /// The time today or tomorrow, the day if it is further away.
    function moment(seconds) {
        if (seconds === "")
            return "";
        const at = new Date(seconds * 1000);
        const soon = at - Date.now() < 20 * 3600 * 1000;
        return at.toLocaleString(Qt.locale(bubble.words.locale), soon ? "HH:mm" : "ddd");
    }

    component Field: Rectangle {
        id: field

        required property string name
        /// Stands there while nobody writes.
        property string value: ""
        property string hint: ""
        readonly property bool typing: bubble.typing
        readonly property string content: typing ? bubble.input.displayText : value
        signal sent

        height: 21
        color: bubble.empty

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
                color: field.content ? bubble.ink : bubble.soft
                font.weight: Font.DemiBold
            }
            TextMetrics {
                id: before

                font: written.font
                text: field.typing ? bubble.input.displayText.slice(0, bubble.input.cursorPosition) : ""
            }
            Rectangle {
                id: caret

                visible: field.typing
                x: written.x + before.advanceWidth
                y: 4
                width: 2
                height: 13
                color: bubble.bar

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
            enabled: bubble.pet.talking && field.enabled
            cursorShape: Qt.IBeamCursor
            onClicked: bubble.startTyping()

            Accessible.role: Accessible.EditableText
            Accessible.name: field.name
        }
        PixelButton {
            anchors.right: parent.right
            width: 9 * bubble.p
            height: parent.height
            name: bubble.words.send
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
            cell: bubble.fine
            tint: bubble.bar
        }
        Tab {
            text: hint.text
            calm: bubble.ink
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
        target: bubble.input
        function onAccepted() {
            bubble.send();
        }
    }
    Connections {
        target: bubble.pet
        function onTalkingChanged() {
            if (!bubble.pet.talking)
                bubble.stopTyping();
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
            readonly property color shade: modelData === 0 ? bubble.line : bubble.fill

            x: modelData * bubble.p
            y: modelData * bubble.p
            width: bubble.width - 2 * x
            height: bubble.height - 2 * y

            Repeater {
                model: 3
                Rectangle {
                    required property int index

                    x: index * bubble.p
                    y: (2 - index) * bubble.p
                    width: shell.width - 2 * x
                    height: shell.height - 2 * y
                    color: shell.shade
                }
            }
        }
    }
    Repeater {
        model: [7, 5, 3, 1]
        Item {
            required property int modelData
            required property int index

            x: bubble.width + (index - 1) * bubble.p
            y: Math.round((bubble.faceY - bubble.y) / bubble.p) * bubble.p - (modelData + 1) / 2 * bubble.p
            Rectangle {
                width: bubble.p
                height: (parent.modelData + 2) * bubble.p
                color: bubble.line
            }
            Rectangle {
                y: bubble.p
                width: bubble.p
                height: parent.modelData * bubble.p
                color: bubble.fill
            }
        }
    }

    Column {
        id: content

        readonly property real room: height + 24

        // Holds on to the top while the bubble grows or shrinks around it
        y: 12 + (Math.ceil(room / bubble.p) * bubble.p - room) / 2
        anchors.horizontalCenter: parent.horizontalCenter
        width: 299
        spacing: 5
        // Together with `tall`, so that the words never run ahead of the bubble
        move: Transition {
            enabled: bubble.open
            NumberAnimation {
                property: "y"
                duration: 160
                easing.type: Easing.InOutQuad
            }
        }

        Item {
            id: top

            /// The chat fills the empty part below with its answer, so the tabs stay in place.
            readonly property real usual: line.single + content.spacing + pages.height
            readonly property real wanted: head.height + content.spacing + (bubble.chatting ? chat.height : pages.height)

            width: parent.width
            height: bubble.settingsShown ? head.height : bubble.chatting ? Math.max(usual, wanted) : wanted

            Column {
                id: head

                // Leaves the corner to the buttons
                width: parent.width - 16 * bubble.p
                spacing: content.spacing

                Row {
                    visible: bubble.asked !== ""
                    spacing: 10

                    Label {
                        width: head.width - 4 * bubble.p - (mark.visible ? mark.width + parent.spacing : 0)
                        height: 17
                        verticalAlignment: Text.AlignVCenter
                        text: bubble.words.you + " " + bubble.asked.replace(/\s+/g, " ")
                        textFormat: Text.PlainText
                        elide: Text.ElideRight
                        color: bubble.soft
                    }
                    Row {
                        id: mark

                        visible: bubble.change !== ""
                        spacing: 5

                        PixelPicture {
                            anchors.verticalCenter: parent.verticalCenter
                            cell: bubble.fine
                            // A bookmark, empty once something is forgotten
                            picture: bubble.change === "noted" ? ["#####", "#####", "#####", "#####", "#####", "##.##", "#...#"] : ["#####", "#...#", "#...#", "#...#", "#.#.#", "##.##", "#...#"]
                            tint: bubble.bar
                        }
                        Tab {
                            text: bubble.change === "noted" ? bubble.words.noted : bubble.words.forgotten
                            calm: bubble.bar
                            font.underline: hovered
                            onPushed: bubble.wanted("memory")
                        }
                    }
                }
                Label {
                    id: line

                    readonly property real single: Math.ceil(metrics.height) + bottomPadding

                    width: parent.width
                    text: bubble.said
                    // An AI may write anything
                    textFormat: Text.PlainText
                    wrapMode: Text.Wrap
                    font.pixelSize: text.length > 160 ? 13 : 15
                    font.weight: Font.Bold
                    bottomPadding: 3

                    FontMetrics {
                        id: metrics

                        font.family: line.font.family
                        font.pixelSize: 15
                        font.weight: Font.Bold
                    }
                }
            }
            Item {
                id: pages

                property string wanted: "computer"
                readonly property string current: wanted === "agents" && bubble.pet.agentsShown || wanted === "rates" && bubble.pet.ratesShown || wanted === "chat" && bubble.pet.chatShown ? wanted : "computer"

                visible: !bubble.settingsShown
                width: parent.width
                // All are equally tall, so the tabs stay under the pointer
                height: Math.max(computer.height, bubble.pet.agentsShown ? others.height : 0, bubble.pet.ratesShown ? money.height : 0, bubble.pet.chatShown ? chat.most : 0)
                y: (bubble.chatting ? line.single : head.height) + content.spacing

                Behavior on y {
                    enabled: bubble.open
                    NumberAnimation {
                        duration: 160
                        easing.type: Easing.InOutQuad
                    }
                }

                Page {
                    id: computer

                    current: pages.current === "computer"

                    Reading {
                        name: "CPU"
                        value: bubble.pet.cpu
                        temperature: bubble.pet.cpuTemp
                        alarming: bubble.pet.cpuHot
                    }
                    Reading {
                        name: "iGPU"
                        value: bubble.pet.integrated
                        temperature: bubble.pet.integratedTemp
                    }
                    Reading {
                        name: bubble.pet.gpuLabel
                        value: bubble.pet.gpu
                        temperature: bubble.pet.gpuTemp
                        alarming: bubble.pet.gpuHot
                        instead: bubble.pet.gpuAsleep ? bubble.words.asleep : ""
                    }
                    Reading {
                        name: "RAM"
                        value: bubble.pet.ram
                    }
                    Reading {
                        name: bubble.words.battery
                        value: bubble.pet.battery
                    }
                    Outside {}
                }
                Page {
                    id: others

                    current: pages.current === "agents"

                    Repeater {
                        model: bubble.pet.agentFolders.length
                        Agent {}
                    }
                    Label {
                        visible: text !== ""
                        height: 17
                        verticalAlignment: Text.AlignVCenter
                        text: bubble.pet.agentsNote
                        color: bubble.soft
                    }
                    Repeater {
                        model: bubble.pet.limitNames.length
                        Reading {
                            required property int index

                            name: bubble.pet.limitNames[index] ?? ""
                            value: Number(bubble.pet.limitValues[index] ?? -1)
                            alarming: value >= 90
                            note: bubble.moment(bubble.pet.limitResets[index] ?? "")
                        }
                    }
                }
                Page {
                    id: chat

                    /// With what a missing key means, which is the longest beside an answer.
                    readonly property real most: 86 + spacing + 21
                    /// Stays at the bottom, whatever happens above.
                    property real floor: top.height
                    readonly property string offer: bubble.pet.chatOffer
                    readonly property bool keyless: offer === "add_key"

                    Behavior on floor {
                        enabled: bubble.open
                        NumberAnimation {
                            duration: 160
                            easing.type: Easing.InOutQuad
                        }
                    }

                    y: floor - pages.y - height
                    current: pages.current === "chat"

                    Item {
                        width: parent.width
                        // The hints and what a missing key means need room, an answer brings its own
                        height: chat.offer === "" ? 0 : chat.offer === "retry" || chat.offer === "new_key" ? 17 : 86

                        Fading {
                            shown: chat.offer === "hints" && !(bubble.typing ? bubble.input.displayText : bubble.draft)

                            Hint {
                                text: bubble.words.hint_computer
                                onPushed: bubble.pet.ask(text)
                            }
                            Hint {
                                visible: bubble.pet.sky !== ""
                                text: bubble.words.hint_outside
                                onPushed: bubble.pet.ask(text)
                            }
                            Hint {
                                text: bubble.words.hint_day
                                onPushed: bubble.pet.ask(text)
                            }
                        }
                        Fading {
                            shown: chat.offer === "retry"

                            Hint {
                                text: bubble.words.retry
                                onPushed: bubble.pet.askAgain()
                            }
                        }
                        Fading {
                            shown: chat.offer === "new_key"

                            Hint {
                                text: bubble.words.new_key
                                onPushed: bubble.wanted("chat")
                            }
                        }
                        Fading {
                            shown: chat.keyless

                            Label {
                                width: content.width
                                wrapMode: Text.WordWrap
                                text: bubble.words.key_about
                                color: bubble.soft
                            }
                            Hint {
                                text: bubble.words.add_key
                                onPushed: bubble.wanted("chat")
                            }
                        }
                    }
                    Field {
                        width: content.width
                        name: bubble.words.write
                        hint: name
                        value: bubble.draft
                        enabled: !chat.keyless
                        opacity: chat.keyless ? 0 : 1
                        onSent: bubble.send()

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
                        model: bubble.pet.rateNames.length
                        Rate {}
                    }
                    Row {
                        height: 17
                        spacing: 4

                        Label {
                            height: 17
                            verticalAlignment: Text.AlignVCenter
                            text: bubble.pet.ratesNote
                            color: bubble.soft
                            font.pixelSize: 11
                        }
                        Label {
                            visible: source.visible
                            height: 17
                            verticalAlignment: Text.AlignVCenter
                            text: bubble.words.data_by
                            color: bubble.soft
                            font.pixelSize: 11
                        }
                        Link {
                            id: source

                            visible: bubble.pet.rateNames.length > 0
                            text: "Frankfurter"
                            target: "https://frankfurter.dev/"
                        }
                    }
                    Label {
                        visible: source.visible
                        height: 17
                        verticalAlignment: Text.AlignVCenter
                        text: bubble.words.graph_about
                        color: bubble.soft
                        font.pixelSize: 11
                    }
                }
            }
        }
        Row {
            visible: !bubble.settingsShown && (bubble.pet.agentsShown || bubble.pet.ratesShown || bubble.pet.chatShown)
            topPadding: 3
            spacing: 16

            Tab {
                text: bubble.words.computer
                current: pages.current === "computer"
                onPushed: pages.wanted = "computer"
            }
            Tab {
                visible: bubble.pet.agentsShown
                text: bubble.words.agents
                current: pages.current === "agents"
                onPushed: {
                    pages.wanted = "agents";
                    bubble.pet.lookAtAgents();
                }
            }
            Tab {
                visible: bubble.pet.ratesShown
                text: bubble.words.rates
                current: pages.current === "rates"
                onPushed: pages.wanted = "rates"
            }
            Tab {
                visible: bubble.pet.chatShown
                text: bubble.words.chat
                current: pages.current === "chat"
                onPushed: pages.wanted = "chat"
            }
        }
        Column {
            visible: bubble.settingsShown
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
                    cell: bubble.fine
                    picture: ["#########", "#########", "#.......#", "#.......#", "#.......#", "#########"]
                    tint: bubble.bar
                }
                Tab {
                    id: all

                    text: bubble.words.all_settings
                    calm: bubble.bar
                    font.underline: hovered
                    onPushed: bubble.wanted("")
                }
            }
        }
    }

    component Page: Column {
        id: page

        required property bool current

        spacing: content.spacing
        add: Transition {
            enabled: bubble.open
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
            SequentialAnimation {
                PauseAnimation {
                    // An answer reaches into the page and has to leave first
                    duration: page !== chat && bubble.chatting ? 90 : 0
                }
                NumberAnimation {
                    duration: 120
                }
            }
        }
    }

    PixelButton {
        id: closeButton

        anchors.right: parent.right
        width: 12 * bubble.p
        height: 13 * bubble.p
        name: bubble.words.close
        picture: ["#...#", ".#.#.", "..#..", ".#.#.", "#...#"]
        pictureX: 3
        pictureY: 4
        onPushed: bubble.pet.close()
    }
    component HeadButton: PixelButton {
        anchors.right: closeButton.left
        width: 10 * bubble.p
        height: 13 * bubble.p
        onPushed: bubble.pet.toggleSettings()
    }
    HeadButton {
        visible: !bubble.settingsShown
        name: bubble.words.settings
        // Teeth need finer pixels than the rest, still whole ones on the screen
        cell: Math.round(bubble.p * Screen.devicePixelRatio / 2) / Screen.devicePixelRatio
        picture: [".....###.....", ".##..###..##.", ".###########.", "..###...###..", "..##.....##..", "###.......###", "###.......###", "###.......###", "..##.....##..", "..###...###..", ".###########.", ".##..###..##.", ".....###....."]
        pictureX: 1
        // Level with the middle of the close button
        pictureY: Math.round(6.5 * (bubble.p - cell) * Screen.devicePixelRatio) / Screen.devicePixelRatio / bubble.p
    }
    HeadButton {
        visible: bubble.settingsShown
        name: bubble.words.back
        picture: ["..#...", ".#....", "######", ".#....", "..#..."]
        pictureX: 2
        pictureY: 4
    }
}
