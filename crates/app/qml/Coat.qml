import QtQuick
import dev.peekoro.app

// What is drawn in the colours of one theme. There are always two of these, one above the other,
// and the second one is empty unless the theme changes.
Item {
    required property int index
    /// The name of its folder. Empty if there is nothing to draw.
    readonly property string colour: App.coats[index]
    readonly property bool fresh: App.front === index
    /// Where Peeko's shadow begins, if there is one. It is half transparent, so drawn twice it
    /// would be darker.
    property real ground: parent.height

    width: parent.width
    height: fresh && App.worn < 1 ? ground : parent.height
    clip: height < parent.height
    z: fresh ? 1 : 0
    opacity: fresh ? App.worn : 1
}
