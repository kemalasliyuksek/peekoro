<div align="center">

<img src="crates/app/assets/icon-128.png" width="96" alt="Peeko's face">

# Peekoro

**Someone lives at the edge of your screen.**

Peeko is an axolotl that keeps an eye on your computer, your AI agents, the weather and your time.<br>
When there is nothing to say, it stays behind the edge and minds its own business.

<img src="design/demo.gif" width="720" alt="The pointer touches the edge of the screen and Peeko comes out. Its panel shows the computer, then the AI agents. Later Peeko comes back by itself with a robot fish: an agent waits for an answer">

</div>

> [!NOTE]
> Peekoro is very new: its first commit is from December 23, 2026. Expect rough edges. It is made for **Linux with KDE Plasma 6 on Wayland**. It builds on Windows and macOS too, but nobody has tried it there by hand, and part of it only works on Linux.

## What Peeko does

<img src="design/panel.png" width="333" align="right" alt="Peeko holds up a shell. The panel below shows processor, graphics cards, memory, disk, battery, network and fans">

- **Computer:** processor, graphics card, memory, disk, battery, network and fans. When the processor gets too hot, Peeko turns red and tells you what keeps it so busy.
- **AI agents:** a robot fish swims around while Claude Code works, and knocks when it needs your answer. The panel shows what is left of your limits, also those for Gemini in Antigravity.
- **Weather:** a warning up to two hours before rain, snow or a storm, the next hours and the week.
- **Exchange rates:** up to five currencies, gold or coins. They are daily reference rates, never live ones.
- **Time:** countdowns, stopwatches, alarms, breaks, and a time to focus in which Peeko reads a book and keeps back the news that can wait.
- **Music:** what is playing, with buttons and the volume of that app.
- **Chat:** Claude answers as Peeko. If you allow it, Peeko also sets alarms, opens apps, looks things up on the web, or locks the screen.
- **Everything else:** it paints, flies a kite, waters a plant, and collects shells to buy hats with.

It speaks English and Turkish. While it hides, it takes about 0.5 % of one processor core and 100 MB of memory, measured on one laptop.

<div align="center">
<img src="design/gifs/agents.gif" width="700" alt="Peeko with the robot fish: working, waiting for an answer, done, hungry and fed">
</div>

## Privacy

Peekoro has no account, no tracking and no server of its own. Whatever asks the internet or another program is off until you turn it on, and sends as little as possible:

| What | Who is asked | What is sent |
| --- | --- | --- |
| Weather | [Open-Meteo](https://open-meteo.com/) | The city you type, and where it is |
| Exchange rates | [Frankfurter](https://frankfurter.dev/) | The same question for everybody, not what you picked |
| Chat and web search | [Claude API](https://platform.claude.com/) | The chat and what Peeko sees at that moment: time, operating system, readings of the computer, the forecast without the name of your city, your exchange rates, your timers with their names, and how Peeko looks. Its notes about you only if you turned them on. A web search gets only the question |
| Your AI agents | Claude Code and Antigravity on your computer | Nothing by Peekoro. They ask their own service for the limits. To notice that Claude Code has asked you something, Peeko reads the end of its conversation files, and keeps and sends none of it |

The chat needs your own API key and costs money on that account. The key stays in the password store of your system, and Peeko stops at the monthly budget you set (2 dollars unless you change it). Claude is never told which apps you have or what you listen to.

## Where Peeko can live

| Desktop | |
| --- | --- |
| KDE Plasma 6 on Wayland | Made for it |
| Sway, Hyprland and others with `wlr-layer-shell` | Should work, but nobody has tried it. Locking the screen, brightness and screenshots are for KDE |
| GNOME, Plasma 5, any desktop on X11 | Not yet: they do not let Peeko sit at the edge of the screen. It tells you so when you start it |

## Install

You need KDE Plasma 6 on Wayland and a 64-bit Intel or AMD processor. The files are on the [releases page](https://github.com/kemalasliyuksek/peekoro/releases/latest).

**Fedora 45 and 44:** download the `.rpm` for your release and install it:

```bash
sudo dnf install ./peekoro-*.fc45.x86_64.rpm    # fc44 on Fedora 44
```

**Other distributions:** download the `.AppImage`, put it where it can stay, and start it:

```bash
chmod +x Peekoro-*.AppImage
./Peekoro-*.AppImage
```

It needs glibc 2.39 or newer and does not update itself. It was tried in containers with the KWin of Arch, openSUSE Tumbleweed, Debian 13 and Ubuntu 26.10, but not yet on a real desktop there. Ubuntu 24.04 still has Plasma 5, so Peeko cannot live there.

Then touch the right edge of the screen with the pointer, towards the top. The settings are behind the gear on the panel. To quit, use the icon in the system tray.

## Build from source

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

## Contributing

Bug reports, code, drawings and translations are welcome, and you do not have to be a programmer to give Peeko a new hat. Start with [CONTRIBUTING.md](CONTRIBUTING.md).

Most of the code was written with AI tools. What Peeko does, how it behaves and what goes in is decided by a person.

| Document | About |
| --- | --- |
| [docs/architecture.md](docs/architecture.md) | Where things are |
| [docs/development.md](docs/development.md) | Building, testing and adding things |
| [docs/principles.md](docs/principles.md) | What Peeko promises, and why |
| [design/README.md](design/README.md) | How Peeko looks, moves and talks |

## License

- **Code:** [GPL 3.0](LICENSE)
- **Drawings:** [CC BY-SA 4.0](ARTWORK.md)

You are welcome to fork Peekoro. Please give your fork a name of its own, so that nobody takes it for this one.

Weather data by [Open-Meteo.com](https://open-meteo.com/) ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)), places from [GeoNames](https://www.geonames.org/). Peekoro is not affiliated with Anthropic, Google or KDE.

Made by [Kemal Aslıyüksek](https://github.com/kemalasliyuksek).
