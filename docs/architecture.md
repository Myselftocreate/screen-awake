# Architecture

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

The UI never performs a blocking D-Bus call. The worker holds one composite
`Lock` that may own several complementary D-Bus handles; dropping it releases
every cookie/fd. Systemd removes its fd-based inhibitor automatically if the
process dies. Providers are complementary (not exclusive): ScreenSaver alone
does not block idle suspend, so successful acquires are combined.
