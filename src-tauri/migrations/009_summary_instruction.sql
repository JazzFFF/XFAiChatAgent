-- 009: per-conversation summary focus instruction (user-guided summarize)
PRAGMA foreign_keys = ON;

ALTER TABLE conversations ADD COLUMN summary_instruction TEXT;
