# Architecture

```mermaid
flowchart LR
    React -->|typed local messages| WebKitGTK
    WebKitGTK --> Core
    CLI --> Core
    Core --> SQLite
    Core --> Linux
    Linux --> Supervisor
    Supervisor --> Chromium
    Supervisor --> Firefox
```

The workspace has three crates. `void-core` defines profile validation and application requests. The Linux adapter owns storage and process handling. The CLI and desktop shell translate input into these shared operations. The React assets are embedded in the desktop executable and the shell performs blocking work outside the GTK thread.

SQLite stores metadata, UI preferences and schema version. Migrations run transactionally. Each profile uses a generated UUID for paths and runtime addresses. Linux uses a private XDG data directory. Chromium receives its own user-data directory. Firefox receives its own profile and XDG cache/config directories. Engine detection uses system locations or an explicit executable override in the parent environment.

A detached supervisor acquires a file lease, binds a per-profile Linux Unix-domain socket and starts the browser as a process-group leader and owns its child handle. The socket and file lease release when the supervisor exits. The manager queries the supervisor for runtime state. The database retains launch time and exit diagnostics. Client and supervisor verify peer UID. Editing and archiving acquire the same per-profile lease. Browser state is observed from the leader, without a claim about the readiness of a browser tab.

The connection uses the engine’s network settings and host route. Browser security features remain enabled. The desktop IPC accepts a limited set of local operations. See [the threat model](docs/security/threat-model.md).
