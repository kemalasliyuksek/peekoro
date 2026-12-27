import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

// What Peeko can buy with the shells it has collected, and how many those are.
Item {
    id: showcase

    /// Somebody looks at it. What Peeko tried on comes off again afterwards.
    required property bool open
    /// What it has on, with what it tries on.
    readonly property list<string> outfit: {
        const outfit = [...App.pet.worn];
        if (tried >= 0)
            outfit[Number(ware(tried, 3))] = ware(tried, 0);
        return outfit;
    }
    /// Which of the wares it tries on. Below zero for none.
    property int tried: -1
    readonly property int count: App.pet.shells
    readonly property int missing: tried < 0 ? 0 : Number(ware(tried, 2)) - count

    width: parent?.width ?? 0
    height: card.y + card.height
    onOpenChanged: tried = -1

    function ware(index, part) {
        return App.pet.wares[4 * index + part] ?? "";
    }

    Connections {
        target: App.pet
        // Bought, or something else was chosen above
        function onWornChanged() {
            showcase.tried = -1;
        }
    }

    component Shell: Image {
        source: "../../assets/shell.png"
        width: 20
        height: 20
        smooth: false
    }

    Row {
        anchors.right: parent.right
        anchors.rightMargin: 2
        visible: showcase.count >= 0
        spacing: 6
        Accessible.role: Accessible.StaticText
        Accessible.name: App.words.shells.arg(showcase.count)

        Phrase {
            id: number

            // Counts to the new number
            property real shown: showcase.count

            height: 20
            verticalAlignment: Text.AlignVCenter
            text: Math.round(shown)
            font.weight: Font.Bold

            Behavior on shown {
                enabled: showcase.open
                NumberAnimation {
                    duration: 400
                }
            }
        }
        Shell {}
    }
    Card {
        id: card

        title: App.words.showcase

        Item {
            width: parent.width
            height: 110

            Row {
                id: row

                anchors.horizontalCenter: parent.horizontalCenter
                y: 12
                spacing: Math.min(14, (parent.width - 24 - 6 * 76) / 5)

                Repeater {
                    model: App.pet.wares.length / 4
                    T.AbstractButton {
                        id: piece

                        required property int index
                        readonly property string label: showcase.ware(index, 1)
                        readonly property bool sold: !App.pet.unsold.includes(showcase.ware(index, 0))
                        readonly property bool tried: showcase.tried === index

                        implicitWidth: 76
                        implicitHeight: 90
                        enabled: !sold
                        text: label + ", " + (sold ? App.words.yours : App.words.shells.arg(showcase.ware(index, 2)))
                        onClicked: showcase.tried = tried ? -1 : index
                        Accessible.role: Accessible.RadioButton
                        Accessible.name: text
                        Accessible.checked: tried

                        HoverHandler {
                            enabled: !piece.sold
                            cursorShape: Qt.PointingHandCursor
                        }
                        background: Stepped {
                            height: 60
                            steps: 2
                            tint: App.picked
                            rim: App.strong
                            opacity: piece.tried ? 1 : piece.hovered ? 0.4 : 0

                            Behavior on opacity {
                                NumberAnimation {
                                    duration: 120
                                }
                            }
                        }
                        Focus {
                            anchors.margins: 0
                            shown: piece.visualFocus
                        }
                        contentItem: Item {
                            Thing {
                                name: showcase.ware(piece.index, 0)
                            }
                            Row {
                                anchors.horizontalCenter: parent.horizontalCenter
                                y: 66
                                spacing: 5
                                opacity: piece.sold ? 0 : 1

                                Behavior on opacity {
                                    NumberAnimation {
                                        duration: 160
                                    }
                                }
                                Phrase {
                                    height: 20
                                    verticalAlignment: Text.AlignVCenter
                                    text: showcase.ware(piece.index, 2)
                                    font.pixelSize: 13
                                    font.weight: Font.DemiBold
                                }
                                Shell {}
                            }
                            Phrase {
                                y: 66
                                width: parent.width
                                height: 20
                                horizontalAlignment: Text.AlignHCenter
                                verticalAlignment: Text.AlignVCenter
                                text: App.words.yours
                                color: App.note
                                font.pixelSize: 13
                                opacity: piece.sold ? 1 : 0

                                Behavior on opacity {
                                    NumberAnimation {
                                        duration: 160
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Rectangle {
                x: 18
                anchors.bottom: parent.bottom
                width: parent.width - 36
                height: 1
                color: App.empty
            }
        }
        Item {
            id: offer

            // The words change while they cannot be seen
            readonly property string wanted: JSON.stringify(words())
            property var said: words()

            width: parent.width
            height: 62
            onWantedChanged: changing.restart()

            function words() {
                if (showcase.count < 0)
                    return ["", App.words.no_shells];
                if (showcase.tried < 0)
                    return ["", App.words.try_on];
                const missing = showcase.missing;
                return [showcase.ware(showcase.tried, 1), missing > 0 ? App.words.too_few.arg(missing) : App.words.shall_we];
            }

            SequentialAnimation {
                id: changing

                NumberAnimation {
                    target: texts
                    property: "opacity"
                    to: 0
                    duration: 80
                }
                ScriptAction {
                    script: offer.said = JSON.parse(offer.wanted)
                }
                NumberAnimation {
                    target: texts
                    property: "opacity"
                    to: 1
                    duration: 120
                }
            }
            Column {
                id: texts

                x: 18
                width: buy.x - x - 16
                anchors.verticalCenter: parent.verticalCenter
                spacing: 3

                Phrase {
                    visible: text !== ""
                    width: parent.width
                    text: offer.said[0]
                    elide: Text.ElideRight
                    font.weight: Font.DemiBold
                }
                Phrase {
                    width: parent.width
                    text: offer.said[1]
                    elide: Text.ElideRight
                    color: App.note
                    font.pixelSize: offer.said[0] ? 12 : 13
                }
            }
            Push {
                id: buy

                anchors.right: parent.right
                anchors.rightMargin: 18
                anchors.verticalCenter: parent.verticalCenter
                text: App.words.buy
                sure: true
                enabled: showcase.count >= 0 && showcase.tried >= 0 && showcase.missing <= 0
                opacity: enabled ? 1 : 0
                visible: opacity > 0
                onClicked: App.pet.buy(showcase.ware(showcase.tried, 0))

                Behavior on opacity {
                    NumberAnimation {
                        duration: 160
                    }
                }
            }
        }
    }
}
