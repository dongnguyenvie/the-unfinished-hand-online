-- Anti-cheat (mmo.md §16.4, P31): what each character gained per hour, summed by apply_save and
-- checked once the hour is over by job characters.hourly-review. Rows live 30 days.
CREATE TABLE character_hourly (
  character_id uuid NOT NULL,
  hour timestamptz NOT NULL,              -- the start of the hour (UTC)
  level smallint NOT NULL,                -- the highest level the hour's saves carried
  xp bigint NOT NULL,                     -- character and mastery xp (a lower bound across level ups)
  levels bigint NOT NULL,
  gold bigint NOT NULL,                   -- without mail claims and trades
  items bigint NOT NULL,                  -- item rows that did not exist before
  kills bigint NOT NULL,
  pvp_kills bigint NOT NULL,
  trade_gold bigint NOT NULL,             -- gold received in trades
  checked boolean NOT NULL DEFAULT false,
  PRIMARY KEY (character_id, hour)
);
CREATE INDEX character_hourly_unchecked ON character_hourly (hour) WHERE NOT checked;
CREATE INDEX character_hourly_hour ON character_hourly (hour);
-- The kill-trading check reads the last day's kills.
CREATE INDEX pk_kills_at ON pk_kills (at);
