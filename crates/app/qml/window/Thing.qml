import QtQuick
import dev.peekoro.app

// Something to wear, on its own. An empty sign stands for nothing.
Item {
    id: thing

    /// The name of its folder.
    required property string name

    width: 76
    height: 60

    Image {
        id: image

        // As large as it fits, in whole pixels
        readonly property int cell: implicitWidth > 0 ? Math.min(4, Math.floor(66 / implicitWidth), Math.floor(46 / implicitHeight)) : 1

        source: thing.name ? "../../assets/worn/" + thing.name + "/item.png" : ""
        x: Math.round((thing.width - width) / 2)
        y: Math.round((thing.height - height) / 2)
        width: implicitWidth * cell
        height: implicitHeight * cell
        smooth: false
    }
    Picture {
        visible: thing.name === ""
        anchors.centerIn: parent
        cell: 3
        rows: ["..#####..", ".#.....#.", "#.....#.#", "#....#..#", "#...#...#", "#..#....#", "#.#.....#", ".#.....#.", "..#####.."]
    }
}
