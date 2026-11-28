-- Rested xp and meditation bookkeeping (docs/specs/mmo.md §13.1, §13.2, rb_mod_characters).
-- Never edit this file once it is applied: a later change is a new migration.
ALTER TABLE characters
  ADD COLUMN rest jsonb NOT NULL DEFAULT '{}'; -- {"saved_unix_ms","meditation_day","meditation_s"}
