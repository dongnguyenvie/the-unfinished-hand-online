-- Parties, guilds, chat archive, reports, sanctions (docs/specs/mmo.md §4.2, §11; rb_mod_social, P13).
-- Never edit this file once it is applied: a later change is a new migration.
-- Member and character ids are bare uuids (no cross-module foreign key).

CREATE TABLE parties (
  id uuid PRIMARY KEY,
  leader uuid NOT NULL,
  kind smallint NOT NULL,                 -- 0 party, 1 raid
  loot_rule smallint NOT NULL DEFAULT 0,
  version integer NOT NULL DEFAULT 0,
  created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE party_members (
  party_id uuid NOT NULL REFERENCES parties (id) ON DELETE CASCADE,
  character_id uuid NOT NULL UNIQUE,
  slot smallint NOT NULL,
  joined_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (party_id, character_id)
);

CREATE TABLE guilds (
  id uuid PRIMARY KEY,
  name text NOT NULL,
  name_key text NOT NULL UNIQUE,
  tag text NOT NULL,
  faction smallint,
  leader uuid NOT NULL,
  version integer NOT NULL DEFAULT 0,
  created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE guild_members (
  guild_id uuid NOT NULL REFERENCES guilds (id) ON DELETE CASCADE,
  character_id uuid NOT NULL UNIQUE,
  rank smallint NOT NULL,
  joined_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (guild_id, character_id)
);

-- Kept 14 days (worker schedule), for reports.
CREATE TABLE chat_log (
  id bigserial PRIMARY KEY,
  channel smallint NOT NULL,
  scope text NOT NULL,
  from_character uuid NOT NULL,
  text text NOT NULL,
  at timestamptz NOT NULL
);
CREATE INDEX chat_log_at ON chat_log (at);

CREATE TABLE social_reports (
  id uuid PRIMARY KEY,
  reporter uuid NOT NULL,
  target_character uuid NOT NULL,
  reason smallint NOT NULL,
  chat_ids bigint[] NOT NULL DEFAULT '{}',
  status smallint NOT NULL DEFAULT 0,
  created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE social_sanctions (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL,
  kind smallint NOT NULL,                 -- 0 mute, 1 ban
  until timestamptz,
  reason text NOT NULL,
  by_admin uuid NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX social_sanctions_user ON social_sanctions (user_id);
