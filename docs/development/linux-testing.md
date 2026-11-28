# Linux desktop acceptance

Run as the regular desktop user under Hyprland or another compositor. Use a new temporary XDG data directory so this exercise does not affect existing profiles.

1. Build the frontend and workspace with the commands in the README.
2. Confirm both engines appear in the desktop engine inventory. Supply an executable override through the environment if the browser uses a custom system path.
3. Launch the manager, create a profile for each engine and close/reopen the manager. Confirm both are listed and their metadata is preserved.
4. Launch both profiles, verify two independent windows, close the manager, reopen it and check that both still show Running.
5. Stop one profile and confirm the other keeps running. Close the remaining browser from its own window and confirm VOID shows Stopped. Run Diagnostics and confirm database integrity and availability checks.
6. Use Ctrl+K and keyboard navigation, edit a stopped profile, archive and restore it, and verify appearance settings survive a manager restart. Repeat with `GDK_BACKEND=x11` when Xwayland is available.
7. Run `python3 tests/browser_smoke.py --chromium /usr/bin/chromium --firefox /usr/bin/firefox` against real browser installations. The script checks same-origin cookies and localStorage across independent sessions and a restart.

Run the metadata benchmark with `cargo build --release --locked -p void-cli` and `python3 tests/profile_benchmark.py`. Its timings include CLI process startup and SQLite access. It does not measure GUI or browser resource usage.
