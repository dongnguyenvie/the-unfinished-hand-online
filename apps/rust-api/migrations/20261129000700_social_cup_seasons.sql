-- The house cup closes with each season (docs/specs/mmo.md §11.4, §14.5, P26; rb_mod_social).
-- `season.merge` writes the final standings here, resets `character_houses.points` and tags the
-- awards it counted; the live standings count only untagged awards.
-- Never edit this file once it is applied: a later change is a new migration.

CREATE TABLE house_cup_seasons (
  season smallint NOT NULL,
  house smallint NOT NULL,
  points bigint NOT NULL,
  members bigint NOT NULL,                -- sorted characters of the house at the close
  rank smallint NOT NULL,                 -- 1 = the winner
  at timestamptz NOT NULL,
  PRIMARY KEY (season, house)
);

ALTER TABLE house_cup_awards ADD COLUMN season smallint;  -- set when its season closed
