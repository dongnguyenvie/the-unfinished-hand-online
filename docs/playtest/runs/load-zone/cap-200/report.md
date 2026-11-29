# Zone load run `cap-200`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 200 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 23 s of setup. 200/200 bots ready, 5 zone instances (at most 3 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 200 |
| ready | 200 |
| zoneRooms | 5 |
| roomsPerShardMax | 3 |
| zoneStepP99Us | `{"shard":1,"median":82,"worst":177}` |
| publishP99Us | `{"shard":1,"median":504,"worst":1232}` |
| latenessP99Us | `{"shard":1,"median":3,"worst":21}` |
| workCores | 0.036 |
| shardBusyPctMax | 2.8 |
| egressKbS | 1600.8 |
| ingressKbS | 107.3 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 1136.2 |
| savesPerS | 6.7 |
| transfers | `{"done":179,"failed":0,"measured":27}` |
| transferMs | `{"count":27,"max":74.24,"p50":57.34,"p90":62.98,"p99":74.24}` |
| disconnects | 0 |
| corrections | 3783 |
| pgCommitsPerS | 12.8 |
| pgActiveMsPerCommit | 1.267 |
| pgCommitMs | `{"mean":0.001,"max":0}` |
| pgStatementMsMean | 0.053 |
| redisCmdPerS | 188.4 |
| redisUsecPerCall | 19.76 |
| redisP99Usec | 446.463 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 43 | 68 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 65 | 162 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 53 | 80 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 82 | 177 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 36 | 55 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 48 | 100 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 1 | 3 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 1 | 3 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 2 | 3 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 3 | 21 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 3 | 21 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 1 | 4 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1 | 4 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 171 | 271 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 190 | 427 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 206 | 497 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 206 | 497 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 357 | 573 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 469 | 841 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 504 | 1232 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 504 | 1232 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 116 | 160 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 124 | 254 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 131 | 281 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 131 | 281 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 4842.3 |
| `game_busy_us_total{shard="1"}` | 27820.28 |
| `game_busy_us_total{shard="2"}` | 3256.85 |
| `game_busy_us_total{shard="3"}` | 0.47 |
| `game_busy_us_total{shard="4"}` | 0.43 |
| `game_busy_us_total{shard="5"}` | 0.78 |
| `game_bytes_out_total{shard="0"}` | 167816.94 |
| `game_bytes_out_total{shard="1"}` | 1388143.13 |
| `game_bytes_out_total{shard="2"}` | 83243.83 |
| `game_frames_total{shard="0"}` | 848.44 |
| `game_frames_total{shard="1"}` | 6321.87 |
| `game_frames_total{shard="2"}` | 527.09 |
| `game_input_late_total{shard="0"}` | 123.93 |
| `game_input_late_total{shard="1"}` | 423.15 |
| `game_input_late_total{shard="2"}` | 43.02 |
| `game_input_missing_total{shard="0"}` | 114.41 |
| `game_input_missing_total{shard="1"}` | 391.98 |
| `game_input_missing_total{shard="2"}` | 39.7 |
| `game_ticks_total{shard="0"}` | 20 |
| `game_ticks_total{shard="1"}` | 60 |
| `game_ticks_total{shard="2"}` | 20 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 1.05 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 2.55 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 0.22 |
| `zone_saves_total{shard="0"}` | 1.08 |
| `zone_saves_total{shard="1"}` | 5.02 |
| `zone_saves_total{shard="2"}` | 0.62 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 8233 B/s, up 550 B/s per client; 20 deltas/s, 412 B per delta
- rtt ms {"count":94298,"max":186.37,"p50":0.06,"p90":0.11,"p99":0.14}; delta gap ms {"count":479992,"max":55.3,"p50":50.18,"p90":50.18,"p99":50.18}
- transfers {"done":179,"failed":0,"measured":27}, ms {"count":27,"max":74.24,"p50":57.34,"p90":62.98,"p99":74.24}
- actions {"casts":9609,"invalid":579,"ok":16594,"rate_limited":0,"sent":17220,"spawn_requests":28,"unsupported":0}; chat {"received":17040,"sent":799}; market {"browses":33,"ok":19,"refused":0,"sent":19}
- client {"corrections":3783,"decode_errors":0,"max_entities_in_view":193,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 77.4 / 83.9 | 79 | 204.3 / 209.3 |
| api | 0.3 / 2.1 | 0.6 | 48.3 / 48.4 |
| loadbot | 22.9 / 67 | 25.7 | 233.4 / 261.6 |
| postgres | 4.7 / 8.4 | - | 135 / 137.4 |
| redis | 2.2 / 3.2 | - | 10.4 / 12 |

## Redis and Postgres

- Redis 188.5 ops/s, in 62.3 KB/s, out 49.3 KB/s, used 6.7 MB
  - `psetex` 44.5/s, 4.2 µs a call, p50 3.007 / p99 21.119 µs
  - `del` 26/s, 8.3 µs a call, p50 6.015 / p99 83.455 µs
  - `evalsha` 20.7/s, 109.3 µs a call, p50 80.383 / p99 446.463 µs
  - `hmget` 9.7/s, 9.8 µs a call, p50 6.015 / p99 63.231 µs
  - `set` 8.9/s, 13.1 µs a call, p50 10.047 / p99 78.335 µs
  - `get` 8.9/s, 7.8 µs a call, p50 5.023 / p99 58.111 µs
  - `zadd` 8.7/s, 14.3 µs a call, p50 10.047 / p99 88.063 µs
  - `srem` 8.7/s, 8.4 µs a call, p50 6.015 / p99 56.063 µs
- Postgres 12.8 commits/s, rows/s {"inserted":24.6,"updated":58,"deleted":0.9,"fetched":333.1}; statements 13901 (740 ms), COMMIT mean 0.001 ms, max 0.0 ms
  - 209 × 0.645 ms (max 2.61, total 134.8): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 841 × 0.135 ms (max 1.33, total 113.6): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 841 × 0.114 ms (max 0.58, total 95.9): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 841 × 0.113 ms (max 0.94, total 95.1): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 871 × 0.079 ms (max 5.16, total 68.7): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 443 × 0.099 ms (max 0.77, total 44.1): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 521 × 0.063 ms (max 0.48, total 33.1): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 841 × 0.038 ms (max 0.72, total 31.6): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 841 × 0.029 ms (max 0.43, total 24.6): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
  - 841 × 0.022 ms (max 0.33, total 18.7): `DELETE FROM items WHERE ((owner_kind = 0 AND owner_id = $1) OR (owner_kind = 1 AND owner_i`
- Tables (rows in the window):
  - `character_quests`: ins 1177, upd 3842, del 0, seq 0, idx 5046
  - `items`: ins 111, upd 1596, del 98, seq 0, idx 5181
  - `characters`: ins 0, upd 868, del 0, seq 0, idx 3858
  - `chat_log`: ins 839, upd 0, del 0, seq 0, idx 0
  - `character_ledger`: ins 527, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 49, upd 472, del 0, seq 0, idx 521
  - `market_listings`: ins 13, upd 6, del 0, seq 0, idx 80
  - `mail`: ins 12, upd 0, del 0, seq 0, idx 41
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 4
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 21
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 27
  - `users`: ins 0, upd 0, del 0, seq 0, idx 21
