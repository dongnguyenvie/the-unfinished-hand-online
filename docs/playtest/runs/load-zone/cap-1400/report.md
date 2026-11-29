# Zone load run `cap-1400`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 1400 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 210.7 s of setup. 1400/1400 bots ready, 22 zone instances (at most 4 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 1400 |
| ready | 1400 |
| zoneRooms | 22 |
| roomsPerShardMax | 4 |
| zoneStepP99Us | `{"shard":4,"median":126,"worst":312}` |
| publishP99Us | `{"shard":1,"median":729,"worst":1468}` |
| latenessP99Us | `{"shard":5,"median":635,"worst":2607}` |
| workCores | 0.22 |
| shardBusyPctMax | 4.1 |
| egressKbS | 7431.7 |
| ingressKbS | 1993 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 49832.6 |
| savesPerS | 46.8 |
| transfers | `{"done":1569,"failed":42,"measured":202}` |
| transferMs | `{"count":202,"max":102.4,"p50":60.67,"p90":82.43,"p99":98.82}` |
| disconnects | 0 |
| corrections | 2215 |
| pgCommitsPerS | 16.8 |
| pgActiveMsPerCommit | 1.298 |
| pgCommitMs | `{"mean":0.001,"max":0.1}` |
| pgStatementMsMean | 0.056 |
| redisCmdPerS | 816.3 |
| redisUsecPerCall | 14.78 |
| redisP99Usec | 315.391 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 71 | 77 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 104 | 217 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 73 | 81 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 113 | 312 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 67 | 74 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 117 | 283 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 66 | 71 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 111 | 229 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 70 | 77 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 126 | 305 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 63 | 68 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 126 | 229 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 3 | 3 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 4 | 2473 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 4 | 2473 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 2 | 3 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 5 | 10 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 5 | 10 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 2 | 3 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 3 | 37 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 3 | 37 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 3 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 2 | 456 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 2 | 456 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 3 | 3 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 4 | 6 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 4 | 6 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 2 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 597 | 626 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 635 | 2607 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 635 | 2607 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 477 | 535 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 644 | 738 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 703 | 1118 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 703 | 1118 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 435 | 590 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 678 | 741 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 729 | 1178 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 729 | 1178 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 426 | 482 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 610 | 685 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 673 | 1330 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 673 | 1330 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 455 | 475 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 624 | 693 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 675 | 1218 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 675 | 1218 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 424 | 484 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 681 | 751 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 724 | 1468 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 724 | 1468 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 428 | 445 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 683 | 715 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 710 | 1089 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 710 | 1089 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 40791.06 |
| `game_busy_us_total{shard="1"}` | 41145.39 |
| `game_busy_us_total{shard="2"}` | 35422.12 |
| `game_busy_us_total{shard="3"}` | 37994.08 |
| `game_busy_us_total{shard="4"}` | 34574.48 |
| `game_busy_us_total{shard="5"}` | 30504.14 |
| `game_bytes_out_total{shard="0"}` | 1466785.43 |
| `game_bytes_out_total{shard="1"}` | 1527016.65 |
| `game_bytes_out_total{shard="2"}` | 1085561.56 |
| `game_bytes_out_total{shard="3"}` | 1250474.66 |
| `game_bytes_out_total{shard="4"}` | 1324204.27 |
| `game_bytes_out_total{shard="5"}` | 956062.67 |
| `game_frames_total{shard="0"}` | 9227.75 |
| `game_frames_total{shard="1"}` | 9664.87 |
| `game_frames_total{shard="2"}` | 7283.8 |
| `game_frames_total{shard="3"}` | 8723.62 |
| `game_frames_total{shard="4"}` | 8176.86 |
| `game_frames_total{shard="5"}` | 6514.58 |
| `game_input_late_total{shard="0"}` | 4887.76 |
| `game_input_late_total{shard="1"}` | 5011.13 |
| `game_input_late_total{shard="2"}` | 3959.58 |
| `game_input_late_total{shard="3"}` | 4369.39 |
| `game_input_late_total{shard="4"}` | 4196.32 |
| `game_input_late_total{shard="5"}` | 3643.99 |
| `game_input_missing_total{shard="0"}` | 4455.36 |
| `game_input_missing_total{shard="1"}` | 4567.13 |
| `game_input_missing_total{shard="2"}` | 3610.47 |
| `game_input_missing_total{shard="3"}` | 3983.88 |
| `game_input_missing_total{shard="4"}` | 3825.93 |
| `game_input_missing_total{shard="5"}` | 3321.63 |
| `game_ticks_total{shard="0"}` | 80 |
| `game_ticks_total{shard="1"}` | 80 |
| `game_ticks_total{shard="2"}` | 80 |
| `game_ticks_total{shard="3"}` | 80 |
| `game_ticks_total{shard="4"}` | 60 |
| `game_ticks_total{shard="5"}` | 60 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 1.82 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 2.66 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 1.87 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 2.57 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 2.09 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 2.07 |
| `zone_saves_total{shard="0"}` | 8.52 |
| `zone_saves_total{shard="1"}` | 8.62 |
| `zone_saves_total{shard="2"}` | 7.59 |
| `zone_saves_total{shard="3"}` | 8.31 |
| `zone_saves_total{shard="4"}` | 7.32 |
| `zone_saves_total{shard="5"}` | 6.44 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 5467 B/s, up 1458 B/s per client; 20 deltas/s, 273 B per delta
- rtt ms {"count":665585,"max":468.99,"p50":0.06,"p90":0.11,"p99":0.21}; delta gap ms {"count":3359540,"max":76.29,"p50":50.18,"p90":50.43,"p99":51.71}
- transfers {"done":1569,"failed":42,"measured":202}, ms {"count":202,"max":102.4,"p50":60.67,"p90":82.43,"p99":98.82}
- actions {"casts":61927,"invalid":10166,"ok":169409,"rate_limited":0,"sent":180053,"spawn_requests":434,"unsupported":0}; chat {"received":223569,"sent":5488}; market {"browses":1045,"ok":0,"refused":0,"sent":0}
- client {"corrections":2215,"decode_errors":1,"max_entities_in_view":210,"resyncs":1}; disconnects {}; errors {"transfer":{"count":40,"first":"/v1/mmo/transfer: {\"title\":\"Forbidden\",\"status\":403,\"code\":\"FORBIDDEN\",\"detail\":\"the zone needs a higher level\",\"requestId\":\"01a224ef-1ef3-727f-9a59-0a4b2f9507b"}}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 253 / 274.3 | 256.7 | 548.6 / 642 |
| api | 0.8 / 3.4 | 1.2 | 36 / 37.4 |
| loadbot | 172.7 / 321.5 | 180.5 | 780.8 / 877 |
| postgres | 6.2 / 7.1 | - | 151.6 / 158.2 |
| redis | 5.1 / 5.3 | - | 58.9 / 68.2 |

## Redis and Postgres

- Redis 816.7 ops/s, in 258.2 KB/s, out 72.9 KB/s, used 56.6 MB
  - `psetex` 303/s, 6.3 µs a call, p50 3.007 / p99 40.191 µs
  - `get` 83.5/s, 6.3 µs a call, p50 5.023 / p99 46.079 µs
  - `del` 71.3/s, 6 µs a call, p50 4.015 / p99 46.079 µs
  - `evalsha` 69.4/s, 88.8 µs a call, p50 79.359 / p99 315.391 µs
  - `set` 48.8/s, 11.6 µs a call, p50 10.047 / p99 65.023 µs
  - `hsetnx` 48.2/s, 17.7 µs a call, p50 14.015 / p99 83.455 µs
  - `lpush` 48.2/s, 4.4 µs a call, p50 4.015 / p99 26.111 µs
  - `rpush` 48.2/s, 7.1 µs a call, p50 6.015 / p99 49.151 µs
- Postgres 16.8 commits/s, rows/s {"inserted":27.2,"updated":51.8,"deleted":1,"fetched":294.8}; statements 17825 (1001 ms), COMMIT mean 0.001 ms, max 0.1 ms
  - 494 × 0.421 ms (max 3.67, total 208.2): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 834 × 0.148 ms (max 2.2, total 123.7): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 834 × 0.129 ms (max 1.44, total 107.6): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 834 × 0.118 ms (max 2.21, total 98.6): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 1116 × 0.066 ms (max 1.8, total 73.8): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 616 × 0.086 ms (max 1.28, total 52.9): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 527 × 0.082 ms (max 0.72, total 43): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 834 × 0.034 ms (max 2.18, total 28.7): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
  - 834 × 0.031 ms (max 0.68, total 26.2): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 834 × 0.03 ms (max 0.48, total 25): `DELETE FROM items WHERE ((owner_kind = 0 AND owner_id = $1) OR (owner_kind = 1 AND owner_i`
- Tables (rows in the window):
  - `character_quests`: ins 1608, upd 2753, del 0, seq 0, idx 4565
  - `items`: ins 118, upd 1582, del 118, seq 0, idx 5488
  - `characters`: ins 0, upd 1044, del 0, seq 0, idx 5229
  - `chat_log`: ins 831, upd 0, del 0, seq 0, idx 0
  - `character_ledger`: ins 642, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 59, upd 562, del 0, seq 0, idx 621
  - `users`: ins 0, upd 76, del 0, seq 0, idx 250
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 1
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 174
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 204
  - `zone_instances`: ins 0, upd 0, del 0, seq 0, idx 203
  - `mail`: ins 0, upd 0, del 0, seq 0, idx 205
