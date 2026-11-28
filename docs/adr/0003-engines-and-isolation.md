# ADR 0003 · Installed engines and managed instances

Status: accepted.

Context: bundling engines adds licensing, update and security responsibilities. Profiles must remain controllable after the manager restarts.

Options: embed an engine, manage arbitrary shell commands, or launch installed engines through a typed adapter. Runtime ownership can be GUI-local or delegated to a process per active profile.

Decision: use trusted installed Chromium and Firefox. Give each profile a dedicated browser storage path and use a short local protocol to a per-profile supervisor. Preserve the built-in browser security defaults and keep process-group control local to the supervisor.

Consequences: browser versions depend on the host, and a launcher that detaches from its original process may be unsuitable. System-level file and network containment has its own milestone. Browser downloads need separately verified distribution manifests.
