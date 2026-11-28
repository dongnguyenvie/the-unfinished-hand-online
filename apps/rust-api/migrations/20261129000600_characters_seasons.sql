-- Seasons (docs/specs/mmo.md §14.5, P26; rb_mod_characters). Job `season.merge` keeps `seasons`
-- in step with content/seasons.json (id = number, name = content key), freezes the season's
-- ladders and mails their rewards (`frozen_at`), moves its characters to the eternal realm, then
-- closes the house cup and sets `merged_at`.
-- Never edit this file once it is applied: a later change is a new migration.

ALTER TABLE seasons ADD COLUMN frozen_at timestamptz;   -- ladders frozen, ladder rewards mailed

-- One row per reward granted, so each is mailed once whatever runs the job twice.
CREATE TABLE season_rewards (
  season smallint NOT NULL,
  reward text NOT NULL,                   -- 'journey:<goal>', 'ladder:<board>', 'cup'
  character_id uuid NOT NULL REFERENCES characters (id) ON DELETE CASCADE,
  rank integer,                           -- the ladder rank (from 1); null otherwise
  mail_id uuid NOT NULL,
  at timestamptz NOT NULL,
  PRIMARY KEY (season, reward, character_id)
);
CREATE INDEX season_rewards_character ON season_rewards (character_id);
