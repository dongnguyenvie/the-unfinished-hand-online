# Zone load run `cap3-2000`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 2000 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","GAME_ZONES_PER_SHARD":"8","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120.1 s after 186.8 s of setup. 2000/2000 bots ready, 29 zone instances (at most 5 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 2000 |
| ready | 2000 |
| zoneRooms | 29 |
| roomsPerShardMax | 5 |
| zoneStepP99Us | `{"shard":5,"median":272,"worst":3749}` |
| publishP99Us | `{"shard":2,"median":1528,"worst":10751}` |
| latenessP99Us | `{"shard":5,"median":1185,"worst":37791}` |
| workCores | 0.428 |
| shardBusyPctMax | 8.1 |
| egressKbS | 17403.9 |
| ingressKbS | 760.8 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 1059.6 |
| savesPerS | 67.3 |
| transfers | `{"done":2205,"failed":0,"measured":302}` |
| transferMs | `{"count":302,"max":194.56,"p10":58.62,"p50":84.48,"p90":122.88,"p99":152.57}` |
| disconnects | 0 |
| corrections | 79498 |
| pgCommitsPerS | 19.4 |
| pgActiveMsPerCommit | 1.901 |
| pgCommitMs | `{"mean":0.001,"max":0.1}` |
| pgStatementMsMean | 0.097 |
| redisCmdPerS | 1113.8 |
| redisUsecPerCall | 19.95 |
| redisP99Usec | 622.591 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 93 | 101 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 231 | 1060 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 87 | 105 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 218 | 1430 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 95 | 109 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 259 | 3277 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 89 | 102 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 254 | 2289 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 90 | 116 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 242 | 1203 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 97 | 114 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 272 | 3749 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 3 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 5 | 2261 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 171 | 32463 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 2409 | 36863 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 3 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 4 | 10087 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 10 | 31631 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 2475 | 35487 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 3 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 46 | 14615 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 826 | 29743 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1248 | 35839 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 2 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 3 | 3731 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 446 | 15495 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1701 | 32271 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 3 | 5 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 260 | 3775 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 963 | 32287 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 1123 | 36671 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 3 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 3 | 5095 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 1185 | 37791 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 1185 | 37791 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 671 | 752 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 765 | 1521 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 1311 | 3483 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 1418 | 9839 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 599 | 828 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 863 | 1406 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 1350 | 4967 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 1430 | 5931 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 643 | 842 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 1010 | 1661 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 1528 | 5991 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 1620 | 12823 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 621 | 695 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 757 | 1500 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 1409 | 4419 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 1518 | 19807 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 560 | 1028 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 964 | 1579 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 1399 | 4891 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 1628 | 6475 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 636 | 769 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 816 | 1532 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 1515 | 10751 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 1515 | 10751 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 69784.15 |
| `game_busy_us_total{shard="1"}` | 77635.05 |
| `game_busy_us_total{shard="2"}` | 72819.45 |
| `game_busy_us_total{shard="3"}` | 67572.37 |
| `game_busy_us_total{shard="4"}` | 81074.79 |
| `game_busy_us_total{shard="5"}` | 59140.07 |
| `game_bytes_out_total{shard="0"}` | 2850283.97 |
| `game_bytes_out_total{shard="1"}` | 3305743.07 |
| `game_bytes_out_total{shard="2"}` | 3116167.91 |
| `game_bytes_out_total{shard="3"}` | 2882574.65 |
| `game_bytes_out_total{shard="4"}` | 3408581.17 |
| `game_bytes_out_total{shard="5"}` | 2258208.42 |
| `game_frames_total{shard="0"}` | 12638.96 |
| `game_frames_total{shard="1"}` | 15043.61 |
| `game_frames_total{shard="2"}` | 12677.92 |
| `game_frames_total{shard="3"}` | 12586.17 |
| `game_frames_total{shard="4"}` | 14929.12 |
| `game_frames_total{shard="5"}` | 9935.8 |
| `game_input_late_total{shard="0"}` | 98.84 |
| `game_input_late_total{shard="1"}` | 99.49 |
| `game_input_late_total{shard="2"}` | 74.36 |
| `game_input_late_total{shard="3"}` | 87.83 |
| `game_input_late_total{shard="4"}` | 96.38 |
| `game_input_late_total{shard="5"}` | 69.15 |
| `game_input_missing_total{shard="0"}` | 99.51 |
| `game_input_missing_total{shard="1"}` | 101.29 |
| `game_input_missing_total{shard="2"}` | 76.11 |
| `game_input_missing_total{shard="3"}` | 89.38 |
| `game_input_missing_total{shard="4"}` | 97.34 |
| `game_input_missing_total{shard="5"}` | 69.92 |
| `game_ticks_total{shard="0"}` | 99.07 |
| `game_ticks_total{shard="1"}` | 99.89 |
| `game_ticks_total{shard="2"}` | 99.05 |
| `game_ticks_total{shard="3"}` | 99.06 |
| `game_ticks_total{shard="4"}` | 99.95 |
| `game_ticks_total{shard="5"}` | 79.25 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 3.78 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 2.18 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 2.87 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 2.06 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 2.72 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 4.12 |
| `zone_saves_total{shard="0"}` | 11.22 |
| `zone_saves_total{shard="1"}` | 13.02 |
| `zone_saves_total{shard="2"}` | 10.6 |
| `zone_saves_total{shard="3"}` | 10.82 |
| `zone_saves_total{shard="4"}` | 12.91 |
| `zone_saves_total{shard="5"}` | 8.76 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 8996 B/s, up 390 B/s per client; 20 deltas/s, 450 B per delta
- rtt ms {"count":947083,"max":22.27,"p10":0.04,"p50":0.06,"p90":0.12,"p99":0.2}; delta gap ms {"count":4799116,"max":188.42,"p10":48.9,"p50":50.18,"p90":51.46,"p99":62.21}
- transfers {"done":2205,"failed":0,"measured":302}, ms {"count":302,"max":194.56,"p10":58.62,"p50":84.48,"p90":122.88,"p99":152.57}
- actions {"casts":98931,"invalid":5640,"ok":292783,"rate_limited":0,"sent":298615,"spawn_requests":190,"unsupported":0}; chat {"received":250619,"sent":7832}; market {"browses":398,"ok":511,"refused":0,"sent":511}
- client {"corrections":79498,"decode_errors":0,"max_entities_in_view":212,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 357.2 / 371.7 | 345.1 | 581 / 616.8 |
| api | 1.3 / 4 | 1.6 | 35.2 / 35.8 |
| loadbot | 208.6 / 216.9 | 204.9 | 1023 / 1048.5 |
| postgres | 8.9 / 9.7 | - | 157.5 / 159.3 |
| redis | 7.1 / 7.3 | - | 74.8 / 86.7 |

## Redis and Postgres

- Redis 1113.8 ops/s, in 352.4 KB/s, out 78.8 KB/s, used 74.9 MB
  - `psetex` 426.1/s, 11.5 µs a call, p50 5.023 / p99 85.503 µs
  - `get` 125.4/s, 8.6 µs a call, p50 5.023 / p99 64.255 µs
  - `del` 93.8/s, 7 µs a call, p50 5.023 / p99 52.223 µs
  - `evalsha` 90.5/s, 109.6 µs a call, p50 84.479 / p99 622.591 µs
  - `set` 69.6/s, 16.2 µs a call, p50 10.047 / p99 103.423 µs
  - `hsetnx` 69.1/s, 24.2 µs a call, p50 15.039 / p99 145.407 µs
  - `lpush` 69.1/s, 4.7 µs a call, p50 3.007 / p99 36.095 µs
  - `rpush` 69.1/s, 8 µs a call, p50 6.015 / p99 60.159 µs
- Postgres 19.4 commits/s, rows/s {"inserted":26.8,"updated":42.9,"deleted":1.1,"fetched":353.2}; statements 19127 (1864 ms), COMMIT mean 0.001 ms, max 0.1 ms
  - 136 × 1.644 ms (max 11.21, total 223.6): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 809 × 0.263 ms (max 4.79, total 212.4): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 1164 × 0.14 ms (max 5.55, total 162.4): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 809 × 0.19 ms (max 2.98, total 153.6): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 809 × 0.165 ms (max 2.57, total 133.5): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 640 × 0.16 ms (max 1.67, total 102.2): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 573 × 0.161 ms (max 4.17, total 92): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 302 × 0.227 ms (max 1.61, total 68.5): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 809 × 0.073 ms (max 16.53, total 59.1): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
  - 809 × 0.064 ms (max 2.1, total 51.6): `SELECT count(*) FROM items WHERE uid = ANY($1)`
- Tables (rows in the window):
  - `character_quests`: ins 1513, upd 1728, del 0, seq 0, idx 3539
  - `items`: ins 144, upd 1504, del 120, seq 12, idx 5927
  - `characters`: ins 0, upd 1103, del 0, seq 0, idx 6163
  - `chat_log`: ins 746, upd 0, del 0, seq 0, idx 0
  - `character_ledger`: ins 653, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 63, upd 573, del 0, seq 0, idx 636
  - `users`: ins 0, upd 42, del 0, seq 0, idx 292
  - `market_listings`: ins 25, upd 13, del 0, seq 12, idx 419
  - `mail`: ins 36, upd 0, del 0, seq 46, idx 289
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 298
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 251
  - `guild_members`: ins 0, upd 0, del 0, seq 0, idx 298
