-- 005_attachments: file attachments for chats (P1.x B1)
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS attachments (
  id              TEXT PRIMARY KEY,
  conversation_id TEXT NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
  message_id      TEXT REFERENCES messages(id) ON DELETE SET NULL,
  file_name       TEXT NOT NULL,
  mime            TEXT,
  size_bytes      INTEGER NOT NULL DEFAULT 0,
  storage_path    TEXT NOT NULL,
  text_extract    TEXT,
  created_at      TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_attachments_conv ON attachments(conversation_id);
CREATE INDEX IF NOT EXISTS idx_attachments_msg ON attachments(message_id);
