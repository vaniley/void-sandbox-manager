# Work queue

| ID | Priority | State | Task | Dependencies | Completion criteria |
| --- | --- | --- | --- | --- | --- |
| VOID-001 | P0 | DONE | Workspace, SQLite and profile operations | — | Format, lint and tests pass. CLI verifies migration, persistence and invalid inputs. |
| VOID-002 | P0 | REVIEW | Browser process lifecycle | VOID-001 | Both real engines pass concurrent launches, restart recovery, normal close and independent stop; add regression for unmanaged browser exit. |
| VOID-003 | P0 | REVIEW | Native Linux manager | VOID-001, VOID-002 | Wayland and X11 UI smoke test passes, including profile creation, appearance persistence and errors. |
| VOID-004 | P0 | BLOCKED | Complete browser isolation acceptance | VOID-002, VOID-003 | Real same-engine sessions keep cookies and localStorage independent through a restart on a loopback site. Current managed environment denies socket creation and display access. |
| VOID-005 | P1 | BLOCKED | Publish GitHub project and run CI | VOID-001 | Authorized GitHub account, secret and dependency audits, public repository with labels, issues and milestones, and a passing Linux CI run. |
| VOID-006 | P1 | TODO | Finish profile lifecycle and portability | VOID-004 | Safe deletion and retention, versioned metadata import/export, and tested backup/restore. |
| VOID-007 | P1 | TODO | Engine capabilities and version detection | VOID-004 | Diagnose engine versions and platform support; add signature or checksum checked builds only after upstream review. |
| VOID-008 | P1 | TODO | Device environments | VOID-007 | Versioned testing presets, validator and tests for every listed capability. |
| VOID-009 | P1 | TODO | Proxy/VPN network management | VOID-007 | System keyring for credentials, diagnostics and traffic-tested claims about routes and failure handling. |
| VOID-010 | P1 | TODO | Limits and OS sandbox | VOID-004 | Linux sandbox prototype with filesystem boundary and safe process containment on supported hosts. |
| VOID-011 | P2 | TODO | Windows adapter | VOID-004 | Real Chromium/Firefox lifecycle, isolation tests and CI installer. |
| VOID-012 | P2 | TODO | Android GeckoView prototype | VOID-008 | Proof of independent browser storage, Rust JNI contract and emulator and device tests. |
| VOID-013 | P2 | TODO | Desktop UX and performance | VOID-004 | Column controls, keyboard and bulk flows, and reproducible benchmarks at 10, 100 and 1,000 profiles. |
| VOID-014 | P3 | TODO | Stable distribution | VOID-007, VOID-010, VOID-011, VOID-012 | Security review, reproducible package builds, signed releases and third-party notices for the exact artifacts. |
