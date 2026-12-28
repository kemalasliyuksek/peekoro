import QtQuick
import dev.peekoro.app

QtObject {
    id: root

    readonly property PetView pet: App.pet
    property bool ready: false
    readonly property int stageHeight: Math.ceil(pet.stageHeight * pet.pixel)
    readonly property int topMargin: pet.topMargin(stage.Screen.height, stageHeight, Math.ceil(below * pet.pixel), anchor)
    /// How far the panel can reach below Peeko's stage, and a chat above it, in sprite pixels.
    readonly property int below: 60
    readonly property int above: 100
    /// The longest line in a chat.
    readonly property int widest: 190
    /// The room for four timers and a long list of apps below the panel, or in three columns to the
    /// left of it.
    readonly property int hanging: 4 * 29 + 77
    readonly property int across: 113 + 3 * 90 + 4
    // Peeko's place on the edge. Follows the setting once nobody presses its arrows any more:
    // they move along, away from under the pointer.
    property real anchor: 0
    /// Where the hand has it.
    property real heldTop: 0

    Behavior on anchor {
        enabled: root.ready && !root.pet.held
        NumberAnimation {
            duration: 600
            easing.type: Easing.InOutQuad
        }
    }

    readonly property string home: Qt.application.screens.length > 0 ? Qt.application.screens[0].name : ""

    onHomeChanged: reopen()

    Component.onCompleted: {
        anchor = pet.anchor;
        open();
    }

    readonly property Timer moving: Timer {
        readonly property real wanted: root.pet.anchor
        onWantedChanged: restart()
        interval: 700
        onTriggered: {
            // The setting has whole percents. Where it was put down it stays
            if (Math.abs(root.anchor - wanted) > 0.0051)
                root.anchor = wanted;
        }
    }

    function open() {
        const screen = Qt.application.screens[0];
        if (!screen)
            return;
        stage.screen = screen;
        trigger.screen = screen;
        // Sets the click shape before the window appears
        pet.tick(stage);
        ready = true;
    }

    // A window stays on the monitor it was opened on and closes when that goes away
    function reopen() {
        ready = false;
        opening.restart();
    }

    readonly property Timer opening: Timer {
        interval: 500
        onTriggered: root.open()
    }

    readonly property Timer clock: Timer {
        /// Asleep it breathes with five frames a second. A dream has ten, like all else.
        readonly property bool slow: root.pet.atRest && root.pet.sheet.endsWith("-sleep")

        // Standing still only needs its ten frames a second
        interval: root.pet.lively ? 16 : slow ? 100 : 50
        repeat: true
        running: root.pet.ticking
        onTriggered: root.pet.tick(root.stage)
    }

    /// Goes on while Peeko hides, but only as often as something changes.
    readonly property Timer beat: Timer {
        readonly property var cards: root.pet.timerCards.length

        interval: 1000
        repeat: true
        running: root.ready && root.pet.timing
        onRunningChanged: if (running) Qt.callLater(look)
        onCardsChanged: Qt.callLater(look)
        onTriggered: look()

        function look() {
            interval = root.pet.keepTime(root.stage);
        }
    }

    readonly property Timer tapping: Timer {
        // Starts anew with the mood, which decides how often
        readonly property string mood: root.pet.mood
        onMoodChanged: rest()
        // With a book it moves more often
        readonly property bool reads: root.pet.sheet.startsWith("calm-read")
        onReadsChanged: rest()
        Component.onCompleted: rest()
        repeat: true
        running: !root.pet.petShown
        onTriggered: {
            root.pet.tap();
            rest();
        }

        function rest() {
            interval = root.pet.nextTap(Math.random());
        }
    }

    readonly property EdgeWindow trigger: EdgeWindow {
        width: 1
        height: root.stageHeight
        topMargin: root.topMargin
        visible: root.ready && root.pet.triggerShown
        onClosing: root.reopen()

        HoverHandler {
            // Hiding the window from inside its own event would pull it from under Qt
            onHoveredChanged: if (hovered) Qt.callLater(root.pet.touchEdge, root.stage)
        }
    }

    // The window with all settings. Takes more than 20 MB, so it is only there while somebody wants it.
    readonly property Loader study: Loader {
        /// How the last one was left.
        property var before: null

        active: false
        source: "window/AppWindow.qml"
        onLoaded: if (before) item.resume(before)
    }
    readonly property Timer clearing: Timer {
        // Whoever closed it by mistake gets it back as it was
        interval: 5000
        running: root.study.item !== null && !root.study.item.visible
        onTriggered: {
            root.study.before = root.study.item.remember();
            root.study.active = false;
            tidying.start();
        }
    }
    readonly property Timer tidying: Timer {
        // Qt takes the window apart a moment later
        interval: 500
        onTriggered: {
            gc();
            root.pet.tidy();
        }
    }

    /// Without a section it opens where it was.
    function openWindow(section) {
        study.active = true;
        study.item.open(section);
        // The panel would cover the window
        pet.close();
    }

    readonly property Tray tray: Tray {
        onOpened: root.openWindow("")
        onLeft: root.leave()
    }
    readonly property Connections again: Connections {
        target: root.pet
        function onWindowWanted() {
            root.openWindow("");
        }
    }

    /// Peeko walks off before the program ends.
    function leave() {
        study.item?.close();
        pet.close();
        leaving.start();
    }

    readonly property Timer leaving: Timer {
        property int waited: 0

        interval: 100
        repeat: true
        onTriggered: {
            waited += interval;
            // It may be called out again meanwhile
            if (!root.pet.petShown || waited >= 4000)
                Qt.quit();
        }
    }

    /// Peeko was clicked since it came out.
    property bool touched: false
    readonly property bool petShown: pet.petShown
    onPetShownChanged: if (!petShown) touched = false

    // Wayland tells nothing about clicks elsewhere, except that they take the focus away. This
    // invisible window holds it from the first click on Peeko until the bubble closes. The stage
    // itself cannot: KWin would focus it when the pointer only comes near, and would not give the
    // focus back to the window that had it. So this window also takes what the user writes.
    readonly property EdgeWindow focus: EdgeWindow {
        property bool held: false

        width: 1
        height: 1
        takesFocus: true
        visible: root.ready && root.pet.talking && (asking.typing || panel.entering !== "" || root.touched && root.pet.closesOutside)
        onVisibleChanged: held = false
        onActiveChanged: {
            if (active)
                held = true;
            else if (held && visible) {
                panel.settle();
                Qt.callLater(root.pet.closesOutside ? root.pet.close : asking.stopTyping);
            }
        }

        TextInput {
            id: written

            focus: true
            readOnly: !asking.typing
            maximumLength: asking.longest
            Keys.onEscapePressed: asking.called = false
        }
        // A number for the tools
        TextInput {
            id: number

            maximumLength: 5
            validator: RegularExpressionValidator {
                regularExpression: /[0-9:]*/
            }
            Keys.onEscapePressed: panel.leave()
            onAccepted: panel.settle()
            onTextEdited: panel.typed()
        }
        Connections {
            target: panel
            function onEnteringChanged() {
                if (panel.entering !== "")
                    asking.stopTyping();
                (panel.entering !== "" ? number : written).forceActiveFocus();
            }
        }
        Connections {
            target: asking
            function onTypingChanged() {
                if (asking.typing)
                    panel.settle();
            }
        }
    }

    // Always on the screen, holding just the paw tips while the pet hides. Opening a window for
    // each visit would let the desktop fade and scale it.
    readonly property EdgeWindow stage: EdgeWindow {
        // Room for the bubble and the panel is always there: resizing would blink. Clicks go through it.
        // It is as tall as the screen, so that Peeko moves in it: a window that moves below the
        // pointer that drags it would tremble.
        width: Math.min(Screen.width, Math.ceil(Math.max(root.pet.stageWidth + root.widest + 20, root.across) * root.pet.pixel))
        height: Screen.height
        /// Where Peeko's part begins.
        readonly property real petTop: root.pet.held ? root.heldTop : home - Math.round(lift / root.pet.pixel) * root.pet.pixel
        readonly property real home: sharp(root.topMargin)
        /// The part of the screen that everything around Peeko may use.
        readonly property real ceiling: Math.max(0, home - root.above * root.pet.pixel)
        readonly property real floor: Math.min(height, ceiling + Math.ceil((root.above + root.pet.stageHeight + root.below + root.hanging) * root.pet.pixel))
        onCeilingChanged: fit()
        /// Peeko moves up while the panel would not fit below it.
        readonly property real risen: root.pet.talking && !root.pet.held ? Math.min(home, Math.max(0, home + (root.pet.ground + 2) * root.pet.pixel + panel.goal - floor)) : 0
        property real lift: risen

        Behavior on lift {
            NumberAnimation {
                duration: 160
                easing.type: Easing.InOutQuad
            }
        }

        /// On whole pixels of the screen, or the art gets blurred.
        function sharp(y) {
            return Math.round(y * Screen.devicePixelRatio) / Screen.devicePixelRatio;
        }

        visible: root.ready
        onClosing: root.reopen()
        onFrameSwapped: root.pet.painted(root.stage)

        Connections {
            target: root.pet
            function onHeldChanged() {
                if (!root.pet.held)
                    stage.fit();
            }
        }

        HoverHandler {
            readonly property point place: point.position
            onPlaceChanged: root.pet.point()
        }
        MouseArea {
            id: hand

            anchors.fill: parent
            hoverEnabled: true
            cursorShape: root.pet.held ? Qt.ClosedHandCursor : Qt.ArrowCursor
            // A click moves a little too
            readonly property real reach: 2 * root.pet.pixel
            /// Where it was pressed, and whether on Peeko.
            property real from: 0
            property bool onPeeko: false
            /// It was dragged, so this is no click any more.
            property bool dragged: false
            property real grip: 0
            // The small bubble is on top and takes the pointer from here
            readonly property bool near: containsMouse || whisper.hovered
            onNearChanged: root.pet.setHovered(near)
            onPressed: mouse => {
                // Clicks on what it says or stands on are not meant for Peeko
                const beside = [speech, panel, asking].some(item => item.visible && item.contains(mapToItem(item, mouse.x, mouse.y)));
                onPeeko = !root.pet.talking || !beside;
                from = mouse.y;
                dragged = false;
            }
            onPositionChanged: mouse => {
                if (!pressed || !onPeeko)
                    return;
                if (root.pet.held)
                    drag(mouse.y - grip);
                else if (!dragged && Math.abs(mouse.y - from) > reach) {
                    // It stays where it is until the hand moves on
                    root.heldTop = stage.petTop;
                    grip = mouse.y - stage.petTop;
                    dragged = root.pet.grab();
                }
            }
            onReleased: drop()
            onCanceled: drop()
            onClicked: if (onPeeko && !dragged) root.pet.click()

            function drag(top) {
                const below = Math.ceil(root.below * root.pet.pixel);
                root.anchor = root.pet.anchorAt(stage.Screen.height, root.stageHeight, below, top);
                // Not past the ends of the edge
                const before = root.heldTop;
                root.heldTop = stage.home;
                root.pet.carry((root.heldTop - before) / root.pet.pixel);
            }

            function drop() {
                // Also if it was sent away meanwhile
                if (dragged)
                    root.pet.letGo(root.anchor);
            }
        }

        // Behind the panel, from where they come out
        Cards {
            id: cards

            pet: root.pet
            board: Qt.rect(panel.x, panel.y, panel.width, panel.height)
            edge: stage.home - stage.risen + root.pet.ground * root.pet.pixel + panel.goal
            floor: stage.floor
            open: panel.opacity === 1 && root.pet.talking
            chatting: asking.shown
            opacity: panel.opacity
            visible: opacity > 0
        }

        EdgeTimes {
            pet: root.pet
            all: cards.timers
            width: parent.width
            y: stage.petTop + (root.pet.ground + 11) * root.pet.pixel
            onPlaceChanged: root.pet.tagPlace = place
            Component.onCompleted: root.pet.tagPlace = place
        }

        Panel {
            id: panel

            pet: root.pet
            chatting: asking.shown
            digits: number
            onWanted: section => root.openWindow(section)
            onChatPushed: asking.called = !asking.called
            // Next time Peeko may have something to say
            onVisibleChanged: if (!visible && !root.pet.held) asking.called = false
            x: parent.width - width - 2 * root.pet.pixel
            y: stage.petTop + root.pet.ground * root.pet.pixel
            opacity: root.pet.talking && !root.pet.held ? 1 : 0
            visible: opacity > 0

            Behavior on opacity {
                NumberAnimation {
                    duration: 120
                }
            }
        }

        Speech {
            id: speech

            pet: root.pet
            faceY: stage.petTop + 40 * root.pet.pixel
            floor: panel.y - 2 * root.pet.pixel
            ceiling: stage.ceiling
            edge: parent.width - (root.pet.stageWidth - 2) * root.pet.pixel
            onWanted: section => root.openWindow(section)
            more: asking.shown && asking.keyless ? App.words.key_about : ""
            onChanged: stage.fit()
            onLowestChanged: stage.fit()
        }

        Asking {
            id: asking

            pet: root.pet
            input: written
            covered: panel.settingsShown
            edge: speech.edge - 6 * p
            foot: speech.y - 3 * p
            onWanted: section => root.openWindow(section)
            onChanged: stage.fit()
        }

        /// Gives both bubbles the shortest lines with which they fit below the top of the window.
        function fit() {
            if (root.pet.held)
                return;
            const p = root.pet.pixel;
            const most = asking.shown ? Math.floor(Math.min(root.widest, width / p - root.pet.stageWidth - 20)) : 90;
            const room = speech.lowest - ceiling - 6 * p;
            let long = 90;
            while (long < most && speech.tallAt(long * p) + asking.tallAt(long * p) > room)
                long = Math.min(most, long + 4);
            const over = asking.shown ? speech.tallAt(long * p) + asking.tallAt(long * p) - room : 0;
            speech.sunk = Math.max(0, Math.min(speech.floor - speech.lowest, over));
            speech.fit(long * p);
            asking.fit(long * p, room + speech.sunk - speech.tallAt(long * p));
        }


        Binding {
            target: root.pet
            property: "panel"
            value: Qt.rect(panel.x, panel.y, panel.width, panel.height)
        }
        Binding {
            target: root.pet
            property: "cards"
            value: cards.place
        }
        Binding {
            target: root.pet
            property: "appPlace"
            value: cards.appPlace
        }
        Binding {
            target: root.pet
            property: "asking"
            value: asking.shown ? Qt.rect(asking.x, asking.y, asking.width, asking.height) : Qt.rect(0, 0, 0, 0)
        }
        Binding {
            target: root.pet
            property: "bubble"
            value: {
                const shown = root.pet.whispering ? whisper : speech;
                return Qt.rect(shown.x, shown.y, shown.width, shown.height);
            }
        }

        Whisper {
            id: whisper

            p: root.pet.pixel
            faceY: stage.petTop + 38 * root.pet.pixel
            edge: parent.width - root.pet.peekReach * p
            onWanted: section => root.openWindow(section)
        }

        Binding {
            target: root.pet
            property: "stageTop"
            value: stage.petTop
        }

        Item {
            anchors.fill: parent
            z: 1

            PointHandler {
                // Only watches: the click still reaches whatever is below
                onActiveChanged: if (active) root.touched = true
            }
        }

        Item {
            id: sprite

            readonly property real pixel: root.pet.pixel

            x: parent.width - (root.pet.stageWidth - root.pet.spriteX) * pixel
            y: stage.petTop + root.pet.spriteY * pixel
            width: root.pet.spriteWidth * pixel
            height: root.pet.spriteHeight * pixel
            clip: true

            // Only for the pointer: the click goes on to what is below
            MouseArea {
                width: parent.width
                // The panel begins at its feet
                height: root.pet.talking ? Math.min(parent.height, panel.y - parent.y) : parent.height
                acceptedButtons: Qt.NoButton
                cursorShape: root.pet.held ? Qt.ClosedHandCursor : Qt.PointingHandCursor
            }
            transform: Scale {
                origin.x: sprite.width / 2
                xScale: root.pet.mirrored ? -1 : 1
            }

            Repeater {
                model: 2

                Coat {
                    id: coat

                    // Around the edge there is no shadow, and the sheets for that are taller
                    ground: root.pet.spriteHeight === 46 ? (root.pet.ground - root.pet.spriteY) * sprite.pixel : sprite.height

                    Image {
                        // All sheets together would take 23 MB. One is there at once, within a millisecond,
                        // so there is no empty frame in between.
                        source: coat.colour && root.pet.sheet ? "../assets/" + coat.colour + "/" + root.pet.sheet + ".png" : ""
                        smooth: false
                        x: -root.pet.frame * sprite.width
                        width: implicitWidth * sprite.pixel
                        height: implicitHeight * sprite.pixel
                    }
                }
            }
            Repeater {
                model: 3

                Worn {
                    // Walking to the left it is mirrored, but what it wears on one side stays there.
                    // The sheet changes a moment before `mirrored`, so that alone does not tell.
                    sheet: root.pet.sheet + (root.pet.mirrored && root.pet.sheet.endsWith("-walk") ? "_left" : "")
                    frame: root.pet.frame
                    wide: sprite.width
                    pixel: sprite.pixel
                }
            }
        }
    }
}
