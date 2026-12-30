<div align="center">

<img src="crates/app/assets/icon-128.png" width="96" alt="Peeko's face">

# Peekoro

**Someone lives at the edge of your screen.**

Peeko is an axolotl that keeps an eye on your computer, your AI agents, the weather and your time.<br>
When there is nothing to say, it stays behind the edge and minds its own business.

<img src="design/gifs/edge-peek.gif" width="300" alt="The pointer touches the edge of the screen and Peeko looks around it">

</div>

> [!NOTE]
> Peekoro is young and has no release yet. It is made for **Linux with KDE Plasma on Wayland**. It builds on Windows and macOS too, but nobody has tried it there by hand, and part of it only works on Linux.

## What Peeko does

<img src="design/panel.png" width="333" align="right" alt="Peeko holds up a shell. The panel below shows processor, graphics cards, memory, disk, battery, network and fans">

- **Computer:** processor, graphics card, memory, disk, battery, network and fans. When the processor gets too hot, Peeko turns red and tells you what keeps it so busy.
- **AI agents:** a robot fish swims around while Claude Code works, and knocks when it needs your answer. The panel shows what is left of your limits, for Gemini in Antigravity too.
- **Weather:** a warning up to two hours before rain, snow or a storm, the next hours and the week.
- **Exchange rates:** up to five currencies, gold or coins. They are daily reference rates, never live ones.
- **Time:** countdowns, stopwatches, alarms, breaks, and a time to focus in which Peeko reads a book and keeps back the news that can wait.
- **Music:** what is playing, with buttons and the volume of that app.
- **Chat:** Claude answers as Peeko. If you allow it, Peeko also sets alarms, opens apps, looks things up on the web, or locks the screen.
- **And the rest of an axolotl's life:** it paints, flies a kite, waters a plant and collects shells. Shells buy hats. Money does not buy shells.

It speaks English and Turkish.

<div align="center">
<img src="design/gifs/agents.gif" width="700" alt="Peeko with the robot fish: working, waiting for an answer, done, hungry and fed">
</div>

## Privacy

There is no account, no tracking and no server of ours. Whatever asks the internet or another program is off until you turn it on, and sends as little as possible:

| What | Who is asked | What is sent |
| --- | --- | --- |
| Weather | [Open-Meteo](https://open-meteo.com/) | The city you type, and where it is |
| Exchange rates | [Frankfurter](https://frankfurter.dev/) | The same question for everybody, not what you picked |
| Chat and web search | [Claude API](https://platform.claude.com/) | The chat, what Peeko sees at that moment and, if you turned them on, its notes about you |
| Limits of your agents | Claude Code and Antigravity on your computer | Nothing by Peekoro. They ask their own service |

The chat needs your own API key and costs money on that account. The key stays in the password store of your system, and Peeko stops at the monthly budget you set (2 dollars unless you change it). Claude is never told which apps you have or what you listen to.

## Build it

You need Rust through [rustup](https://rustup.rs/), a C++ compiler, Qt 6 and LayerShellQt. On Fedora:

```bash
sudo dnf install git gcc-c++ rustup qt6-qtbase-devel qt6-qtdeclarative-devel layer-shell-qt
rustup-init    # only if you do not have Rust yet; open a new terminal afterwards
```

Then:

```bash
git clone https://github.com/kemalasliyuksek/peekoro.git
cd peekoro
CARGO_BUILD_JOBS=8 cargo build --locked --release
tools/install.sh
```

The build starts many C++ compilers at once. With little memory, choose a lower number than 8. `tools/install.sh` installs Peekoro for the current user, with an entry in the menu. `tools/install.sh --remove` undoes it and keeps your settings.

After the start, touch the right edge of the screen with the pointer. The settings are behind the gear on the panel.

## Take part

Bug reports, ideas and languages are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md). [AGENTS.md](AGENTS.md) explains how the code is laid out and the rules it follows, [design/README.md](design/README.md) how Peeko is drawn.

## License

The code is free software under the [GNU GPL, version 3](LICENSE).

**Peeko is not.** The drawings and the character belong to Kemal Aslıyüksek, all rights reserved. You may pass them on as a part of Peekoro, but not use them in something else: see [ARTWORK.md](ARTWORK.md).

Weather data by [Open-Meteo.com](https://open-meteo.com/) ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)), places from [GeoNames](https://www.geonames.org/). Peekoro is not affiliated with Anthropic, Google or KDE.

Made by [Kemal Aslıyüksek](https://github.com/kemalasliyuksek).
