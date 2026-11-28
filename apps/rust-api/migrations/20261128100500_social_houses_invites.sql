-- Party/guild invites and academy house state (docs/specs/mmo.md §11, rb_mod_social, P13).
-- Never edit this file once it is applied: a later change is a new migration.

CREATE TABLE party_invites (
  id uuid PRIMARY KEY,
  party_id uuid NOT NULL REFERENCES parties (id) ON DELETE CASCADE,
  inviter uuid NOT NULL,
  target_character uuid NOT NULL,
  expires_at timestamptz NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX party_invites_target ON party_invites (target_character);

CREATE TABLE guild_invites (
  id uuid PRIMARY KEY,
  guild_id uuid NOT NULL REFERENCES guilds (id) ON DELETE CASCADE,
  inviter uuid NOT NULL,
  target_character uuid NOT NULL,
  expires_at timestamptz NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX guild_invites_target ON guild_invites (target_character);

-- Academy house membership, reputation, and season change tracking (§11.4, §20.2).
-- house: 0 sepia, 1 graphite, 2 chalk.
CREATE TABLE character_houses (
  character_id uuid PRIMARY KEY,
  house smallint NOT NULL,
  reputation integer NOT NULL DEFAULT 0,
  points bigint NOT NULL DEFAULT 0,
  changed_season smallint,
  sorted_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX character_houses_house ON character_houses (house);
