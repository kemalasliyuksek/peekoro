# Development

[README.md](../README.md#build-from-source) lists what you need to build Peekoro. [architecture.md](architecture.md) explains where things are, [principles.md](principles.md) what a change has to respect.

## Commands

```bash
cargo build --locked --release     # target/release/peekoro
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo test --locked -p peekoro-apps -p peekoro-chat -p peekoro-rates -p peekoro-weather -- --ignored   # asks the real desktop, services and password store
```

Set `CARGO_BUILD_JOBS` to 8 or less and run one cargo command at a time. The Qt bridge starts a C++ compiler per core, and two builds at once can fill 30 GB of memory. Do not build into `/tmp` if that is in memory on your system.

Only one copy of Peekoro runs per user: starting a second one opens the window of the first. Quit it before you try a new build. With `--background` it starts quietly, as it does with the computer.

| For | Run |
| --- | --- |
| Installing for the current user, with a menu entry | `tools/install.sh`, undone with `--remove` |
| The website | `cd site && pnpm install && pnpm dev`, before a commit `pnpm check` and `pnpm build` |
| What the music players say | `cargo run -p peekoro-music --example listen` |
| A chat in the terminal, costs money | `cargo run -p peekoro-chat --example talk` |
| Comparing personalities after a change in `crates/core/persona`, costs about 15 cents | `uv run tools/persona/compare.py` |
| The licenses of all crates, for a package | `python3 tools/notices.py` |

### Drawings

```bash
uv run --no-project --with pillow python design/export_sprites.py    # after changing a drawing or a theme
uv run --no-project --with pillow python design/wardrobe.py export   # always after that. Without `export` it only checks
uv run --no-project --with pillow python design/items.py             # only how things to wear look on their own
uv run --no-project --with pillow python design/icon.py              # after changing the icon or how Peeko stands
```

The first two take over two minutes together. Run them one after the other, and no cargo command meanwhile: they write `shapes.rs` and `hats.rs`.

## Trying it in a hidden session

`tools/hidden/run.sh` starts Peekoro in an invisible KWin session with its own home folder and a fake pointer, and takes screenshots. It needs KWin, Spectacle, CMake, Ninja, LayerShellQt and PlasmaWaylandProtocols with their development files. The comment at its top lists the usual steps and variables, `tools/edge-box/probe.cpp` has all steps.

```bash
SETTINGS='rates_in = "TRY"' tools/hidden/run.sh build/shots rates "wait:700 move:0,200 wait:1000 move:20,210 click wait:4500 shot:1"
```

These steps make Peeko come out and talk. Where the buttons are depends on the text, so take a screenshot before you aim at one. `tools/hidden/sheet.py` puts several side by side.

- `move` counts x from the right edge.
- Leave 700 ms between two `shot` steps, because overlapping Spectacle processes use a lot of memory, and 1200 ms before the next click, because a `shot` does not wait for its picture.
- `type:` knows lower case letters and uses your keyboard layout. Use `press:` with a key code for the rest: 57 is a space, 2 is a 1.
- Try `SCALE=1.25` too. Qt draws differently on such a screen, and some mistakes only show there.
- Keep a run under a minute, and start several at once instead of one long one.

The session has its own D-Bus that starts no services, so it reaches neither your desktop nor your password store. Start stand-ins from `SETUP`: `tray.py` for the system tray, `player.py` for a music player, `desktop.py` for what Peeko controls in KDE. Put a fake `pactl` and `pw-play` first in the `PATH`, or the real volume changes and the real sound plays. Timers can be put into `$XDG_STATE_HOME/peekoro/timers`.

After a change to anything that takes the keyboard, check that it is given back: the window behind Peeko writes `UNDER key` into the log for each key it gets, and `say:<text>` leaves a mark there.

**Rare events**, such as a jump of a rate or a full limit, are easiest to see in a copy of `crates/` with a lower threshold. Give the copy its own target folder: cargo would otherwise take what it built there for the original. A chat needs a fake `answer` and `key` in such a copy.

**Measuring the CPU:** run the versions before and after at the same time, with `opens_with` set to the page. Check in a screenshot that what you measure really happens.

## Code for other systems

CI builds every push to `main` and every pull request on Linux, Windows and macOS. Stand-ins for Linux code (`nowhere` in `music`, for example) are not compiled on Linux. After changing something behind `cfg(target_os = "linux")` or a function with such a twin, check it in a copy in which no code is for Linux:

```bash
T=~/.cache/peekoro/nowhere; mkdir -p "$T" && cp -r crates Cargo.toml Cargo.lock rust-toolchain.toml packaging design "$T"
grep -rl 'target_os = "linux"' "$T/crates" --include=*.rs | xargs sed -i 's/target_os = "linux"/target_os = "haiku"/g'
(cd "$T" && CARGO_TARGET_DIR="$T/target" cargo check -p peekoro)   # no error and no unused code
rm -r "$T"
```

It does not see code behind `cfg(windows)`, and not whether the app starts there.

## Conventions

- **Texts:** none in the code. They are in `crates/core/words/`, one Fluent file per language. Rust passes a `Text` around, `view.rs` turns it into words, and QML takes them from `App.words`. What Peeko says fits two lines: 24 characters for an act, 48 for news. Tests check both. The test that looks for texts counts quotes, so write a quote as the character `'\u{22}'`, not `'"'`.
- **Colors in QML** come from `App`, or they stay the same in every theme. A `Behavior` on one needs `enabled: App.settled`.
- **An `id` in QML** must not have the name of a property every item has (`layer`, `state`, `data`, `top`). The property wins, without a warning.
- **Opacity:** what stands directly in a `Rows` or a `Piece` of the panel must not animate its own. The column fades it in, both get in each other's way, and it stays invisible. Fade an item inside it, as `Week` does.
- **Turning drawings:** look at every single frame. Four bent blades looked like a swastika in some of them.
- **Dependencies** have to fit the GPL 3.0 and allow commercial use.

## Fedora package

```bash
tools/rpm.sh          # build/rpm/peekoro-<version>-1.fc45.x86_64.rpm and the source package
```

It builds the last commit in a clean Fedora container with Fedora's own Rust, so it needs Docker, and never contains uncommitted changes. `packaging/fedora/peekoro.spec.in` is the recipe. The crates are in a second source archive, because the build has no network.

## AppImage

```bash
tools/appimage.sh     # build/appimage/Peekoro-<version>-x86_64.AppImage
```

One file for other distributions, with a Qt and LayerShellQt of its own. It is built on Ubuntu 24.04 and needs glibc 2.39 or newer, so no older system can start it. Raising the base in `packaging/appimage/Dockerfile` shuts out more of them. Like the Fedora package, it contains the last commit and needs Docker.

- What every desktop has is not in it, such as Wayland, fontconfig and Kerberos. `pack.sh` lists the few libraries of the system that are.
- `AppRun` hides the variables of the AppImage from the programs that Peeko starts, and hands on where the file is. Without that, starting with the computer would point to a folder that is gone.
- A new QML import or Qt plugin has to be added to `pack.sh`. Test the AppImage itself with `APP=` and `tools/hidden/run.sh`.

## Version

It is in the root `Cargo.toml`, and the window shows it. Raise it, together with `Cargo.lock`, in the commit that changes something users notice: the last number for a fix, the middle one for something new. A version that is released also needs a `<release>` in `packaging/linux/dev.peekoro.app.metainfo.xml`, or `tools/rpm.sh` stops.

## Adding things

### A language

Copy `crates/core/words/en.ftl` and add the language to `Language` in `crates/core/src/words.rs`. Write the texts anew in Peeko's voice instead of translating word by word. The tests find what is missing or too long. Then look at all pages in the hidden session.

### A tip

Put its words into every language as `tip-…`, and a line that says when it fits into `TIPS` in `crates/core/src/tips.rs`. Check that it is true. Never rename a tip: its name is stored once it was told.

### Something to wear

1. Draw it in `design/wear.py` and add it to `ITEMS`. What goes on the face or around the neck also needs a drawing without Peeko, in `ALONE` in `design/items.py`.
2. Run `design/wardrobe.py`, which says where it does not fit, then `design/wardrobe.py export`.
3. Add it to `Wear` and to `HEAD`, `FACE` or `NECK` in `crates/core/src/settings.rs`, to the same place in `things` in `crates/app/qml/window/Sections.qml`, and its name as `value-…` to every language.
4. If it costs shells, add its price to `SHOP` in `crates/core/src/shells.rs`. Never rename it there: the name is stored once somebody has bought it.

The tests find a missing drawing, a missing word and a different order in the window.

### An act, a mood or a theme

See [design/README.md](../design/README.md).

### A setting

Add it at the end of `Setting` in `crates/core/src/settings.rs`. The compiler and the tests point to the rest. Give it an `OptionLine` in the right section of `Sections.qml`, which finds it by its name in the file. Only what is changed often goes into the panel (`Quick` in `Panel.qml`), with a name of at most 18 characters.

### A row on a page of the panel

It is a `Piece` in `layout.rs` and needs a place in `Piece::ALL`, a `Piece` in `Panel.qml` and a name in the `Order` of its page in `Sections.qml`. Users can hide and move each.
