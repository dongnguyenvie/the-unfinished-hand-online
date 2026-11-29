# Zone load run `cap-1200`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 1200 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 157.8 s of setup. 1200/1200 bots ready, 18 zone instances (at most 3 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 1200 |
| ready | 1200 |
| zoneRooms | 18 |
| roomsPerShardMax | 3 |
| zoneStepP99Us | `{"shard":0,"median":115,"worst":221}` |
| publishP99Us | `{"shard":1,"median":750,"worst":1276}` |
| latenessP99Us | `{"shard":1,"median":3,"worst":9071}` |
| workCores | 0.18 |
| shardBusyPctMax | 3.8 |
| egressKbS | 6743.8 |
| ingressKbS | 1707.7 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 42755.4 |
| savesPerS | 40.1 |
| transfers | `{"done":1277,"failed":0,"measured":180}` |
| transferMs | `{"count":180,"max":90.11,"p50":58.11,"p90":81.41,"p99":89.09}` |
| disconnects | 0 |
| corrections | 1938 |
| pgCommitsPerS | 15.1 |
| pgActiveMsPerCommit | 1.278 |
| pgCommitMs | `{"mean":0.001,"max":0.1}` |
| pgStatementMsMean | 0.052 |
| redisCmdPerS | 715.3 |
| redisUsecPerCall | 14.23 |
| redisP99Usec | 301.055 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 67 | 79 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 115 | 221 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 74 | 81 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 115 | 189 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 61 | 67 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 98 | 129 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 54 | 62 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 112 | 154 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 60 | 68 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 107 | 199 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 46 | 50 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 101 | 129 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 2 | 3 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 2 | 3 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 3 | 374 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 3 | 374 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 2 | 4 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 2 | 4 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 2 | 3 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 3 | 1308 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 3 | 1308 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 2 | 9071 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 2 | 9071 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 2 | 2353 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 2 | 2353 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 479 | 612 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 595 | 724 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 624 | 1235 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 624 | 1235 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 597 | 661 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 695 | 741 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 750 | 1276 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 750 | 1276 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 458 | 489 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 533 | 567 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 553 | 691 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 553 | 691 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 363 | 413 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 522 | 560 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 549 | 762 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 549 | 762 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 409 | 467 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 535 | 596 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 581 | 1077 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 581 | 1077 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 410 | 435 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 709 | 795 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 739 | 1124 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 739 | 1124 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 32493.13 |
| `game_busy_us_total{shard="1"}` | 37681.14 |
| `game_busy_us_total{shard="2"}` | 29640.54 |
| `game_busy_us_total{shard="3"}` | 25078.19 |
| `game_busy_us_total{shard="4"}` | 28688.66 |
| `game_busy_us_total{shard="5"}` | 26627.01 |
| `game_bytes_out_total{shard="0"}` | 1332202.11 |
| `game_bytes_out_total{shard="1"}` | 1353956.43 |
| `game_bytes_out_total{shard="2"}` | 1108370.43 |
| `game_bytes_out_total{shard="3"}` | 863751.4 |
| `game_bytes_out_total{shard="4"}` | 1146218.97 |
| `game_bytes_out_total{shard="5"}` | 1101126.18 |
| `game_frames_total{shard="0"}` | 7139.34 |
| `game_frames_total{shard="1"}` | 8302.34 |
| `game_frames_total{shard="2"}` | 7105.21 |
| `game_frames_total{shard="3"}` | 5871.35 |
| `game_frames_total{shard="4"}` | 7716.27 |
| `game_frames_total{shard="5"}` | 6727.19 |
| `game_input_late_total{shard="0"}` | 4268 |
| `game_input_late_total{shard="1"}` | 5237.31 |
| `game_input_late_total{shard="2"}` | 3281.24 |
| `game_input_late_total{shard="3"}` | 2929.97 |
| `game_input_late_total{shard="4"}` | 3249.45 |
| `game_input_late_total{shard="5"}` | 3399.45 |
| `game_input_missing_total{shard="0"}` | 3890.3 |
| `game_input_missing_total{shard="1"}` | 4771.64 |
| `game_input_missing_total{shard="2"}` | 2993.31 |
| `game_input_missing_total{shard="3"}` | 2672.14 |
| `game_input_missing_total{shard="4"}` | 2963.83 |
| `game_input_missing_total{shard="5"}` | 3098.76 |
| `game_ticks_total{shard="0"}` | 59.99 |
| `game_ticks_total{shard="1"}` | 59.99 |
| `game_ticks_total{shard="2"}` | 59.99 |
| `game_ticks_total{shard="3"}` | 59.99 |
| `game_ticks_total{shard="4"}` | 59.99 |
| `game_ticks_total{shard="5"}` | 59.99 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 5.08 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 3.58 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 1.09 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 1.92 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 0.57 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 1.2 |
| `zone_saves_total{shard="0"}` | 6.97 |
| `zone_saves_total{shard="1"}` | 8.11 |
| `zone_saves_total{shard="2"}` | 6.69 |
| `zone_saves_total{shard="3"}` | 5.87 |
| `zone_saves_total{shard="4"}` | 6.74 |
| `zone_saves_total{shard="5"}` | 5.67 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 5785 B/s, up 1457 B/s per client; 20 deltas/s, 289 B per delta
- rtt ms {"count":569386,"max":282.62,"p50":0.07,"p90":0.12,"p99":0.19}; delta gap ms {"count":2879540,"max":217.09,"p50":50.18,"p90":50.43,"p99":50.94}
- transfers {"done":1277,"failed":0,"measured":180}, ms {"count":180,"max":90.11,"p50":58.11,"p90":81.41,"p99":89.09}
- actions {"casts":55142,"invalid":7046,"ok":126956,"rate_limited":0,"sent":134371,"spawn_requests":363,"unsupported":0}; chat {"received":213528,"sent":4692}; market {"browses":800,"ok":0,"refused":0,"sent":0}
- client {"corrections":1938,"decode_errors":0,"max_entities_in_view":203,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 221.2 / 243.6 | 223.2 | 578.5 / 583.9 |
| api | 0.5 / 2 | 1 | 38.3 / 38.6 |
| loadbot | 147.3 / 244 | 154.8 | 784.8 / 865.1 |
| postgres | 6.1 / 7.4 | - | 147.8 / 149.5 |
| redis | 4.8 / 5 | - | 42.7 / 48.9 |

## Redis and Postgres

- Redis 715.3 ops/s, in 222.1 KB/s, out 69.3 KB/s, used 41.5 MB
  - `psetex` 259.6/s, 5.8 µs a call, p50 3.007 / p99 37.119 µs
  - `get` 71.2/s, 5.8 µs a call, p50 4.015 / p99 48.127 µs
  - `del` 64.5/s, 5.8 µs a call, p50 4.015 / p99 42.239 µs
  - `evalsha` 61.7/s, 86.5 µs a call, p50 77.311 / p99 301.055 µs
  - `set` 42.2/s, 11.2 µs a call, p50 10.047 / p99 61.183 µs
  - `rpush` 41.6/s, 7.5 µs a call, p50 7.007 / p99 36.095 µs
  - `hsetnx` 41.6/s, 16.3 µs a call, p50 13.055 / p99 75.263 µs
  - `lpush` 41.6/s, 4.4 µs a call, p50 4.015 / p99 16.063 µs
- Postgres 15.1 commits/s, rows/s {"inserted":26.7,"updated":40.3,"deleted":1.3,"fetched":308.6}; statements 16174 (840 ms), COMMIT mean 0.001 ms, max 0.1 ms
  - 146 × 1.025 ms (max 3.73, total 149.7): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 761 × 0.141 ms (max 1.15, total 107.5): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 761 × 0.132 ms (max 1.09, total 100.4): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 761 × 0.108 ms (max 0.61, total 81.9): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 1060 × 0.068 ms (max 1.8, total 71.7): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 548 × 0.08 ms (max 0.49, total 43.8): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 432 × 0.088 ms (max 0.84, total 38.2): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 761 × 0.039 ms (max 0.37, total 29.5): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 181 × 0.136 ms (max 4.13, total 24.6): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 761 × 0.028 ms (max 0.32, total 21.6): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
- Tables (rows in the window):
  - `character_quests`: ins 1658, upd 1776, del 0, seq 0, idx 3615
  - `items`: ins 138, upd 1393, del 138, seq 0, idx 4938
  - `characters`: ins 0, upd 938, del 0, seq 0, idx 4947
  - `chat_log`: ins 768, upd 0, del 0, seq 0, idx 0
  - `character_ledger`: ins 554, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 69, upd 475, del 0, seq 0, idx 544
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 2
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 144
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 181
  - `users`: ins 0, upd 0, del 0, seq 0, idx 144
  - `zone_instances`: ins 0, upd 0, del 0, seq 0, idx 181
  - `mail`: ins 0, upd 0, del 0, seq 0, idx 182
