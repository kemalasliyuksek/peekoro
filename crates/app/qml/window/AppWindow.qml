import QtQuick
import QtQuick.Templates as T
import dev.peekoro.app

// The ordinary window with everything that can be changed. More than settings may live here one day.
Window {
    id: window

    /// The section that is open, and the one it turns to.
    property string current: "general"
    property string goal: current
    readonly property var section: sections.find(section => section.name === current)
    readonly property var sections: [
        {
            name: "general",
            title: App.words.general,
            line: App.words.line_general,
            about: App.words.about_general,
            acts: ["wave"],
            icon: ["..#......", "#########", "..#......", ".........", "......#..", "#########", "......#.."]
        },
        {
            name: "panel",
            title: App.words.panel,
            line: App.words.line_panel,
            about: App.words.about_panel,
            acts: ["look"],
            icon: ["#########", "#.......#", "#.##.##.#", "#.......#", "#.##.##.#", "#.......#", "#########"]
        },
        {
            name: "wardrobe",
            title: App.words.wardrobe,
            line: App.words.line_wardrobe,
            about: App.words.about_wardrobe,
            acts: ["look"],
            icon: ["....#....", "...###...", "..#####..", ".#######.", ".#######.", "#########", "#.#.#.#.#", "#########"]
        },
        {
            name: "computer",
            group: App.words.group_watch,
            title: App.words.computer,
            line: App.words.line_computer,
            about: App.words.about_computer,
            acts: ["look"],
            icon: ["#########", "#.......#", "#.......#", "#.......#", "#########", "...###...", "..#####.."]
        },
        {
            name: "weather",
            title: App.words.weather,
            line: App.words.line_weather,
            about: App.words.about_weather,
            acts: ["rain"],
            icon: ["...###...", "..#...#..", ".##...##.", "#.......#", "#.......#", ".#######."]
        },
        {
            name: "agents",
            title: App.words.agents,
            line: App.words.line_agents,
            about: App.words.about_agents,
            acts: ["work"],
            icon: ["...####..", "#.#....#.", "###..#..#", "#.#.....#", "#.#....#.", "...####.."]
        },
        {
            name: "rates",
            title: App.words.rates,
            line: App.words.line_rates,
            about: App.words.about_rates,
            acts: ["toss"],
            icon: ["..#####..", ".#.....#.", "#...#...#", "#..###..#", "#..###..#", "#..###..#", "#...#...#", ".#.....#.", "..#####.."]
        },
        {
            name: "chat",
            group: App.words.group_talk,
            title: App.words.chat,
            line: App.words.line_chat,
            about: App.words.about_chat,
            acts: ["talk_paw"],
            icon: ["#########", "#.......#", "#.#.#.#.#", "#.......#", "#########", "..##.....", "..#......"]
        },
        {
            name: "personality",
            title: App.words.personality,
            line: App.words.line_personality,
            about: App.words.about_personality,
            acts: ["giggle"],
            icon: [".##...##.", "#..#.#..#", "#...#...#", "#.......#", ".#.....#.", "..#...#..", "...#.#...", "....#...."]
        },
        {
            name: "memory",
            title: App.words.memory,
            line: "",
            about: App.words.about_memory,
            acts: ["ponder", "think", "found"],
            icon: ["#######", "#.....#", "#.....#", "#.....#", "#.....#", "#..#..#", "#.#.#.#", "##...##"]
        }
    ]

    title: "Peekoro"
    width: 900
    height: Math.min(framed ? 806 : 776, Screen.desktopAvailableHeight - 60)
    minimumWidth: 820
    minimumHeight: 480
    color: framed ? "transparent" : App.fill
    flags: framed ? Qt.Window | Qt.FramelessWindowHint : Qt.Window

    /// Has its own title bar and frame. Windows and macOS keep theirs, nobody could try ours there.
    readonly property bool framed: Qt.platform.os === "linux"
    readonly property bool full: visibility === Window.Maximized || visibility === Window.FullScreen
    /// Room for the frame, which a full window does not have.
    readonly property int rim: framed && !full ? 2 : 0
    property bool wasFull: false
    onVisibilityChanged: {
        if (full)
            wasFull = true;
        else if (visibility === Window.Windowed)
            wasFull = false;
    }

    /// What the next window needs to look like this one.
    function remember() {
        return {
            section: goal,
            scrolled: body.contentY,
            full: wasFull,
            width,
            height
        };
    }

    function resume(last) {
        current = last.section;
        goal = last.section;
        body.contentY = last.scrolled;
        wasFull = last.full;
        // The size of a full window is not one to go back to
        if (!wasFull) {
            width = last.width;
            height = last.height;
        }
        speech.hear();
    }

    function open(section) {
        if (section)
            turnTo(section);
        if (!visible)
            peeko.perform(sections.find(s => s.name === goal).acts);
        // show() alone would make a full window small again
        if (!visible || visibility === Window.Minimized) {
            if (wasFull)
                showMaximized();
            else
                show();
        }
        raise();
        requestActivate();
    }

    function turnTo(section) {
        if (section === goal)
            return;
        goal = section;
        peeko.perform(sections.find(s => s.name === section).acts);
        if (visible)
            turning.restart();
        else
            current = goal;
    }

    readonly property string looking: visible ? current : ""
    onLookingChanged: App.pet.lookAtSection(looking)

    SequentialAnimation {
        id: turning

        NumberAnimation {
            targets: [speech, body]
            property: "opacity"
            to: 0
            duration: 90
        }
        ScriptAction {
            script: {
                window.current = window.goal;
                body.contentY = 0;
                speech.hear();
            }
        }
        NumberAnimation {
            targets: [speech, body]
            property: "opacity"
            to: 1
            duration: 120
        }
    }
    Connections {
        target: App.pet
        function onLanguageChosen() {
            translating.restart();
        }
        function onWornChanged() {
            if (window.visible)
                peeko.perform(["giggle"]);
        }
    }
    SequentialAnimation {
        id: translating

        // The bubble changes the words in between
        NumberAnimation {
            targets: [side, main]
            property: "opacity"
            to: 0
            duration: 80
        }
        PauseAnimation {
            duration: 140
        }
        NumberAnimation {
            targets: [side, main]
            property: "opacity"
            to: 1
            duration: 100
        }
    }

    Stepped {
        visible: window.rim > 0
        anchors.fill: parent
        steps: 2
        tint: App.fill
        rim: App.frame
    }
    Rectangle {
        visible: window.rim === 0
        anchors.fill: parent
        color: App.fill
    }
    Item {
        id: side

        width: 204
        height: parent.height

        Repeater {
            // Follows the steps of the corners
            model: window.rim > 0 ? 3 : 1
            Rectangle {
                required property int index

                x: window.rim > 0 ? window.rim + index * 3 : 0
                y: window.rim > 0 ? window.rim + (2 - index) * 3 : 0
                width: 204 - x
                height: side.height - 2 * y
                color: App.side
            }
        }

        Row {
            x: 20
            y: 18
            spacing: 10

            Item {
                width: 44
                height: 44

                Repeater {
                    model: 2
                    Coat {
                        id: coat

                        Image {
                            source: coat.colour ? "../../assets/" + coat.colour + "/face-22.png" : ""
                            width: 44
                            height: 44
                            smooth: false
                        }
                    }
                }
            }
            Phrase {
                height: 44
                verticalAlignment: Text.AlignVCenter
                text: window.title
                font.pixelSize: 18
                font.weight: Font.Bold
            }
        }
        Flickable {
            y: 78
            width: parent.width
            height: version.y - y
            contentHeight: list.height + 12
            boundsBehavior: Flickable.StopAtBounds
            clip: true
            T.ScrollBar.vertical: Bar {}

            Column {
                id: list

                x: 10
                spacing: 2

                Repeater {
                    model: window.sections.length
                    Column {
                        id: place

                        required property int index
                        readonly property var section: window.sections[index]
                        readonly property bool current: window.goal === section.name

                        Phrase {
                            visible: text !== ""
                            x: 14
                            height: 34
                            bottomPadding: 6
                            verticalAlignment: Text.AlignBottom
                            text: place.section.group ?? ""
                            color: App.note
                            font.pixelSize: 11
                            font.weight: Font.Bold
                        }
                        T.AbstractButton {
                            id: button

                            width: 184
                            height: 40
                            text: place.section.title
                            onClicked: window.turnTo(place.section.name)
                            Accessible.role: Accessible.PageTab
                            Accessible.name: text

                            HoverHandler {
                                cursorShape: Qt.PointingHandCursor
                            }
                            background: Stepped {
                                tint: App.picked
                                opacity: place.current ? 1 : button.hovered ? 0.5 : 0

                                Behavior on opacity {
                                    NumberAnimation {
                                        duration: 120
                                    }
                                }
                            }
                            Focus {
                                anchors.margins: 0
                                shown: button.visualFocus
                            }
                            contentItem: Item {
                                Picture {
                                    x: 23 - width / 2
                                    anchors.verticalCenter: parent.verticalCenter
                                    rows: place.section.icon
                                    tint: place.current ? App.strong : App.note

                                    Behavior on tint {
                                        enabled: App.settled
                                        ColorAnimation {
                                            duration: 120
                                        }
                                    }
                                }
                                Phrase {
                                    x: 46
                                    height: parent.height
                                    verticalAlignment: Text.AlignVCenter
                                    text: button.text
                                    font.weight: Font.DemiBold
                                    color: place.current ? App.ink : App.note

                                    Behavior on color {
                                        enabled: App.settled
                                        ColorAnimation {
                                            duration: 120
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        Phrase {
            id: version

            x: 24
            y: parent.height - height
            height: 40
            verticalAlignment: Text.AlignVCenter
            text: Application.version
            color: App.note
            font.pixelSize: 11
        }
    }

    Item {
        id: main

        /// Wide windows keep their lines short.
        readonly property real room: Math.min(760, width - 56)

        x: side.width
        y: window.framed ? 30 : 0
        // The edges to pull at are beside the scroll bar, not on it
        width: parent.width - x - (window.rim > 0 ? 5 : 0)
        height: parent.height - y - window.rim

        Actor {
            id: peeko

            x: speech.x + main.room - width + 4
            y: 12
            playing: window.visible
            outfit: content.outfit
        }
        Item {
            id: bubble

            x: speech.x
            y: Math.max(12, 98 - height / 2)
            width: peeko.x - x - 6
            height: text.height + 30

            Behavior on height {
                enabled: window.visible
                NumberAnimation {
                    duration: 160
                    easing.type: Easing.InOutQuad
                }
            }
            Stepped {
                anchors.fill: parent
                steps: 2
                thick: 3
                tint: App.fill
                rim: App.line
            }
            Repeater {
                model: [7, 5, 3, 1]
                Item {
                    id: tail

                    required property int modelData
                    required property int index

                    x: bubble.width + (index - 1) * 3
                    y: Math.round(98 - bubble.y - (modelData + 2) * 1.5)
                    Rectangle {
                        width: 3
                        height: (tail.modelData + 2) * 3
                        color: App.line
                    }
                    Rectangle {
                        y: 3
                        width: 3
                        height: tail.modelData * 3
                        color: App.fill
                    }
                }
            }
        }
        Item {
            id: speech

            /// What Peeko says. Trouble comes before the usual line.
            readonly property string wanted: App.pet.notice || window.section.line
            property string said: ""

            x: Math.max(28, (main.width - main.room) / 2)
            y: bubble.y
            width: bubble.width
            height: bubble.height
            Component.onCompleted: hear()
            onWantedChanged: {
                if (turning.running)
                    return;
                if (window.visible)
                    changing.restart();
                else
                    hear();
            }

            function hear() {
                said = wanted;
            }

            SequentialAnimation {
                id: changing

                NumberAnimation {
                    target: line
                    property: "opacity"
                    to: 0
                    duration: 90
                }
                ScriptAction {
                    script: speech.hear()
                }
                NumberAnimation {
                    target: line
                    property: "opacity"
                    to: 1
                    duration: 120
                }
            }
            Column {
                id: text

                x: 20
                y: 15
                width: parent.width - 2 * x
                spacing: 5

                Phrase {
                    id: line

                    width: parent.width
                    wrapMode: Text.WordWrap
                    text: speech.said
                    font.pixelSize: 18
                    font.weight: Font.Bold
                }
                Phrase {
                    width: parent.width
                    wrapMode: Text.WordWrap
                    text: window.section.about
                    font.pixelSize: 13
                    lineHeight: 1.15
                }
            }
        }
        Flickable {
            id: body

            y: 172
            width: parent.width
            height: parent.height - y
            contentHeight: content.implicitHeight + 24
            boundsBehavior: Flickable.StopAtBounds
            clip: true
            T.ScrollBar.vertical: Bar {}

            MouseArea {
                // A click beside a field ends the writing
                width: body.width
                height: Math.max(body.height, body.contentHeight)
                onClicked: forceActiveFocus()
            }
            Sections {
                id: content

                x: speech.x
                width: main.room
                current: window.current
                open: window.looking === "wardrobe"
                onWanted: section => window.turnTo(section)
            }
        }
    }

    Loader {
        active: window.framed
        anchors.fill: parent
        sourceComponent: Top {
            full: window.full
        }
    }
}
