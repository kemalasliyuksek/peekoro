import QtQuick
import dev.peekoro.app

// What Peeko remembers about the user.
Column {
    id: notes

    /// What the list shows. Follows the pet once a movement is over.
    property var shown: []

    width: parent?.width ?? 0
    spacing: 14
    Component.onCompleted: shown = App.pet.notes

    function follow() {
        if (leaving.running || shown.join("\n") === App.pet.notes.join("\n"))
            return;
        if (visible)
            turning.restart();
        else
            show();
    }

    function show() {
        // The same notes as before make no new rows, so one that stays has to come back
        if (leaving.target)
            leaving.target.presence = 1;
        shown = App.pet.notes;
    }

    Connections {
        target: App.pet
        function onNotesChanged() {
            notes.follow();
        }
    }
    SequentialAnimation {
        id: turning

        NumberAnimation {
            target: notes
            property: "opacity"
            to: 0
            duration: 90
        }
        ScriptAction {
            script: notes.show()
        }
        NumberAnimation {
            target: notes
            property: "opacity"
            to: 1
            duration: 120
        }
    }
    NumberAnimation {
        id: leaving

        property: "presence"
        to: 0
        duration: 160
        easing.type: Easing.InOutQuad
        onFinished: {
            const rest = notes.shown.filter((_, i) => i !== target.index);
            // Everything stands where it belongs, unless the note could not be deleted
            if (rest.length > 0 && rest.join("\n") === App.pet.notes.join("\n"))
                notes.show();
            else
                turning.restart();
        }
    }

    Card {
        title: App.words.notes

        Phrase {
            visible: notes.shown.length === 0
            width: parent.width
            padding: 18
            wrapMode: Text.WordWrap
            text: App.words.no_notes
            color: App.note
        }
        Repeater {
            model: notes.shown
            Item {
                id: note

                required property string modelData
                required property int index
                /// 1 there, 0 gone
                property real presence: 1

                width: parent.width
                height: Math.max(44, written.height + 22) * presence
                opacity: presence
                clip: presence < 1

                Phrase {
                    id: written

                    x: 18
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width - 36 - ask.implicitWidth - 12
                    wrapMode: Text.Wrap
                    text: note.modelData
                    color: App.pet.notesUsed ? App.ink : App.note
                }
                Ask {
                    id: ask

                    anchors.right: parent.right
                    anchors.rightMargin: asking ? 18 : 10
                    anchors.verticalCenter: parent.verticalCenter
                    small: true
                    text: App.words.forget_note + ": " + note.modelData
                    sure: App.words.delete_sure
                    onConfirmed: {
                        // One is on its way out already
                        if (leaving.running)
                            return;
                        leaving.target = note;
                        leaving.start();
                        App.pet.forgetNote(note.modelData);
                    }

                    Behavior on anchors.rightMargin {
                        NumberAnimation {
                            duration: 120
                        }
                    }
                }
                Rectangle {
                    visible: note.index < notes.shown.length - 1
                    x: 18
                    anchors.bottom: parent.bottom
                    width: parent.width - 36
                    height: 1
                    color: App.empty
                }
            }
        }
    }
    Ask {
        visible: notes.shown.length > 0
        anchors.right: parent.right
        text: App.words.forget_notes
        sure: App.words.delete_sure
        onConfirmed: {
            if (!leaving.running)
                App.pet.forgetNotes();
        }
    }
}
