CREATE TABLE profiles (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    engine TEXT NOT NULL CHECK (engine IN ('chromium', 'firefox')),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    last_launch INTEGER,
    last_error TEXT,
    archived INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0, 1))
) STRICT;
