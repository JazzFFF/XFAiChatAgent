-- Prompt → recommended character (nullable FK-ish text id)
ALTER TABLE prompts ADD COLUMN recommended_character_id TEXT;
