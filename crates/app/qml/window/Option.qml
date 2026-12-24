import QtQuick
import dev.peekoro.app

// One of the settings, by its name in the file.
QtObject {
    required property string key
    readonly property int index: App.pet.settingKeys.indexOf(key)
    readonly property string name: App.pet.settingNames[index]
    /// The place of its value among the choices.
    readonly property int chosen: Number(App.pet.settingChosen[index])
    readonly property var choices: {
        // They come in the language of the words
        App.words;
        return App.pet.choices(index);
    }

    function choose(choice) {
        App.pet.chooseSetting(index, choice);
    }
}
