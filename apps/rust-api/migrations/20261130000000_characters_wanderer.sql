-- Wanderers (issue 116, docs/decisions.md): characters played by the rb_bin_wanderers service so a
-- quiet world does not feel empty. The flag is server-only: no API response the web client reads
-- carries it. Ladders, season standings, the market, mail and trades leave these characters out,
-- and the service wipes and remakes them every few days.
-- Additive: to undo, `DROP INDEX characters_recent; ALTER TABLE characters DROP COLUMN wanderer;`.
-- Never edit this file once it is applied: a later change is a new migration.

ALTER TABLE characters ADD COLUMN wanderer boolean NOT NULL DEFAULT false;

-- The wanderers' demand read: real characters that saved or entered in the last minutes.
CREATE INDEX characters_recent ON characters (updated_at) WHERE deleted_at IS NULL AND NOT wanderer;
