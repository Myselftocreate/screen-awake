# Screen Awake — Tech stack, tools & setup

All-in-one guide: what the project is built with, which tools to use, and how to
build and run it step by step.

---

## What it is

**Screen Awake** is a native Linux desktop application for Ubuntu 22.04+ and
GNOME-based distributions. When enabled, it asks the desktop to keep the display
awake, avoid idle suspend, and avoid screen locking.

- No fake keyboard or mouse input
- No root privileges
- Real D-Bus inhibition APIs only

---

## Tech stack

| Layer | Technology | Role |
|--------|------------|------|
| **Language** | **Rust** 1.75+ (edition 2021) | Application logic, memory safety, packaging |
| **Build system** | **Cargo** | Dependencies, build, test, release |
| **UI toolkit** | **GTK 4** (`gtk4` crate 0.6, API v4.6) | Windows, switches, labels, layout |
| **UI design system** | **Libadwaita** 1.1+ (`libadwaita` crate 0.4) | GNOME-style rows, clamp, header bar |
| **Desktop IPC** | **D-Bus** via **zbus** 4.4 | ScreenSaver, GNOME SessionManager, logind |
| **System tray** | **ksni** 0.3 + **async-io** | StatusNotifierItem (tray icon + menu) |
| **Configuration** | **serde** + **toml** + **dirs** | XDG settings and autostart |
| **Error handling** | **thiserror** | Typed inhibition / backend errors |
| **Desktop integration** | XDG `.desktop`, hicolor SVG icons | App menu, autostart, tray icons |
| **License** | GPL-3.0-or-later | Open source |

### Runtime desktop services

The app acquires **every available** provider and holds them together
(complementary, not exclusive fallbacks):

| # | D-Bus interface | Bus | Purpose |
|---|-----------------|-----|---------|
| 1 | `org.freedesktop.ScreenSaver.Inhibit` | Session | Blanking / lock prevention |
| 2 | `org.gnome.SessionManager.Inhibit` | Session | Idle + suspend (flags: suspend \| idle) |
| 3 | `org.freedesktop.login1.Manager.Inhibit` | **System** | `systemd-inhibit` style fd lock (`idle:sleep`, mode `block`) |

Dropping the RAII `Lock` releases cookie-based inhibitors; logind releases when
the file descriptor closes (including process crash).

### Cargo features

| Feature | Default | Purpose |
|---------|---------|---------|
| `gui` | Yes | Pulls `gio`, `glib`, `gtk4`, `libadwaita`; required for the binary |
| *(none)* | — | `cargo test --no-default-features` tests backend/config without GTK |

Binary `screen-awake` requires the `gui` feature (`required-features = ["gui"]`).

### Direct Cargo dependencies

**Always linked:**

- `async-io` — async runtime helper for the tray
- `dirs` — XDG config paths
- `ksni` — StatusNotifierItem
- `serde` (derive) — settings serialization
- `thiserror` — error types
- `toml` — settings file format
- `zbus` — D-Bus client

**With `gui` (default):**

- `gio`, `glib` — GLib application / notification helpers
- `gtk` → package `gtk4`
- `adw` → package `libadwaita`

**Dev only:**

- `tempfile` — config round-trip tests

**Release profile:** LTO on, `codegen-units = 1`, `strip = true`.

---

## Coding tools

| Tool | Purpose |
|------|---------|
| **rustc + cargo** | Compile, run, test |
| **rustup** (optional) | Install / upgrade Rust when distro packages are too old |
| **pkg-config** | Locate GTK, Libadwaita, and D-Bus development libraries |
| **rust-analyzer** | IDE completion, go-to-def, diagnostics |
| **clippy** | Lints (`cargo clippy --all-targets`) |
| **gdb / rust-gdb** | Crash debugging |
| **busctl / dbus-monitor** | Inspect live D-Bus inhibit traffic |
| **systemd-inhibit --list** | Confirm the logind inhibitor is held |
| **flatpak-builder** | Optional Flatpak builds |
| **appimagetool** | Optional AppImage builds |
| **dpkg-deb** | Optional Debian package builds |

There is no Node.js, Python, Electron, or web frontend. The app is pure native
Rust + GTK.

Recommended editors: VS Code / Codium, Zed, Neovim, or any editor with
rust-analyzer support.

---

## Architecture

```text
GTK4 + Libadwaita UI                StatusNotifierItem tray
          | commands/events                  |
          +----------+------------------------+
                     v
              Backend worker thread
              | config | notifications
              v
  ScreenSaver + GNOME SessionManager + systemd-logind
  (session D-Bus)  (session D-Bus)      (system D-Bus fd lock)
```

- The **UI thread** only renders state and sends `Command`s.
- The **backend worker** owns blocking D-Bus and filesystem work and emits `Event`s.
- One composite **`Lock`** may hold several D-Bus handles; drop releases all of them.

See also [architecture.md](architecture.md).

---

## Project layout

```text
screen-awake/
├── Cargo.toml                 # package metadata, features, dependencies
├── Cargo.lock                 # locked dependency versions
├── README.md
├── src/
│   ├── main.rs                # adw::Application entry point
│   ├── lib.rs                 # modules, APP_ID, APP_NAME
│   ├── ui.rs                  # GTK / Libadwaita presentation
│   ├── tray.rs                # StatusNotifierItem tray
│   ├── backend/
│   │   ├── mod.rs             # worker thread, Command / Event
│   │   └── inhibitor.rs       # composite D-Bus inhibition
│   ├── config.rs              # settings.toml + XDG autostart
│   └── model.rs               # InhibitionStatus, methods, formatting
├── data/
│   ├── io.github.screenawake.ScreenAwake.desktop
│   └── icons/hicolor/scalable/apps/
│       ├── io.github.screenawake.ScreenAwake.svg
│       ├── screen-awake-on.svg
│       └── screen-awake-off.svg
├── tests/
│   └── dbus_integration.rs
├── packaging/
│   ├── debian/                # .deb staging script + control
│   ├── flatpak/               # Flatpak manifest
│   └── appimage/              # AppImage script
└── docs/
    ├── INSTALL.md
    ├── architecture.md
    └── tech stack.md          # this file
```

### Runtime data paths

| What | Path |
|------|------|
| Settings | `~/.config/screen-awake/settings.toml` |
| Autostart entry | `~/.config/autostart/io.github.screenawake.ScreenAwake.desktop` |
| Application ID | `io.github.screenawake.ScreenAwake` |
| Application name | `Screen Awake` |

Settings fields: `restore_enabled`, `autostart`.

---

## Setup step by step

### Step 1 — Requirements

- Ubuntu 22.04+ or a comparable GNOME distribution
- Graphical session (Wayland or X11) with a session D-Bus
- Rust **1.75+**
- GTK 4 and Libadwaita 1.1+ development packages
- Optional: AppIndicator / StatusNotifier host for the tray  
  (Ubuntu usually provides one; stock GNOME may need the extension)  
  The main window works without a tray host.

### Step 2 — Install system packages (Ubuntu / Debian)

```bash
sudo apt update
sudo apt install \
  build-essential \
  cargo \
  rustc \
  pkg-config \
  libgtk-4-dev \
  libadwaita-1-dev \
  libdbus-1-dev
```

Verify:

```bash
rustc --version                 # need 1.75 or newer
pkg-config --modversion gtk4
pkg-config --modversion libadwaita-1
```

### Step 3 — Upgrade Rust if the distro toolchain is too old

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustc --version
```

### Step 4 — Enter the project

```bash
cd /path/to/screen-awake
```

### Step 5 — Build (debug)

```bash
cargo build
```

Output binary: `target/debug/screen-awake`

### Step 6 — Build (release)

```bash
cargo build --release
```

Output binary: `target/release/screen-awake`

### Step 7 — Run

```bash
./target/release/screen-awake
```

Or:

```bash
cargo run --release
```

### Step 8 — Run tests

```bash
# Full suite (library + binary + integration, with GUI features)
cargo test

# Backend / config only (no GTK development packages required)
cargo test --no-default-features

# D-Bus session smoke test under a disposable bus
dbus-run-session -- cargo test --test dbus_integration

# Live ScreenSaver probe on a real desktop (optional)
cargo test --test dbus_integration \
  screensaver_service_can_be_probed_manually -- --ignored
```

### Step 9 — Confirm inhibition works

1. Launch the app and turn **Keep Screen Awake** on.
2. Status should become **Enabled** and list the active providers.
3. Check logind:

```bash
systemd-inhibit --list | grep -i "Screen Awake"
```

Expect a `block` inhibitor whose `WHAT` includes idle/sleep.

4. Turn the switch off; the inhibitor should disappear from the list.
5. Optional crash safety check: enable, kill the process, confirm logind no
   longer lists the app (`systemd-inhibit --list`).

### Step 10 — Optional packaging

**Debian package:**

```bash
packaging/debian/build-deb.sh 0.1.0
sudo apt install ./screen-awake_0.1.0_amd64.deb
```

**Flatpak (local development manifest):**

```bash
# Requires flatpak-builder and org.gnome.Sdk//46 (or matching runtime)
flatpak-builder --user --install --force-clean build-dir \
  packaging/flatpak/io.github.screenawake.ScreenAwake.yml
flatpak run io.github.screenawake.ScreenAwake
```

The Flatpak finish-args grant session access to ScreenSaver and SessionManager,
and **system** access to `org.freedesktop.login1`.

**AppImage:**

```bash
# Install appimagetool first; needs an Ubuntu-compatible host for linked libs
packaging/appimage/build-appimage.sh
```

More packaging notes: [INSTALL.md](INSTALL.md).

---

## Day-to-day command cheat sheet

```bash
cargo build --release              # optimized binary
cargo run --release                # build and run
cargo test                         # full tests
cargo test --no-default-features   # no GTK
cargo clippy --all-targets         # lints
cargo clean                        # wipe target/
systemd-inhibit --list             # inspect inhibitors
```

---

## Manual test checklist

- [ ] Enable; status **Enabled**, elapsed time increments, providers listed
- [ ] Idle longer than blank/suspend timeout; machine stays awake and unlocked
- [ ] Disable; status/tray update, timers reset, normal idle policy resumes
- [ ] Tray: Enable, Disable, Quit
- [ ] **Launch at login** survives sign-out / sign-in
- [ ] Kill while enabled; logind inhibitor is gone
- [ ] Non-GNOME desktop: clear error if nothing works, or logind still works

---

## Limitations

- The desktop ultimately decides whether inhibition is honoured.
- Sandboxed Flatpak builds need the D-Bus permissions in the provided manifest.
- Some systems may restrict logind sleep inhibition by policy.
- Tray icons need a StatusNotifier host; the window still works without one.
- The UI reports failure honestly rather than pretending the screen is awake.

---

## Related docs

| Doc | Contents |
|-----|----------|
| [../README.md](../README.md) | Product overview, quick start, packaging summary |
| [INSTALL.md](INSTALL.md) | Short install / package commands |
| [architecture.md](architecture.md) | Component diagram and Lock ownership |
| **tech stack.md** (this file) | Stack, tools, full setup walkthrough |
