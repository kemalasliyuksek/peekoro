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
    /// All fixed texts, in the user's language.
    readonly property var words: pet.words
    readonly property bool dark: Application.styleHints.colorScheme === Qt.ColorScheme.Dark
    readonly property color fill: dark ? "#2b2530" : "#fff8f6"
    readonly property color line: dark ? "#dd8fa3" : "#c2788c"
    readonly property color ink: dark ? "#f6e9ec" : "#3a2a33"
    readonly property color soft: dark ? "#b39fa9" : "#85707b"
    readonly property color empty: dark ? "#443a48" : "#f1dcdf"
    readonly property color bar: dark ? "#f47797" : "#e0587d"
    readonly property color alarm: dark ? "#ff8a3d" : "#d2500a"

    width: 111 * p
    height: Math.ceil(tall / p) * p

    /// What the user is writing: a place, a key, something in the chat or nothing. The keys arrive at
    /// `input`, which lives in a window that can have the focus.
    property string field: ""
    readonly property bool typing: field !== ""
    /// How much the field takes.
    readonly property int longest: ({
            "chat": 500,
            "key": 300
        })[field] ?? 60
    /// What has been written in the chat and not been sent.
    property string draft: ""
    required property TextInput input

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
    /// The page with words of its own.
    readonly property string looking: settingsShown ? ({
            5: "key",
            6: "personality",
            7: "memory"
        })[options.page] ?? "" : pages.current === "chat" ? "chat" : ""
    onLookingChanged: {
        stopTyping();
        pet.lookAt(looking);
        // The question comes and goes with the page, even when the words stay the same
        tell();
    }

    function hear() {
        said = pet.line;
        chatting = looking === "chat";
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
                "w": bubble.dark ? "#ffffff" : "#8fb4d8"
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

    component Option: Row {
        id: option

        required property int index
        readonly property string name: bubble.pet.settingNames[index]
        /// Shows its percentage also as four blocks.
        readonly property int percent: Number(bubble.pet.traits[index - options.traits] ?? -1)
        height: 17

        function step(up) {
            bubble.pet.stepSetting(index, up);
        }

        Label {
            width: 140
            text: option.name
            color: bubble.soft
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Arrow {
            option: option
            up: false
        }
        Item {
            width: 103
            height: parent.height

            Row {
                visible: option.percent >= 0
                x: 5
                spacing: 3
                anchors.verticalCenter: parent.verticalCenter
                Repeater {
                    model: 4
                    Rectangle {
                        required property int index

                        width: 11
                        height: 9
                        color: index < option.percent / 25 ? bubble.bar : bubble.empty

                        Behavior on color {
                            ColorAnimation {
                                duration: 120
                            }
                        }
                    }
                }
            }
            Label {
                anchors.fill: parent
                anchors.rightMargin: option.percent >= 0 ? 3 : 0
                horizontalAlignment: option.percent >= 0 ? Text.AlignRight : Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
                text: bubble.pet.settingValues[option.index]
                font.weight: Font.DemiBold
            }
        }
        Arrow {
            option: option
            up: true
        }
    }

    component Arrow: PixelButton {
        id: arrow

        required property Option option
        required property bool up

        width: 28
        height: 21
        anchors.verticalCenter: parent.verticalCenter
        name: option.name + (up ? ": next" : ": previous")
        picture: up ? ["#..", ".#.", "..#", ".#.", "#.."] : ["..#", ".#.", "#..", ".#.", "..#"]
        pictureX: 3
        pictureY: 1
        onPushed: if (!repeating.used)
            option.step(up)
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
                arrow.option.step(arrow.up);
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

    /// Deletes something once it is asked to a second time.
    component Drop: Item {
        id: drop

        required property string name
        /// A cross stands there without it.
        property string label: ""
        property bool asking: false
        readonly property real asked: question.implicitWidth
        signal pushed
        signal confirmed

        width: label ? Math.max(offer.implicitWidth, asked) : 7 * bubble.p
        height: 17

        PixelButton {
            visible: opacity > 0
            enabled: bubble.pet.talking && !drop.asking && !drop.label
            opacity: drop.asking || drop.label ? 0 : 1
            anchors.fill: parent
            name: drop.name
            cell: bubble.fine
            picture: ["#...#", ".#.#.", "..#..", ".#.#.", "#...#"]
            pictureX: (width - 5 * cell) / bubble.p - 1
            pictureY: (height - 5 * cell) / 2 / bubble.p
            onPushed: drop.pushed()

            Behavior on opacity {
                NumberAnimation {
                    duration: 120
                }
            }
        }
        Tab {
            id: offer

            visible: opacity > 0
            enabled: !drop.asking
            opacity: drop.label && !drop.asking ? 1 : 0
            anchors.right: parent.right
            text: drop.label
            onPushed: drop.pushed()

            Behavior on opacity {
                NumberAnimation {
                    duration: 120
                }
            }
        }
        Tab {
            id: question

            visible: opacity > 0
            enabled: drop.asking
            opacity: drop.asking ? 1 : 0
            anchors.right: parent.right
            text: bubble.words.sure
            calm: bubble.bar
            onPushed: {
                if (!thinking.running)
                    drop.confirmed();
            }

            Behavior on opacity {
                NumberAnimation {
                    duration: 120
                }
            }
        }
    }

    /// Hides the end of a list. The solid part is below.
    component Shade: Rectangle {
        width: parent.width - 2 * bubble.p
        height: 20
        gradient: Gradient {
            GradientStop {
                position: 0
                color: Qt.alpha(bubble.fill, 0)
            }
            GradientStop {
                position: 0.7
                color: bubble.fill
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

        /// What `bubble.field` is while the user writes here.
        required property string purpose
        required property string name
        /// Stands there while nobody writes.
        property string value: ""
        property string hint: ""
        property bool sends: false
        readonly property bool typing: bubble.field === purpose
        readonly property string content: typing ? bubble.input.displayText : value
        signal sent

        height: 21
        color: bubble.empty

        Item {
            id: room

            x: 6
            width: parent.width - 12 - (field.sends ? 24 : 0)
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
            onClicked: bubble.startTyping(field.purpose)

            Accessible.role: Accessible.EditableText
            Accessible.name: field.name
        }
        PixelButton {
            visible: field.sends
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

    function startTyping(purpose) {
        if (field === purpose)
            return;
        stopTyping();
        field = purpose;
        // Unlike clear(), this also empties what Ctrl+Z would bring back
        input.text = purpose === "chat" ? draft : "";
    }

    function stopTyping() {
        if (!typing)
            return;
        if (field === "chat")
            draft = input.text;
        if (field === "place") {
            searching.stop();
            pet.searchPlace("");
        }
        // A key must be gone before the field shows letters again
        input.text = "";
        field = "";
    }

    function send() {
        if (pet.ask(field === "chat" ? input.text : draft)) {
            draft = "";
            if (field === "chat")
                input.text = "";
        }
    }

    function saveKey() {
        if (field !== "key" || input.text === "")
            return;
        pet.saveKey(input.text);
        stopTyping();
    }

    /// The page on which the settings open next.
    property int goal: 0

    function openSettings(page) {
        goal = page;
        pet.toggleSettings();
    }

    function search() {
        searching.stop();
        pet.searchPlace(input.text);
    }

    Connections {
        target: bubble.input
        function onTextEdited() {
            if (bubble.field === "place")
                searching.restart();
        }
        function onAccepted() {
            if (bubble.field === "chat")
                bubble.send();
            else if (bubble.field === "key")
                bubble.saveKey();
            else if (bubble.pet.places.length > 0 && !searching.running)
                bubble.choose(0);
            else
                bubble.search();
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
    Timer {
        id: searching

        // Not for every letter
        interval: 600
        onTriggered: bubble.search()
    }

    function choose(index) {
        pet.choosePlace(index);
        stopTyping();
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
                            onPushed: bubble.openSettings(7)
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
                            shown: chat.offer === "hints" && !(bubble.field === "chat" ? bubble.input.displayText : bubble.draft)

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
                                onPushed: bubble.openSettings(5)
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
                                onPushed: bubble.openSettings(5)
                            }
                        }
                    }
                    Field {
                        width: content.width
                        purpose: "chat"
                        name: bubble.words.write
                        hint: name
                        value: bubble.draft
                        sends: true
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
            id: options

            /// How many settings the first page has.
            readonly property int split: 5
            /// The one that stands on the page about the weather.
            readonly property int rain: 8
            /// The first one on the page about AI agents.
            readonly property int agents: 9
            /// And on the one about exchange rates.
            readonly property int rates: 13
            /// The switch for the chat.
            readonly property int chat: 18
            /// The first one on the page about Peeko's personality.
            readonly property int traits: 19
            /// The switch for the memory.
            readonly property int memory: 24
            property int page: 0
            property bool sure: false
            /// The same for the key.
            property bool keySure: false

            visible: bubble.settingsShown
            onVisibleChanged: {
                page = visible ? bubble.goal : 0;
                bubble.goal = 0;
                sure = false;
            }
            onPageChanged: {
                sure = false;
                keySure = false;
                memory.ask(-1);
                bubble.stopTyping();
            }
            spacing: parent.spacing

            Repeater {
                // Only the number, so that other words do not make new rows under the pointer
                model: bubble.pet.settingNames.length
                Option {
                    visible: options.page === (index < options.split ? 0 : index < options.rain ? 1 : index < options.agents ? -1 : index < options.rates ? 3 : index < options.chat ? 4 : index < options.traits ? 5 : index < options.memory ? 6 : 7)
                        // What to tell matters only while it watches
                        && (index <= options.agents || index >= options.rates || bubble.pet.agentsShown)
                        && (index <= options.rates || index >= options.chat || bubble.pet.ratesShown)
                }
            }
            Label {
                // The switches for the news take its place
                visible: options.page === 3 && !bubble.pet.agentsShown
                width: parent.width
                height: 3 * 17 + 2 * options.spacing
                topPadding: 3
                wrapMode: Text.WordWrap
                text: bubble.words.agents_about
                color: bubble.soft
                font.pixelSize: 11
            }
            Label {
                visible: options.page === 4 && !bubble.pet.ratesShown
                width: parent.width
                height: 2 * 17 + options.spacing
                topPadding: 3
                wrapMode: Text.WordWrap
                text: bubble.words.rates_about
                color: bubble.soft
                font.pixelSize: 11
            }
            Row {
                visible: options.page === 4 && !bubble.pet.ratesShown
                spacing: 4

                Label {
                    height: 17
                    verticalAlignment: Text.AlignVCenter
                    text: bubble.words.data_by_start
                    color: bubble.soft
                    font.pixelSize: 11
                }
                Link {
                    text: "Frankfurter"
                    target: "https://frankfurter.dev/"
                }
            }
            Row {
                visible: options.page === 5
                height: 17

                Label {
                    width: 62
                    text: bubble.words.key
                    color: bubble.soft
                    opacity: bubble.pet.chatShown ? 1 : 0

                    Behavior on opacity {
                        NumberAnimation {
                            duration: 120
                        }
                    }
                    font.weight: Font.DemiBold
                    anchors.verticalCenter: parent.verticalCenter
                }
                Item {
                    id: keyPlace

                    readonly property bool asks: bubble.pet.chatShown && bubble.pet.keyState === "missing"
                    width: 237
                    height: 17

                    Fading {
                        shown: keyPlace.asks

                        Field {
                            width: keyPlace.width
                            purpose: "key"
                            name: bubble.words.key
                            hint: bubble.words.paste_key
                            sends: true
                            onSent: bubble.saveKey()
                        }
                        // The field is taller than its row
                        transform: Translate {
                            y: -2
                        }
                    }
                    Fading {
                        shown: bubble.pet.chatShown && !keyPlace.asks

                        Label {
                            height: 17
                            verticalAlignment: Text.AlignVCenter
                            text: bubble.pet.keyState === "stored" ? bubble.words.key_stored : bubble.words.key_asking
                            font.weight: Font.DemiBold
                        }
                    }
                    Fading {
                        anchors.right: parent.right
                        shown: bubble.pet.chatShown && bubble.pet.keyState === "stored"

                        Tab {
                            text: options.keySure ? bubble.words.sure : bubble.words.forget_key
                            onPushed: {
                                if (options.keySure)
                                    bubble.pet.forgetKey();
                                options.keySure = !options.keySure;
                            }
                        }
                    }
                }
            }
            Label {
                visible: options.page === 5
                width: parent.width
                height: 2 * 17 + options.spacing
                wrapMode: Text.WordWrap
                text: bubble.words.chat_about
                color: bubble.soft
                font.pixelSize: 11
            }
            Row {
                visible: options.page === 5
                spacing: 4

                Label {
                    height: 17
                    verticalAlignment: Text.AlignVCenter
                    text: bubble.words.get_key
                    color: bubble.soft
                    font.pixelSize: 11
                }
                Link {
                    text: "Claude Console"
                    target: "https://platform.claude.com/settings/keys"
                }
            }
            Item {
                id: memory

                /// What the list shows. Follows the pet once a movement is over.
                property var shown: []
                /// The note that is asked about, or the number of notes for all of them.
                property int asking: -1
                readonly property bool open: visible && bubble.open

                visible: options.page === 7
                width: parent.width
                height: 4 * 17 + 3 * options.spacing

                function ask(index) {
                    asking = index;
                    // A double click must not answer the question
                    if (index >= 0)
                        thinking.restart();
                }

                function follow() {
                    if (leaving.running || shown.join("\n") === bubble.pet.notes.join("\n"))
                        return;
                    if (open && shown.length > 0)
                        turningOver.restart();
                    else
                        show();
                }

                function show() {
                    ask(-1);
                    // The same notes as before make no new rows, so one that stays has to come back
                    if (leaving.target)
                        leaving.target.presence = 1;
                    shown = bubble.pet.notes;
                }

                Component.onCompleted: show()
                onVisibleChanged: {
                    if (visible)
                        list.contentY = 0;
                }

                Timer {
                    id: thinking

                    interval: 400
                }
                Connections {
                    target: bubble.pet
                    function onNotesChanged() {
                        memory.follow();
                    }
                }
                SequentialAnimation {
                    id: turningOver

                    NumberAnimation {
                        target: list
                        property: "opacity"
                        to: 0
                        duration: 90
                    }
                    ScriptAction {
                        script: memory.show()
                    }
                    NumberAnimation {
                        target: list
                        property: "opacity"
                        to: 1
                        duration: 120
                    }
                }
                NumberAnimation {
                    id: leaving

                    property: "presence"
                    to: 0
                    duration: 160
                    easing.type: Easing.InOutQuad
                    onFinished: {
                        const rest = memory.shown.filter((_, i) => i !== target.index);
                        // Everything stands where it belongs, unless the note could not be deleted
                        if (rest.length > 0 && rest.join("\n") === bubble.pet.notes.join("\n"))
                            memory.show();
                        else
                            turningOver.restart();
                    }
                }

                Fading {
                    shown: memory.shown.length === 0 && !bubble.pet.notesUsed

                    Label {
                        width: memory.width
                        topPadding: 3
                        wrapMode: Text.WordWrap
                        text: bubble.words.memory_about
                        color: bubble.soft
                        font.pixelSize: 11
                    }
                }
                Fading {
                    shown: memory.shown.length === 0 && bubble.pet.notesUsed

                    Label {
                        width: memory.width
                        topPadding: 3
                        wrapMode: Text.WordWrap
                        text: bubble.words.memory_empty
                        color: bubble.soft
                    }
                }
                Flickable {
                    id: list

                    readonly property real below: contentHeight - height - contentY

                    visible: memory.shown.length > 0
                    anchors.fill: parent
                    contentHeight: rows.height
                    boundsBehavior: Flickable.StopAtBounds
                    clip: true
                    onBelowChanged: {
                        if (below < 0 && contentY > 0)
                            contentY = Math.max(0, contentY + below);
                    }

                    Column {
                        id: rows

                        Repeater {
                            model: memory.shown
                            Item {
                                id: note

                                required property string modelData
                                required property int index
                                /// 1 there, 0 gone
                                property real presence: 1

                                width: list.width - 5 * bubble.p
                                height: (written.height + options.spacing) * presence
                                opacity: presence
                                clip: presence < 1

                                Label {
                                    id: written

                                    // Leaves room for the question, so that it never wraps anew
                                    width: parent.width - Math.max(drop.width, drop.asked) - 6
                                    text: note.modelData
                                    // An AI has written it
                                    textFormat: Text.PlainText
                                    wrapMode: Text.Wrap
                                    lineHeightMode: Text.FixedHeight
                                    lineHeight: 16
                                    color: bubble.pet.notesUsed ? bubble.ink : bubble.soft

                                    Behavior on color {
                                        ColorAnimation {
                                            duration: 120
                                        }
                                    }
                                }
                                Drop {
                                    id: drop

                                    anchors.right: parent.right
                                    name: bubble.words.forget_note + ": " + note.modelData
                                    asking: memory.asking === note.index
                                    onPushed: memory.ask(note.index)
                                    onConfirmed: {
                                        // One is on its way out already
                                        if (leaving.running)
                                            return;
                                        leaving.target = note;
                                        leaving.start();
                                        memory.ask(-1);
                                        bubble.pet.forgetNote(note.modelData);
                                    }
                                }
                            }
                        }
                        Item {
                            width: list.width - 5 * bubble.p
                            height: 17 + 5

                            Label {
                                anchors.bottom: parent.bottom
                                height: 17
                                verticalAlignment: Text.AlignVCenter
                                text: bubble.words.memory_sent
                                color: bubble.soft
                                font.pixelSize: 11
                                opacity: bubble.pet.notesUsed ? 1 : 0

                                Behavior on opacity {
                                    NumberAnimation {
                                        duration: 120
                                    }
                                }
                            }
                            Drop {
                                anchors.right: parent.right
                                anchors.bottom: parent.bottom
                                name: bubble.words.forget_notes
                                label: name
                                asking: memory.asking === memory.shown.length
                                onPushed: memory.ask(memory.shown.length)
                                onConfirmed: {
                                    if (!leaving.running)
                                        bubble.pet.forgetNotes();
                                }
                            }
                        }
                    }
                }
                // Lines that are cut in half fade out
                Shade {
                    visible: list.visible
                    opacity: Math.min(1, Math.max(0, list.contentY) / height)
                    rotation: 180
                }
                Shade {
                    visible: list.visible
                    anchors.bottom: parent.bottom
                    opacity: Math.min(1, Math.max(0, list.below) / height)
                }
                Rectangle {
                    // How far it is scrolled
                    property real needed: list.contentHeight > list.height ? 1 : 0

                    visible: list.visible
                    opacity: needed * list.opacity
                    anchors.right: parent.right
                    width: bubble.p
                    height: parent.height
                    color: bubble.empty

                    Behavior on needed {
                        enabled: memory.open
                        NumberAnimation {
                            duration: 120
                        }
                    }
                    Rectangle {
                        readonly property real share: Math.min(1, list.height / Math.max(1, list.contentHeight))

                        width: parent.width
                        height: Math.round(parent.height * share / bubble.p) * bubble.p
                        y: Math.round(list.contentY / Math.max(1, list.contentHeight - list.height) * (parent.height - height) / bubble.p) * bubble.p
                        color: bubble.bar
                    }
                }
            }
            Row {
                visible: options.page === 2
                height: 17

                Label {
                    width: 50
                    text: bubble.words.city
                    color: bubble.soft
                    font.weight: Font.DemiBold
                    anchors.verticalCenter: parent.verticalCenter
                }
                Field {
                    width: 249
                    anchors.verticalCenter: parent.verticalCenter
                    purpose: "place"
                    name: bubble.words.city
                    value: bubble.pet.placeName
                    hint: bubble.words.no_city
                }
            }
            Item {
                visible: options.page === 2
                width: parent.width
                height: 3 * 17 + 2 * options.spacing

                Column {
                    spacing: options.spacing
                    visible: bubble.typing

                    Label {
                        visible: text !== ""
                        height: 17
                        text: bubble.pet.searchNote
                        color: bubble.soft
                    }
                    Repeater {
                        model: bubble.pet.places
                        Tab {
                            required property int index
                            required property string modelData

                            width: content.width
                            elide: Text.ElideRight
                            text: modelData
                            onPushed: bubble.choose(index)
                        }
                    }
                }
                Column {
                    spacing: options.spacing
                    visible: !bubble.typing

                    Option {
                        index: options.rain
                    }
                    Tab {
                        // Keeps its room, so that the links below never slide under the pointer
                        text: bubble.words.forget_city
                        enabled: bubble.pet.placeName !== ""
                        opacity: enabled ? 1 : 0
                        onPushed: bubble.pet.forgetPlace()
                    }
                    Row {
                        spacing: 4
                        Label {
                            height: 17
                            verticalAlignment: Text.AlignVCenter
                            text: bubble.words.data_by_start
                            color: bubble.soft
                            font.pixelSize: 11
                        }
                        Link {
                            text: "Open-Meteo"
                            target: "https://open-meteo.com/"
                        }
                        Label {
                            height: 17
                            verticalAlignment: Text.AlignVCenter
                            text: bubble.words.and
                            color: bubble.soft
                            font.pixelSize: 11
                        }
                        Link {
                            text: "GeoNames"
                            target: "https://www.geonames.org/"
                        }
                    }
                }
            }
            Item {
                // All pages are as tall as the longest, so the tabs stay under the pointer
                readonly property int rows: [0, 2, 1, 1, bubble.pet.ratesShown ? 0 : 1, 0, 0, 0][options.page]

                visible: rows > 0
                width: 1
                height: rows * 17 + (rows - 1) * options.spacing
            }
            Column {
                topPadding: 3
                width: parent.width
                spacing: 3

                Row {
                    spacing: 16

                    Tab {
                        text: bubble.words.habits
                        current: options.page === 0
                        onPushed: options.page = 0
                    }
                    Tab {
                        text: bubble.words.heat
                        current: options.page === 1
                        onPushed: options.page = 1
                    }
                    Tab {
                        text: bubble.words.weather
                        current: options.page === 2
                        onPushed: options.page = 2
                    }
                    Tab {
                        text: bubble.words.agents
                        current: options.page === 3
                        onPushed: options.page = 3
                    }
                }
                Item {
                    width: parent.width
                    height: 17

                    Row {
                        spacing: 16

                        Tab {
                            text: bubble.words.rates
                            current: options.page === 4
                            onPushed: options.page = 4
                        }
                        Tab {
                            text: bubble.words.chat
                            current: options.page === 5
                            onPushed: options.page = 5
                        }
                        Tab {
                            text: bubble.words.personality
                            current: options.page === 6
                            onPushed: options.page = 6
                        }
                        Tab {
                            // Notes can be deleted even when nobody chats any more
                            enabled: bubble.pet.chatShown || bubble.pet.notes.length > 0 || current
                            opacity: enabled ? 1 : 0
                            text: bubble.words.memory
                            current: options.page === 7
                            onPushed: options.page = 7

                            Behavior on opacity {
                                NumberAnimation {
                                    duration: 120
                                }
                            }
                        }
                    }
                    Tab {
                        anchors.right: parent.right
                        text: options.sure ? bubble.words.sure : bubble.words.reset
                        onPushed: {
                            if (options.sure)
                                bubble.pet.resetSettings();
                            options.sure = !options.sure;
                        }
                    }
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
