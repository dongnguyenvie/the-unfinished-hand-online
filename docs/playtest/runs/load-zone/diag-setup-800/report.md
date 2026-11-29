# Zone load run `diag-setup-800`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 800 --zones 0:0,0:-1,1:0,-1:0 --duration 60s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 60 s after 54.3 s of setup. 800/800 bots ready, 14 zone instances (at most 3 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 800 |
| ready | 800 |
| zoneRooms | 14 |
| roomsPerShardMax | 3 |
| zoneStepP99Us | `{"shard":1,"median":107,"worst":416}` |
| publishP99Us | `{"shard":0,"median":722,"worst":1447}` |
| latenessP99Us | `{"shard":0,"median":3,"worst":7199}` |
| workCores | 0.138 |
| shardBusyPctMax | 4.1 |
| egressKbS | 7007.4 |
| ingressKbS | 300 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 98.3 |
| savesPerS | 26.6 |
| transfers | `{"done":697,"failed":0,"measured":62}` |
| transferMs | `{"count":62,"max":82.43,"p10":38.4,"p50":60.67,"p90":77.31,"p99":82.43}` |
| disconnects | 0 |
| corrections | 13282 |
| pgCommitsPerS | 11.2 |
| pgActiveMsPerCommit | 0.945 |
| pgCommitMs | `{"mean":0.001,"max":0}` |
| pgStatementMsMean | 0.049 |
| redisCmdPerS | 505.1 |
| redisUsecPerCall | 15.62 |
| redisP99Usec | 342.015 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 63 | 79 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 92 | 197 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 67 | 86 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 107 | 416 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 64 | 82 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 88 | 116 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 65 | 88 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 90 | 213 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 52 | 60 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 80 | 197 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 46 | 58 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 68 | 170 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 2 | 3 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 3 | 21 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 3 | 21 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 3 | 7199 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 3 | 7199 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 1 | 23 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1 | 23 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 6 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 6 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 1 | 3 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 1 | 3 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 1 | 4 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 1 | 4 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 471 | 542 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 689 | 741 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 722 | 1447 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 722 | 1447 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 577 | 666 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 684 | 757 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 712 | 1119 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 712 | 1119 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 352 | 480 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 515 | 580 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 534 | 752 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 534 | 752 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 435 | 482 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 530 | 576 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 554 | 1071 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 554 | 1071 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 254 | 447 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 558 | 584 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 577 | 1172 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 577 | 1172 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 227 | 250 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 256 | 281 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 268 | 546 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 268 | 546 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 27921.5 |
| `game_busy_us_total{shard="1"}` | 40508.81 |
| `game_busy_us_total{shard="2"}` | 19669.65 |
| `game_busy_us_total{shard="3"}` | 21233.59 |
| `game_busy_us_total{shard="4"}` | 17880.81 |
| `game_busy_us_total{shard="5"}` | 11207.01 |
| `game_bytes_out_total{shard="0"}` | 1468702.68 |
| `game_bytes_out_total{shard="1"}` | 2370762.18 |
| `game_bytes_out_total{shard="2"}` | 924561.49 |
| `game_bytes_out_total{shard="3"}` | 1037449.91 |
| `game_bytes_out_total{shard="4"}` | 877740.58 |
| `game_bytes_out_total{shard="5"}` | 496341.42 |
| `game_frames_total{shard="0"}` | 6204.67 |
| `game_frames_total{shard="1"}` | 9692.93 |
| `game_frames_total{shard="2"}` | 4258.67 |
| `game_frames_total{shard="3"}` | 4854.74 |
| `game_frames_total{shard="4"}` | 4223.52 |
| `game_frames_total{shard="5"}` | 2561.64 |
| `game_input_late_total{shard="0"}` | 10.02 |
| `game_input_late_total{shard="1"}` | 9.22 |
| `game_input_late_total{shard="2"}` | 7.68 |
| `game_input_late_total{shard="3"}` | 6.75 |
| `game_input_late_total{shard="4"}` | 7.93 |
| `game_input_late_total{shard="5"}` | 5.98 |
| `game_input_missing_total{shard="0"}` | 11.02 |
| `game_input_missing_total{shard="1"}` | 10.22 |
| `game_input_missing_total{shard="2"}` | 7.93 |
| `game_input_missing_total{shard="3"}` | 7.63 |
| `game_input_missing_total{shard="4"}` | 7.93 |
| `game_input_missing_total{shard="5"}` | 5.98 |
| `game_ticks_total{shard="0"}` | 60 |
| `game_ticks_total{shard="1"}` | 60 |
| `game_ticks_total{shard="2"}` | 40 |
| `game_ticks_total{shard="3"}` | 40 |
| `game_ticks_total{shard="4"}` | 40 |
| `game_ticks_total{shard="5"}` | 40 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 1.28 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 4.12 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 1.03 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 1.62 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 0.03 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 0.15 |
| `zone_saves_total{shard="0"}` | 5.07 |
| `zone_saves_total{shard="1"}` | 7.3 |
| `zone_saves_total{shard="2"}` | 4.2 |
| `zone_saves_total{shard="3"}` | 3.9 |
| `zone_saves_total{shard="4"}` | 3.78 |
| `zone_saves_total{shard="5"}` | 2.37 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 8994 B/s, up 384 B/s per client; 20 deltas/s, 450 B per delta
- rtt ms {"count":188878,"max":0.58,"p10":0.05,"p50":0.07,"p90":0.11,"p99":0.21}; delta gap ms {"count":959855,"max":94.21,"p10":49.92,"p50":50.18,"p90":50.18,"p99":50.69}
- transfers {"done":697,"failed":0,"measured":62}, ms {"count":62,"max":82.43,"p10":38.4,"p50":60.67,"p90":77.31,"p99":82.43}
- actions {"casts":19736,"invalid":994,"ok":48997,"rate_limited":0,"sent":50023,"spawn_requests":23,"unsupported":0}; chat {"received":48332,"sent":1569}; market {"browses":100,"ok":70,"refused":0,"sent":70}
- client {"corrections":13282,"decode_errors":0,"max_entities_in_view":181,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 173.9 / 190.5 | 176.1 | 462 / 561.4 |
| api | 0.1 / 1 | 0.6 | 45.1 / 47.8 |
| loadbot | 84.5 / 91.3 | 84.4 | 789.7 / 934 |
| postgres | 9.5 / 12.6 | - | 115 / 116 |
| redis | 5.6 / 6.7 | - | 24.4 / 27 |

## Redis and Postgres

- Redis 505.4 ops/s, in 157.7 KB/s, out 57.3 KB/s, used 22.2 MB
  - `psetex` 174.7/s, 5.2 µs a call, p50 3.007 / p99 36.095 µs
  - `get` 50.5/s, 7 µs a call, p50 5.023 / p99 48.127 µs
  - `del` 50/s, 6.2 µs a call, p50 5.023 / p99 42.239 µs
  - `evalsha` 43.7/s, 98.1 µs a call, p50 80.383 / p99 342.015 µs
  - `set` 28.7/s, 11.8 µs a call, p50 10.047 / p99 59.135 µs
  - `rpush` 28.1/s, 7.8 µs a call, p50 6.015 / p99 54.015 µs
  - `hsetnx` 28.1/s, 21.2 µs a call, p50 17.023 / p99 139.263 µs
  - `lpush` 28.1/s, 4.9 µs a call, p50 4.015 / p99 13.055 µs
- Postgres 11.2 commits/s, rows/s {"inserted":13.3,"updated":8.1,"deleted":0.6,"fetched":206.4}; statements 3997 (194 ms), COMMIT mean 0.001 ms, max 0.0 ms
  - 351 × 0.079 ms (max 0.9, total 27.6): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 23 × 1.155 ms (max 2.38, total 26.6): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 108 × 0.144 ms (max 0.38, total 15.5): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 108 × 0.134 ms (max 0.82, total 14.5): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 108 × 0.121 ms (max 0.72, total 13.1): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 71 × 0.149 ms (max 1.46, total 10.6): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 104 × 0.089 ms (max 0.24, total 9.2): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 62 × 0.109 ms (max 0.27, total 6.8): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 108 × 0.053 ms (max 0.64, total 5.8): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 62 × 0.082 ms (max 0.25, total 5.1): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
- Tables (rows in the window):
  - `character_quests`: ins 456, upd 48, del 0, seq 0, idx 565
  - `items`: ins 42, upd 172, del 36, seq 0, idx 829
  - `characters`: ins 0, upd 165, del 0, seq 0, idx 1334
  - `chat_log`: ins 153, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 45, upd 55, del 0, seq 0, idx 100
  - `character_ledger`: ins 83, upd 0, del 0, seq 0, idx 0
  - `market_listings`: ins 6, upd 0, del 0, seq 0, idx 81
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 1
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 61
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 61
  - `users`: ins 0, upd 0, del 0, seq 0, idx 62
  - `zone_instances`: ins 0, upd 0, del 0, seq 0, idx 62
