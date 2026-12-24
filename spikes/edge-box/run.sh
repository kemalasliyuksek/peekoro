#!/usr/bin/env bash
# Runs box and probe in a hidden, throwaway KWin session: run.sh <build dir> <mode> [scale]
# OUTPUTS is the number of monitors.
# LIMIT is the longest it may take, in seconds.
# APP replaces box with another program, STEPS replaces the built-in checks (see probe.cpp)
set -euo pipefail
build=$(realpath "$1"); mode=$2; scale=${3:-1}
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
mkdir -m700 "$tmp/run"; mkdir "$tmp/home"
# A bus that cannot start services, so no portal or wallet wakes up
cat > "$tmp/bus.conf" <<S
<busconfig><type>session</type><listen>unix:dir=$tmp/run</listen>
<policy context="default"><allow send_destination="*" eavesdrop="true"/><allow eavesdrop="true"/><allow own="*"/></policy></busconfig>
S
cat > "$tmp/session.sh" <<S
#!/bin/sh
export QT_QPA_PLATFORM=wayland QT_WAYLAND_SHELL_INTEGRATION=
if [ "$scale" != 1 ]; then kscreen-doctor output.1.scale.$scale >/dev/null 2>&1; sleep 0.7; fi
${APP:-"$build/box" $mode} & box=\$!
sleep 0.7
"$build/probe" ${STEPS:-}
kill \$box
S
chmod +x "$tmp/session.sh"
env -u WAYLAND_DISPLAY -u DISPLAY -u DBUS_SESSION_BUS_ADDRESS \
  HOME="$tmp/home" XDG_RUNTIME_DIR="$tmp/run" XDG_CONFIG_HOME="$tmp/home" XDG_CACHE_HOME="$tmp/home" XDG_DATA_HOME="$tmp/home" \
  KWIN_COMPOSE=O2 KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1 timeout "${LIMIT:-40}" dbus-run-session --config-file="$tmp/bus.conf" -- kwin_wayland --virtual --output-count ${OUTPUTS:-1} --width 1280 --height 800 \
  --no-lockscreen --socket peekoro-test --exit-with-session "$tmp/session.sh" 2>&1 |
  if [[ -n ${RAW:-} ]]; then cat; else grep -E '^[0-9]+ (BOX|UNDER|----)'; fi | sed -E "s/^[0-9]{8}//"
