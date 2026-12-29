import QtQuick
import dev.peekoro.app

// Everything that can be changed. Only the current section is shown.
Item {
    id: sections

    required property string current
    /// The wardrobe can be seen.
    property bool open: false
    /// What Peeko in the window has on, with what it tries on.
    readonly property list<string> outfit: showcase.outfit
    signal wanted(string section)

    // Not `childrenRect`: it counts the hidden ones too, and each would scroll as far as the tallest
    implicitHeight: Array.from(children).find(section => section.name === current)?.height ?? 0

    component Section: Column {
        required property string name

        visible: sections.current === name
        width: sections.width
        spacing: 14
    }
    component Sources: Row {
        required property string before

        x: 2
        spacing: 6

        Phrase {
            text: parent.before
            color: App.note
            font.pixelSize: 12
        }
    }
    /// Says why the rest of the section has no effect.
    component ChatIsOff: Card {
        visible: !App.pet.chatShown

        Line {
            name: App.words.chat_is_off
            last: true

            Push {
                text: App.words.go_to_chat
                onClicked: sections.wanted("chat")
            }
        }
    }

    Section {
        name: "general"

        Card {
            title: App.words.peeko

            OptionLine {
                key: "position"
                kind: "slide"
                about: App.words.more_position
            }
            OptionLine {
                key: "energy"
                kind: "pick"
                about: App.words.more_energy
            }
            OptionLine {
                key: "plays_hidden"
                kind: "toggle"
                about: App.words.more_plays_hidden
            }
            OptionLine {
                key: "sleep"
                kind: "pick"
                about: App.words.more_sleep
            }
            OptionLine {
                key: "tips"
                kind: "pick"
                about: App.words.more_tips
            }
            OptionLine {
                key: "sounds"
                kind: "toggle"
                about: App.words.more_sounds
            }
            OptionLine {
                key: "breaks"
                kind: "pick"
                visible: App.pet.breaksKnown
                about: App.words.more_breaks
            }
            OptionLine {
                key: "focus_quiet"
                kind: "toggle"
                visible: App.pet.controlsKnown
                about: App.words.more_focus_quiet
            }
            OptionLine {
                key: "focus_waiting"
                kind: "toggle"
                live: App.pet.claudeShown
                about: App.words.more_focus_waiting
            }
            OptionLine {
                key: "shows_music"
                kind: "toggle"
                visible: App.pet.musicKnown
                about: App.words.more_shows_music
            }
            OptionLine {
                key: "closing"
                kind: "pick"
                last: true
            }
        }
        Card {
            title: App.words.app

            Line {
                name: App.words.starts_itself
                about: App.words.more_starts_itself

                Toggle {
                    name: App.words.starts_itself
                    value: App.pet.startsItself
                    onPicked: value => App.pet.startItself(value)
                }
            }
            OptionLine {
                key: "theme"
                kind: "pick"
            }
            OptionLine {
                key: "colour"
                kind: "faces"
                about: App.words.more_colour
            }
            OptionLine {
                key: "language"
                kind: "dropdown"
                last: true
            }
        }
        Card {
            Line {
                name: App.words.reset_all
                about: App.words.reset_about
                last: true

                Ask {
                    text: App.words.reset
                    sure: App.words.reset_sure
                    onConfirmed: App.pet.resetSettings()
                }
            }
        }
    }
    Section {
        name: "panel"

        Order {
            title: App.words.tabs
            tabs: true
            names: ({
                    computer: App.words.computer,
                    agents: App.words.agents,
                    rates: App.words.rates,
                    weather: App.words.weather,
                    tools: App.words.tools
                })
            off: [App.pet.agentsShown ? "" : "agents", App.pet.ratesShown ? "" : "rates", App.pet.sky !== "" ? "" : "weather"]
        }
        Card {
            OptionLine {
                key: "opens_with"
                kind: "dropdown"
                last: true
            }
        }
        Phrase {
            x: 2
            width: parent.width - 4
            wrapMode: Text.WordWrap
            text: App.words.more_opens_with
            color: App.note
            font.pixelSize: 12
        }
        Order {
            title: App.words.computer
            names: ({
                    cpu: App.words.piece_cpu,
                    igpu: App.words.piece_igpu,
                    gpu: App.words.piece_gpu,
                    ram: App.words.piece_ram,
                    disk: App.words.piece_disk,
                    battery: App.words.battery,
                    network: App.words.piece_network,
                    fans: App.words.fans
                })
        }
        Order {
            visible: App.pet.agentsShown
            title: App.words.agents
            names: ({
                    sessions: App.words.piece_sessions,
                    limits: App.words.piece_limits,
                    gemini: App.words.piece_gemini
                })
        }
        Order {
            visible: App.pet.ratesShown
            title: App.words.rates
            names: ({
                    graph: App.words.piece_graph,
                    change: App.words.piece_change
                })
        }
        Phrase {
            visible: App.pet.ratesShown
            x: 2
            width: parent.width - 4
            wrapMode: Text.WordWrap
            text: App.words.more_sides
            color: App.note
            font.pixelSize: 12
        }
        Order {
            visible: App.pet.sky !== ""
            title: App.words.weather
            names: ({
                    hours: App.words.piece_hours,
                    facts: App.words.piece_facts,
                    days: App.words.piece_days
                })
        }
        Order {
            title: App.words.tools
            names: ({
                    clock: App.words.piece_clock,
                    focus: App.words.focus,
                    countdown: App.words.countdown,
                    alarm: App.words.alarm,
                    stopwatch: App.words.stopwatch,
                    repeats: App.words.piece_repeats
                })
        }
        Phrase {
            x: 2
            width: parent.width - 4
            wrapMode: Text.WordWrap
            text: App.words.more_panel
            color: App.note
            font.pixelSize: 12
        }
    }
    Section {
        name: "wardrobe"

        Card {
            OptionLine {
                key: "wears_head"
                kind: "clothes"
                things: ["", "beanie", "straw_hat", "crown", "flower", "starfish", "sailor_cap", "pirate_hat"]
            }
            OptionLine {
                key: "wears_face"
                kind: "clothes"
                things: ["", "glasses", "monocle", "goggles"]
            }
            OptionLine {
                key: "wears_neck"
                kind: "clothes"
                things: ["", "scarf", "bow_tie", "necklace", "garland"]
                last: true
            }
        }
        Phrase {
            x: 2
            width: parent.width - 4
            wrapMode: Text.WordWrap
            text: App.words.more_wardrobe
            color: App.note
            font.pixelSize: 12
        }
        Showcase {
            id: showcase

            open: sections.open
        }
        Phrase {
            x: 2
            width: parent.width - 4
            wrapMode: Text.WordWrap
            text: App.words.more_showcase
            color: App.note
            font.pixelSize: 12
        }
    }
    Section {
        name: "computer"

        Card {
            OptionLine {
                key: "shows_heat"
                kind: "toggle"
                about: App.words.more_shows_heat
            }
            OptionLine {
                key: "cpu_limit"
                kind: "slide"
            }
            OptionLine {
                key: "gpu_limit"
                kind: "slide"
                last: true
            }
        }
        Phrase {
            x: 2
            width: parent.width - 4
            wrapMode: Text.WordWrap
            text: App.words.more_limits
            color: App.note
            font.pixelSize: 12
        }
    }
    Section {
        name: "weather"

        Card {
            City {}
            OptionLine {
                key: "shows_rain"
                kind: "toggle"
                live: App.pet.placeName !== ""
                about: App.words.more_shows_rain
                last: true
            }
        }
        Sources {
            before: App.words.data_by_start

            Source {
                text: "Open-Meteo"
                target: "https://open-meteo.com/"
            }
            Phrase {
                text: App.words.and
                color: App.note
                font.pixelSize: 12
            }
            Source {
                text: "GeoNames"
                target: "https://www.geonames.org/"
            }
        }
    }
    Section {
        name: "agents"

        Card {
            OptionLine {
                key: "watches_claude"
                kind: "toggle"
            }
            OptionLine {
                key: "watches_gemini"
                kind: "toggle"
                about: App.words.more_watches_gemini
                last: true
            }
        }
        Card {
            title: App.words.tell_when

            OptionLine {
                key: "tells_waiting"
                kind: "toggle"
                live: App.pet.claudeShown
                about: App.words.more_tells_waiting
            }
            OptionLine {
                key: "tells_limits"
                kind: "toggle"
                live: App.pet.agentsShown
                about: App.words.more_tells_limits
            }
            OptionLine {
                key: "tells_done"
                kind: "pick"
                live: App.pet.claudeShown
                about: App.words.more_tells_done
                last: true
            }
        }
    }
    Section {
        name: "rates"

        Card {
            OptionLine {
                key: "rates_in"
                kind: "dropdown"
                about: App.words.more_rates_in
                last: true
            }
        }
        Card {
            title: App.words.rates_to_show

            OptionLine {
                key: "first_rate"
                kind: "dropdown"
                live: App.pet.ratesShown
            }
            OptionLine {
                key: "second_rate"
                kind: "dropdown"
                live: App.pet.ratesShown
            }
            OptionLine {
                key: "third_rate"
                kind: "dropdown"
                live: App.pet.ratesShown
            }
            OptionLine {
                key: "fourth_rate"
                kind: "dropdown"
                live: App.pet.ratesShown
            }
            OptionLine {
                key: "fifth_rate"
                kind: "dropdown"
                live: App.pet.ratesShown
                last: true
            }
        }
        Card {
            OptionLine {
                key: "tells_rates"
                kind: "toggle"
                live: App.pet.ratesShown
                about: App.words.more_tells_rates
                last: true
            }
        }
        Sources {
            before: App.words.data_by_start

            Source {
                text: "Frankfurter"
                target: "https://frankfurter.dev/"
            }
        }
    }
    Section {
        name: "chat"

        Card {
            OptionLine {
                key: "chats"
                kind: "toggle"
            }
            OptionLine {
                key: "budget"
                kind: "dropdown"
                live: App.pet.chatShown
                about: App.pet.spent
            }
            OptionLine {
                key: "opens_apps"
                kind: "toggle"
                visible: App.pet.appsKnown
                live: App.pet.chatShown
                about: App.words.more_opens_apps
            }
            OptionLine {
                key: "searches_web"
                kind: "toggle"
                live: App.pet.chatShown
                about: App.words.more_searches_web
            }
            OptionLine {
                key: "controls_computer"
                kind: "toggle"
                visible: App.pet.controlsKnown
                live: App.pet.chatShown
                about: App.words.more_controls_computer
            }
            Key {}
        }
        Sources {
            before: App.words.get_key

            Source {
                text: "Claude Console"
                target: "https://platform.claude.com/settings/keys"
            }
        }
    }
    Section {
        name: "personality"

        ChatIsOff {}
        Card {
            Repeater {
                model: ["smarts", "humor", "seriousness", "warmth", "curiosity"]
                OptionLine {
                    required property string modelData
                    required property int index

                    key: modelData
                    kind: "blocks"
                    live: App.pet.chatShown
                    last: index === 4
                }
            }
        }
    }
    Section {
        name: "memory"

        ChatIsOff {}
        Card {
            OptionLine {
                key: "remembers"
                kind: "toggle"
                live: App.pet.chatShown
                last: true
            }
        }
        Notes {}
    }
}
