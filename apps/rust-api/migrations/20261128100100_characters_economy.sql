-- Mail, market, seasons, ladders (docs/specs/mmo.md §4.2, §13.7, §14.5, §14.6; rb_mod_characters).
-- Never edit this file once it is applied: a later change is a new migration.

CREATE TABLE mail (
  id uuid PRIMARY KEY,
  realm smallint NOT NULL,
  character_id uuid NOT NULL,             -- recipient
  kind smallint NOT NULL,                 -- 0 market sale, 1 market purchase, 2 market return, 3 refund, 4 season, 5 gm, 6 event reward
  gold bigint NOT NULL DEFAULT 0 CHECK (gold >= 0),   -- items of this mail: items.owner_kind = 3, owner_id = mail.id
  ref text,                               -- listing id, event id …
  claimed_epoch bigint,                   -- set by the save that takes it (M17)
  claimed_seq bigint,
  claimed_at timestamptz,
  expires_at timestamptz NOT NULL,        -- 30 days, then the worker returns it (sales) or deletes it
  created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX mail_open ON mail (character_id) WHERE claimed_at IS NULL;

CREATE TABLE market_listings (
  id uuid PRIMARY KEY,                    -- chosen by the sim (uid space), so the save is idempotent
  realm smallint NOT NULL,
  seller uuid NOT NULL,                   -- character id
  item_uid bigint NOT NULL UNIQUE,        -- items row with owner_kind 2, owner_id = id
  price bigint NOT NULL CHECK (price > 0),
  fee bigint NOT NULL,                    -- listing fee taken at listing (sink, kept on cancel)
  -- search columns copied from the item at listing time
  base text NOT NULL,
  slot_kind smallint NOT NULL,
  rarity smallint NOT NULL,
  ilvl smallint NOT NULL,
  class text,
  power integer NOT NULL,
  affix_ids text[] NOT NULL,
  status smallint NOT NULL DEFAULT 0,     -- 0 open, 1 sold, 2 cancelled, 3 expired
  buyer uuid,
  sold_at timestamptz,
  expires_at timestamptz NOT NULL,        -- 48 h
  created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX market_search ON market_listings (realm, slot_kind, rarity, ilvl) WHERE status = 0;
CREATE INDEX market_affix ON market_listings USING gin (affix_ids) WHERE status = 0;
CREATE INDEX market_seller ON market_listings (seller) WHERE status = 0;

CREATE TABLE seasons (
  id smallint PRIMARY KEY,
  name text NOT NULL,
  theme text NOT NULL,                    -- content mechanic id
  starts_at timestamptz NOT NULL,
  ends_at timestamptz NOT NULL,
  merged_at timestamptz
);

-- §14.6; one best row per (board, character).
CREATE TABLE ladder_entries (
  realm smallint NOT NULL,
  board smallint NOT NULL,                -- 0 level race, 1 rift solo per class, 2 rift party, 3 arena, 4 house cup, 5 mastery
  class text,
  character_id uuid NOT NULL,
  score bigint NOT NULL,
  time_ms integer,
  detail jsonb NOT NULL,
  at timestamptz NOT NULL,
  PRIMARY KEY (realm, board, character_id)
);
CREATE INDEX ladder_top ON ladder_entries (realm, board, class, score DESC, time_ms);

CREATE TABLE rift_runs (
  id uuid PRIMARY KEY,
  realm smallint NOT NULL,
  instance uuid NOT NULL,
  level smallint NOT NULL,
  members uuid[] NOT NULL,
  classes text[] NOT NULL,
  time_ms integer NOT NULL,
  success boolean NOT NULL,
  at timestamptz NOT NULL
);

-- Worker rollup of character_ledger, for the sink dashboard (§13.8).
CREATE TABLE economy_daily (
  day date NOT NULL,
  realm smallint NOT NULL,
  kind smallint NOT NULL,
  reason text NOT NULL,
  gold_in bigint NOT NULL,
  gold_out bigint NOT NULL,
  items integer NOT NULL,
  PRIMARY KEY (day, realm, kind, reason)
);
