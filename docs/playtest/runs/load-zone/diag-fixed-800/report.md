# Zone load run `diag-fixed-800`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 800 --zones 0:0,0:-1,1:0,-1:0 --duration 60s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 60 s after 73 s of setup. 800/800 bots ready, 16 zone instances (at most 4 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 800 |
| ready | 800 |
| zoneRooms | 16 |
| roomsPerShardMax | 4 |
| zoneStepP99Us | `{"shard":1,"median":121,"worst":161}` |
| publishP99Us | `{"shard":1,"median":752,"worst":1057}` |
| latenessP99Us | `{"shard":0,"median":3,"worst":4307}` |
| workCores | 0.145 |
| shardBusyPctMax | 4.6 |
| egressKbS | 6788.4 |
| ingressKbS | 299.8 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 36.9 |
| savesPerS | 26.5 |
| transfers | `{"done":630,"failed":392,"measured":37}` |
| transferMs | `{"count":37,"max":83.46,"p10":28.29,"p50":47.1,"p90":69.12,"p99":83.46}` |
| disconnects | 0 |
| corrections | 16568 |
| pgCommitsPerS | 10.6 |
| pgActiveMsPerCommit | 1.153 |
| pgCommitMs | `{"mean":0.001,"max":0}` |
| pgStatementMsMean | 0.041 |
| redisCmdPerS | 492 |
| redisUsecPerCall | 15.18 |
| redisP99Usec | 299.007 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 30 | 42 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 99 | 121 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 89 | 96 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 121 | 139 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 67 | 74 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 91 | 144 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 73 | 79 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 102 | 147 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 63 | 71 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 87 | 161 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 36 | 38 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 103 | 137 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 3 | 4307 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 3 | 4307 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 2 | 3 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 2 | 3 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 2 | 3 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 2 | 3 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 3 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 3 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 1 | 4 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 1 | 4 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 2 | 3 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 3 | 3459 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 3 | 3459 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 44 | 98 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 495 | 601 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 537 | 661 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 537 | 661 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 678 | 757 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 714 | 803 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 752 | 1002 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 752 | 1002 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 428 | 512 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 692 | 744 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 705 | 797 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 705 | 797 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 332 | 586 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 699 | 778 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 720 | 808 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 720 | 808 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 376 | 406 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 423 | 458 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 448 | 868 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 448 | 868 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 116 | 121 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 514 | 546 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 545 | 1057 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 545 | 1057 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 18683.84 |
| `game_busy_us_total{shard="1"}` | 45504.27 |
| `game_busy_us_total{shard="2"}` | 23913.27 |
| `game_busy_us_total{shard="3"}` | 22424.99 |
| `game_busy_us_total{shard="4"}` | 17433.19 |
| `game_busy_us_total{shard="5"}` | 17347.11 |
| `game_bytes_out_total{shard="0"}` | 749713.27 |
| `game_bytes_out_total{shard="1"}` | 2224043.28 |
| `game_bytes_out_total{shard="2"}` | 1191924.57 |
| `game_bytes_out_total{shard="3"}` | 1231542.17 |
| `game_bytes_out_total{shard="4"}` | 789683.12 |
| `game_bytes_out_total{shard="5"}` | 764390.69 |
| `game_frames_total{shard="0"}` | 3695.12 |
| `game_frames_total{shard="1"}` | 10485.08 |
| `game_frames_total{shard="2"}` | 5095.2 |
| `game_frames_total{shard="3"}` | 4919.13 |
| `game_frames_total{shard="4"}` | 3979.57 |
| `game_frames_total{shard="5"}` | 3942.63 |
| `game_input_late_total{shard="0"}` | 1.42 |
| `game_input_late_total{shard="1"}` | 5.73 |
| `game_input_late_total{shard="2"}` | 1.85 |
| `game_input_late_total{shard="3"}` | 1.45 |
| `game_input_late_total{shard="4"}` | 2.83 |
| `game_input_late_total{shard="5"}` | 4.12 |
| `game_input_missing_total{shard="0"}` | 2.27 |
| `game_input_missing_total{shard="1"}` | 6.33 |
| `game_input_missing_total{shard="2"}` | 2.1 |
| `game_input_missing_total{shard="3"}` | 1.7 |
| `game_input_missing_total{shard="4"}` | 2.98 |
| `game_input_missing_total{shard="5"}` | 4.12 |
| `game_ticks_total{shard="0"}` | 80 |
| `game_ticks_total{shard="1"}` | 59 |
| `game_ticks_total{shard="2"}` | 39.33 |
| `game_ticks_total{shard="3"}` | 39.33 |
| `game_ticks_total{shard="4"}` | 39.33 |
| `game_ticks_total{shard="5"}` | 59 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 1.3 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 5.18 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 1.48 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 0.72 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 1.6 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 0.03 |
| `zone_saves_total{shard="0"}` | 3.55 |
| `zone_saves_total{shard="1"}` | 7.2 |
| `zone_saves_total{shard="2"}` | 4.13 |
| `zone_saves_total{shard="3"}` | 3.82 |
| `zone_saves_total{shard="4"}` | 3.95 |
| `zone_saves_total{shard="5"}` | 3.87 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 8847 B/s, up 384 B/s per client; 20 deltas/s, 442 B per delta
- rtt ms {"count":188023,"max":1.94,"p10":0.05,"p50":0.08,"p90":0.14,"p99":0.21}; delta gap ms {"count":959916,"max":67.58,"p10":49.92,"p50":50.18,"p90":50.43,"p99":50.69}
- transfers {"done":630,"failed":392,"measured":37}, ms {"count":37,"max":83.46,"p10":28.29,"p50":47.1,"p90":69.12,"p99":83.46}
- actions {"casts":19412,"invalid":1377,"ok":56943,"rate_limited":0,"sent":58444,"spawn_requests":27,"unsupported":0}; chat {"received":39938,"sent":1486}; market {"browses":105,"ok":88,"refused":0,"sent":88}
- client {"corrections":16568,"decode_errors":0,"max_entities_in_view":216,"resyncs":0}; disconnects {}; errors {"transfer":{"count":340,"first":"/v1/mmo/transfer: {\"title\":\"Forbidden\",\"status\":403,\"code\":\"FORBIDDEN\",\"detail\":\"the zone needs a higher level\",\"requestId\":\"01a224fd-743b-714c-bc8a-d6c1530aaec"}}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 190.1 / 203.8 | 191.4 | 470.5 / 544.5 |
| api | 0.6 / 1.4 | 0.5 | 40.6 / 43.3 |
| loadbot | 79.5 / 82.1 | 80.3 | 663 / 893.4 |
| postgres | 9.4 / 11.9 | - | 139.6 / 140.1 |
| redis | 5.5 / 6.3 | - | 27.9 / 30.4 |

## Redis and Postgres

- Redis 491.9 ops/s, in 154.5 KB/s, out 54.3 KB/s, used 24.4 MB
  - `psetex` 173.4/s, 4.6 µs a call, p50 3.007 / p99 24.063 µs
  - `del` 49.3/s, 7.3 µs a call, p50 5.023 / p99 53.247 µs
  - `get` 44/s, 5.8 µs a call, p50 5.023 / p99 34.047 µs
  - `evalsha` 43.2/s, 97.5 µs a call, p50 80.383 / p99 299.007 µs
  - `set` 28.9/s, 10.7 µs a call, p50 10.047 / p99 47.103 µs
  - `hsetnx` 28.4/s, 18.8 µs a call, p50 15.039 / p99 123.391 µs
  - `lpush` 28.4/s, 5.8 µs a call, p50 4.015 / p99 17.023 µs
  - `rpush` 28.4/s, 7.3 µs a call, p50 6.015 / p99 35.071 µs
- Postgres 10.6 commits/s, rows/s {"inserted":9.7,"updated":7.9,"deleted":0.4,"fetched":119.6}; statements 3632 (148 ms), COMMIT mean 0.001 ms, max 0.0 ms
  - 405 × 0.064 ms (max 0.6, total 26.1): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 30 × 0.653 ms (max 2.37, total 19.6): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 100 × 0.128 ms (max 0.76, total 12.8): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 100 × 0.12 ms (max 0.39, total 12): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 100 × 0.115 ms (max 0.72, total 11.5): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 94 × 0.064 ms (max 0.26, total 6.1): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 48 × 0.118 ms (max 0.38, total 5.7): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 43 × 0.119 ms (max 0.41, total 5.1): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 100 × 0.045 ms (max 0.24, total 4.5): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 361 × 0.01 ms (max 0.23, total 3.7): `SELECT 1 FROM ONLY "public"."characters" x WHERE "id" OPERATOR(pg_catalog.=) $1 FOR KEY SH`
- Tables (rows in the window):
  - `character_quests`: ins 361, upd 73, del 0, seq 0, idx 482
  - `items`: ins 29, upd 174, del 26, seq 0, idx 795
  - `characters`: ins 0, upd 148, del 0, seq 0, idx 1248
  - `chat_log`: ins 114, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 17, upd 77, del 0, seq 0, idx 94
  - `character_ledger`: ins 46, upd 0, del 0, seq 0, idx 0
  - `market_listings`: ins 3, upd 0, del 0, seq 0, idx 62
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 38
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 48
  - `users`: ins 0, upd 0, del 0, seq 0, idx 38
  - `zone_instances`: ins 0, upd 0, del 0, seq 0, idx 43
  - `mail`: ins 0, upd 0, del 0, seq 0, idx 48
