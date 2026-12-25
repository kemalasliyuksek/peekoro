import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

T.ComboBox {
    id: dropdown

    required property Option option

    implicitWidth: 190
    implicitHeight: 34
    model: option.choices
    currentIndex: option.chosen
    displayText: option.choices[option.chosen] ?? ""
    onActivated: index => option.choose(index)
    Accessible.name: option.name

    HoverHandler {
        cursorShape: Qt.PointingHandCursor
    }
    background: Stepped {
        tint: App.well
        rim: dropdown.hovered || dropdown.popup.visible ? App.strong : App.frame

        Behavior on rim {
            enabled: App.settled
            ColorAnimation {
                duration: 120
            }
        }
        Focus {
            shown: dropdown.visualFocus
        }
    }
    contentItem: Phrase {
        leftPadding: 14
        rightPadding: 30
        verticalAlignment: Text.AlignVCenter
        text: dropdown.displayText
        elide: Text.ElideRight
        font.weight: Font.DemiBold
    }
    indicator: Picture {
        x: dropdown.width - width - 12
        y: (dropdown.height - height) / 2
        rows: ["#...#", ".#.#.", "..#.."]
    }
    delegate: T.ItemDelegate {
        id: entry

        required property int index
        required property string modelData

        width: ListView.view.width
        implicitHeight: 32
        highlighted: dropdown.highlightedIndex === index

        HoverHandler {
            cursorShape: Qt.PointingHandCursor
        }
        background: Rectangle {
            color: App.picked
            opacity: entry.highlighted ? 1 : 0
        }
        contentItem: Phrase {
            leftPadding: 12
            verticalAlignment: Text.AlignVCenter
            text: entry.modelData
            elide: Text.ElideRight
            font.weight: Font.DemiBold
            color: entry.index === dropdown.option.chosen ? App.strong : App.ink
        }
    }
    popup: T.Popup {
        y: dropdown.height + 4
        width: dropdown.width
        height: Math.min(contentItem.implicitHeight + 8, 264)
        margins: 8
        padding: 4

        enter: Transition {
            NumberAnimation {
                property: "opacity"
                from: 0
                to: 1
                duration: 100
            }
        }
        exit: Transition {
            NumberAnimation {
                property: "opacity"
                to: 0
                duration: 100
            }
        }
        background: Stepped {
            tint: App.card
            rim: App.frame
        }
        contentItem: ListView {
            clip: true
            implicitHeight: contentHeight
            model: dropdown.popup.visible ? dropdown.delegateModel : null
            currentIndex: dropdown.highlightedIndex
            boundsBehavior: Flickable.StopAtBounds
            T.ScrollBar.vertical: Bar {}
        }
    }
}
