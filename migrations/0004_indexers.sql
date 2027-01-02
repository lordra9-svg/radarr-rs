CREATE TABLE IF NOT EXISTS indexer (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL COLLATE NOCASE UNIQUE,
    implementation TEXT NOT NULL,
    config_contract TEXT NOT NULL,
    enable_rss INTEGER NOT NULL DEFAULT 1 CHECK (enable_rss IN (0, 1)),
    enable_automatic_search INTEGER NOT NULL DEFAULT 1 CHECK (enable_automatic_search IN (0, 1)),
    enable_interactive_search INTEGER NOT NULL DEFAULT 1 CHECK (enable_interactive_search IN (0, 1)),
    priority INTEGER NOT NULL DEFAULT 25,
    download_client_id INTEGER NOT NULL DEFAULT 0,
    tags TEXT NOT NULL DEFAULT '[]',
    fields TEXT NOT NULL DEFAULT '[]',
    added TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
