# Zone load run `cap-400`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 400 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 46.1 s of setup. 400/400 bots ready, 9 zone instances (at most 3 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 400 |
| ready | 400 |
| zoneRooms | 9 |
| roomsPerShardMax | 3 |
| zoneStepP99Us | `{"shard":1,"median":100,"worst":118}` |
| publishP99Us | `{"shard":1,"median":683,"worst":805}` |
| latenessP99Us | `{"shard":3,"median":2,"worst":509}` |
| workCores | 0.064 |
| shardBusyPctMax | 3.9 |
| egressKbS | 2843.5 |
| ingressKbS | 301.4 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 5262.8 |
| savesPerS | 13.3 |
| transfers | `{"done":370,"failed":3,"measured":57}` |
| transferMs | `{"count":57,"max":76.29,"p50":49.92,"p90":70.66,"p99":76.29}` |
| disconnects | 0 |
| corrections | 3618 |
| pgCommitsPerS | 13.5 |
| pgActiveMsPerCommit | 1.38 |
| pgCommitMs | `{"mean":0.001,"max":0.2}` |
| pgStatementMsMean | 0.049 |
| redisCmdPerS | 302 |
| redisUsecPerCall | 16.5 |
| redisP99Usec | 391.167 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 36 | 41 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 47 | 70 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 70 | 80 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 100 | 113 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 26 | 48 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 75 | 118 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 34 | 40 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 47 | 81 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 23 | 27 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 31 | 80 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 1 | 3 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 1 | 3 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 1 | 30 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 1 | 30 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 1 | 29 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1 | 29 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 2 | 509 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 2 | 509 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 3 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 2 | 5 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 2 | 5 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 225 | 254 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 235 | 269 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 241 | 274 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 241 | 274 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 545 | 655 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 657 | 787 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 683 | 805 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 683 | 805 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 55 | 61 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 332 | 395 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 357 | 421 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 357 | 421 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 136 | 236 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 197 | 271 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 206 | 280 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 206 | 280 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 115 | 130 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 120 | 136 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 126 | 251 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 126 | 251 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 5259.86 |
| `game_busy_us_total{shard="1"}` | 38587.38 |
| `game_busy_us_total{shard="2"}` | 9074.75 |
| `game_busy_us_total{shard="3"}` | 7794.13 |
| `game_busy_us_total{shard="4"}` | 2819.22 |
| `game_busy_us_total{shard="5"}` | 0.08 |
| `game_bytes_out_total{shard="0"}` | 165121.83 |
| `game_bytes_out_total{shard="1"}` | 1990511.37 |
| `game_bytes_out_total{shard="2"}` | 347974.96 |
| `game_bytes_out_total{shard="3"}` | 306534.71 |
| `game_bytes_out_total{shard="4"}` | 101579.27 |
| `game_frames_total{shard="0"}` | 849.58 |
| `game_frames_total{shard="1"}` | 9516.4 |
| `game_frames_total{shard="2"}` | 1820.13 |
| `game_frames_total{shard="3"}` | 1771.94 |
| `game_frames_total{shard="4"}` | 627.72 |
| `game_input_late_total{shard="0"}` | 403.5 |
| `game_input_late_total{shard="1"}` | 1862.89 |
| `game_input_late_total{shard="2"}` | 384.04 |
| `game_input_late_total{shard="3"}` | 69.22 |
| `game_input_late_total{shard="4"}` | 24.02 |
| `game_input_missing_total{shard="0"}` | 369.85 |
| `game_input_missing_total{shard="1"}` | 1708.88 |
| `game_input_missing_total{shard="2"}` | 352.58 |
| `game_input_missing_total{shard="3"}` | 65.3 |
| `game_input_missing_total{shard="4"}` | 22.53 |
| `game_ticks_total{shard="0"}` | 20 |
| `game_ticks_total{shard="1"}` | 60 |
| `game_ticks_total{shard="2"}` | 40 |
| `game_ticks_total{shard="3"}` | 40 |
| `game_ticks_total{shard="4"}` | 20 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 0.07 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 2.27 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 0.73 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 0.12 |
| `zone_saves_total{shard="0"}` | 1.36 |
| `zone_saves_total{shard="1"}` | 7.55 |
| `zone_saves_total{shard="2"}` | 1.86 |
| `zone_saves_total{shard="3"}` | 1.89 |
| `zone_saves_total{shard="4"}` | 0.67 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 7318 B/s, up 772 B/s per client; 20 deltas/s, 366 B per delta
- rtt ms {"count":189429,"max":196.61,"p50":0.06,"p90":0.12,"p99":0.18}; delta gap ms {"count":959870,"max":225.28,"p50":50.18,"p90":50.18,"p99":50.43}
- transfers {"done":370,"failed":3,"measured":57}, ms {"count":57,"max":76.29,"p50":49.92,"p90":70.66,"p99":76.29}
- actions {"casts":19185,"invalid":1312,"ok":32048,"rate_limited":0,"sent":33381,"spawn_requests":77,"unsupported":0}; chat {"received":37265,"sent":1574}; market {"browses":169,"ok":13,"refused":0,"sent":13}
- client {"corrections":3618,"decode_errors":0,"max_entities_in_view":193,"resyncs":0}; disconnects {}; errors {"transfer":{"count":3,"first":"/v1/mmo/transfer: {\"title\":\"Forbidden\",\"status\":403,\"code\":\"FORBIDDEN\",\"detail\":\"the zone needs a higher level\",\"requestId\":\"01a224da-5402-7687-a356-902731e927e"}}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 96.8 / 101.3 | 98.8 | 363.1 / 368.5 |
| api | 0.4 / 1.6 | 0.6 | 48.7 / 48.7 |
| loadbot | 40.6 / 88.6 | 49.1 | 473.9 / 473.9 |
| postgres | 5.2 / 8.1 | - | 137.7 / 139.6 |
| redis | 3 / 3.8 | - | 16.1 / 17.7 |

## Redis and Postgres

- Redis 302 ops/s, in 99.2 KB/s, out 62.2 KB/s, used 11.8 MB
  - `psetex` 88.3/s, 4 µs a call, p50 3.007 / p99 17.023 µs
  - `del` 35.5/s, 7 µs a call, p50 5.023 / p99 52.223 µs
  - `evalsha` 29.9/s, 97.7 µs a call, p50 75.263 / p99 391.167 µs
  - `get` 21/s, 6.3 µs a call, p50 5.023 / p99 51.199 µs
  - `set` 15.5/s, 11.9 µs a call, p50 10.047 / p99 61.183 µs
  - `lpush` 14.9/s, 5.7 µs a call, p50 4.015 / p99 16.063 µs
  - `rpush` 14.9/s, 9.4 µs a call, p50 7.007 / p99 59.135 µs
  - `hsetnx` 14.9/s, 20.6 µs a call, p50 16.063 / p99 126.463 µs
- Postgres 13.5 commits/s, rows/s {"inserted":32.6,"updated":52.2,"deleted":1.5,"fetched":309.3}; statements 16244 (791 ms), COMMIT mean 0.001 ms, max 0.2 ms
  - 217 × 0.777 ms (max 3.16, total 168.6): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 881 × 0.13 ms (max 1.53, total 114.9): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 881 × 0.117 ms (max 0.97, total 102.9): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 881 × 0.104 ms (max 0.71, total 92): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 1050 × 0.068 ms (max 1.28, total 71): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 641 × 0.065 ms (max 0.58, total 41.7): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 881 × 0.041 ms (max 0.91, total 35.7): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 434 × 0.071 ms (max 0.52, total 31): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 881 × 0.029 ms (max 0.65, total 25.2): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
  - 881 × 0.023 ms (max 0.48, total 20.5): `DELETE FROM items WHERE ((owner_kind = $5 AND owner_id = $1) OR (owner_kind = $6 AND owner`
- Tables (rows in the window):
  - `character_quests`: ins 2163, upd 3001, del 0, seq 0, idx 5225
  - `items`: ins 184, upd 1586, del 180, seq 0, idx 5418
  - `chat_log`: ins 984, upd 0, del 0, seq 0, idx 0
  - `characters`: ins 0, upd 939, del 0, seq 0, idx 5260
  - `character_hourly`: ins 90, upd 548, del 0, seq 0, idx 642
  - `character_ledger`: ins 461, upd 0, del 0, seq 0, idx 2
  - `economy_daily`: ins 2, upd 0, del 0, seq 0, idx 2
  - `seasons`: ins 1, upd 0, del 0, seq 0, idx 2
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 3
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 52
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 61
  - `users`: ins 0, upd 0, del 0, seq 0, idx 52
