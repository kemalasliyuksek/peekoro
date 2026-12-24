#!/usr/bin/env bash
# Runs Peeko in a hidden, throwaway KWin session with a fake pointer: run.sh <out dir> <name> <steps>
#
# Steps, separated by spaces:
#   wait:<ms>  move:<from the right edge>,<y>  click  down  up  wheel:<down>  key  type:<text>
#   press:<code> (15 Tab, 57 Space, 1 Escape, 108 Down, 28 Enter)  shot:<name>
# The screen has 1280x800 pixels. Screenshots end up in <out dir> as <name>-<shot>.png, what the
# app and KWin print as <name>.log.
# Leave at least 700 ms between two of them.
#
# SETTINGS  lines for settings.toml, such as $'rates_in = "TRY"\nenergy = "calm"'
# SETUP     a script to source before the app starts, for fake programs or files in $HOME
# APP       another build of the app
# SCALE     of the screen, such as 1.25; the steps then count in its larger units
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../.." && pwd)
mkdir -p "$1"; out=$(realpath "$1"); name=$2; steps=$3
probe=$root/build/edge-box
[[ -x $probe/probe ]] || { cmake -S "$root/spikes/edge-box" -B "$probe" -G Ninja && cmake --build "$probe"; } >&2
export PEEKO=${APP:-$root/target/release/peekoro} SETTINGS=${SETTINGS:-} SETUP=${SETUP:-}
start=$out/$name.start.sh
trap 'rm -f "$start"' EXIT
cat > "$start" <<'S'
#!/usr/bin/env bash
# HOME is already a throwaway folder here
export XDG_STATE_HOME=$HOME/state CLAUDE_CONFIG_DIR=$HOME/.claude
mkdir -p "$HOME/peekoro"
printf '%s\n' "$SETTINGS" > "$HOME/peekoro/settings.toml"
[[ -z $SETUP ]] || . "$SETUP"
exec "$PEEKO"
S
chmod +x "$start"
steps=$(sed -E "s#shot:([^ ]+)#shot:$out/$name-\1.png#g" <<< "$steps")
rm -f "$out/$name"-*.png "$out/$name.log"
# Screenshots that overlap have made Spectacle fill 25 GB, and the kernel then ended other programs
APP=$start STEPS=$steps RAW=1 LIMIT=${LIMIT:-85} QT_FORCE_STDERR_LOGGING=1 \
  systemd-run --user --scope --quiet --collect -p MemoryMax=4G -p MemorySwapMax=0 \
  "$root/spikes/edge-box/run.sh" "$probe" app "${SCALE:-1}" > "$out/$name.log" 2>&1 || true
grep -aE '\.qml|panicked|peekoro:' "$out/$name.log" || true
ls "$out/$name"-*.png
