#!/usr/bin/env bash
# Renders every GIF into gifs/. Needs Pillow (system or through uv).
set -euo pipefail
cd "$(dirname "$0")"
font=$(fc-match -f '%{file}' 'sans:bold')
if python3 -c 'import PIL' 2>/dev/null; then py=(python3); else py=(uv run --no-project --with pillow python); fi
PYTHONDONTWRITEBYTECODE=1 "${py[@]}" poses.py "$font" &
PYTHONDONTWRITEBYTECODE=1 "${py[@]}" edge_peek.py &
wait -n; wait -n
