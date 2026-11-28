-- House cup points no single character earned (docs/specs/mmo.md §11.4, §15.7, P28;
-- rb_mod_social): a won war. `source` makes an award idempotent.
-- Never edit this file once it is applied: a later change is a new migration.
CREATE TABLE house_cup_awards (
  source text PRIMARY KEY,                -- 'war:<zone_key>:<realm>:<war>'
  house smallint NOT NULL,
  points bigint NOT NULL CHECK (points >= 0),
  at timestamptz NOT NULL
);
