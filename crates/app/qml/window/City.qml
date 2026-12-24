import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

// Finds the user's city while they write.
Column {
    id: city

    width: parent?.width ?? 0

    function choose(index) {
        App.pet.choosePlace(index);
        stop();
    }

    function stop() {
        searching.stop();
        entry.focus = false;
        entry.text = Qt.binding(() => App.pet.placeName);
    }

    Line {
        name: App.words.city

        Row {
            spacing: 16

            Push {
                plain: true
                text: App.words.forget_city
                enabled: App.pet.placeName !== "" && !entry.activeFocus
                opacity: enabled ? 1 : 0
                onClicked: App.pet.forgetPlace()

                Behavior on opacity {
                    NumberAnimation {
                        duration: 120
                    }
                }
            }
            Entry {
                id: entry

                text: App.pet.placeName
                placeholderText: App.words.write_city
                maximumLength: 60
                Accessible.name: App.words.city
                onActiveFocusChanged: {
                    if (activeFocus) {
                        selectAll();
                    } else {
                        App.pet.searchPlace("");
                        city.stop();
                    }
                }
                onTextEdited: searching.restart()
                onAccepted: {
                    if (App.pet.places.length > 0 && !searching.running) {
                        city.choose(0);
                    } else {
                        searching.stop();
                        App.pet.searchPlace(text);
                    }
                }
                Keys.onEscapePressed: city.stop()
            }
        }
    }
    Timer {
        id: searching

        // Not for every letter
        interval: 600
        onTriggered: App.pet.searchPlace(entry.text)
    }
    Item {
        // What was found opens below and pushes the rest down
        width: parent.width
        height: found.height
        clip: true

        Behavior on height {
            NumberAnimation {
                duration: 160
                easing.type: Easing.InOutQuad
            }
        }
        Stepped {
            visible: found.any
            x: 18
            y: 10
            width: found.width
            height: found.height - 22
            tint: App.well
        }
        Rectangle {
            x: 18
            y: found.height - 1
            width: found.width
            height: 1
            color: App.empty
        }
        Column {
            id: found

            readonly property bool any: App.pet.places.length > 0 || App.pet.searchNote !== ""

            x: 18
            width: parent.width - 36
            topPadding: any ? 12 : 0
            bottomPadding: any ? 14 : 0

            Phrase {
                visible: text !== ""
                x: 14
                height: 40
                verticalAlignment: Text.AlignVCenter
                text: App.pet.searchNote
                color: App.note
            }
            Repeater {
                model: App.pet.places
                T.AbstractButton {
                    id: place

                    required property string modelData
                    required property int index

                    width: found.width
                    implicitHeight: 40
                    text: modelData
                    // Taking the focus would end the search before the click is over
                    focusPolicy: Qt.NoFocus
                    onClicked: city.choose(index)

                    HoverHandler {
                        cursorShape: Qt.PointingHandCursor
                    }
                    background: Rectangle {
                        x: 3
                        width: parent.width - 6
                        color: App.picked
                        // Enter takes the first one
                        opacity: place.hovered ? 1 : place.index === 0 ? 0.6 : 0

                        Behavior on opacity {
                            NumberAnimation {
                                duration: 80
                            }
                        }
                    }
                    contentItem: Phrase {
                        leftPadding: 14
                        rightPadding: 14
                        verticalAlignment: Text.AlignVCenter
                        text: place.text
                        elide: Text.ElideRight
                        font.weight: Font.DemiBold
                    }
                }
            }
        }
    }
}
