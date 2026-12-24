#!/usr/bin/env bash
# The app must start and keep running, without a complaint about its QML files. Starting it again
# must only open the window of the first one.
set -u
export QT_QPA_PLATFORM=offscreen QT_FORCE_STDERR_LOGGING=1
"$1" > smoke.log 2>&1 &
pid=$!
sleep 4
"$1" > second.log 2>&1 &
second=$!
sleep 4
if kill "$second" 2>/dev/null; then
  cat second.log smoke.log
  echo "The second copy did not stop"
  kill "$pid"
  exit 1
fi
if ! kill -0 "$pid" 2>/dev/null; then
  cat smoke.log
  echo "The app stopped by itself"
  exit 1
fi
kill "$pid"
cat smoke.log
! grep -E 'qrc:|QQml' smoke.log
