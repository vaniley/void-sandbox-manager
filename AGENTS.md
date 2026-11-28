# Working on VOID

Read this file, [TODO.md](TODO.md), [PROGRESS.md](PROGRESS.md), [ARCHITECTURE.md](ARCHITECTURE.md) and the relevant platform and security notes before editing.

VOID is a local-first browser environment manager. Put shared application operations in `crates/core`, platform-specific code in adapters, and UI and argument parsing in `apps/desktop` and `apps/cli`. Preserve existing migrations and users’ browser data. Keep new code small, typed and independently verifiable.

Use `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked`. Run `npm ci`, `npm run check`, `npm test` and `npm run build` in `apps/desktop/ui` before building desktop. See the README for dependencies and the browser smoke test.

Use parameterized SQL, generated path components, fixed argument arrays and scoped native commands. Keep privileged IPC away from remote content. Preserve browser security. Keep secrets out of logs, exports, fixtures and Git. Describe isolation by capability. Never substitute mock behavior for a missing production feature.

Pick the highest-priority unblocked TODO. Implement the complete operation, test failure and restart behavior, then update TODO and PROGRESS. Use Conventional Commits and preserve user changes and history. Avoid force pushes and changes to existing remotes. Continue through recoverable failures. Completion requires verified behavior, current docs and a recorded commit or a documented Git blocker.

## Local environment

Apply `/home/user/.codex/RTK.md` where present. On the original development machine use the OmniRoute MCP search gateway for fresh public information. For subGate production tasks use `/home/user/Загрузки/AyuGram Desktop/subGate-OPS.md`.
