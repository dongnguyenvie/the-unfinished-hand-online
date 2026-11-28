-- House wars (docs/specs/mmo.md §15.7, P28; rb_mod_zones). Who holds a territory is the
-- `zone_state` row with key 'territory' (written only by the settlement of a war).
-- Never edit this file once it is applied: a later change is a new migration.

-- One weekly war on one territory.
CREATE TABLE territory_wars (
  zone_key text NOT NULL,
  realm smallint NOT NULL,
  war bigint NOT NULL,                    -- its start minute (unix ms / 60000), the same on every channel
  event text NOT NULL,                    -- content event key
  cup_points bigint NOT NULL,             -- house cup points of the winner
  ends_at timestamptz NOT NULL,
  settled_at timestamptz,
  winner smallint,                        -- the holder after settlement; null: unheld
  PRIMARY KEY (zone_key, realm, war)
);
CREATE INDEX territory_wars_due ON territory_wars (ends_at) WHERE settled_at IS NULL;

-- The totals of each room (channel) of a war; a later report of a room replaces its earlier one.
CREATE TABLE territory_war_scores (
  zone_key text NOT NULL,
  realm smallint NOT NULL,
  war bigint NOT NULL,
  instance uuid NOT NULL,
  seq bigint NOT NULL,
  sepia bigint NOT NULL CHECK (sepia >= 0),
  graphite bigint NOT NULL CHECK (graphite >= 0),
  chalk bigint NOT NULL CHECK (chalk >= 0),
  updated_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (zone_key, realm, war, instance),
  FOREIGN KEY (zone_key, realm, war) REFERENCES territory_wars (zone_key, realm, war) ON DELETE CASCADE
);
