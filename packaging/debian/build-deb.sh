#!/usr/bin/env bash
set -euo pipefail

# Lightweight reproducible staging script; run from the repository root.
version="${1:-0.1.0}"
arch="${2:-$(dpkg --print-architecture)}"
root="target/deb-root"
output="screen-awake_${version}_${arch}.deb"

cargo build --release
rm -rf "$root"
install -Dm755 target/release/screen-awake "$root/usr/bin/screen-awake"
install -Dm644 data/io.github.screenawake.ScreenAwake.desktop "$root/usr/share/applications/io.github.screenawake.ScreenAwake.desktop"
install -Dm644 data/icons/hicolor/scalable/apps/io.github.screenawake.ScreenAwake.svg "$root/usr/share/icons/hicolor/scalable/apps/io.github.screenawake.ScreenAwake.svg"
install -Dm644 data/icons/hicolor/scalable/apps/screen-awake-on.svg "$root/usr/share/icons/hicolor/scalable/apps/screen-awake-on.svg"
install -Dm644 data/icons/hicolor/scalable/apps/screen-awake-off.svg "$root/usr/share/icons/hicolor/scalable/apps/screen-awake-off.svg"
install -d "$root/DEBIAN"
sed -e "s/@VERSION@/$version/" -e "s/@ARCH@/$arch/" packaging/debian/control.in > "$root/DEBIAN/control"
dpkg-deb --build --root-owner-group "$root" "$output"
