# What tools/appimage.sh builds in: an old system, so that the result also starts on others that
# are not the newest, with a Qt of its own.
FROM ubuntu:24.04

ARG QT=6.12.1
ARG ECM=6.33.0
ARG LAYER_SHELL_QT=6.8.4
ARG WAYLAND=1.24.0
ENV DEBIAN_FRONTEND=noninteractive QT_DIR=/opt/qt/$QT/gcc_64
ENV PATH=$QT_DIR/bin:/opt/tools/bin:$PATH

RUN apt-get -qq update && apt-get -qq install --no-install-recommends \
    ca-certificates curl desktop-file-utils file g++ git libdbus-1-3 libegl-dev libexpat1-dev libffi-dev libfontconfig1 \
    libfreetype6 libgl-dev libglib2.0-0t64 libicu74 libx11-xcb1 libxcb-cursor0 \
    libxcb-icccm4 libxcb-image0 libxcb-keysyms1 libxcb-randr0 libxcb-render-util0 libxcb-shape0 \
    libxcb-sync1 libxcb-xfixes0 libxcb-xinerama0 libxcb-xkb1 libxkbcommon-dev libxkbcommon-x11-0 \
    make mold patchelf pkg-config python3-venv rustup wayland-protocols xz-utils > /dev/null

RUN python3 -m venv /opt/tools && pip -q install aqtinstall==3.3.0 cmake==4.5.2 meson==1.13.1 ninja && \
    aqt install-qt linux desktop $QT linux_gcc_64 -O /opt/qt \
      --archives qtbase qtdeclarative qtsvg qtwayland qttools icu

# get <address> <sha256>: into this folder, unpacked if it is an archive
RUN printf '%s\n' '#!/bin/sh -e' 'file=${1##*/}' \
      'curl -sSfL --retry 5 --retry-all-errors --connect-timeout 20 -o "$file" "$1"' \
      'echo "$2  $file" | sha256sum -c --quiet' \
      'case $file in *.tar.xz) tar -xf "$file" ;; esac' > /usr/local/bin/get && \
    chmod +x /usr/local/bin/get
WORKDIR /src

# Ubuntu's headers of Wayland are too old for this Qt. Peekoro still runs with the Wayland of the
# user's system.
RUN get https://gitlab.freedesktop.org/wayland/wayland/-/releases/$WAYLAND/downloads/wayland-$WAYLAND.tar.xz \
      82892487a01ad67b334eca83b54317a7c86a03a89cfadacfef5211f11a5d0536 && \
    meson setup wayland wayland-$WAYLAND --buildtype=release --libdir=lib -Ddocumentation=false -Dtests=false -Ddtd_validation=false && \
    meson install -C wayland > /dev/null && ldconfig

RUN get https://download.kde.org/stable/frameworks/${ECM%.*}/extra-cmake-modules-$ECM.tar.xz \
      fac715dbed88a9faa8ca0c43d7c2fc83d748707a5038178c472ed469cef6fd12 && \
    cmake -S extra-cmake-modules-$ECM -B ecm -DBUILD_TESTING=OFF > /dev/null && \
    cmake --install ecm > /dev/null

# Ubuntu's own is for Ubuntu's own Qt
RUN get https://download.kde.org/stable/plasma/$LAYER_SHELL_QT/layer-shell-qt-$LAYER_SHELL_QT.tar.xz \
      56a82dfa65ac139561bc27c68768746ba4ad521eb85112b3c41308bf301c9130 && \
    cmake -S layer-shell-qt-$LAYER_SHELL_QT -B layer -DCMAKE_BUILD_TYPE=Release -DBUILD_TESTING=OFF \
      -DCMAKE_PREFIX_PATH=$QT_DIR -DCMAKE_INSTALL_PREFIX=$QT_DIR -DKDE_INSTALL_LIBDIR=lib \
      -DKDE_INSTALL_USE_QT_SYS_PATHS=ON && \
    cmake --build layer -j8 && cmake --install layer

RUN get https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage \
      ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0 && \
    get https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64 \
      2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d && \
    install appimagetool-x86_64.AppImage /opt/tools/bin/appimagetool && \
    install -m644 runtime-x86_64 /opt/tools/runtime

ENV RUSTUP_TOOLCHAIN=1.100.1
RUN rustup toolchain install $RUSTUP_TOOLCHAIN --profile minimal --no-self-update > /dev/null
