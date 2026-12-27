import QtQuick
import dev.peekoro.app
import "window"

// What the user says to Peeko, and where it is written. Its lower side stays above what Peeko
// says, so it grows upwards. `Main.qml` makes both wider once there is no room left above.
Item {
    id: asking

    required property PetView pet
    readonly property real p: pet.pixel
    readonly property real fine: Math.round(p * Screen.devicePixelRatio * 2 / 3) / Screen.devicePixelRatio
    readonly property var words: App.words
    /// The keys arrive here, in a window that can have the focus.
    required property TextInput input
    required property real edge
    required property real foot
    /// The settings are in the way.
    property bool covered: false
    /// The user wants to talk.
    property bool called: false
    readonly property bool shown: called && pet.chatShown && !covered
    /// How much a question takes.
    readonly property int longest: 500
    property bool typing: false
    /// What has been written and not been sent.
    property string draft: ""
    readonly property string content: typing ? input.displayText : draft
    /// The question Peeko answers. Follows the pet through a short fade, never at once.
    property string asked: ""
    readonly property bool keyless: pet.chatOffer === "add_key"
    /// What there is to press, unless something is being written.
    readonly property var offered: {
        if (content !== "")
            return [];
        const list = [];
        const offer = pet.chatOffer;
        if (offer === "hints") {
            list.push([words.hint_computer, "ask"]);
            list.push([words.hint_act, "ask"]);
        } else if (offer === "retry") {
            list.push([words.retry, "again"]);
        } else if (offer === "new_key") {
            list.push([words.new_key, "chat"]);
        } else if (offer === "budget") {
            list.push([words.more_budget_now, "chat"]);
        } else if (offer === "add_key") {
            list.push([words.add_key, "chat"]);
        }
        if (pet.chatChange !== "")
            list.push([pet.chatChange === "noted" ? words.noted : words.forgotten, "memory"]);
        return list.map(([text, to]) => ({
                    text: text,
                    to: to
                }));
    }
    /// Those on show, which follow through a fade too.
    property var offers: []
    readonly property string lines: content || asked || words.write
    /// The size may have to change.
    signal changed
    /// The user wants a section of the window.
    signal wanted(string section)

    onShownChanged: {
        pet.lookAtChat(shown);
        if (shown) {
            hear();
            offers = offered;
            startTyping();
        } else {
            stopTyping();
        }
        changed();
    }
    onLinesChanged: changed()
    onKeylessChanged: changed()
    onOffersChanged: changed()
    onOfferedChanged: {
        const same = offered.length === offers.length && offered.every((one, i) => one.text === offers[i].text);
        if (!same)
            offering.restart();
    }

    function hear() {
        asked = pet.chatQuestion.replace(/\s+/g, " ");
    }

    function startTyping() {
        // Unlike clear(), this also empties what Ctrl+Z would bring back
        input.text = draft;
        typing = true;
    }

    function stopTyping() {
        if (!typing)
            return;
        draft = input.text;
        typing = false;
        input.text = "";
    }

    function send() {
        if (keyless || !pet.ask(typing ? input.text : draft))
            return;
        draft = "";
        if (typing)
            input.text = "";
    }

    Connections {
        target: asking.input
        function onAccepted() {
            asking.send();
        }
        function onCursorPositionChanged() {
            paper.place();
        }
    }
    Connections {
        target: asking.pet
        function onChatQuestionChanged() {
            // Behind what was just written nobody sees it change
            if (asking.opacity < 1 || asking.content !== "")
                asking.hear();
            else
                changing.restart();
        }
        function onTalkingChanged() {
            if (!asking.pet.talking)
                asking.stopTyping();
        }
    }

    component Fade: NumberAnimation {
        property: "opacity"
        duration: 120
    }

    SequentialAnimation {
        id: changing

        Fade {
            target: paper
            to: 0
            duration: 90
        }
        ScriptAction {
            script: asking.hear()
        }
        Fade {
            target: paper
            to: 1
        }
    }
    SequentialAnimation {
        id: offering

        Fade {
            target: leads
            to: 0
            duration: 90
        }
        ScriptAction {
            script: asking.offers = asking.offered
        }
        PauseAnimation {
            duration: 120
        }
        Fade {
            target: leads
            to: 1
        }
    }

    // Around the words: the corners on the left, the arrow on the right
    readonly property real beside: 17 * p
    readonly property real around: 7 * p

    Text {
        id: ruler

        visible: false
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        font: paper.font
    }
    FontMetrics {
        id: letters

        font.pixelSize: 13
        font.weight: Font.DemiBold
    }

    function wordsAt(room) {
        return wordsOf(lines, room);
    }

    function wordsOf(text, room) {
        ruler.text = text;
        ruler.width = room;
        // Without a key there is nothing to write, only a button
        return keyless ? 0 : ruler.contentHeight;
    }

    readonly property int leadHeight: 19
    readonly property int leadGap: 14

    /// A button of its own above the bubble, so that nothing but words stands where one writes.
    /// Without a key there is nothing to write, and the button takes that place.
    readonly property bool apart: !keyless
    readonly property real chip: whole(leadHeight + 4 * p)
    readonly property real chipGap: 2 * p

    function marked(lead) {
        return !apart || lead.to === "memory";
    }

    function leadWidth(lead) {
        const mark = marked(lead) ? 5 * fine + 6 : 0;
        const words = Math.ceil(letters.advanceWidth(lead.text)) + 2 + mark;
        return apart ? whole(words + 8 * p) : words;
    }

    /// How tall and how wide the row of offers is, which may need several lines.
    function offersAt(room) {
        let rows = offers.length > 0 ? 1 : 0;
        let x = 0;
        let widest = 0;
        for (const lead of offers) {
            const next = leadWidth(lead);
            if (x > 0 && x + next > room) {
                rows += 1;
                x = 0;
            }
            widest = Math.max(widest, x + next);
            x += next + (apart ? chipGap : leadGap);
        }
        return Qt.size(widest, rows * (apart ? chip + chipGap : leadHeight));
    }

    function whole(length) {
        return Math.ceil(length / p) * p;
    }

    /// Its height if a line of the bubbles may be `most` long.
    function tallAt(most) {
        const inside = most + 10 * p;
        const words = wordsAt(inside - beside);
        if (apart)
            return whole(Math.max(15 * p, words + around)) + offersAt(inside).height;
        return whole(Math.max(15 * p, words + offersAt(inside - 10 * p).height + around));
    }

    function fit(most, tallest) {
        const inside = most + 10 * p;
        const row = offersAt(apart ? inside : inside - 10 * p);
        const line = wordsAt(1e6);
        const natural = Math.ceil(ruler.implicitWidth) + 2 + beside;
        wide = whole(Math.max(90 * p, Math.min(inside, Math.max(natural, row.width + (apart ? 0 : 10 * p + 2)))));
        // Whatever does not even fit then can be scrolled with the caret
        const left = Math.max(1, Math.floor((tallest - around - row.height) / Math.max(1, line)));
        lead = apart ? 0 : row.height;
        above = apart ? row.height : 0;
        page = Math.min(wordsAt(wide - beside), left * line);
        tall = whole(Math.max(15 * p, page + lead + around));
        written = shortened(wide - beside);
    }

    /// The words as they are, or with their end cut off if nobody can move through them.
    function shortened(room) {
        let text = lines;
        while (content === "" && wordsOf(text, room) > page && text.includes(" "))
            text = text.slice(0, text.lastIndexOf(" ")).replace(/[\s…]+$/, "") + "…";
        return text;
    }

    property real wide: 90 * p
    property real tall: 15 * p
    /// Room for the offers inside the bubble, and above it.
    property real lead: 0
    property real above: 0
    /// Room for what is written.
    property real page: 0
    /// What stands there.
    property string written: ""

    component Growing: Behavior {
        enabled: asking.opacity === 1
        NumberAnimation {
            duration: 160
            easing.type: Easing.InOutQuad
        }
    }
    Growing on wide {}
    Growing on tall {}
    Growing on lead {}
    Growing on above {}

    width: whole(wide)
    readonly property real body: whole(tall)

    height: body + above
    x: edge - width
    y: foot - height
    opacity: shown && pet.talking && !pet.held ? 1 : 0
    visible: opacity > 0

    Behavior on opacity {
        Fade {}
    }

    Stepped {
        y: asking.above
        width: parent.width
        height: asking.body
        step: asking.p
        steps: 2
        thick: asking.p
        tint: App.mine
        rim: App.mineLine
    }
    Tail {
        y: parent.height - 8 * asking.p
        p: asking.p
        mirrored: true
        rows: [5, 3, 1]
        tint: App.mine
        rim: App.mineLine
    }
    MouseArea {
        id: field

        y: asking.above
        width: parent.width
        height: asking.body
        enabled: asking.shown && asking.pet.talking && !asking.keyless
        cursorShape: enabled ? Qt.IBeamCursor : Qt.ArrowCursor
        onClicked: mouse => {
            if (!asking.typing)
                asking.startTyping();
            else if (asking.content !== "")
                asking.input.cursorPosition = paper.positionAt(mouse.x - sheet.x - paper.x, mouse.y + field.y - sheet.y - paper.y);
        }

        Accessible.role: Accessible.EditableText
        Accessible.name: asking.words.write
    }
    Item {
        id: sheet

        /// For the caret in front of the first letter.
        readonly property int before: 3
        readonly property real margin: (asking.body - asking.lead - asking.page) / 2

        x: 5 * asking.p - before
        // The offers are above, so that the line that is written stays where it is
        y: asking.above + margin + asking.lead
        width: asking.width - asking.beside + before
        height: asking.page
        clip: true

        TextEdit {
            id: paper

            property rect spot

            // Not a binding: asking for a place lays out the text, which would ask again
            function place() {
                spot = positionToRectangle(asking.content === "" ? 0 : Math.min(asking.input.cursorPosition, length));
            }

            Component.onCompleted: place()
            onTextChanged: place()
            onWidthChanged: place()
            y: asking.content === "" ? 0 : -Math.max(0, spot.y + spot.height - sheet.height)
            x: sheet.before
            width: parent.width - x
            readOnly: true
            activeFocusOnPress: false
            selectByMouse: false
            enabled: false
            textFormat: TextEdit.PlainText
            wrapMode: TextEdit.Wrap
            text: asking.written
            font.pixelSize: 15
            font.weight: Font.DemiBold
            // An answered question waits to be written over
            color: asking.content !== "" || asking.pet.thinking ? App.mineInk : App.mineSoft

            Behavior on color {
                enabled: App.settled
                ColorAnimation {
                    duration: 120
                }
            }
        }
        Rectangle {
            id: caret

            visible: asking.typing && !asking.keyless && (asking.content !== "" || !asking.pet.thinking)
            x: paper.x + paper.spot.x - (asking.content === "" ? 3 : 0)
            y: paper.y + paper.spot.y + 2
            width: 2
            height: paper.spot.height - 4
            color: App.mineInk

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
    Flow {
        id: leads

        // Each offer brings the gap to the next one
        readonly property real gap: asking.apart ? asking.chipGap : asking.leadGap

        x: asking.apart ? 0 : 5 * asking.p
        y: asking.apart ? 0 : sheet.margin
        width: asking.width - 2 * x + gap
        spacing: 0

        Repeater {
            model: asking.offers

            MouseArea {
                id: offer

                required property var modelData

                readonly property real wide: asking.leadWidth(modelData)

                width: wide + leads.gap
                height: asking.apart ? asking.chip + asking.chipGap : asking.leadHeight
                enabled: asking.shown && asking.pet.talking && leads.opacity === 1
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: push()

                function push() {
                    if (modelData.to === "ask")
                        asking.pet.ask(modelData.text);
                    else if (modelData.to === "again")
                        asking.pet.askAgain();
                    else
                        asking.wanted(modelData.to);
                }

                Accessible.role: Accessible.Button
                Accessible.name: modelData.text
                Accessible.onPressAction: push()

                Stepped {
                    visible: asking.apart
                    width: offer.wide
                    height: asking.chip
                    step: asking.p
                    thick: asking.p
                    tint: App.mine
                    // Quieter than the bubble, until the pointer is on it
                    rim: offer.containsMouse ? App.mineLine : App.mine

                    Behavior on rim {
                        enabled: App.settled
                        ColorAnimation {
                            duration: 120
                        }
                    }
                }
                PixelPicture {
                    visible: asking.marked(offer.modelData)
                    x: asking.apart ? 4 * asking.p : 0
                    y: Math.round(((asking.apart ? asking.chip : 17) - height) / 2)
                    cell: asking.fine
                    // A bookmark, empty once something is forgotten
                    picture: offer.modelData.to !== "memory" ? ["#..", ".#.", "..#", ".#.", "#.."] : offer.modelData.text === asking.words.noted ? ["#####", "#####", "#####", "#####", "#####", "##.##", "#...#"] : ["#####", "#...#", "#...#", "#...#", "#.#.#", "##.##", "#...#"]
                    tint: App.mineSoft
                }
                Text {
                    x: (asking.apart ? 4 * asking.p : 0) + (asking.marked(offer.modelData) ? 5 * asking.fine + 6 : 0)
                    height: asking.apart ? asking.chip : 17
                    verticalAlignment: Text.AlignVCenter
                    text: offer.modelData.text
                    textFormat: Text.PlainText
                    font.pixelSize: letters.font.pixelSize
                    font.weight: letters.font.weight
                    font.underline: offer.containsMouse && !asking.apart
                    color: App.mineInk
                }
            }
        }
    }
    MouseArea {
        id: arrow

        anchors.right: parent.right
        anchors.bottom: parent.bottom
        width: 12 * asking.p
        height: 15 * asking.p
        visible: !asking.keyless
        enabled: asking.shown && asking.pet.talking
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: asking.send()

        Accessible.role: Accessible.Button
        Accessible.name: asking.words.send
        Accessible.onPressAction: asking.send()

        PixelPicture {
            x: 3 * asking.p
            y: 5 * asking.p
            picture: ["..#..", "...#.", "#####", "...#.", "..#.."]
            tint: arrow.containsMouse || asking.content !== "" ? App.mineInk : App.mineSoft
        }
    }
}
