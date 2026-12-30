# Peekoro

A desktop pet at the edge of the screen, written in Rust and Qt 6/QML (CXX-Qt). The product is Peekoro, the pet is Peeko, an axolotl. Linux with KDE Plasma on Wayland comes first. This file is for coding agents. The documents below are for everybody and have the details.

| Before you | Read |
| --- | --- |
| look for something in the code | [docs/architecture.md](docs/architecture.md) |
| build, test, measure or add something | [docs/development.md](docs/development.md) |
| change what Peeko does, says, sends or stores | [docs/principles.md](docs/principles.md) |
| touch how Peeko looks, moves or talks | [design/README.md](design/README.md) |
| open a pull request | [CONTRIBUTING.md](CONTRIBUTING.md) |

## Checks

```bash
export CARGO_BUILD_JOBS=8
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

- One cargo command at a time, and never into `/tmp`: two builds at once can use up the memory of the whole computer.
- After changing the interface, look at it with `tools/hidden/run.sh`, also with `SCALE=1.25`.
- After changing code behind `cfg(target_os = "linux")` or a function with a twin for other systems, do the check in "Code for other systems".

## Rules that are easy to break

- Never edit generated files: `shapes.rs`, `hats.rs`, `Colours.qml`, and the images in `crates/app/assets/` and `packaging/`. Change their source in `design/`.
- No text for the user in the code, only in `crates/core/words/`, in every language.
- Colors in QML come from `App`.
- Nothing on the screen changes without a movement.
- Whatever asks the internet or another program is off until the user turns it on.
- Never log API keys, notes, titles of tracks or windows, or what is said in a chat. The key is only stored in the password store and notes only in their private file, the rest nowhere. Never touch the sign-in of another program.
- Claude only chooses from a fixed list, and our code checks each value. Its answer never becomes a command, a path or an address.
- Commands marked "costs money" need the user's consent.
- Propose a new drawing as a GIF before it goes into the app.
- Keep the documents, the README and `site/src/data/copy.ts` true when a feature changes.

Code, comments, documents and commits are in English. Commits follow [Conventional Commits](https://www.conventionalcommits.org/). Comments say why, not what.
