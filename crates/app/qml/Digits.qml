import QtQuick
import dev.peekoro.app

// A time in letters made of pixels.
Row {
    id: digits

    required property string time
    property real cell: App.pet.pixel
    property color tint: App.ink
    readonly property var shapes: ({
            "0": [".##.", "#..#", "#..#", "#..#", "#..#", "#..#", ".##."],
            "1": ["..#.", ".##.", "..#.", "..#.", "..#.", "..#.", ".###"],
            "2": [".##.", "#..#", "...#", "..#.", ".#..", "#...", "####"],
            "3": ["###.", "...#", "...#", ".##.", "...#", "...#", "###."],
            "4": ["#..#", "#..#", "#..#", "####", "...#", "...#", "...#"],
            "5": ["####", "#...", "###.", "...#", "...#", "#..#", ".##."],
            "6": [".##.", "#...", "###.", "#..#", "#..#", "#..#", ".##."],
            "7": ["####", "...#", "..#.", "..#.", ".#..", ".#..", ".#.."],
            "8": [".##.", "#..#", "#..#", ".##.", "#..#", "#..#", ".##."],
            "9": [".##.", "#..#", "#..#", ".###", "...#", "...#", ".##."],
            ":": [".", ".", "#", ".", "#", ".", "."],
            ".": [".", ".", ".", ".", ".", ".", "#"]
        })

    spacing: cell

    Repeater {
        model: digits.time.length
        PixelPicture {
            required property int index

            picture: digits.shapes[digits.time[index]] ?? ["."]
            cell: digits.cell
            tint: digits.tint
        }
    }
}
