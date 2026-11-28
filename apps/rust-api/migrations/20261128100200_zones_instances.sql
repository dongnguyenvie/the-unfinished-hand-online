-- Zone instances and persistent zone state (docs/specs/mmo.md §4.2, §5.4, §6; rb_mod_zones, P9).
-- Never edit this file once it is applied: a later change is a new migration.

-- Like matchmaking_matches: one live room a node runs.
CREATE TABLE zone_instances (
  id uuid PRIMARY KEY,
  zone_key text NOT NULL,                 -- 'ow:<zx>:<zz>' | 'dg:<site>:<n>' | 'rift' | 'raid:<id>' | 'boss:<id>' | 'arena:<mode>' | 'jail'
  realm smallint NOT NULL,                -- M16
  tier smallint NOT NULL,                 -- world tier (§14.1)
  channel smallint NOT NULL,              -- 1.. per (zone_key, realm, tier) ("Ashford Vale 2")
  kind smallint NOT NULL,                 -- 0 overworld, 1 dungeon, 2 raid, 3 arena, 4 jail, 5 rift, 6 boss lair
  rift_level smallint,                    -- rifts only (§14.3)
  key_affixes text[],                     -- dungeon keys and rifts (§14.2)
  server_id text NOT NULL,
  server_url text NOT NULL,
  seed bigint NOT NULL,
  owner_party uuid,                       -- dungeon/raid instances
  status smallint NOT NULL,               -- 0 live, 1 closed
  created_at timestamptz NOT NULL DEFAULT now(),
  closed_at timestamptz
);
CREATE INDEX zone_instances_live ON zone_instances (zone_key, realm, tier, channel) WHERE status = 0;

-- The few things a zone keeps across restarts (§5.4).
CREATE TABLE zone_state (
  zone_key text NOT NULL,
  key text NOT NULL,
  value jsonb NOT NULL,
  epoch bigint NOT NULL,
  seq bigint NOT NULL,
  updated_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (zone_key, key)
);
