#!/usr/bin/env bash
# Builds the AppImage in a container: appimage.sh [commit]
#
# Takes the last commit unless told otherwise, never uncommitted changes. The result ends up in
# build/appimage/. Needs Docker. The first time takes longer, because the container is built too.
# JOBS  how many compilers may run at once
set -euo pipefail
cd "$(dirname "$0")/.."
commit=${1:-HEAD}; out=$PWD/build/appimage
version=$(git show "$commit:Cargo.toml" | sed -n 's/^version = "\(.*\)"/\1/p')
docker build -t peekoro-appimage - < <(git show "$commit:packaging/appimage/Dockerfile")
mkdir -p "$out"
git archive "$commit" | docker run --rm -i --memory 16g -e CARGO_BUILD_JOBS="${JOBS:-8}" -v "$out:/out:z" peekoro-appimage bash -euc '
  mkdir /peekoro; cd /peekoro; tar -x
  bash packaging/appimage/pack.sh "$1"
  chown "$2" /out/*.AppImage' - "$version" "$(id -u):$(id -g)"
ls -lh "$out"
