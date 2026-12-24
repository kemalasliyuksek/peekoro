#!/usr/bin/env bash
# Installs the release build for the current user, with its entry in the menu: install.sh [--remove]
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd); id=dev.peekoro.app
data=${XDG_DATA_HOME:-$HOME/.local/share}; program=$HOME/.local/bin/peekoro
entry=$data/applications/$id.desktop; icons=$root/packaging/linux/icons/hicolor

# A running desktop keeps in mind which icons there are. KDE listens for the signal, others look at
# the age of the folder.
tell_desktop() {
  [[ ! -d $data/icons/hicolor ]] || touch "$data/icons/hicolor"
  dbus-send --session --type=signal /KIconLoader org.kde.KIconLoader.iconChanged int32:0 2>/dev/null || true
}

if [[ ${1:-} == --remove ]]; then
  rm -f "$program" "$entry" "${XDG_CONFIG_HOME:-$HOME/.config}/autostart/$id.desktop"
  for size in "$icons"/*; do rm -f "$data/icons/hicolor/${size##*/}/apps/$id.png"; done
  tell_desktop
  echo "Removed. The settings, the notes and the key are still there."
  exit
fi
[[ -x $root/target/release/peekoro ]] || { echo "Build it first: cargo build --locked --release" >&2; exit 1; }
# install replaces the file, so a running copy is not disturbed
install -Dm755 "$root/target/release/peekoro" "$program"
for size in "$icons"/*; do
  install -Dm644 "$size/apps/$id.png" "$data/icons/hicolor/${size##*/}/apps/$id.png"
done
tell_desktop
mkdir -p "$data/applications"
# Not every session looks for programs in ~/.local/bin
sed "s|^Exec=.*|Exec=\"$program\"|" "$root/packaging/linux/$id.desktop" > "$entry"
echo "Installed as $program"
