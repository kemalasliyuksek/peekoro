#!/usr/bin/env bash
# Runs in the container of tools/appimage.sh, in the source of Peekoro: pack.sh <version>
set -euo pipefail
version=$1; app=/AppDir; usr=$app/usr; id=dev.peekoro.app
RUSTFLAGS='-Cstrip=symbols -Clink-arg=-Wl,-rpath,$ORIGIN/../lib' \
  cargo build --release --locked -p peekoro

mkdir -p "$usr"/{bin,lib,plugins,qml,share/licenses/peekoro}
install -m755 target/release/peekoro "$usr/bin/"
printf '[Paths]\nPrefix=..\nPlugins=plugins\nQmlImports=qml\n' > "$usr/bin/qt.conf"

plugins=(platforms/libqwayland.so platforms/libqxcb.so platforms/libqoffscreen.so
  wayland-shell-integration wayland-decoration-client platforminputcontexts
  iconengines/libqsvgicon.so imageformats/libqsvg.so)
(cd "$QT_DIR/plugins" && cp -r --parents "${plugins[@]}" "$usr/plugins/")
(cd "$QT_DIR/qml" && cp --parents QtQuick/{qmldir,*.so,*.qmltypes} "$usr/qml/" &&
  cp -r --parents QtQml QtQuick/{Templates,Window} Qt/labs/platform org/kde/layershell "$usr/qml/")

# Everything from Qt that these need, and of the system only what not every desktop has. Never one
# of two libraries that share their insides: libxkbcommon-x11 with a newer libxkbcommon crashes.
while read -r library; do
  case $library in
    "$QT_DIR"/*|*/libxcb-cursor.*|*/libxcb-icccm.*|*/libxcb-image.*|*/libxcb-keysyms.*|*/libxcb-render-util.*|*/libxcb-util.*|*/libgthread-2.0.*)
      cp -Ln "$library" "$usr/lib/" ;;
  esac
done < <({ LD_LIBRARY_PATH=$QT_DIR/lib ldd "$usr/bin/peekoro"
  find "$usr/plugins" "$usr/qml" -name '*.so' -exec env LD_LIBRARY_PATH="$QT_DIR/lib" ldd {} +; } |
  awk '$2 == "=>" { print $3 }' | sort -u)
for library in "$usr"/lib/*; do patchelf --set-rpath '$ORIGIN' "$library"; done
find "$usr/plugins" "$usr/qml" -name '*.so' | while read -r file; do
  patchelf --set-rpath "\$ORIGIN/$(realpath --relative-to="$(dirname "$file")" "$usr/lib")" "$file"
done

licenses=$usr/share/licenses/peekoro
python3 tools/notices.py "$licenses/THIRD_PARTY_LICENSES.txt"
cp LICENSE ARTWORK.md "$licenses/"; cp design/LICENSE "$licenses/LICENSE-CC-BY-SA-4.0"
cp /usr/share/common-licenses/LGPL-3 "$licenses/LICENSE-LGPL-3.0"
cp /usr/share/common-licenses/LGPL-2.1 "$licenses/LICENSE-LGPL-2.1"
for package in libicu74 libxcb-cursor0 libxcb-icccm4 libxcb-image0 libxcb-keysyms1 libxcb-render-util0 libxcb-util1 libglib2.0-0t64; do
  cp "/usr/share/doc/$package/copyright" "$licenses/$package.txt"
done
sed "s/@QT@/$(basename "$(dirname "$QT_DIR")")/; s/@LAYER@/$(sed -n 's/.*PACKAGE_VERSION "\(.*\)".*/\1/p' "$QT_DIR"/lib/cmake/LayerShellQt/LayerShellQtConfigVersion.cmake | head -1)/" \
  packaging/appimage/LIBRARIES.txt > "$licenses/LIBRARIES.txt"

install -Dm644 packaging/linux/$id.metainfo.xml -t "$usr/share/metainfo"
install -Dm644 packaging/linux/$id.desktop -t "$usr/share/applications"
cp -r packaging/linux/icons "$usr/share/"
install -m755 packaging/appimage/AppRun "$app/"
cp packaging/linux/$id.desktop "$app/"
cp packaging/linux/icons/hicolor/256x256/apps/$id.png "$app/"
ln -s $id.png "$app/.DirIcon"
ARCH=x86_64 VERSION=$version appimagetool --appimage-extract-and-run --no-appstream \
  --runtime-file /opt/tools/runtime "$app" "/out/Peekoro-$version-x86_64.AppImage"
