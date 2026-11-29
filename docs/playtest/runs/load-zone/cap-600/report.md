# Zone load run `cap-600`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 600 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 68.8 s of setup. 600/600 bots ready, 11 zone instances (at most 2 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 600 |
| ready | 600 |
| zoneRooms | 11 |
| roomsPerShardMax | 2 |
| zoneStepP99Us | `{"shard":1,"median":119,"worst":178}` |
| publishP99Us | `{"shard":2,"median":739,"worst":1305}` |
| latenessP99Us | `{"shard":1,"median":3,"worst":8423}` |
| workCores | 0.098 |
| shardBusyPctMax | 2.9 |
| egressKbS | 4183.4 |
| ingressKbS | 681.5 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 15601.6 |
| savesPerS | 19.8 |
| transfers | `{"done":573,"failed":0,"measured":86}` |
| transferMs | `{"count":86,"max":77.82,"p50":51.71,"p90":70.14,"p99":77.82}` |
| disconnects | 0 |
| corrections | 1759 |
| pgCommitsPerS | 13.1 |
| pgActiveMsPerCommit | 1.271 |
| pgCommitMs | `{"mean":0.001,"max":0}` |
| pgStatementMsMean | 0.046 |
| redisCmdPerS | 400.3 |
| redisUsecPerCall | 15.7 |
| redisP99Usec | 323.583 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 59 | 73 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 93 | 133 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 80 | 87 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 119 | 151 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 42 | 72 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 103 | 178 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 20 | 30 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 76 | 176 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 37 | 55 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 51 | 96 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 51 | 61 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 72 | 114 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 1 | 5 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 1 | 5 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 3 | 8423 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 3 | 8423 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 2 | 110 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 2 | 110 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 6439 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 6439 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 1 | 3 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 1 | 3 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 1 | 16 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 1 | 16 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 390 | 420 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 456 | 539 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 476 | 672 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 476 | 672 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 632 | 696 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 701 | 784 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 719 | 799 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 719 | 799 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 129 | 193 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 713 | 784 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 739 | 1305 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 739 | 1305 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 18 | 27 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 364 | 420 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 383 | 669 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 383 | 669 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 188 | 217 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 196 | 232 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 204 | 261 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 204 | 261 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 413 | 479 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 446 | 507 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 462 | 735 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 462 | 735 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 18985.19 |
| `game_busy_us_total{shard="1"}` | 28562.02 |
| `game_busy_us_total{shard="2"}` | 18243.58 |
| `game_busy_us_total{shard="3"}` | 8992.03 |
| `game_busy_us_total{shard="4"}` | 4558.73 |
| `game_busy_us_total{shard="5"}` | 19036.62 |
| `game_bytes_out_total{shard="0"}` | 665297.71 |
| `game_bytes_out_total{shard="1"}` | 1494232.05 |
| `game_bytes_out_total{shard="2"}` | 797127.43 |
| `game_bytes_out_total{shard="3"}` | 242211.66 |
| `game_bytes_out_total{shard="4"}` | 155618.51 |
| `game_bytes_out_total{shard="5"}` | 929301.58 |
| `game_frames_total{shard="0"}` | 3908.74 |
| `game_frames_total{shard="1"}` | 6420.53 |
| `game_frames_total{shard="2"}` | 4057.25 |
| `game_frames_total{shard="3"}` | 1617.34 |
| `game_frames_total{shard="4"}` | 856.08 |
| `game_frames_total{shard="5"}` | 4792.52 |
| `game_input_late_total{shard="0"}` | 1419.18 |
| `game_input_late_total{shard="1"}` | 3037.8 |
| `game_input_late_total{shard="2"}` | 1351.33 |
| `game_input_late_total{shard="3"}` | 915 |
| `game_input_late_total{shard="4"}` | 263.55 |
| `game_input_late_total{shard="5"}` | 1167.03 |
| `game_input_missing_total{shard="0"}` | 1298.63 |
| `game_input_missing_total{shard="1"}` | 2769.93 |
| `game_input_missing_total{shard="2"}` | 1233.11 |
| `game_input_missing_total{shard="3"}` | 835.45 |
| `game_input_missing_total{shard="4"}` | 241.45 |
| `game_input_missing_total{shard="5"}` | 1069.17 |
| `game_ticks_total{shard="0"}` | 40 |
| `game_ticks_total{shard="1"}` | 40 |
| `game_ticks_total{shard="2"}` | 40 |
| `game_ticks_total{shard="3"}` | 40 |
| `game_ticks_total{shard="4"}` | 20 |
| `game_ticks_total{shard="5"}` | 40 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 0.96 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 2.34 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 1.82 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 0.34 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 0.72 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 0.12 |
| `zone_saves_total{shard="0"}` | 4.07 |
| `zone_saves_total{shard="1"}` | 5.29 |
| `zone_saves_total{shard="2"}` | 3.33 |
| `zone_saves_total{shard="3"}` | 1.97 |
| `zone_saves_total{shard="4"}` | 1.03 |
| `zone_saves_total{shard="5"}` | 4.12 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 7170 B/s, up 1163 B/s per client; 20 deltas/s, 359 B per delta
- rtt ms {"count":283737,"max":207.87,"p50":0.06,"p90":0.1,"p99":0.15}; delta gap ms {"count":1439823,"max":239.62,"p50":50.18,"p90":50.18,"p99":50.43}
- transfers {"done":573,"failed":0,"measured":86}, ms {"count":86,"max":77.82,"p50":51.71,"p90":70.14,"p99":77.82}
- actions {"casts":27903,"invalid":2327,"ok":55490,"rate_limited":0,"sent":57894,"spawn_requests":124,"unsupported":0}; chat {"received":71227,"sent":2350}; market {"browses":260,"ok":2,"refused":0,"sent":2}
- client {"corrections":1759,"decode_errors":0,"max_entities_in_view":214,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 136.2 / 139.3 | 138.9 | 352.6 / 449.1 |
| api | 0.5 / 1.4 | 0.6 | 38.2 / 48.4 |
| loadbot | 62.6 / 130 | 73 | 460.1 / 680.8 |
| postgres | 5.6 / 8.3 | - | 140 / 145.1 |
| redis | 3.6 / 4.3 | - | 22.1 / 25 |

## Redis and Postgres

- Redis 400.6 ops/s, in 128.7 KB/s, out 63.4 KB/s, used 18.1 MB
  - `psetex` 130.8/s, 4 µs a call, p50 3.007 / p99 24.063 µs
  - `del` 42.3/s, 7.2 µs a call, p50 5.023 / p99 54.015 µs
  - `evalsha` 37.1/s, 98.1 µs a call, p50 78.335 / p99 323.583 µs
  - `get` 32.9/s, 5.2 µs a call, p50 4.015 / p99 45.055 µs
  - `set` 21.9/s, 11.9 µs a call, p50 10.047 / p99 63.231 µs
  - `rpush` 21.3/s, 8.1 µs a call, p50 6.015 / p99 30.079 µs
  - `lpush` 21.3/s, 5.7 µs a call, p50 4.015 / p99 14.015 µs
  - `hsetnx` 21.3/s, 19.3 µs a call, p50 15.039 / p99 123.391 µs
- Postgres 13.1 commits/s, rows/s {"inserted":35.4,"updated":38.2,"deleted":1.8,"fetched":280.7}; statements 15346 (713 ms), COMMIT mean 0.001 ms, max 0.0 ms
  - 177 × 0.89 ms (max 3.09, total 157.5): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 754 × 0.125 ms (max 0.65, total 94.5): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 754 × 0.115 ms (max 0.56, total 86.9): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 754 × 0.106 ms (max 0.8, total 79.7): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 1009 × 0.06 ms (max 1.21, total 60.8): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 630 × 0.066 ms (max 0.51, total 41.7): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 451 × 0.069 ms (max 0.45, total 31.3): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 754 × 0.04 ms (max 0.56, total 29.8): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 2496 × 0.01 ms (max 0.23, total 24): `SELECT 1 FROM ONLY "public"."characters" x WHERE "id" OPERATOR(pg_catalog.=) $1 FOR KEY SH`
  - 754 × 0.026 ms (max 0.78, total 19.4): `DELETE FROM items WHERE ((owner_kind = 0 AND owner_id = $1) OR (owner_kind = 1 AND owner_i`
- Tables (rows in the window):
  - `character_quests`: ins 2472, upd 1728, del 0, seq 0, idx 4284
  - `items`: ins 209, upd 1290, del 206, seq 0, idx 4650
  - `chat_log`: ins 929, upd 0, del 0, seq 0, idx 0
  - `characters`: ins 0, upd 826, del 0, seq 0, idx 5289
  - `character_hourly`: ins 103, upd 518, del 0, seq 0, idx 621
  - `character_ledger`: ins 509, upd 0, del 0, seq 0, idx 0
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 2
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 71
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 84
  - `users`: ins 0, upd 0, del 0, seq 0, idx 71
  - `zone_instances`: ins 0, upd 0, del 0, seq 0, idx 84
  - `mail`: ins 0, upd 0, del 0, seq 0, idx 85
