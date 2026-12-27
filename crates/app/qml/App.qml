pragma Singleton
import QtQuick
import dev.peekoro.app

// What the bubble and the window share: the pet, its words and its colours.
QtObject {
    id: app

    readonly property PetView pet: PetView {}
    /// All fixed texts, in the user's language.
    readonly property var words: pet.words
    /// Minutes to choose from for a focus.
    readonly property var focusTimes: [25, 50, 90]
    readonly property bool dark: pet.theme === "dark" || pet.theme === "system" && Application.styleHints.colorScheme === Qt.ColorScheme.Dark
    /// 0 by day, 1 by night, and in between while the colours change.
    property real night: dark ? 1 : 0
    property bool ready: false
    /// Nothing changes its colours as a whole. A fade of its own could only lag behind that.
    readonly property bool settled: worn === 1 && (night === 0 || night === 1)
    Component.onCompleted: {
        dress();
        ready = true;
    }

    Behavior on night {
        enabled: app.ready
        NumberAnimation {
            duration: 200
        }
    }

    // Every theme has its own, by day and by night. See design/themes.py.
    readonly property var themes: colours.themes
    property Colours colours: Colours {}
    readonly property color fill: shade("fill")
    readonly property color line: shade("line")
    readonly property color ink: shade("ink")
    readonly property color soft: shade("soft")
    readonly property color empty: shade("empty")
    readonly property color bar: shade("bar")
    readonly property color cord: shade("cord")
    readonly property color alarm: shade("alarm")
    readonly property color snow: shade("snow")
    readonly property color wet: shade("wet")
    readonly property color ring: shade("ring")

    // What the user says
    readonly property color mine: shade("mine")
    readonly property color mineLine: shade("mineLine")
    readonly property color mineInk: shade("mineInk")
    readonly property color mineSoft: shade("mineSoft")

    // Only in the window. Its smaller text and its controls need more contrast.
    readonly property color side: shade("side")
    readonly property color card: shade("card")
    readonly property color well: shade("well")
    readonly property color picked: shade("picked")
    readonly property color note: shade("note")
    readonly property color strong: shade("strong")
    readonly property color chosen: shade("chosen")
    readonly property color frame: shade("frame")
    readonly property color track: shade("track")

    /// Peeko wears the colours of one theme. While they change it wears two, and the new ones,
    /// those of `front`, appear above the old ones.
    property var coats: ["", ""]
    property int front: 0
    /// How much of the new ones can be seen.
    property real worn: 1

    function dress() {
        // When it changes again on the way, that waits until this is done
        if (dressing.running || pet.colour === coats[front])
            return;
        const coats_ = [...coats];
        coats_[1 - front] = pet.colour;
        coats = coats_;
        if (coats[front] === "") {
            front = 1 - front;
            return;
        }
        worn = 0;
        front = 1 - front;
        dressing.start();
    }

    readonly property Connections changing: Connections {
        target: app.pet
        function onColourChanged() {
            app.dress();
        }
    }
    readonly property NumberAnimation dressing: NumberAnimation {
        target: app
        property: "worn"
        from: 0
        to: 1
        duration: 250
        onFinished: {
            app.coats = app.coats.map((coat, index) => index === app.front ? coat : "");
            app.dress();
        }
    }

    function shade(name: string): color {
        const of = coat => mix(themes[coat][name][0], themes[coat][name][1], night);
        const coat = coats[front] || pet.colour;
        const old = coats[1 - front];
        return worn < 1 && old ? mix(of(old), of(coat), worn) : of(coat);
    }

    function mix(one: color, other: color, share: real): color {
        const part = (a, b) => a + (b - a) * share;
        return Qt.rgba(part(one.r, other.r), part(one.g, other.g), part(one.b, other.b), 1);
    }
}
