# ADR 0001 · Rust, workspace and SQLite

Status: accepted.

Context: the desktop and CLI share profile operations. Metadata needs validation, transactional writes and migrations.

Options: Rust or a JavaScript backend. For persistence, JSON or SQLite with rusqlite, SQLx, or the platform SQLite library.

Decision: a three-member Rust workspace separates the core and two entry points. SQLite stores metadata and UI preferences. Use a narrow system SQLite binding on Linux while registry access is offline. All SQL is internal, with parameters for user data.

Consequences: local builds require SQLite with STRICT tables and open no-follow support. The wrapper needs careful review of FFI lifetimes. Revisit rusqlite when registry access returns and retain migration compatibility.
