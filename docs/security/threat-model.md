# Threat model

## Assets and trust

Assets include profile cookies, history, browser storage and workspace metadata. Trust the local account, the configured XDG data root and its ancestors, the installed browser and WebKitGTK, and executable paths deliberately supplied via environment overrides. Other local user accounts, websites, and unrecognized IPC requests are untrusted. A local process already executing as the same user can inspect and modify the user's data.

## Implemented controls

- Persistent profiles derive storage locations from validated UUIDs. Chromium receives its own user-data directory. Firefox receives its own profile and dedicated XDG cache/config directories.
- Private directories are verified for owner, mode and symlinks at manager-defined boundaries. The SQLite VFS opens the database with its no-follow flag, with a private parent directory and parameterized statements. Store the root under a trusted parent on a local filesystem.
- The desktop webview loads three embedded, allowlisted resources, restricts top-level navigation to one local URI, denies permission requests and uses a restrictive CSP. Browser content opens in separate engine processes. The JSON bridge caps message size and concurrency and exposes typed operations.
- The manager runs unprivileged. Browser security controls stay at engine defaults. The supervisor verifies peer UID before signaling its own process group. The leader stays unreaped until cleanup signaling finishes. Normal stop sends SIGTERM first and allows time for the browser to save.
- A nonzero browser exit or early launch failure can produce a short diagnostic. Raw browser stderr, browser history, request payloads and credentials are excluded from diagnostics.

## Limits

Profiles distinguish browser storage and managed processes. Processes use the host user account, filesystem permissions, network, OS services, keyring and system resources. A browser may still use shared downloads, fonts or system integrations. A browser process that creates a new process group may escape group cleanup. A supervisor crash has best-effort parent-death handling for the browser leader and relies on browser-owned profile locks during recovery. A local user who can predict an abstract socket name could attempt to deny service by reserving it. The current application has no per-profile firewall, VPN, proxy credentials, anti-escape process sandbox, browser package download, or import permissions. Those features need separate threat reviews.
