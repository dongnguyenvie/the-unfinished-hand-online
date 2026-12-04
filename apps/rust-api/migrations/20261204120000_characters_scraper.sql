-- Scrapers (spec §11.9): a wanderer (rb_bin_wanderers) of the hostile faction. Set by
-- `POST /v1/internal/wanderers/characters/{id}/setup` together with `wanderer`, in one UPDATE:
-- a later setup without it makes the character a plain wanderer again.
-- Additive: to undo, `ALTER TABLE characters DROP CONSTRAINT characters_scraper_wanderer; ALTER TABLE characters DROP COLUMN scraper;`.
-- Never edit this file once it is applied: a later change is a new migration.

ALTER TABLE characters ADD COLUMN scraper boolean NOT NULL DEFAULT false;

ALTER TABLE characters
    ADD CONSTRAINT characters_scraper_wanderer CHECK (NOT scraper OR wanderer);
