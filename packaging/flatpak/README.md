# Flatpak release preparation

The manifest is ready for local source builds. For a distributable/offline
Flatpak, generate Cargo sources after changing `Cargo.lock`:

```bash
flatpak-cargo-generator Cargo.lock -o cargo-sources.json
```

Then replace the `type: dir` source with a pinned archive/git source and append
the generated entries from `cargo-sources.json` under `sources:`. This pins all
Rust dependencies for reproducible Flathub-style builds.
