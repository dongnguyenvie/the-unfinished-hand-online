-- Anonymous performance reports of real players (issue #172, docs/specs/server.md §5.12, rb_mod_perf).
-- Never edit this file once it is applied: a later change is a new migration.
--
-- One row per play session: the client sends a cumulative report after 3 minutes of play and again
-- on leave, and the newest replaces the older. No account, character, email or IP: the session id
-- is random per page load. Kept 30 days (the perf.prune job).
CREATE TABLE perf_reports (
  session_id uuid PRIMARY KEY,
  first_at timestamptz NOT NULL,
  received_at timestamptz NOT NULL,
  reports integer NOT NULL DEFAULT 1,
  play_seconds integer NOT NULL,
  frames integer NOT NULL,
  fps_avg real NOT NULL,
  fps_p5 real NOT NULL,
  frame_p50_ms real NOT NULL,
  frame_p95_ms real NOT NULL,
  frame_p99_ms real NOT NULL,
  hitch50_per_min real NOT NULL,
  hitch100_per_min real NOT NULL,
  -- cause -> count from the client's hitch log, when it has one.
  hitch_causes jsonb,
  graphics text NOT NULL,
  frame_cap smallint NOT NULL,
  auto_scale real NOT NULL,
  gpu text NOT NULL,
  gpu_vendor text NOT NULL,
  browser text NOT NULL,
  browser_major smallint NOT NULL,
  os text NOT NULL,
  touch boolean NOT NULL,
  screen_w smallint NOT NULL,
  screen_h smallint NOT NULL,
  dpr real NOT NULL,
  first_load_ms integer,
  sign_in_ms integer,
  zone text NOT NULL
);
CREATE INDEX perf_reports_received_at ON perf_reports (received_at);
