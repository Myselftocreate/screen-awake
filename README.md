# Screen Awake

Screen Awake is a native GTK4/Libadwaita desktop application for Ubuntu 22.04+
and GNOME-based Linux distributions. When enabled, it asks the desktop to keep
the display awake, avoid idle suspend, and avoid screen locking. It never fakes
keyboard or mouse input and never needs root privileges.

## What it does

- One switch to enable or disable inhibition.
- Shows current status, elapsed active time, and selected backend.
- Acquires every available inhibition provider and holds them together:
  1. `org.freedesktop.ScreenSaver.Inhibit` (blanking / lock)
  2. `org.gnome.SessionManager.Inhibit` (idle + suspend)
  3. `org.freedesktop.login1.Manager.Inhibit` (the D-Bus equivalent of `systemd-inhibit`)
- Releases inhibition on disable, app exit, and process crash (the systemd fd
  lock is automatically released by the OS).
- Provides a StatusNotifierItem tray icon with Enable, Disable, and Quit items.
- Supports per-user XDG auto start and restores the previous enabled state.
- Sends desktop notifications when inhibition starts/stops or cannot start.

On GNOME, tray icons need a StatusNotifier/AppIndicator host. Ubuntu provides
one by default; on stock GNOME install the AppIndicator extension if required.
The main window works even if no tray host exists.

## Requirements

Ubuntu 22.04+ (or a comparable GNOME distribution), Rust 1.75+, GTK 4,
Libadwaita 1.1+, D-Bus development headers, and `pkg-config`.

```bash
sudo apt install build-essential cargo rustc pkg-config libgtk-4-dev libadwaita-1-dev libdbus-1-dev
cargo build --release
./target/release/screen-awake
```

For build, packaging, and install commands, see [docs/INSTALL.md](docs/INSTALL.md).
Full tech stack, coding tools, and step-by-step setup: [docs/tech stack.md](docs/tech%20stack.md).

## Architecture

```text
Gtk/Libadwaita UI --commands--> backend worker --D-Bus--> desktop inhibitor
       ^                              |                         |
       +-----------events-------------+----settings-------------+
       |
StatusNotifier tray
```

The UI owns presentation only. The worker serializes D-Bus acquisition, state
persistence, and auto-start changes. A single RAII `Lock` owns the D-Bus cookie
or logind file descriptor, so normal shutdown and errors cannot leave a stale
application-owned lock. Full detail: [docs/architecture.md](docs/architecture.md).

## Tests

```bash
cargo test
dbus-run-session -- cargo test --test dbus_integration

# Checks D-Bus/configuration code without GTK development packages
cargo test --no-default-features
```

The live ScreenSaver probe is intentionally ignored because CI normally does
not expose a desktop ScreenSaver service:

```bash
cargo test --test dbus_integration screensaver_service_can_be_probed_manually -- --ignored
```

### Manual test checklist

- [ ] Enable the switch; status becomes **Enabled**, elapsed time increments,
      and the reported backend is one of the three documented methods.
- [ ] Leave the machine idle longer than its blank/suspend timeout; it remains
      awake and unlocked while the switch is on.
- [ ] Disable; status and tray icon update, time resets, and normal idle policy
      resumes.
- [ ] Use the tray's Enable, Disable, and Quit commands.
- [ ] Turn on **Launch at login**, sign out/in, and verify it starts.
- [ ] Enable, terminate the process, then verify logind no longer lists the
      application's inhibitor (`systemd-inhibit --list`).
- [ ] Test in a non-GNOME desktop; confirm the error is clear if no provider
      supports inhibition, or the systemd fallback is used.

## Packaging

```bash
# .deb
packaging/debian/build-deb.sh 0.1.0

# Flatpak (local development manifest)
flatpak-builder --user --install build-dir packaging/flatpak/io.github.screenawake.ScreenAwake.yml

# AppImage
packaging/appimage/build-appimage.sh
```

See the manifests and scripts in `packaging/`. A release pipeline should run
each build in its target distribution/container and sign the resulting artifact.

## Limitations and desktop support

This application requests inhibition; desktop policy ultimately decides whether
it is honoured. Sandboxed Flatpak builds may need the D-Bus permissions present
in the provided manifest, and some systems may restrict logind sleep inhibition
by policy. The UI reports failure rather than pretending the screen is awake.
