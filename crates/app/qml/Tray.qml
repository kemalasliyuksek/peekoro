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
        P.MenuItem {
            text: App.words.tray_quit
            onTriggered: tray.left()
        }
    }
}
