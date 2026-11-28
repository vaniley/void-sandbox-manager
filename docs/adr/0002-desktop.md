# ADR 0002 · Desktop shell

Status: accepted for the Linux milestone.

Context: Tauri 2 was preferred. The local Rust cache has no Tauri sources and package registries are unreachable. GTK 3 and WebKitGTK 4.1 headers and libraries are installed.

Options: delay the desktop release, build with a heavyweight JS runtime, or use the available native webview.

Decision: use a small WebKitGTK shell with embedded React/Vite assets and an allowlisted, typed message channel. Toolkit behavior, including scaling and display backend, follows GTK.

Consequences: Linux can build offline. Native shell review and verification are required. A later Tauri shell can preserve the core operations and React client by replacing the UI transport. Windows and Android need separate host choices.
