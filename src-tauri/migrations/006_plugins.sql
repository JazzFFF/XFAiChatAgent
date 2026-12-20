-- 006_plugins: built-in / user plugin registry (P1.x C)
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS plugins (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL,
  enabled     INTEGER NOT NULL DEFAULT 0,
  config_json TEXT,
  source      TEXT NOT NULL DEFAULT 'builtin',
  created_at  TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_plugins_enabled ON plugins(enabled);
