# ADR 0005 · Android platform adapter

Status: planned.

Context: Android uses app-specific storage and lifecycle services and needs a touch UI. Desktop browser binaries and process control do not apply.

Options: GeckoView with Kotlin/JNI, Android WebView, or maintaining a Chromium-based mobile engine.

Decision: prototype GeckoView in Kotlin and reuse Rust metadata and validation through JNI. Study WebView data-directory constraints before offering a compatibility mode. Defer a custom Chromium build until update and distribution responsibilities are understood.

Consequences: independent GeckoView storage and concurrent sessions each need an on-device acceptance test. VPN and desktop-site behavior need platform-specific capabilities and documentation.
