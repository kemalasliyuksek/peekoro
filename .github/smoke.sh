#!/usr/bin/env bash
# The app must start and keep running, without a complaint about its QML files.
set -u
export QT_QPA_PLATFORM=offscreen QT_FORCE_STDERR_LOGGING=1
"$1" > smoke.log 2>&1 &
pid=$!
sleep 5
if ! kill -0 "$pid" 2>/dev/null; then
  cat smoke.log
  echo "The app stopped by itself"
  exit 1
fi
kill "$pid"
cat smoke.log
! grep -E 'qrc:|QQml' smoke.log
