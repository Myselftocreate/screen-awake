#!/usr/bin/env bash
set -euo pipefail

# Requires appimagetool and an Ubuntu-compatible build environment.
appdir="AppDir"
cargo build --release
rm -rf "$appdir"
install -Dm755 target/release/screen-awake "$appdir/usr/bin/screen-awake"
install -Dm644 data/io.github.screenawake.ScreenAwake.desktop "$appdir/usr/share/applications/io.github.screenawake.ScreenAwake.desktop"
install -Dm644 data/icons/hicolor/scalable/apps/io.github.screenawake.ScreenAwake.svg "$appdir/usr/share/icons/hicolor/scalable/apps/io.github.screenawake.ScreenAwake.svg"
install -Dm644 data/icons/hicolor/scalable/apps/screen-awake-on.svg "$appdir/usr/share/icons/hicolor/scalable/apps/screen-awake-on.svg"
install -Dm644 data/icons/hicolor/scalable/apps/screen-awake-off.svg "$appdir/usr/share/icons/hicolor/scalable/apps/screen-awake-off.svg"
cp data/io.github.screenawake.ScreenAwake.desktop "$appdir/screen-awake.desktop"
cp data/icons/hicolor/scalable/apps/io.github.screenawake.ScreenAwake.svg "$appdir/screen-awake.svg"
ln -s screen-awake.svg "$appdir/.DirIcon"
cat > "$appdir/AppRun" <<'EOF'
#!/bin/sh
exec "$(dirname "$0")/usr/bin/screen-awake" "$@"
EOF
chmod +x "$appdir/AppRun"
appimagetool "$appdir" "Screen-Awake-x86_64.AppImage"
