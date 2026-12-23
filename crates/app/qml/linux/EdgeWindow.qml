import QtQuick
import org.kde.layershell as LayerShell

// A window on the right screen edge: above other windows, below fullscreen ones, focused only if it says so.
Window {
    property int topMargin: 0
    property bool takesFocus: false

    flags: Qt.FramelessWindowHint | (takesFocus ? Qt.WindowTransparentForInput : Qt.WindowDoesNotAcceptFocus)
    color: "transparent"

    LayerShell.Window.scope: "peekoro"
    LayerShell.Window.layer: LayerShell.Window.LayerTop
    LayerShell.Window.anchors: LayerShell.Window.AnchorRight | LayerShell.Window.AnchorTop
    LayerShell.Window.margins.top: topMargin
    LayerShell.Window.exclusionZone: -1
    LayerShell.Window.keyboardInteractivity: takesFocus ? LayerShell.Window.KeyboardInteractivityOnDemand : LayerShell.Window.KeyboardInteractivityNone
    LayerShell.Window.activateOnShow: takesFocus
}
