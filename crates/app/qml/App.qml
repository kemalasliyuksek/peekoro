pragma Singleton
import QtQuick
import dev.peekoro.app

// What the bubble and the window share: the pet, its words and its colours.
QtObject {
    id: app

    readonly property PetView pet: PetView {}
    /// All fixed texts, in the user's language.
    readonly property var words: pet.words
    readonly property bool dark: pet.theme === "dark" || pet.theme === "system" && Application.styleHints.colorScheme === Qt.ColorScheme.Dark
    /// 0 by day, 1 by night, and in between while the colours change.
    property real night: dark ? 1 : 0
    property bool ready: false
    Component.onCompleted: ready = true

    Behavior on night {
        enabled: app.ready
        NumberAnimation {
            duration: 200
        }
    }

    readonly property color fill: mix("#fff8f6", "#2b2530")
    readonly property color line: mix("#c2788c", "#dd8fa3")
    readonly property color ink: mix("#3a2a33", "#f6e9ec")
    readonly property color soft: mix("#85707b", "#b39fa9")
    readonly property color empty: mix("#f1dcdf", "#443a48")
    readonly property color bar: mix("#e0587d", "#f47797")
    readonly property color cord: mix("#a9808f", "#a8899a")
    readonly property color alarm: mix("#d2500a", "#ff8a3d")
    readonly property color snow: mix("#8fb4d8", "#ffffff")
    readonly property color wet: mix("#4a78c4", "#8db4f2")

    // What the user says
    readonly property color mine: mix("#b04a70", "#a04366")
    readonly property color mineLine: mix("#8c3557", "#f0b6c5")
    readonly property color mineInk: "#fff6f8"
    readonly property color mineSoft: "#ecc0cd"

    // Only in the window. Its smaller text and its controls need more contrast.
    readonly property color side: mix("#fbecec", "#231e28")
    readonly property color card: mix("#ffffff", "#352d3b")
    readonly property color well: mix("#f8e8ea", "#28222d")
    readonly property color picked: mix("#f7d6dc", "#3d3344")
    readonly property color note: mix("#6d5863", "#b39fa9")
    readonly property color strong: mix("#c23560", "#f47797")
    readonly property color chosen: mix("#ffffff", "#2b1620")
    readonly property color frame: mix("#a08490", "#8f7d92")
    readonly property color track: mix("#ecd3d8", "#51455a")

    function mix(day: color, night: color): color {
        const part = (a, b) => a + (b - a) * app.night;
        return Qt.rgba(part(day.r, night.r), part(day.g, night.g), part(day.b, night.b), 1);
    }
}
