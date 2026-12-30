# Taking part in Peekoro

Thank you for looking after Peeko!

## Something is wrong

Open an issue and say what you did, what happened and what you expected. These help: the version (below the menu in the window), your distribution and desktop, the scale of your screen, and what Peekoro prints when you start it in a terminal. Quit the running copy first, because only one runs per user.

Read what you paste before you send it, and leave out your API key and anything private.

Something that puts users at risk does not belong in a public issue. Write to <kemal@kemalasliyuksek.com>.

## You have an idea

Open an issue before you write code for anything larger than a fix, so that nobody works for nothing. Some things are left out on purpose. Peeko never:

- does what loses work or cannot be undone
- asks the internet or another program before the user has turned that on
- hints at buying or selling a currency
- takes money for shells

## You want to change the code

1. Read [AGENTS.md](AGENTS.md). It is written for AI agents and people alike: the layout, the commands, and the rules with their reasons. Most of Peekoro's code is written with AI agents. You may use them too, but you answer for what you send: read it, run it and be able to explain it.
2. Make one change per pull request, with a title like `fix: keep the panel open while dragging` ([Conventional Commits](https://www.conventionalcommits.org/)). Code, comments and commits are in English.
3. Run the checks:

   ```bash
   export CARGO_BUILD_JOBS=8
   cargo fmt --all --check
   cargo clippy --locked --workspace --all-targets -- -D warnings
   cargo test --locked -p peekoro -p peekoro-core -p peekoro-agents -p peekoro-apps -p peekoro-chat -p peekoro-music -p peekoro-rates -p peekoro-system -p peekoro-weather -p peekoro-web
   ```

4. If it can be seen, look at it in the running app and add a screenshot.

## You speak another language

"Adding a language" in [AGENTS.md](AGENTS.md) has the steps. Write it anew in Peeko's voice instead of translating word by word.

## You want to draw

Read [design/README.md](design/README.md) and show a GIF in an issue first. How Peeko looks is decided by Kemal, so a good drawing may still be turned down.

## The rights to what you send

You keep the copyright to your work. By opening a pull request you confirm that you may give it away, and you agree that:

- your code and texts are published under the [GNU GPL, version 3](LICENSE)
- your drawings are published under the terms in [ARTWORK.md](ARTWORK.md)
- Kemal Aslıyüksek may also publish your contribution, changed or not, under other terms, including paid ones. This right is worldwide, free of charge and cannot be taken back.

The last point keeps it possible to sell a ready-made version one day, for example for Windows. What has been published under the GPL stays under the GPL.
