# Progress log

## 2026-11-28 · Initial Linux implementation

- Added a Rust workspace with shared profile operations, SQLite migrations, JSON CLI and native desktop launch. Profiles support create, edit, copy configuration, archive and restore. Desktop adds list/grid views, search, command palette, appearance preferences and diagnostics.
- Added installed Chromium and Firefox adapters with engine-specific data directories. The per-profile Linux supervisor owns the browser process, applies graceful termination with a bounded fallback and exposes live state over a same-user Unix socket. A file lease excludes concurrent launch and metadata changes.
- Used system WebKitGTK and SQLite because package registries and public search were unreachable and Tauri and rusqlite were absent from the local Rust cache. React, Vite and TypeScript dependencies were available from the local npm cache.
- Verified metadata persistence across CLI processes, concurrent first-run migration, v1-to-v2 upgrade, persisted preferences, rejection of unsafe inputs and symlink roots, executable availability reporting and signaling an owned process. TypeScript, ESLint, frontend filtering tests and bundle generation ran locally.
- The managed sandbox denies local socket bind, peer credentials and display connections. It prevented the native UI walkthrough, supervisor socket integration and real Chromium/Firefox smoke test. CI awaits publication. npm audit could not reach the registry; cargo-audit is absent locally.
- The workspace has read-only Git metadata. Local Git history can be recovered from the Git bundle. GitHub CLI reports an invalid token. See [publishing](docs/development/publishing.md).

### Commands

```sh
npm --prefix apps/desktop/ui ci
npm --prefix apps/desktop/ui run build
cargo build --locked --workspace
cargo run --locked -p void-desktop
cargo run --locked -p void-cli -- doctor
cargo test --locked --workspace
```

**Next** Run VOID-002 through VOID-004 in a desktop session with socket access. Follow [Linux desktop acceptance](docs/development/linux-testing.md) for both engines, manager restarts, stop behavior and cookie/localStorage separation.
