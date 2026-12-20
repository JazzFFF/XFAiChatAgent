-- 007: conversation plugin overrides + plugin.kind for custom imports
PRAGMA foreign_keys = ON;

ALTER TABLE plugins ADD COLUMN kind TEXT;

UPDATE plugins SET kind = id WHERE kind IS NULL OR TRIM(kind) = '';

CREATE TABLE IF NOT EXISTS conversation_plugins (
  conversation_id TEXT NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
  plugin_id       TEXT NOT NULL REFERENCES plugins(id) ON DELETE CASCADE,
  enabled         INTEGER NOT NULL,
  PRIMARY KEY (conversation_id, plugin_id)
);

CREATE INDEX IF NOT EXISTS idx_conversation_plugins_conv
  ON conversation_plugins(conversation_id);
