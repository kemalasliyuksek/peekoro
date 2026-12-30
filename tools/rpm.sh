#!/usr/bin/env bash
# Builds the Fedora package in a clean container: rpm.sh [commit]
#
# Takes the last commit unless told otherwise, never uncommitted changes. The packages end up in
# build/rpm/. Needs Docker and cargo.
# FEDORA  the release to build for
# JOBS    how many compilers may run at once
set -euo pipefail
cd "$(dirname "$0")/.."
commit=${1:-HEAD}; out=$PWD/build/rpm; fedora=${FEDORA:-45}; jobs=${JOBS:-8}
version=$(git show "$commit:Cargo.toml" | sed -n 's/^version = "\(.*\)"/\1/p')
name=peekoro-$version
git show "$commit:packaging/linux/dev.peekoro.app.metainfo.xml" | grep -q "<release version=\"$version\"" ||
  { echo "The metainfo file has no release $version" >&2; exit 1; }

rm -rf "$out"; mkdir -p "$out/sources"
work=$(mktemp -d "$PWD/build/rpm-XXXXXX"); trap 'rm -rf "$work"' EXIT
git archive --prefix="$name/" -o "$out/sources/$name.tar.gz" "$commit"
tar -xf "$out/sources/$name.tar.gz" -C "$work"
(cd "$work/$name" && cargo vendor --locked --quiet vendor > /dev/null && tar -cf - vendor | xz -T0 -3) > "$out/sources/$name-vendor.tar.xz"
sed "s/@VERSION@/$version/g; s/@DATE@/$(LC_ALL=C date '+%a %b %d %Y')/" "$work/$name/packaging/fedora/peekoro.spec.in" > "$out/sources/peekoro.spec"

# The results are given to whoever runs this, not to root
docker run --rm --memory 16g -e JOBS="$jobs" -e OWNER="$(id -u):$(id -g)" -v "$out:/out:z" "fedora:$fedora" bash -euc '
  dnf -yq --setopt=install_weak_deps=False install rpm-build "dnf5-command(builddep)"
  dnf -yq --setopt=install_weak_deps=False builddep /out/sources/peekoro.spec
  RPM_BUILD_NCPUS=$JOBS rpmbuild -ba --define "_sourcedir /out/sources" --define "_topdir /root/rpmbuild" /out/sources/peekoro.spec
  cp /root/rpmbuild/RPMS/*/*.rpm /root/rpmbuild/SRPMS/*.rpm /out/
  chown -R "$OWNER" /out'
ls -lh "$out"/*.rpm
