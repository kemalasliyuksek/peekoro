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
    height: Math.ceil((content.height + 24) / p) * p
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
            // Leaves the corner to the close button
            width: parent.width - 8 * bubble.p
            text: bubble.pet.line
            wrapMode: Text.WordWrap
            font.pixelSize: 15
            font.weight: Font.Bold
            bottomPadding: 3
        }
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

    MouseArea {
        id: closeButton

        anchors.right: parent.right
        width: 13 * bubble.p
        height: 13 * bubble.p
        enabled: bubble.pet.talking
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: bubble.pet.close()

        Accessible.role: Accessible.Button
        Accessible.name: "Close"
        Accessible.onPressAction: bubble.pet.close()

        Repeater {
            model: 10
            Rectangle {
                required property int index
                readonly property int row: index % 5

                x: (4 + (index < 5 ? row : 4 - row)) * bubble.p
                y: (4 + row) * bubble.p
                width: bubble.p
                height: bubble.p
                color: closeButton.containsMouse ? bubble.bar : bubble.soft
            }
        }
    }
}
