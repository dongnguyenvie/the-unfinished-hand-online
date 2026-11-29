# Zone load run `cap2-1200`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 1200 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 87.3 s of setup. 1200/1200 bots ready, 19 zone instances (at most 4 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 1200 |
| ready | 1200 |
| zoneRooms | 19 |
| roomsPerShardMax | 4 |
| zoneStepP99Us | `{"shard":0,"median":120,"worst":243}` |
| publishP99Us | `{"shard":1,"median":784,"worst":1666}` |
| latenessP99Us | `{"shard":0,"median":589,"worst":5527}` |
| workCores | 0.214 |
| shardBusyPctMax | 4.5 |
| egressKbS | 10345.4 |
| ingressKbS | 450.1 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 107.5 |
| savesPerS | 40.2 |
| transfers | `{"done":1180,"failed":0,"measured":172}` |
| transferMs | `{"count":172,"max":92.16,"p10":39.94,"p50":62.98,"p90":78.33,"p99":87.04}` |
| disconnects | 0 |
| corrections | 34674 |
| pgCommitsPerS | 13.8 |
| pgActiveMsPerCommit | 1.081 |
| pgCommitMs | `{"mean":0.001,"max":0.1}` |
| pgStatementMsMean | 0.05 |
| redisCmdPerS | 702.4 |
| redisUsecPerCall | 14.95 |
| redisP99Usec | 352.255 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 80 | 84 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 120 | 243 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 82 | 87 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 113 | 221 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 77 | 84 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 106 | 200 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 67 | 73 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 100 | 205 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 62 | 72 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 103 | 243 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 46 | 53 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 106 | 194 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 3 | 14 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 542 | 578 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 589 | 2617 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 589 | 2617 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 2 | 3 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 3 | 19 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 3 | 19 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 2 | 5527 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 2 | 5527 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 2 | 8 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 2 | 8 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 2 | 94 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 2 | 94 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 2 | 8 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 2 | 8 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 479 | 497 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 717 | 751 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 763 | 1369 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 763 | 1369 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 683 | 740 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 736 | 803 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 784 | 1451 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 784 | 1451 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 593 | 632 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 635 | 678 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 682 | 1399 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 682 | 1399 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 468 | 535 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 607 | 639 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 672 | 1338 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 672 | 1338 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 470 | 584 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 730 | 862 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 765 | 1666 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 765 | 1666 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 268 | 360 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 627 | 688 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 650 | 828 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 650 | 828 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 39567.4 |
| `game_busy_us_total{shard="1"}` | 44871.41 |
| `game_busy_us_total{shard="2"}` | 37714.95 |
| `game_busy_us_total{shard="3"}` | 32291.26 |
| `game_busy_us_total{shard="4"}` | 34932.71 |
| `game_busy_us_total{shard="5"}` | 24917.49 |
| `game_bytes_out_total{shard="0"}` | 1742187.72 |
| `game_bytes_out_total{shard="1"}` | 2268546.65 |
| `game_bytes_out_total{shard="2"}` | 1930024.01 |
| `game_bytes_out_total{shard="3"}` | 1648559.58 |
| `game_bytes_out_total{shard="4"}` | 1940235.66 |
| `game_bytes_out_total{shard="5"}` | 1064181.23 |
| `game_frames_total{shard="0"}` | 8699.69 |
| `game_frames_total{shard="1"}` | 10473.14 |
| `game_frames_total{shard="2"}` | 8316.76 |
| `game_frames_total{shard="3"}` | 7010.91 |
| `game_frames_total{shard="4"}` | 8275.24 |
| `game_frames_total{shard="5"}` | 5207.85 |
| `game_input_late_total{shard="0"}` | 3.88 |
| `game_input_late_total{shard="1"}` | 6.79 |
| `game_input_late_total{shard="2"}` | 11.47 |
| `game_input_late_total{shard="3"}` | 7.83 |
| `game_input_late_total{shard="4"}` | 16.87 |
| `game_input_late_total{shard="5"}` | 4.74 |
| `game_input_missing_total{shard="0"}` | 4.11 |
| `game_input_missing_total{shard="1"}` | 7.37 |
| `game_input_missing_total{shard="2"}` | 12.56 |
| `game_input_missing_total{shard="3"}` | 8.23 |
| `game_input_missing_total{shard="4"}` | 18.17 |
| `game_input_missing_total{shard="5"}` | 5.44 |
| `game_ticks_total{shard="0"}` | 79.33 |
| `game_ticks_total{shard="1"}` | 59.5 |
| `game_ticks_total{shard="2"}` | 59.5 |
| `game_ticks_total{shard="3"}` | 59.5 |
| `game_ticks_total{shard="4"}` | 59.5 |
| `game_ticks_total{shard="5"}` | 59.5 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 1.51 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 3.69 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 1.7 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 2.57 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 2.8 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 1.52 |
| `zone_saves_total{shard="0"}` | 7.66 |
| `zone_saves_total{shard="1"}` | 7.85 |
| `zone_saves_total{shard="2"}` | 7.17 |
| `zone_saves_total{shard="3"}` | 6.08 |
| `zone_saves_total{shard="4"}` | 6.57 |
| `zone_saves_total{shard="5"}` | 4.85 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 8929 B/s, up 384 B/s per client; 20 deltas/s, 446 B per delta
- rtt ms {"count":568256,"max":1.33,"p10":0.05,"p50":0.07,"p90":0.15,"p99":0.24}; delta gap ms {"count":2879601,"max":73.73,"p10":49.92,"p50":50.18,"p90":50.43,"p99":51.46}
- transfers {"done":1180,"failed":0,"measured":172}, ms {"count":172,"max":92.16,"p10":39.94,"p50":62.98,"p90":78.33,"p99":87.04}
- actions {"casts":59174,"invalid":2944,"ok":129675,"rate_limited":0,"sent":132696,"spawn_requests":66,"unsupported":0}; chat {"received":140081,"sent":4666}; market {"browses":187,"ok":206,"refused":0,"sent":206}
- client {"corrections":34674,"decode_errors":0,"max_entities_in_view":198,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 208.7 / 224.9 | 210.3 | 517.6 / 525.6 |
| api | 0.3 / 2.2 | 0.8 | 36.1 / 37.4 |
| loadbot | 129.9 / 133 | 129.4 | 782.9 / 814.3 |
| postgres | 9.1 / 13.1 | - | 121.6 / 123.4 |
| redis | 6.4 / 7.6 | - | 40.9 / 46.5 |

## Redis and Postgres

- Redis 702.6 ops/s, in 222.9 KB/s, out 65.3 KB/s, used 37.8 MB
  - `psetex` 259.7/s, 5.3 µs a call, p50 3.007 / p99 33.023 µs
  - `get` 70.9/s, 6 µs a call, p50 5.023 / p99 51.199 µs
  - `del` 64.5/s, 6.9 µs a call, p50 6.015 / p99 45.055 µs
  - `evalsha` 58.9/s, 95.3 µs a call, p50 82.431 / p99 352.255 µs
  - `set` 42.5/s, 11.8 µs a call, p50 10.047 / p99 57.087 µs
  - `hsetnx` 41.9/s, 19.2 µs a call, p50 15.039 / p99 95.231 µs
  - `rpush` 41.9/s, 7.2 µs a call, p50 6.015 / p99 42.239 µs
  - `lpush` 41.9/s, 4.5 µs a call, p50 4.015 / p99 20.095 µs
- Postgres 13.8 commits/s, rows/s {"inserted":19.1,"updated":24.9,"deleted":0.9,"fetched":257.2}; statements 12027 (605 ms), COMMIT mean 0.001 ms, max 0.1 ms
  - 92 × 1.111 ms (max 4.08, total 102.2): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 895 × 0.074 ms (max 8.72, total 66.2): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 449 × 0.141 ms (max 1.24, total 63.5): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 449 × 0.124 ms (max 0.72, total 55.7): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 449 × 0.109 ms (max 0.95, total 49): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 395 × 0.075 ms (max 0.64, total 29.8): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 322 × 0.082 ms (max 0.68, total 26.5): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 172 × 0.114 ms (max 0.34, total 19.6): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 449 × 0.04 ms (max 0.34, total 18): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 449 × 0.033 ms (max 0.37, total 14.7): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
- Tables (rows in the window):
  - `character_quests`: ins 1176, upd 984, del 0, seq 0, idx 2331
  - `items`: ins 110, upd 803, del 96, seq 0, idx 3491
  - `characters`: ins 0, upd 618, del 0, seq 0, idx 4065
  - `chat_log`: ins 520, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 49, upd 345, del 0, seq 0, idx 394
  - `character_ledger`: ins 377, upd 0, del 0, seq 0, idx 0
  - `mail`: ins 18, upd 0, del 0, seq 0, idx 189
  - `market_listings`: ins 14, upd 2, del 0, seq 0, idx 237
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 1
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 136
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 171
  - `users`: ins 0, upd 0, del 0, seq 0, idx 136
