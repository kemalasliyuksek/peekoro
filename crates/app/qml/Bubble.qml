import QtQuick
import dev.peekoro.app

// What Peeko says, with the readings below it. Built from sprite-sized pixels.
Item {
    id: bubble

    required property PetView pet
    /// Height of Peeko's face, which the tail points at.
    required property real faceY
    readonly property real p: pet.pixel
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

    /// The user writes the name of a place. The keys arrive at `input`, which lives in a window that
    /// can have the focus.
    property bool typing: false
    required property TextInput input

    property real tall: content.room
    /// Fully there. What changes from now on is seen.
    readonly property bool open: opacity === 1 && content.opacity === 1
    /// What is on show. Follows the pet through a short fade, never at once.
    property bool settingsShown: false
    property string said: ""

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
            if (!turning.running)
                bubble.said = bubble.pet.line;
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
                bubble.said = bubble.pet.line;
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
            script: bubble.said = bubble.pet.line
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
            tint: button.containsMouse ? bubble.bar : bubble.soft
        }
    }

    component Option: Row {
        id: option

        required property int index
        readonly property string name: bubble.pet.settingNames[index]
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
        Label {
            width: 103
            horizontalAlignment: Text.AlignHCenter
            text: bubble.pet.settingValues[option.index]
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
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
        signal pushed

        color: current || area.containsMouse ? bubble.bar : bubble.soft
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

    component PlaceField: Row {
        height: 17

        Label {
            width: 50
            text: bubble.words.city
            color: bubble.soft
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Rectangle {
            width: 249
            height: 21
            anchors.verticalCenter: parent.verticalCenter
            color: bubble.empty

            Label {
                id: written

                x: 6
                width: parent.width - 12
                clip: true
                // The end of a long name is where the writing goes on
                elide: bubble.typing ? Text.ElideLeft : Text.ElideRight
                anchors.verticalCenter: parent.verticalCenter
                text: bubble.typing ? bubble.input.displayText : bubble.pet.placeName || bubble.words.no_city
                color: bubble.typing || bubble.pet.placeName ? bubble.ink : bubble.soft
                font.weight: Font.DemiBold
            }
            TextMetrics {
                id: before

                font: written.font
                text: bubble.input.displayText.slice(0, bubble.input.cursorPosition)
            }
            Rectangle {
                id: caret

                visible: bubble.typing
                x: Math.min(written.x + before.advanceWidth, parent.width - 5)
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
            MouseArea {
                anchors.fill: parent
                enabled: bubble.pet.talking
                cursorShape: Qt.IBeamCursor
                onClicked: {
                    if (!bubble.typing)
                        bubble.input.clear();
                    bubble.typing = true;
                }

                Accessible.role: Accessible.EditableText
                Accessible.name: bubble.words.city
            }
        }
    }

    function stopTyping() {
        typing = false;
        searching.stop();
        pet.searchPlace("");
    }

    function search() {
        searching.stop();
        pet.searchPlace(input.text);
    }

    Connections {
        target: bubble.input
        function onTextEdited() {
            searching.restart();
        }
        function onAccepted() {
            if (bubble.pet.places.length > 0 && !searching.running)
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
    Timer {
        id: searching

        // Not for every letter
        interval: 600
        onTriggered: bubble.search()
    }

    function choose(index) {
        typing = false;
        searching.stop();
        pet.choosePlace(index);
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

        Label {
            // Leaves the corner to the buttons
            width: parent.width - 16 * bubble.p
            text: bubble.said
            wrapMode: Text.WordWrap
            font.pixelSize: 15
            font.weight: Font.Bold
            bottomPadding: 3
        }
        Item {
            id: pages

            property string wanted: "computer"
            readonly property string current: wanted === "agents" && bubble.pet.agentsShown || wanted === "rates" && bubble.pet.ratesShown ? wanted : "computer"

            visible: !bubble.settingsShown
            width: parent.width
            // All are equally tall, so the tabs stay under the pointer
            height: Math.max(computer.height, bubble.pet.agentsShown ? others.height : 0, bubble.pet.ratesShown ? money.height : 0)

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
        Row {
            visible: !bubble.settingsShown && (bubble.pet.agentsShown || bubble.pet.ratesShown)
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
            property int page: 0
            property bool sure: false

            visible: bubble.settingsShown
            onVisibleChanged: {
                page = 0;
                sure = false;
            }
            onPageChanged: {
                sure = false;
                bubble.stopTyping();
            }
            spacing: parent.spacing

            Repeater {
                // Only the number, so that other words do not make new rows under the pointer
                model: bubble.pet.settingNames.length
                Option {
                    visible: options.page === (index < options.split ? 0 : index < options.rain ? 1 : index < options.agents ? -1 : index < options.rates ? 3 : 4)
                        // What to tell matters only while it watches
                        && (index <= options.agents || index >= options.rates || bubble.pet.agentsShown)
                        && (index <= options.rates || bubble.pet.ratesShown)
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
            PlaceField {
                visible: options.page === 2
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
                readonly property int rows: [0, 2, 1, 1, bubble.pet.ratesShown ? 0 : 1][options.page]

                visible: rows > 0
                width: 1
                height: rows * 17 + (rows - 1) * options.spacing
            }
            Row {
                topPadding: 3
                spacing: 12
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
                Tab {
                    text: bubble.words.rates
                    current: options.page === 4
                    onPushed: options.page = 4
                }
                Tab {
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
            NumberAnimation {
                duration: 120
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
