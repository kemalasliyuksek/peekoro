import QtQuick
import dev.peekoro.app

// What Peeko says, with the readings below it. Built from sprite-sized pixels.
Item {
    id: bubble

    required property PetView pet
    /// Height of Peeko's face, which the tail points at.
    required property real faceY
    readonly property real p: pet.pixel
    readonly property bool dark: Application.styleHints.colorScheme === Qt.ColorScheme.Dark
    readonly property color fill: dark ? "#2b2530" : "#fff8f6"
    readonly property color line: dark ? "#dd8fa3" : "#c2788c"
    readonly property color ink: dark ? "#f6e9ec" : "#3a2a33"
    readonly property color soft: dark ? "#b39fa9" : "#85707b"
    readonly property color empty: dark ? "#443a48" : "#f1dcdf"
    readonly property color bar: dark ? "#f47797" : "#e0587d"
    readonly property color alarm: dark ? "#ff8a3d" : "#d2500a"

    width: 96 * p
    height: Math.ceil(tall / p) * p

    property real tall: content.height + 24
    /// What is on show. Follows the pet through a short fade, never at once.
    property bool settingsShown: false
    property string said: ""

    Behavior on tall {
        enabled: bubble.visible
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
        font.features: ({ "tnum": 1 })
    }

    component Reading: Row {
        id: reading

        required property string name
        required property int value
        property int temperature: -1
        property bool alarming: false
        property string instead: ""

        visible: value >= 0 || instead !== ""
        spacing: 8
        height: 17

        Label {
            width: 50
            text: reading.name
            color: bubble.soft
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Row {
            spacing: 3
            anchors.verticalCenter: parent.verticalCenter
            Repeater {
                model: 12
                Rectangle {
                    required property int index

                    width: 6
                    height: 9
                    // Something is never shown as nothing
                    color: index >= Math.max(reading.value > 0 ? 1 : 0, Math.round(reading.value * 12 / 100)) ? bubble.empty : reading.alarming ? bubble.alarm : bubble.bar
                }
            }
        }
        Label {
            width: 38
            horizontalAlignment: Text.AlignRight
            text: reading.instead || reading.value + "%"
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Label {
            width: 38
            horizontalAlignment: Text.AlignRight
            text: reading.temperature >= 0 ? reading.temperature + "°C" : ""
            color: reading.alarming ? bubble.alarm : bubble.soft
            font.weight: reading.alarming ? Font.DemiBold : Font.Normal
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    component PixelButton: MouseArea {
        id: button

        required property string name
        /// One string per row, # is a pixel.
        required property var picture
        /// Size of one of those pixels.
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

        Repeater {
            model: button.picture.length * button.picture[0].length
            Rectangle {
                required property int index
                readonly property int column: index % button.picture[0].length
                readonly property int row: Math.floor(index / button.picture[0].length)

                visible: button.picture[row]?.[column] === "#"
                x: button.pictureX * bubble.p + column * button.cell
                y: button.pictureY * bubble.p + row * button.cell
                width: button.cell
                height: button.cell
                color: button.containsMouse ? bubble.bar : bubble.soft
            }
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
            width: 126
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
            width: 72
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
        onPushed: if (!repeating.used) option.step(up)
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

        anchors.centerIn: parent
        width: 254
        spacing: 5

        Label {
            // Leaves the corner to the buttons
            width: parent.width - 16 * bubble.p
            text: bubble.said
            wrapMode: Text.WordWrap
            font.pixelSize: 15
            font.weight: Font.Bold
            bottomPadding: 3
        }
        Column {
            visible: !bubble.settingsShown
            spacing: parent.spacing

            Reading {
                name: "CPU"
                value: bubble.pet.cpu
                temperature: bubble.pet.cpuTemp
                alarming: bubble.pet.cpuHot
            }
            Reading {
                name: "GPU"
                value: bubble.pet.gpu
                temperature: bubble.pet.gpuTemp
                alarming: bubble.pet.gpuHot
                instead: bubble.pet.gpuAsleep ? "asleep" : ""
            }
            Reading {
                name: "RAM"
                value: bubble.pet.ram
            }
            Reading {
                name: "Battery"
                value: bubble.pet.battery
            }
        }
        Column {
            id: options

            /// How many settings the first page has.
            readonly property int split: 4
            property bool second: false
            property bool sure: false

            visible: bubble.settingsShown
            onVisibleChanged: {
                second = false;
                sure = false;
            }
            onSecondChanged: sure = false
            spacing: parent.spacing

            Repeater {
                model: bubble.pet.settingNames
                Option {
                    visible: (index >= options.split) === options.second
                }
            }
            Item {
                // Both pages are equally tall, so the tabs stay under the pointer
                visible: options.second
                width: 1
                height: 17
            }
            Row {
                topPadding: 3
                spacing: 16
                Tab {
                    text: "Habits"
                    current: !options.second
                    onPushed: options.second = false
                }
                Tab {
                    text: "Heat"
                    current: options.second
                    onPushed: options.second = true
                }
                Tab {
                    text: options.sure ? "Sure? Reset all" : "Reset"
                    onPushed: {
                        if (options.sure)
                            bubble.pet.resetSettings();
                        options.sure = !options.sure;
                    }
                }
            }
        }
    }

    PixelButton {
        id: closeButton

        anchors.right: parent.right
        width: 12 * bubble.p
        height: 13 * bubble.p
        name: "Close"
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
        name: "Settings"
        // Teeth need finer pixels than the rest, still whole ones on the screen
        cell: Math.round(bubble.p * Screen.devicePixelRatio / 2) / Screen.devicePixelRatio
        picture: [
            ".....###.....",
            ".##..###..##.",
            ".###########.",
            "..###...###..",
            "..##.....##..",
            "###.......###",
            "###.......###",
            "###.......###",
            "..##.....##..",
            "..###...###..",
            ".###########.",
            ".##..###..##.",
            ".....###....."
        ]
        pictureX: 1
        // Level with the middle of the close button
        pictureY: Math.round(6.5 * (bubble.p - cell) * Screen.devicePixelRatio) / Screen.devicePixelRatio / bubble.p
    }
    HeadButton {
        visible: bubble.settingsShown
        name: "Back"
        picture: ["..#...", ".#....", "######", ".#....", "..#..."]
        pictureX: 2
        pictureY: 4
    }
}
