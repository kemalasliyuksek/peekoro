@AGENTS.md

# Claude Code only

Shared rules are in `AGENTS.md`; only what is specific to Claude Code goes here.

- In the sandbox set `CARGO_HOME=~/.cache/peekoro/cargo` (once `cargo fetch --locked` with index.crates.io and static.crates.io allowed, then `--offline`).
- `tools/hidden/run.sh` has to run outside the sandbox.
