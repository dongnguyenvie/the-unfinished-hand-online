-- PK data (docs/specs/mmo.md §4.2, §15.9; rb_mod_characters: PK data belongs to the character).
-- Never edit this file once it is applied: a later change is a new migration.

CREATE TABLE pk_kills (
  id bigserial PRIMARY KEY,
  killer uuid NOT NULL,
  victim uuid NOT NULL,
  zone_key text NOT NULL,
  lawful boolean NOT NULL,
  reason smallint NOT NULL,
  at timestamptz NOT NULL
);
CREATE INDEX pk_kills_pair ON pk_kills (killer, victim, at);
CREATE INDEX pk_kills_victim ON pk_kills (victim);

CREATE TABLE pk_vendettas (
  id uuid PRIMARY KEY,
  hunter uuid NOT NULL,
  target uuid NOT NULL,
  until timestamptz NOT NULL,
  done boolean NOT NULL DEFAULT false,
  created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX pk_vendettas_live ON pk_vendettas (hunter) WHERE done = false;

CREATE TABLE arena_ratings (
  character_id uuid NOT NULL,
  bracket smallint NOT NULL,
  rating integer NOT NULL DEFAULT 1500,
  wins integer NOT NULL DEFAULT 0,
  losses integer NOT NULL DEFAULT 0,
  PRIMARY KEY (character_id, bracket)
);
