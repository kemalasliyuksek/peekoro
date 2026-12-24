import QtQuick
import dev.peekoro.app

// The user's own key for Claude. It can be given and deleted, but never read again.
Line {
    id: line

    readonly property string known: App.pet.keyState

    live: App.pet.chatShown
    name: App.words.key
    about: !live || known === "missing" ? App.words.key_missing : known === "stored" ? App.words.key_stored : App.words.key_asking
    last: true

    function save() {
        if (entry.text === "")
            return;
        App.pet.saveKey(entry.text);
        entry.clear();
    }

    Item {
        width: 330
        height: 34

        Row {
            anchors.right: parent.right
            spacing: 10
            enabled: line.live && line.known === "missing"
            opacity: enabled ? 1 : 0
            visible: opacity > 0

            Behavior on opacity {
                NumberAnimation {
                    duration: 120
                }
            }
            Entry {
                id: entry

                echoMode: TextInput.Password
                placeholderText: App.words.paste_key
                maximumLength: 300
                Accessible.name: App.words.key
                onAccepted: line.save()
                onVisibleChanged: if (!visible) clear()
            }
            Push {
                text: App.words.save
                enabled: entry.length > 0
                opacity: enabled ? 1 : 0.5
                onClicked: line.save()

                Behavior on opacity {
                    NumberAnimation {
                        duration: 120
                    }
                }
            }
        }
        Ask {
            anchors.right: parent.right
            enabled: line.live && line.known === "stored"
            opacity: enabled ? 1 : 0
            visible: opacity > 0
            text: App.words.forget_key
            sure: App.words.delete_sure
            onConfirmed: App.pet.forgetKey()

            Behavior on opacity {
                NumberAnimation {
                    duration: 120
                }
            }
        }
    }
}
