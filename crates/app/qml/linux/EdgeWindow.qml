import QtQuick
import org.kde.layershell as LayerShell

// A window on the right screen edge: above other windows, below fullscreen ones, never focused.
Window {
    property int topMargin: 0

    flags: Qt.FramelessWindowHint | Qt.WindowDoesNotAcceptFocus
    color: "transparent"

    LayerShell.Window.scope: "peekoro"
    LayerShell.Window.layer: LayerShell.Window.LayerTop
    LayerShell.Window.anchors: LayerShell.Window.AnchorRight | LayerShell.Window.AnchorTop
    LayerShell.Window.margins.top: topMargin
    LayerShell.Window.exclusionZone: -1
    LayerShell.Window.keyboardInteractivity: LayerShell.Window.KeyboardInteractivityNone
    LayerShell.Window.activateOnShow: false
}
