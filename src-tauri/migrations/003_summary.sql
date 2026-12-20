-- 003_summary: conversation summary text (P1.0)
PRAGMA foreign_keys = ON;

ALTER TABLE conversations ADD COLUMN summary TEXT;
