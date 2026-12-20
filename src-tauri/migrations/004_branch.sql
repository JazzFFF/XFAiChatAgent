-- 004_branch: conversation active leaf + message parent index (P1.x A1)
PRAGMA foreign_keys = ON;

ALTER TABLE conversations ADD COLUMN active_leaf_id TEXT;

CREATE INDEX IF NOT EXISTS idx_messages_parent
  ON messages(conversation_id, parent_id);
