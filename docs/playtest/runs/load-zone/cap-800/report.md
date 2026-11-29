# Zone load run `cap-800`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 800 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 98.6 s of setup. 800/800 bots ready, 14 zone instances (at most 3 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 800 |
| ready | 800 |
| zoneRooms | 14 |
| roomsPerShardMax | 3 |
| zoneStepP99Us | `{"shard":2,"median":128,"worst":177}` |
| publishP99Us | `{"shard":2,"median":680,"worst":1089}` |
| latenessP99Us | `{"shard":4,"median":3,"worst":4823}` |
| workCores | 0.123 |
| shardBusyPctMax | 2.5 |
| egressKbS | 5019.8 |
| ingressKbS | 1067.6 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 25980 |
| savesPerS | 26.5 |
| transfers | `{"done":791,"failed":1,"measured":115}` |
| transferMs | `{"count":115,"max":88.58,"p50":48.13,"p90":70.66,"p99":82.94}` |
| disconnects | 0 |
| corrections | 1465 |
| pgCommitsPerS | 13.1 |
| pgActiveMsPerCommit | 1.158 |
| pgCommitMs | `{"mean":0.001,"max":0}` |
| pgStatementMsMean | 0.046 |
| redisCmdPerS | 507.5 |
| redisUsecPerCall | 14.3 |
| redisP99Usec | 288.767 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 57 | 62 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 94 | 137 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 62 | 82 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 98 | 119 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 83 | 96 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 128 | 177 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 56 | 67 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 80 | 137 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 35 | 38 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 86 | 113 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 45 | 57 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 88 | 149 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 2 | 12 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 2 | 12 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 1 | 4823 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 1 | 4823 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 1 | 3 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1 | 3 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 2689 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 2689 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 3 | 20 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 3 | 20 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 3 | 11 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 3 | 11 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 363 | 427 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 552 | 621 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 576 | 835 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 576 | 835 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 321 | 468 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 627 | 702 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 644 | 741 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 644 | 741 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 471 | 510 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 659 | 708 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 680 | 1089 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 680 | 1089 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 414 | 527 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 450 | 600 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 477 | 616 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 477 | 616 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 190 | 226 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 576 | 662 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 602 | 690 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 602 | 690 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 205 | 254 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 535 | 610 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 565 | 794 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 565 | 794 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 22334.13 |
| `game_busy_us_total{shard="1"}` | 20821.59 |
| `game_busy_us_total{shard="2"}` | 25007.37 |
| `game_busy_us_total{shard="3"}` | 19881.17 |
| `game_busy_us_total{shard="4"}` | 18569.98 |
| `game_busy_us_total{shard="5"}` | 16429.48 |
| `game_bytes_out_total{shard="0"}` | 685998.48 |
| `game_bytes_out_total{shard="1"}` | 984752.25 |
| `game_bytes_out_total{shard="2"}` | 877798.44 |
| `game_bytes_out_total{shard="3"}` | 953294.1 |
| `game_bytes_out_total{shard="4"}` | 893402.35 |
| `game_bytes_out_total{shard="5"}` | 745069.15 |
| `game_frames_total{shard="0"}` | 4715.04 |
| `game_frames_total{shard="1"}` | 4749.89 |
| `game_frames_total{shard="2"}` | 5620.17 |
| `game_frames_total{shard="3"}` | 4964.87 |
| `game_frames_total{shard="4"}` | 4642.78 |
| `game_frames_total{shard="5"}` | 4206.82 |
| `game_input_late_total{shard="0"}` | 2457.79 |
| `game_input_late_total{shard="1"}` | 2415.84 |
| `game_input_late_total{shard="2"}` | 3246.7 |
| `game_input_late_total{shard="3"}` | 2085.98 |
| `game_input_late_total{shard="4"}` | 1770.24 |
| `game_input_late_total{shard="5"}` | 1610.21 |
| `game_input_missing_total{shard="0"}` | 2241.75 |
| `game_input_missing_total{shard="1"}` | 2203.32 |
| `game_input_missing_total{shard="2"}` | 2958.58 |
| `game_input_missing_total{shard="3"}` | 1904.54 |
| `game_input_missing_total{shard="4"}` | 1615.02 |
| `game_input_missing_total{shard="5"}` | 1469.98 |
| `game_ticks_total{shard="0"}` | 59.5 |
| `game_ticks_total{shard="1"}` | 40 |
| `game_ticks_total{shard="2"}` | 39.67 |
| `game_ticks_total{shard="3"}` | 40 |
| `game_ticks_total{shard="4"}` | 59.5 |
| `game_ticks_total{shard="5"}` | 39.67 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 1.31 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 0.89 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 1.31 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 3.2 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 0.76 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 0.8 |
| `zone_saves_total{shard="0"}` | 4.9 |
| `zone_saves_total{shard="1"}` | 4.32 |
| `zone_saves_total{shard="2"}` | 5.27 |
| `zone_saves_total{shard="3"}` | 4.39 |
| `zone_saves_total{shard="4"}` | 3.96 |
| `zone_saves_total{shard="5"}` | 3.7 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 6491 B/s, up 1366 B/s per client; 20 deltas/s, 325 B per delta
- rtt ms {"count":378835,"max":230.4,"p50":0.06,"p90":0.1,"p99":0.14}; delta gap ms {"count":1919821,"max":56.32,"p50":50.18,"p90":50.18,"p99":50.43}
- transfers {"done":791,"failed":1,"measured":115}, ms {"count":115,"max":88.58,"p50":48.13,"p90":70.66,"p99":82.94}
- actions {"casts":37699,"invalid":3751,"ok":76925,"rate_limited":0,"sent":80859,"spawn_requests":180,"unsupported":0}; chat {"received":113926,"sent":3154}; market {"browses":431,"ok":0,"refused":0,"sent":0}
- client {"corrections":1465,"decode_errors":1,"max_entities_in_view":229,"resyncs":1}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 175.5 / 182.6 | 176.5 | 413.2 / 541.4 |
| api | 0.2 / 2 | 0.7 | 36.8 / 48.2 |
| loadbot | 85.5 / 168.8 | 98.5 | 550.2 / 846.4 |
| postgres | 5.8 / 7.8 | - | 142.9 / 144.6 |
| redis | 4 / 4.6 | - | 28 / 31.5 |

## Redis and Postgres

- Redis 507.5 ops/s, in 159.5 KB/s, out 64.3 KB/s, used 24.1 MB
  - `psetex` 174.1/s, 4.5 µs a call, p50 3.007 / p99 27.007 µs
  - `del` 49.9/s, 5.9 µs a call, p50 4.015 / p99 46.079 µs
  - `get` 46.9/s, 5.7 µs a call, p50 5.023 / p99 44.031 µs
  - `evalsha` 45.4/s, 89.8 µs a call, p50 78.335 / p99 288.767 µs
  - `set` 28.7/s, 10.2 µs a call, p50 10.047 / p99 50.175 µs
  - `rpush` 28.1/s, 7.5 µs a call, p50 6.015 / p99 56.063 µs
  - `hsetnx` 28.1/s, 16.6 µs a call, p50 13.055 / p99 77.311 µs
  - `lpush` 28.1/s, 4.7 µs a call, p50 4.015 / p99 17.023 µs
- Postgres 13.1 commits/s, rows/s {"inserted":27.9,"updated":33.9,"deleted":1.4,"fetched":280.9}; statements 13960 (645 ms), COMMIT mean 0.001 ms, max 0.0 ms
  - 140 × 0.92 ms (max 3.98, total 128.8): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 646 × 0.13 ms (max 1.38, total 84.2): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 646 × 0.126 ms (max 1.17, total 81.6): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 646 × 0.1 ms (max 0.75, total 64.6): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 964 × 0.056 ms (max 0.73, total 54.4): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 509 × 0.066 ms (max 0.55, total 33.8): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 381 × 0.081 ms (max 0.58, total 30.9): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 646 × 0.037 ms (max 0.71, total 23.6): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 646 × 0.029 ms (max 0.47, total 18.8): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
  - 1872 × 0.01 ms (max 0.26, total 18.5): `SELECT 1 FROM ONLY "public"."characters" x WHERE "id" OPERATOR(pg_catalog.=) $1 FOR KEY SH`
- Tables (rows in the window):
  - `character_quests`: ins 1872, upd 1488, del 0, seq 0, idx 3476
  - `items`: ins 156, upd 1149, del 156, seq 0, idx 4130
  - `characters`: ins 0, upd 760, del 0, seq 0, idx 4582
  - `chat_log`: ins 723, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 78, upd 429, del 0, seq 0, idx 507
  - `character_ledger`: ins 488, upd 0, del 0, seq 0, idx 0
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 1
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 98
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 116
  - `users`: ins 0, upd 0, del 0, seq 0, idx 98
  - `zone_instances`: ins 0, upd 0, del 0, seq 0, idx 116
  - `mail`: ins 0, upd 0, del 0, seq 0, idx 116
