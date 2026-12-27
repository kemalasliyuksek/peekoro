import QtQuick
import Qt.labs.platform as P
import dev.peekoro.app

// The icon in the system tray. Where there is no tray, starting Peekoro again opens the window.
P.SystemTrayIcon {
    id: tray

    signal opened
    signal left

    visible: true
    tooltip: Application.name
    icon.source: Qt.resolvedUrl("../assets/" + App.pet.colour + "/face-44.png")
    onActivated: reason => {
        // On macOS the same click already opens the menu
        if (reason === P.SystemTrayIcon.Trigger && Qt.platform.os !== "osx")
            tray.opened();
    }

    menu: P.Menu {
        P.MenuItem {
            text: App.words.tray_open
            onTriggered: tray.opened()
        }
        P.MenuItem {
            text: App.pet.called ? App.words.tray_hide : App.words.tray_call
            onTriggered: {
                if (App.pet.called)
                    App.pet.close();
                else
                    App.pet.invite();
            }
        }
        P.MenuSeparator {}
        // Not in a menu of their own: Qt leaves that one empty in the tray.
        P.MenuItem {
            text: App.words.tray_focus + " · " + App.focusTimes[0] + " " + App.words.tray_minutes
            visible: App.pet.focusButton !== "end"
            enabled: App.pet.focusButton === "begin"
            onTriggered: App.pet.beginFocus(App.focusTimes[0])
        }
        P.MenuItem {
            text: App.words.tray_focus + " · " + App.focusTimes[1] + " " + App.words.tray_minutes
            visible: App.pet.focusButton !== "end"
            enabled: App.pet.focusButton === "begin"
            onTriggered: App.pet.beginFocus(App.focusTimes[1])
        }
        P.MenuItem {
            text: App.words.tray_focus + " · " + App.focusTimes[2] + " " + App.words.tray_minutes
            visible: App.pet.focusButton !== "end"
            enabled: App.pet.focusButton === "begin"
            onTriggered: App.pet.beginFocus(App.focusTimes[2])
        }
        P.MenuItem {
            text: App.words.tray_focus_end
            visible: App.pet.focusButton === "end"
            onTriggered: App.pet.endFocus()
        }
        P.MenuSeparator {}
        P.MenuItem {
            text: App.words.tray_quit
            onTriggered: tray.left()
        }
    }
}
