# Architecture

Peekoro is a Rust workspace with a Qt 6/QML interface, connected by [CXX-Qt](https://kdab.github.io/cxx-qt/book/). `core` decides everything and knows neither Qt nor the system. The other crates ask the outside world, and `app` puts it on the screen.

```text
system  agents  weather  rates  apps  music  chat     ask the computer, programs and services
   \       \       |       |      |     /     /
    background threads in app/src/*.rs                report what changed
                       |
                 app/src/view.rs  <-->  core          decides what Peeko does and says
                       |
                   app/qml/                           draws it
```

## Crates

| Crate | Responsibility |
| --- | --- |
| `core` | All behavior, tested and without side effects |
| `app` | The program: background threads, the bridge to QML, windows, tray and storage |
| `system` | Sensors, disks, network, fans, idle time, and the few things Peeko may control (`control.rs`, KDE) |
| `agents` | Sessions and limits of Claude Code, limits of Gemini in Antigravity |
| `apps` | Installed apps and open windows, and how much each uses |
| `music` | Players over MPRIS, volume over `pactl` |
| `weather` | Open-Meteo |
| `rates` | Frankfurter |
| `chat` | The Claude API, web search, and the API key in the password store |
| `web` | HTTPS requests. No other crate goes to the internet |

A source can be replaced by another crate with the same functions.

### Inside `core`

| Module | Content |
| --- | --- |
| `pet`, `acts`, `corners`, `carry` | What Peeko does outside, at the edge and in the user's hand |
| `speech`, `news`, `tips`, `words` | What it says, when it comes out for something, and the languages |
| `chat`, `memory`, `budget`, `research` | What Claude is told, what is noted, what it may cost, web search |
| `control`, `apps`, `music` | What a chat may do with the computer |
| `timers`, `alarms`, `dials`, `chime`, `breaks` | Countdowns, focus, alarms, their page, their sound, breaks |
| `vitals`, `usage`, `disk`, `weather`, `rates`, `agents` | Making sense of what the sources report |
| `plant`, `shells` | The plant and what Peeko collects and wears |
| `trigger`, `presence`, `placement`, `startup` | The strip at the edge, how far Peeko has come out, its height on the screen, starting with the computer |
| `settings`, `layout` | The settings, and the order of the panel |

`core/persona/` has the instructions for Claude, `core/words/` the texts of the interface.

### Inside `app/qml`

| File | Content |
| --- | --- |
| `Main.qml` | Peeko at the edge |
| `Speech.qml`, `Whisper.qml`, `Asking.qml` | Its bubble outside, the small one at the edge, and the user's own |
| `Panel.qml`, `Cards.qml`, `EdgeTimes.qml` | The panel, what hangs below it, and the times at the edge |
| `window/` | The window with the settings and the wardrobe |
| `App.qml` | Words and colors for all of them |
| `linux/`, `fallback/` | How a window sits at the edge of the screen |

## Generated files

Do not edit these by hand.

| Files | Made by |
| --- | --- |
| `crates/core/src/shapes.rs`, `crates/app/qml/Colours.qml`, `crates/app/assets/<theme>/` | `design/export_sprites.py` |
| `crates/core/src/hats.rs`, `crates/app/assets/worn/` | `design/wardrobe.py export` |
| Icons in `crates/app/assets/` and `packaging/` | `design/icon.py` |

## The window at the edge

Peeko is drawn in one window (`Main.qml`) as tall as the screen that never moves: a window that moves below the pointer trembles while Peeko is dragged, and KWin fades every window that opens or closes. Drawings stay between `stage.ceiling` and `stage.floor`.

The edge is watched by a layer-shell strip one pixel wide. It hides as soon as it is touched and returns 150 ms later (`trigger.rs`), so clicks on the last pixel, for example on a scroll bar, reach the window below. `tools/edge-box/` has the experiment behind this.

The settings window and the tray icon need a `QApplication`. Without one, Qt's tray icon ends the program on desktops that have no tray.

## Platforms

Linux with KDE Plasma on Wayland is the main platform.

| Only on | What |
| --- | --- |
| Linux | Battery, network, fans, AMD and integrated graphics, usage by app, opening and listing apps, music, noticing whether the user is away (`ext-idle-notify-v1`, version 2) |
| Linux and Windows | NVIDIA cards |
| KDE | Lock, brightness, screenshots and Do Not Disturb, bringing a window to the front |

Peeko needs a compositor with `wlr-layer-shell` (version 4) to stay at the edge. Plasma 6 has it, while Plasma 5, GNOME and X11 do not. `main.rs` asks for it at the start and shows a message instead of Peeko where it is missing, or only ends if Peekoro was started together with the computer.

Other systems get a stand-in with the same functions. "Code for other systems" in [development.md](development.md) shows how to check it.

## The website

`site/` is an Astro page in English (`/`) and Turkish (`/tr/`). `scripts/assets.ts` copies drawings, colors, prices and words from `crates/` before each build. A drawing it needs has to be listed in `src/data/cast.ts`.

| File | Content |
| --- | --- |
| `src/components/Page.astro` | Puts the page together. `AROUND` says what stands where |
| `src/components/Panel.astro` | The panel, written again after `Panel.qml`. Check it when that changes |
| `src/data/copy.ts` | All texts, what Peeko does in each part (`CHOICES`), and the address of the download (`DOWNLOAD`) |
| `src/data/sea.ts` | Plants, stones and animals that are not part of the app |
| `src/scripts/peeko.ts` | Plays the drawings the way `pet.rs` does |
| `src/scripts/main.ts` | Gives each Peeko something to do while it can be seen |

What the page says about the app has to stay true, so a changed feature may need a changed text. To keep the page from flickering:

- Turn off animations that are out of sight with `animation: none`. Pausing them keeps their pictures on the graphics card.
- Give nothing that keeps moving a `mask` or a `clip-path`: it is cut out again for every frame.
- Let Peeko change drawings through `#soften` in `peeko.ts`, because not every movement begins where another one ends.
