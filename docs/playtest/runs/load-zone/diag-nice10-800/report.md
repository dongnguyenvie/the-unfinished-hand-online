# Zone load run `diag-nice10-800`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 800 --zones 0:0,0:-1,1:0,-1:0 --duration 60s --warmup 15s --setup 32` in 1 process(es) at nice 10; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 60 s after 55.2 s of setup. 800/800 bots ready, 15 zone instances (at most 3 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 800 |
| ready | 800 |
| zoneRooms | 15 |
| roomsPerShardMax | 3 |
| zoneStepP99Us | `{"shard":1,"median":101,"worst":174}` |
| publishP99Us | `{"shard":3,"median":702,"worst":1013}` |
| latenessP99Us | `{"shard":2,"median":139,"worst":161}` |
| workCores | 0.136 |
| shardBusyPctMax | 3.7 |
| egressKbS | 6541 |
| ingressKbS | 299.6 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 32.6 |
| savesPerS | 26.2 |
| transfers | `{"done":694,"failed":0,"measured":61}` |
| transferMs | `{"count":61,"max":91.14,"p10":36.35,"p50":63.74,"p90":75.26,"p99":91.14}` |
| disconnects | 0 |
| corrections | 13155 |
| pgCommitsPerS | 10.8 |
| pgActiveMsPerCommit | 0.982 |
| pgCommitMs | `{"mean":0.001,"max":0}` |
| pgStatementMsMean | 0.047 |
| redisCmdPerS | 502 |
| redisUsecPerCall | 15.85 |
| redisP99Usec | 358.399 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 50 | 56 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 83 | 120 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 70 | 73 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 101 | 174 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 62 | 68 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 98 | 172 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 65 | 69 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 90 | 131 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 55 | 65 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 95 | 130 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 55 | 61 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 82 | 132 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 2 | 3 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 3 | 10 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 3 | 10 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 2 | 7 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 2 | 7 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 2 | 3 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 124 | 134 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 139 | 161 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 139 | 161 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 5 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 5 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 3 | 4 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 3 | 4 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 3 | 3 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 3 | 3 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 261 | 288 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 429 | 493 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 445 | 515 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 445 | 515 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 536 | 590 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 597 | 705 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 628 | 751 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 628 | 751 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 325 | 348 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 388 | 410 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 411 | 674 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 411 | 674 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 531 | 626 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 680 | 739 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 702 | 829 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 702 | 829 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 268 | 492 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 631 | 659 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 646 | 889 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 646 | 889 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 259 | 494 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 549 | 577 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 585 | 1013 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 585 | 1013 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 17159.23 |
| `game_busy_us_total{shard="1"}` | 36802.69 |
| `game_busy_us_total{shard="2"}` | 19416.55 |
| `game_busy_us_total{shard="3"}` | 25760.01 |
| `game_busy_us_total{shard="4"}` | 19309.86 |
| `game_busy_us_total{shard="5"}` | 17702.76 |
| `game_bytes_out_total{shard="0"}` | 659101.61 |
| `game_bytes_out_total{shard="1"}` | 1787745.16 |
| `game_bytes_out_total{shard="2"}` | 664880.89 |
| `game_bytes_out_total{shard="3"}` | 1402049.67 |
| `game_bytes_out_total{shard="4"}` | 1189403.02 |
| `game_bytes_out_total{shard="5"}` | 994841.04 |
| `game_chat_dropped_total` | 0.02 |
| `game_frames_total{shard="0"}` | 3255.81 |
| `game_frames_total{shard="1"}` | 8550.63 |
| `game_frames_total{shard="2"}` | 3713.69 |
| `game_frames_total{shard="3"}` | 6204.41 |
| `game_frames_total{shard="4"}` | 4874 |
| `game_frames_total{shard="5"}` | 4241.99 |
| `game_input_late_total{shard="0"}` | 0.58 |
| `game_input_late_total{shard="1"}` | 3.1 |
| `game_input_late_total{shard="2"}` | 1.92 |
| `game_input_late_total{shard="3"}` | 4.98 |
| `game_input_late_total{shard="4"}` | 2.13 |
| `game_input_late_total{shard="5"}` | 2.07 |
| `game_input_missing_total{shard="0"}` | 1.08 |
| `game_input_missing_total{shard="1"}` | 3.9 |
| `game_input_missing_total{shard="2"}` | 2.12 |
| `game_input_missing_total{shard="3"}` | 6.18 |
| `game_input_missing_total{shard="4"}` | 2.23 |
| `game_input_missing_total{shard="5"}` | 2.27 |
| `game_ticks_total{shard="0"}` | 59 |
| `game_ticks_total{shard="1"}` | 59 |
| `game_ticks_total{shard="2"}` | 59 |
| `game_ticks_total{shard="3"}` | 39.33 |
| `game_ticks_total{shard="4"}` | 39.33 |
| `game_ticks_total{shard="5"}` | 39.33 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 1.35 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 2.4 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 1.92 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 1.05 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 0.17 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 0.4 |
| `zone_saves_total{shard="0"}` | 3.25 |
| `zone_saves_total{shard="1"}` | 7.27 |
| `zone_saves_total{shard="2"}` | 3.62 |
| `zone_saves_total{shard="3"}` | 4.53 |
| `zone_saves_total{shard="4"}` | 3.77 |
| `zone_saves_total{shard="5"}` | 3.73 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 8548 B/s, up 384 B/s per client; 20 deltas/s, 427 B per delta
- rtt ms {"count":188946,"max":3.41,"p10":0.05,"p50":0.07,"p90":0.12,"p99":0.17}; delta gap ms {"count":959896,"max":69.12,"p10":49.92,"p50":50.18,"p90":50.18,"p99":50.69}
- transfers {"done":694,"failed":0,"measured":61}, ms {"count":61,"max":91.14,"p10":36.35,"p50":63.74,"p90":75.26,"p99":91.14}
- actions {"casts":19781,"invalid":1020,"ok":48304,"rate_limited":0,"sent":49354,"spawn_requests":36,"unsupported":0}; chat {"received":46213,"sent":1563}; market {"browses":104,"ok":72,"refused":0,"sent":72}
- client {"corrections":13155,"decode_errors":0,"max_entities_in_view":183,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 163.6 / 178.1 | 165 | 368.9 / 450.3 |
| api | 0.3 / 1.3 | 0.6 | 38.5 / 38.6 |
| loadbot | 84.1 / 86.4 | 84.3 | 518.6 / 733.4 |
| postgres | 9.7 / 12.8 | - | 115.7 / 116.5 |
| redis | 5.7 / 6.6 | - | 24.2 / 27.2 |

## Redis and Postgres

- Redis 502.3 ops/s, in 156.6 KB/s, out 56.3 KB/s, used 22.2 MB
  - `psetex` 174.8/s, 4.7 µs a call, p50 3.007 / p99 27.007 µs
  - `get` 49.6/s, 6.6 µs a call, p50 5.023 / p99 51.199 µs
  - `del` 49.5/s, 6.4 µs a call, p50 5.023 / p99 46.079 µs
  - `evalsha` 43.5/s, 101.8 µs a call, p50 83.455 / p99 358.399 µs
  - `set` 28.6/s, 11.5 µs a call, p50 10.047 / p99 51.199 µs
  - `lpush` 28/s, 5.2 µs a call, p50 4.015 / p99 13.055 µs
  - `rpush` 28/s, 8.7 µs a call, p50 7.007 / p99 35.071 µs
  - `hsetnx` 28/s, 21.5 µs a call, p50 18.047 / p99 115.199 µs
- Postgres 10.8 commits/s, rows/s {"inserted":14.5,"updated":8.6,"deleted":0.7,"fetched":225.3}; statements 4026 (191 ms), COMMIT mean 0.001 ms, max 0.0 ms
  - 24 × 1.263 ms (max 2.46, total 30.3): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 352 × 0.073 ms (max 0.58, total 25.9): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 111 × 0.149 ms (max 0.5, total 16.6): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 111 × 0.146 ms (max 0.7, total 16.3): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 111 × 0.103 ms (max 0.35, total 11.4): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 110 × 0.083 ms (max 0.37, total 9.1): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 70 × 0.117 ms (max 0.48, total 8.2): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 60 × 0.134 ms (max 0.38, total 8): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 552 × 0.009 ms (max 0.09, total 5.2): `SELECT $2 FROM ONLY "public"."characters" x WHERE "id" OPERATOR(pg_catalog.=) $1 FOR KEY S`
  - 60 × 0.081 ms (max 0.27, total 4.9): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
- Tables (rows in the window):
  - `character_quests`: ins 552, upd 24, del 0, seq 0, idx 634
  - `items`: ins 48, upd 174, del 44, seq 0, idx 857
  - `characters`: ins 0, upd 167, del 0, seq 0, idx 1431
  - `chat_log`: ins 132, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 23, upd 85, del 0, seq 0, idx 108
  - `character_ledger`: ins 97, upd 0, del 0, seq 0, idx 0
  - `market_listings`: ins 4, upd 0, del 0, seq 0, idx 74
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 55
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 58
  - `users`: ins 0, upd 0, del 0, seq 0, idx 55
  - `zone_instances`: ins 0, upd 0, del 0, seq 0, idx 58
  - `mail`: ins 0, upd 0, del 0, seq 0, idx 58
