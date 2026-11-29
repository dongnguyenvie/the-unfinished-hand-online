# Zone load run `cap2-600`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 600 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 43.9 s of setup. 600/600 bots ready, 13 zone instances (at most 3 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 600 |
| ready | 600 |
| zoneRooms | 13 |
| roomsPerShardMax | 3 |
| zoneStepP99Us | `{"shard":1,"median":103,"worst":221}` |
| publishP99Us | `{"shard":5,"median":650,"worst":821}` |
| latenessP99Us | `{"shard":1,"median":2,"worst":5155}` |
| workCores | 0.106 |
| shardBusyPctMax | 4 |
| egressKbS | 4919.5 |
| ingressKbS | 224.6 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 6.5 |
| savesPerS | 19.9 |
| transfers | `{"done":555,"failed":0,"measured":86}` |
| transferMs | `{"count":86,"max":80.9,"p10":33.53,"p50":52.48,"p90":67.07,"p99":80.9}` |
| disconnects | 0 |
| corrections | 12561 |
| pgCommitsPerS | 12.7 |
| pgActiveMsPerCommit | 1.149 |
| pgCommitMs | `{"mean":0.001,"max":0}` |
| pgStatementMsMean | 0.046 |
| redisCmdPerS | 399.4 |
| redisUsecPerCall | 14.85 |
| redisP99Usec | 335.871 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 28 | 51 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 69 | 93 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 73 | 81 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 103 | 221 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 39 | 55 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 77 | 96 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 39 | 58 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 75 | 103 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 20 | 31 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 80 | 101 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 61 | 66 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 85 | 123 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 1 | 36 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 1 | 36 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 2 | 5155 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 2 | 5155 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 1 | 4811 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1 | 4811 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 34 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 34 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 2 | 4151 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 2 | 4151 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 2 | 17 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 2 | 17 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 71 | 105 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 283 | 323 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 307 | 398 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 307 | 398 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 577 | 656 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 622 | 693 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 649 | 821 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 649 | 821 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 128 | 208 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 293 | 348 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 302 | 457 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 302 | 457 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 111 | 136 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 355 | 458 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 372 | 478 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 372 | 478 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 23 | 36 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 562 | 619 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 581 | 635 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 581 | 635 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 468 | 518 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 633 | 713 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 650 | 746 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 650 | 746 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 8562.58 |
| `game_busy_us_total{shard="1"}` | 39845.92 |
| `game_busy_us_total{shard="2"}` | 9832.19 |
| `game_busy_us_total{shard="3"}` | 11135.68 |
| `game_busy_us_total{shard="4"}` | 13161.02 |
| `game_busy_us_total{shard="5"}` | 23490.58 |
| `game_bytes_out_total{shard="0"}` | 288913.45 |
| `game_bytes_out_total{shard="1"}` | 1907567.84 |
| `game_bytes_out_total{shard="2"}` | 324434.86 |
| `game_bytes_out_total{shard="3"}` | 405332.33 |
| `game_bytes_out_total{shard="4"}` | 751804.81 |
| `game_bytes_out_total{shard="5"}` | 1359540.42 |
| `game_frames_total{shard="0"}` | 1617.18 |
| `game_frames_total{shard="1"}` | 8784.45 |
| `game_frames_total{shard="2"}` | 2072.37 |
| `game_frames_total{shard="3"}` | 2210.3 |
| `game_frames_total{shard="4"}` | 3231.18 |
| `game_frames_total{shard="5"}` | 5282.42 |
| `game_input_late_total{shard="0"}` | 0.47 |
| `game_input_late_total{shard="1"}` | 0.62 |
| `game_input_late_total{shard="2"}` | 0.43 |
| `game_input_late_total{shard="5"}` | 0.65 |
| `game_input_missing_total{shard="0"}` | 0.47 |
| `game_input_missing_total{shard="1"}` | 1.1 |
| `game_input_missing_total{shard="2"}` | 0.98 |
| `game_input_missing_total{shard="3"}` | 0.37 |
| `game_input_missing_total{shard="4"}` | 0.45 |
| `game_input_missing_total{shard="5"}` | 0.95 |
| `game_ticks_total{shard="0"}` | 40 |
| `game_ticks_total{shard="1"}` | 60 |
| `game_ticks_total{shard="2"}` | 40 |
| `game_ticks_total{shard="3"}` | 40 |
| `game_ticks_total{shard="4"}` | 40 |
| `game_ticks_total{shard="5"}` | 40 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 0.72 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 2.06 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 0.96 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 0.74 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 0.5 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 0.49 |
| `zone_saves_total{shard="0"}` | 1.82 |
| `zone_saves_total{shard="1"}` | 7.2 |
| `zone_saves_total{shard="2"}` | 2.13 |
| `zone_saves_total{shard="3"}` | 2.08 |
| `zone_saves_total{shard="4"}` | 2.41 |
| `zone_saves_total{shard="5"}` | 4.28 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 8416 B/s, up 383 B/s per client; 20 deltas/s, 421 B per delta
- rtt ms {"count":282642,"max":1.8,"p10":0.05,"p50":0.07,"p90":0.12,"p99":0.16}; delta gap ms {"count":1439864,"max":61.18,"p10":49.92,"p50":50.18,"p90":50.18,"p99":50.43}
- transfers {"done":555,"failed":0,"measured":86}, ms {"count":86,"max":80.9,"p10":33.53,"p50":52.48,"p90":67.07,"p99":80.9}
- actions {"casts":29453,"invalid":1002,"ok":51860,"rate_limited":0,"sent":52900,"spawn_requests":12,"unsupported":0}; chat {"received":69344,"sent":2357}; market {"browses":77,"ok":86,"refused":0,"sent":86}
- client {"corrections":12561,"decode_errors":0,"max_entities_in_view":216,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 150.2 / 157.1 | 152.8 | 392 / 394.7 |
| api | 0.4 / 2 | 0.6 | 47.5 / 47.8 |
| loadbot | 61.1 / 63.8 | 62 | 470.2 / 517.5 |
| postgres | 6.5 / 11.5 | - | 124.3 / 128.5 |
| redis | 4.2 / 5.9 | - | 21.6 / 25.2 |

## Redis and Postgres

- Redis 399.4 ops/s, in 130.2 KB/s, out 62.7 KB/s, used 17.5 MB
  - `psetex` 131.9/s, 4.1 µs a call, p50 3.007 / p99 22.015 µs
  - `del` 42.5/s, 6.4 µs a call, p50 5.023 / p99 55.039 µs
  - `evalsha` 36.3/s, 92.8 µs a call, p50 78.335 / p99 335.871 µs
  - `get` 33.8/s, 6.1 µs a call, p50 5.023 / p99 48.127 µs
  - `set` 22.1/s, 11.5 µs a call, p50 10.047 / p99 60.159 µs
  - `hsetnx` 21.5/s, 17.2 µs a call, p50 14.015 / p99 77.311 µs
  - `rpush` 21.5/s, 8 µs a call, p50 6.015 / p99 41.215 µs
  - `lpush` 21.5/s, 5.2 µs a call, p50 4.015 / p99 16.063 µs
- Postgres 12.7 commits/s, rows/s {"inserted":38.1,"updated":26.8,"deleted":2,"fetched":266.7}; statements 14399 (661 ms), COMMIT mean 0.001 ms, max 0.0 ms
  - 167 × 1.001 ms (max 3.75, total 167.2): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 614 × 0.127 ms (max 0.66, total 77.9): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 614 × 0.114 ms (max 0.79, total 70): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 614 × 0.096 ms (max 0.87, total 59.2): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 933 × 0.058 ms (max 0.72, total 54.6): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 553 × 0.064 ms (max 0.43, total 35.3): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 2909 × 0.011 ms (max 0.51, total 31.3): `SELECT $2 FROM ONLY "public"."characters" x WHERE "id" OPERATOR(pg_catalog.=) $1 FOR KEY S`
  - 405 × 0.074 ms (max 0.46, total 29.9): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 614 × 0.027 ms (max 0.29, total 16.3): `DELETE FROM items WHERE ((owner_kind = $5 AND owner_id = $1) OR (owner_kind = $6 AND owner`
  - 614 × 0.025 ms (max 0.38, total 15.6): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
- Tables (rows in the window):
  - `character_quests`: ins 2909, upd 1080, del 0, seq 0, idx 4075
  - `items`: ins 247, upd 991, del 236, seq 0, idx 4028
  - `chat_log`: ins 777, upd 0, del 0, seq 0, idx 0
  - `characters`: ins 0, upd 696, del 0, seq 0, idx 5537
  - `character_hourly`: ins 121, upd 429, del 0, seq 0, idx 550
  - `character_ledger`: ins 505, upd 0, del 0, seq 0, idx 0
  - `mail`: ins 20, upd 0, del 0, seq 0, idx 105
  - `market_listings`: ins 11, upd 6, del 0, seq 0, idx 141
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 1
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 76
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 86
  - `users`: ins 0, upd 0, del 0, seq 0, idx 76
