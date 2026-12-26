import QtQuick
import dev.peekoro.app

// What Peeko wears in one place, above its coats. It fades out and in when that changes.
Item {
    id: worn

    required property int index
    /// The same as of the coats below it, such as calm-idle.
    required property string sheet
    required property int frame
    required property real wide
    required property real pixel
    readonly property string thing: App.pet.worn[index] ?? ""
    property string shown: ""

    anchors.fill: parent
    z: 2
    Component.onCompleted: shown = thing
    onThingChanged: changing.restart()

    SequentialAnimation {
        id: changing

        NumberAnimation {
            target: worn
            property: "opacity"
            to: 0
            duration: worn.shown ? 120 : 0
        }
        ScriptAction {
            script: worn.shown = worn.thing
        }
        NumberAnimation {
            target: worn
            property: "opacity"
            from: 0
            to: 1
            duration: 160
        }
    }
    Image {
        source: worn.shown && worn.sheet ? "../assets/worn/" + worn.shown + "/" + worn.sheet + ".png" : ""
        smooth: false
        x: -worn.frame * worn.wide
        width: implicitWidth * worn.pixel
        height: implicitHeight * worn.pixel
    }
}
