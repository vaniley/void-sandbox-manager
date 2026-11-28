# VOID

VOID is a local-first Linux desktop manager for independent Chromium and Firefox environments. It stores metadata in SQLite and launches installed browsers in dedicated profile directories.

The initial release code includes a native GTK/WebKitGTK window, profile editor, search, archive and restore, table and grid views, six themes, command palette (`Ctrl+K`), engine detection, runtime diagnostics and a JSON-capable CLI. Linux is the initial target. [Windows and Android are roadmap milestones.](ROADMAP.md)

## Build from source

Use a recent stable Rust toolchain (1.89 or later), Node 24 or later, npm and a C compiler. Build the desktop as a regular user. Install at least one supported browser to use its profiles.

| Distribution | System packages |
| --- | --- |
| CachyOS / Arch | `base-devel pkgconf sqlite gtk3 webkit2gtk-4.1` |
| Ubuntu 24.04 | `build-essential pkg-config libsqlite3-dev libgtk-3-dev libwebkit2gtk-4.1-dev` |

```sh
npm --prefix apps/desktop/ui ci
npm --prefix apps/desktop/ui run build
cargo build --locked --workspace
cargo run --locked -p void-desktop
```

GTK uses the current session display. Run `GDK_BACKEND=x11 cargo run --locked -p void-desktop` for explicit X11 selection when the session provides an X server. Browser detection uses common system paths. To use another trusted local build, set `VOID_CHROMIUM=/absolute/path/to/chromium` or `VOID_FIREFOX=/absolute/path/to/firefox` before starting VOID.

## CLI

```sh
cargo run --locked -p void-cli -- --help
cargo run --locked -p void-cli -- doctor
cargo run --locked -p void-cli -- profile create "Work" firefox
cargo run --locked -p void-cli -- profile list --json
```

Use the returned ID with `profile start <id>` or `profile stop <id>`. Metadata is stored at `${XDG_DATA_HOME:-$HOME/.local/share}/void-sandbox-manager`. Browser sessions remain running when the manager closes. The archive operation preserves browser files. Copying a profile copies its configuration and creates a new data directory at first launch.

## Verify changes

```sh
npm --prefix apps/desktop/ui run check
npm --prefix apps/desktop/ui test
npm --prefix apps/desktop/ui run build
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
python3 tests/browser_smoke.py --chromium /usr/bin/chromium --firefox /usr/bin/firefox
```

Run the browser smoke test in a normal desktop session with local socket access. It uses temporary XDG directories and a loopback test page. Current verification and platform restrictions are recorded in [PROGRESS.md](PROGRESS.md).

## Security

Profiles separate cookies, browser storage and browser history through engine-specific data directories. Sessions share the host user permissions and network route. Browser processes keep their own security defaults. The current release offers no extra OS containment or per-profile VPN. Read [the threat model](docs/security/threat-model.md) for behavior and limits.

See [architecture](ARCHITECTURE.md), [contributing](CONTRIBUTING.md), [the roadmap](ROADMAP.md) and the [Apache-2.0 license](LICENSE).
