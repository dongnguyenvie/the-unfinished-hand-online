# Zone load run `cap2-400`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 400 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 30.2 s of setup. 400/400 bots ready, 11 zone instances (at most 3 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 400 |
| ready | 400 |
| zoneRooms | 11 |
| roomsPerShardMax | 3 |
| zoneStepP99Us | `{"shard":1,"median":100,"worst":270}` |
| publishP99Us | `{"shard":1,"median":715,"worst":1086}` |
| latenessP99Us | `{"shard":0,"median":3,"worst":5075}` |
| workCores | 0.068 |
| shardBusyPctMax | 3.8 |
| egressKbS | 3117 |
| ingressKbS | 149.8 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 2.6 |
| savesPerS | 13.3 |
| transfers | `{"done":368,"failed":0,"measured":64}` |
| transferMs | `{"count":64,"max":78.85,"p10":28.42,"p50":59.65,"p90":71.68,"p99":78.85}` |
| disconnects | 0 |
| corrections | 8335 |
| pgCommitsPerS | 13.6 |
| pgActiveMsPerCommit | 1.234 |
| pgCommitMs | `{"mean":0.001,"max":0}` |
| pgStatementMsMean | 0.047 |
| redisCmdPerS | 301.6 |
| redisUsecPerCall | 15.94 |
| redisP99Usec | 362.495 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 13 | 17 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 66 | 88 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 67 | 80 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 100 | 270 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 48 | 53 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 60 | 181 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 41 | 45 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 52 | 67 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 31 | 34 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 43 | 99 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 34 | 41 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 46 | 65 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 3 | 9 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 3 | 9 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 2 | 312 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 2 | 312 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 1 | 3 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1 | 3 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 3 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 3 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 1 | 5075 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 1 | 5075 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 1 | 27 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 1 | 27 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 13 | 15 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 276 | 339 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 298 | 367 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 298 | 367 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 594 | 664 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 687 | 781 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 715 | 1086 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 715 | 1086 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 214 | 227 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 225 | 239 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 231 | 338 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 231 | 338 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 148 | 170 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 157 | 177 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 164 | 287 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 164 | 287 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 178 | 188 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 190 | 200 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 198 | 304 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 198 | 304 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 219 | 279 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 227 | 290 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 238 | 304 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 238 | 304 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 7584.22 |
| `game_busy_us_total{shard="1"}` | 38077.79 |
| `game_busy_us_total{shard="2"}` | 5258.6 |
| `game_busy_us_total{shard="3"}` | 3837.66 |
| `game_busy_us_total{shard="4"}` | 8417.7 |
| `game_busy_us_total{shard="5"}` | 5086.37 |
| `game_bytes_out_total{shard="0"}` | 253555.47 |
| `game_bytes_out_total{shard="1"}` | 2112427.15 |
| `game_bytes_out_total{shard="2"}` | 151619.38 |
| `game_bytes_out_total{shard="3"}` | 103753.36 |
| `game_bytes_out_total{shard="4"}` | 355129.02 |
| `game_bytes_out_total{shard="5"}` | 215346.13 |
| `game_frames_total{shard="0"}` | 1413.25 |
| `game_frames_total{shard="1"}` | 9109.16 |
| `game_frames_total{shard="2"}` | 1030.89 |
| `game_frames_total{shard="3"}` | 636.54 |
| `game_frames_total{shard="4"}` | 1910 |
| `game_frames_total{shard="5"}` | 1235.49 |
| `game_input_late_total{shard="1"}` | 0.05 |
| `game_input_late_total{shard="2"}` | 0.25 |
| `game_input_late_total{shard="3"}` | 0.2 |
| `game_input_late_total{shard="5"}` | 0.01 |
| `game_input_missing_total{shard="0"}` | 0.22 |
| `game_input_missing_total{shard="1"}` | 0.82 |
| `game_input_missing_total{shard="2"}` | 0.25 |
| `game_input_missing_total{shard="3"}` | 0.2 |
| `game_input_missing_total{shard="5"}` | 0.61 |
| `game_ticks_total{shard="0"}` | 59.5 |
| `game_ticks_total{shard="1"}` | 59.5 |
| `game_ticks_total{shard="2"}` | 19.83 |
| `game_ticks_total{shard="3"}` | 19.83 |
| `game_ticks_total{shard="4"}` | 39.67 |
| `game_ticks_total{shard="5"}` | 19.83 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 0.66 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 4.07 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 0.27 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 0.3 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 0.02 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 0.03 |
| `zone_saves_total{shard="0"}` | 1.46 |
| `zone_saves_total{shard="1"}` | 6.84 |
| `zone_saves_total{shard="2"}` | 1.07 |
| `zone_saves_total{shard="3"}` | 0.82 |
| `zone_saves_total{shard="4"}` | 1.93 |
| `zone_saves_total{shard="5"}` | 1.22 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 8072 B/s, up 384 B/s per client; 20 deltas/s, 404 B per delta
- rtt ms {"count":188372,"max":0.36,"p10":0.05,"p50":0.06,"p90":0.1,"p99":0.13}; delta gap ms {"count":959862,"max":55.3,"p10":50.18,"p50":50.18,"p90":50.18,"p99":50.18}
- transfers {"done":368,"failed":0,"measured":64}, ms {"count":64,"max":78.85,"p10":28.42,"p50":59.65,"p90":71.68,"p99":78.85}
- actions {"casts":19943,"invalid":810,"ok":33346,"rate_limited":0,"sent":34189,"spawn_requests":3,"unsupported":0}; chat {"received":33083,"sent":1584}; market {"browses":50,"ok":51,"refused":0,"sent":51}
- client {"corrections":8335,"decode_errors":0,"max_entities_in_view":198,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 125.4 / 131.6 | 128.2 | 396.1 / 397.5 |
| api | 0.3 / 1.2 | 0.6 | 48 / 48.5 |
| loadbot | 39.2 / 41.2 | 40.2 | 473.6 / 476.9 |
| postgres | 5.6 / 10.2 | - | 137.2 / 141.4 |
| redis | 3.3 / 4.7 | - | 15.7 / 18.2 |

## Redis and Postgres

- Redis 301.7 ops/s, in 99.8 KB/s, out 61.4 KB/s, used 11.7 MB
  - `psetex` 89.5/s, 4.1 µs a call, p50 3.007 / p99 23.039 µs
  - `del` 35.5/s, 6.7 µs a call, p50 5.023 / p99 53.247 µs
  - `evalsha` 29.2/s, 95.3 µs a call, p50 77.311 / p99 362.495 µs
  - `get` 22/s, 6.5 µs a call, p50 5.023 / p99 51.199 µs
  - `set` 15.5/s, 11.7 µs a call, p50 10.047 / p99 60.159 µs
  - `rpush` 15/s, 8.1 µs a call, p50 6.015 / p99 27.007 µs
  - `lpush` 15/s, 5.4 µs a call, p50 4.015 / p99 16.063 µs
  - `hsetnx` 15/s, 19.5 µs a call, p50 16.063 / p99 85.503 µs
- Postgres 13.6 commits/s, rows/s {"inserted":35.3,"updated":46.8,"deleted":1.6,"fetched":339.5}; statements 15395 (719 ms), COMMIT mean 0.001 ms, max 0.0 ms
  - 209 × 0.762 ms (max 2.98, total 159.4): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 792 × 0.126 ms (max 1.08, total 100.1): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 792 × 0.109 ms (max 0.56, total 86.1): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 792 × 0.101 ms (max 4.39, total 80.3): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 989 × 0.063 ms (max 2.56, total 62.5): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 564 × 0.065 ms (max 0.61, total 36.7): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 413 × 0.082 ms (max 2.07, total 34): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 792 × 0.039 ms (max 0.37, total 30.8): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 792 × 0.026 ms (max 0.32, total 20.3): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
  - 2357 × 0.009 ms (max 0.25, total 20.1): `SELECT 1 FROM ONLY "public"."characters" x WHERE "id" OPERATOR(pg_catalog.=) $1 FOR KEY SH`
- Tables (rows in the window):
  - `character_quests`: ins 2357, upd 2665, del 0, seq 0, idx 5086
  - `items`: ins 207, upd 1398, del 192, seq 0, idx 5032
  - `chat_log`: ins 871, upd 0, del 0, seq 0, idx 0
  - `characters`: ins 0, upd 856, del 0, seq 0, idx 5284
  - `character_hourly`: ins 98, upd 466, del 0, seq 0, idx 564
  - `character_ledger`: ins 462, upd 0, del 0, seq 0, idx 0
  - `market_listings`: ins 15, upd 5, del 0, seq 0, idx 125
  - `mail`: ins 17, upd 0, del 0, seq 0, idx 83
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 3
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 44
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 64
  - `users`: ins 0, upd 0, del 0, seq 0, idx 44
