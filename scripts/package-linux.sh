#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
test "$(uname -sm)" = 'Linux x86_64'
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
cargo build --release --locked
cargo build --release --locked --manifest-path desktop/Cargo.toml
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml)
mkdir -p dist
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
install -Dm755 target/release/agan "$root/usr/bin/agan"
install -Dm755 desktop/target/release/agan-desktop "$root/usr/bin/agan-desktop"
install -Dm644 desktop/icons/icon.png "$root/usr/share/icons/hicolor/256x256/apps/agan.png"
install -Dm644 LICENSE "$root/usr/share/doc/agan/copyright"
mkdir -p "$root/DEBIAN" "$root/usr/share/applications"
cat >"$root/DEBIAN/control" <<META
Package: agan
Version: $version
Architecture: amd64
Maintainer: AGAN contributors <255401410+ED-TECH-0@users.noreply.github.com>
Depends: libwebkit2gtk-4.1-0, libgtk-3-0 | libgtk-3-0t64, libc6 (>= 2.39), libgcc-s1
Description: AGAN desktop, command line and terminal AI assistant
META
cat >"$root/usr/share/applications/agan.desktop" <<META
[Desktop Entry]
Name=AGAN
Type=Application
Exec=agan-desktop
Icon=agan
Terminal=false
Categories=Development;Utility;
META
dpkg-deb --root-owner-group --build "$root" "dist/agan_${version}_amd64.deb"
for bin in agan agan-desktop; do
 tar -czf "dist/$bin-$version-linux-x86_64.tar.gz" -C "$root/usr/bin" "$bin" -C "$PWD" LICENSE README.md
done
cd dist
sha256sum "agan_${version}_amd64.deb" *-"$version"-linux-x86_64.tar.gz > SHA256SUMS
sha256sum -c SHA256SUMS
