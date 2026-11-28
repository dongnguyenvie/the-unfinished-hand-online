-- Characters and persistence (docs/specs/mmo.md §4.2, rb_mod_characters).
-- Never edit this file once it is applied: a later change is a new migration.
-- user_id is a bare uuid like every member id outside the users module (no cross-module foreign
-- key; users registry: Purge("characters")).

CREATE TABLE characters (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL,
  name text NOT NULL,
  name_key text NOT NULL,                 -- lower(NFKC(name)); unique among live characters
  class text NOT NULL,
  look jsonb NOT NULL,
  level smallint NOT NULL DEFAULT 1,
  xp bigint NOT NULL DEFAULT 0,
  gold bigint NOT NULL DEFAULT 0 CHECK (gold >= 0),
  skill_ranks jsonb NOT NULL,             -- {"strike":1,…}
  bonus_points smallint NOT NULL DEFAULT 0,
  stat_points smallint NOT NULL DEFAULT 0,
  attributes jsonb NOT NULL DEFAULT '{}', -- allocated stat points {"might":12,…} (§13.3)
  mastery_level smallint NOT NULL DEFAULT 0,
  mastery_xp bigint NOT NULL DEFAULT 0,
  mastery_board jsonb NOT NULL DEFAULT '{}',
  loadouts jsonb NOT NULL DEFAULT '[]',   -- ≤ 2 saved builds (tree, attributes, bar, gear uids)
  realm smallint NOT NULL DEFAULT 0,      -- M16: 0 eternal, n season n
  world_tier smallint NOT NULL DEFAULT 1, -- §14.1; ≤ highest unlocked (journey)
  rested_xp bigint NOT NULL DEFAULT 0,    -- §13.2
  bar jsonb NOT NULL,                     -- 6 skill ids or null
  materials jsonb NOT NULL DEFAULT '{}',
  potions smallint NOT NULL,
  potion_tier smallint NOT NULL DEFAULT 0,
  journey jsonb NOT NULL,                 -- found/known/ways/lands/boon/satchel/dungeons (string keys)
  flags bytea NOT NULL DEFAULT '\x',      -- story flags bitset, index = content flag id order (append-only list)
  tally jsonb NOT NULL,
  faction smallint,                       -- academy house, null until sorted (§11.4)
  pk_mode smallint NOT NULL DEFAULT 0,
  pk_points smallint NOT NULL DEFAULT 0,
  pk_decay_s integer NOT NULL DEFAULT 0,
  zone_key text NOT NULL DEFAULT 'ow:0:0',
  pos_x real NOT NULL,
  pos_z real NOT NULL,
  hp integer NOT NULL,
  resource integer NOT NULL,
  played_s bigint NOT NULL DEFAULT 0,
  lease_epoch bigint NOT NULL DEFAULT 0,  -- M7: bumped by every zone entry
  save_seq bigint NOT NULL DEFAULT 0,     -- last applied seq within lease_epoch
  data_version smallint NOT NULL DEFAULT 1,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz
);
CREATE UNIQUE INDEX characters_name ON characters (name_key) WHERE deleted_at IS NULL;
CREATE INDEX characters_user ON characters (user_id, realm) WHERE deleted_at IS NULL;

-- Every item that exists. uid is issued by the zone sim or the API (§8.6); the owner moves only
-- through a save (M17) or a trade commit. The slot key is deferred to the commit, so one save
-- can swap two items' slots.
CREATE TABLE items (
  uid bigint PRIMARY KEY,
  realm smallint NOT NULL,                -- M16; an item never changes realm except at season end (§14.5)
  owner_kind smallint NOT NULL,           -- 0 character, 1 account (stash), 2 market listing, 3 mail
  owner_id uuid NOT NULL,                 -- character id, user id, listing id or mail id
  place smallint NOT NULL,                -- 0 bag, 1 equip, 2 stash, 3 escrow
  slot smallint NOT NULL,                 -- bag index, equip slot index, stash tab*50+index, 0 in escrow
  base text NOT NULL,
  rarity smallint NOT NULL,
  ilvl smallint NOT NULL,
  quality smallint NOT NULL DEFAULT 0,    -- 0 normal, 1 sacred (tier III), 2 ancestral (tier IV) (§14.1)
  affixes jsonb NOT NULL,                 -- [{"id":…,"roll":0..65535,"greater":bool,"skill":…}]
  aspect jsonb,
  unique_id text,
  set_id text,
  class text,
  sockets jsonb NOT NULL DEFAULT '[]',    -- [gem id | null] × 0..3 (§13.6)
  upgrade smallint NOT NULL DEFAULT 0,    -- +0..+10 (§13.6)
  durability smallint NOT NULL,
  durability_max smallint NOT NULL,
  bound boolean NOT NULL DEFAULT false,   -- soulbound: never drops on PK death, never trades or lists
  source smallint NOT NULL,               -- 0 drop, 1 vendor, 2 quest, 3 starter, 4 pk-loot, 5 trade, 6 gm, 7 craft, 8 market
  created_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT items_place UNIQUE (owner_kind, owner_id, realm, place, slot) DEFERRABLE INITIALLY DEFERRED
);

CREATE TABLE character_quests (
  character_id uuid NOT NULL REFERENCES characters (id) ON DELETE CASCADE,
  quest text NOT NULL,
  state smallint NOT NULL,                -- 0 active, 1 done, 2 failed, 3 abandoned
  stage smallint NOT NULL DEFAULT 0,
  counters smallint[] NOT NULL DEFAULT '{}',   -- one per objective of the stage
  completions integer NOT NULL DEFAULT 0,
  available_at timestamptz,               -- repeatables: next time it may be taken
  updated_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (character_id, quest)
);

-- Append-only economy and audit trail, written by the save job from the save's ledger (§16.1).
CREATE TABLE character_ledger (
  id bigserial PRIMARY KEY,
  character_id uuid NOT NULL,
  epoch bigint NOT NULL,
  seq bigint NOT NULL,
  kind smallint NOT NULL,                 -- rb_game_ticket::mmo::LedgerKind
  amount bigint NOT NULL,
  item_uid bigint,
  ref text,
  at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX character_ledger_char ON character_ledger (character_id, at);

-- Saves refused for review (§16.3): a uid owned by someone else without a trade or PK-loot
-- entry, or a save that breaks the item rules. The admin list of flagged characters (P31).
CREATE TABLE character_flags (
  id bigserial PRIMARY KEY,
  character_id uuid NOT NULL,
  epoch bigint NOT NULL,
  seq bigint NOT NULL,
  reason text NOT NULL,                   -- foreign_item, bad_save
  detail jsonb NOT NULL,
  reviewed_at timestamptz,
  at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX character_flags_open ON character_flags (at) WHERE reviewed_at IS NULL;
CREATE INDEX character_flags_char ON character_flags (character_id);
