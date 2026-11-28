# Third-party notices

VOID is Apache-2.0. Cargo and npm lockfiles enumerate dependencies for the initial build. Direct dependencies include Serde and serde_json (MIT or Apache-2.0), thiserror (MIT or Apache-2.0), libc (MIT or Apache-2.0), getrandom (MIT or Apache-2.0), React (MIT) and Lucide (ISC, with upstream notices for inherited icons). Vite, ESLint and TypeScript are development tools.

The Linux executable dynamically links the system's GTK, WebKitGTK and SQLite. SQLite is dedicated to the public domain. Consult the system packages for WebKitGTK and GTK license terms, redistribution notices and corresponding-source obligations. System Chromium and Firefox executables are invoked independently. VOID does not distribute either engine in this revision.

Before publishing a packaged release, generate license notices for the exact dependency graph and review bundled artifacts. Preserve upstream notices when redistributing.
