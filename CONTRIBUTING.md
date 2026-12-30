# Contributing to Peekoro

Thank you for helping Peeko along. Bug reports, code, drawings, translations and better documentation are all welcome. Everybody here follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Reporting a bug

Look through the open issues first, then open a new one with the bug template. The output of Peekoro in a terminal often helps. Read it before you paste it and leave out anything private.

Report security problems as described in [SECURITY.md](SECURITY.md), not in an issue.

## Proposing a change

Small fixes can go straight into a pull request. For anything larger, open an issue first, so that you do not work on something that cannot be merged. [docs/principles.md](docs/principles.md) explains what Peeko does and does not do, and why.

## Pull requests

1. Fork the repository and create a branch.
2. Make your change. [docs/architecture.md](docs/architecture.md) shows where things are, [docs/development.md](docs/development.md) how to build, test and add things.
3. Add a test when you change logic.
4. Run the checks:

   ```bash
   export CARGO_BUILD_JOBS=8
   cargo fmt --all --check
   cargo clippy --locked --workspace --all-targets -- -D warnings
   cargo test --locked --workspace
   ```

5. Open the pull request with a title in the style of [Conventional Commits](https://www.conventionalcommits.org/), such as `fix: keep the panel open while dragging`. Add a screenshot or a GIF if the change can be seen.

Keep to one topic per pull request. Code, comments and commits are in English.

## Drawings

New hats, acts, themes and animations are very welcome. [design/README.md](design/README.md) explains how Peeko is drawn and how a drawing gets into the app. Post a GIF or a sketch in an issue early: it is easier to change a sketch than a finished animation, and not every good drawing fits Peeko.

You do not need to write Python for that. A pixel drawing in an issue is a good start.

## Translations

[docs/development.md](docs/development.md#a-language) has the steps. Peeko's jokes rarely survive a literal translation, so write what Peeko would say in your language.

## AI tools

You may use them, as this project does. You are responsible for what you submit: understand it, test it, and answer questions about it yourself. Pull requests and issues that nobody has read before sending are closed.

## License of your contribution

You keep the copyright to your work and publish it under the license of the part you change:

- code and texts under the [GPL 3.0](LICENSE), with the permission in [ARTWORK.md](ARTWORK.md#together-with-the-gpl) to combine them with the artwork
- drawings and everything in `design/` under [CC BY-NC-SA 4.0 with additional permissions](ARTWORK.md). You also allow Kemal Aslıyüksek, who maintains Peekoro, to include them in official builds that cost money, for example in an app store. That could help pay for the project one day. The source stays free.

Only submit what you made yourself or may publish under these terms, and name your sources.
