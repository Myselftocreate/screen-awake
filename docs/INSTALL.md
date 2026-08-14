# Installation

## Build prerequisites (Ubuntu 22.04+)

```bash
sudo apt install build-essential cargo rustc pkg-config libgtk-4-dev libadwaita-1-dev libdbus-1-dev
```

Then run `cargo build --release` and start `target/release/screen-awake`.

## Package formats

- Debian: `packaging/debian/build-deb.sh 0.1.0`, then `sudo apt install ./screen-awake_0.1.0_amd64.deb`.
- Flatpak: `flatpak-builder --user --install build-dir packaging/flatpak/io.github.screenawake.ScreenAwake.yml`.
- AppImage: install `appimagetool`, then run `packaging/appimage/build-appimage.sh`.

The Flatpak manifest uses the local source directory; for a published release,
replace it with a pinned archive and Cargo dependency sources.
