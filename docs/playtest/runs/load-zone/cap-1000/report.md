# Zone load run `cap-1000`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 1000 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 129.4 s of setup. 1000/1000 bots ready, 16 zone instances (at most 4 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 1000 |
| ready | 1000 |
| zoneRooms | 16 |
| roomsPerShardMax | 4 |
| zoneStepP99Us | `{"shard":1,"median":112,"worst":229}` |
| publishP99Us | `{"shard":2,"median":739,"worst":1411}` |
| latenessP99Us | `{"shard":1,"median":4,"worst":378}` |
| workCores | 0.149 |
| shardBusyPctMax | 4 |
| egressKbS | 5670.7 |
| ingressKbS | 1391 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 34396.3 |
| savesPerS | 32.9 |
| transfers | `{"done":1031,"failed":3,"measured":152}` |
| transferMs | `{"count":152,"max":82.43,"p50":59.39,"p90":75.26,"p99":81.41}` |
| disconnects | 0 |
| corrections | 1525 |
| pgCommitsPerS | 14.2 |
| pgActiveMsPerCommit | 1.192 |
| pgCommitMs | `{"mean":0.001,"max":0}` |
| pgStatementMsMean | 0.049 |
| redisCmdPerS | 609.6 |
| redisUsecPerCall | 14.35 |
| redisP99Usec | 290.815 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 64 | 79 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 109 | 181 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 55 | 67 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 112 | 191 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 60 | 67 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 104 | 229 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 48 | 63 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 92 | 120 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 65 | 83 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 106 | 133 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 64 | 70 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 94 | 117 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 3 | 5 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 3 | 5 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 4 | 13 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 4 | 13 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 3 | 33 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 3 | 33 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 23 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 23 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 1 | 5 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 1 | 5 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 1 | 378 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 1 | 378 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 450 | 478 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 506 | 581 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 539 | 940 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 539 | 940 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 387 | 456 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 642 | 742 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 689 | 1411 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 689 | 1411 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 511 | 569 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 694 | 779 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 739 | 1380 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 739 | 1380 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 189 | 237 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 416 | 453 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 429 | 471 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 429 | 471 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 470 | 537 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 547 | 591 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 616 | 1157 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 616 | 1157 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 446 | 497 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 516 | 545 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 538 | 968 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 538 | 968 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 39974.87 |
| `game_busy_us_total{shard="1"}` | 24383.63 |
| `game_busy_us_total{shard="2"}` | 28033.14 |
| `game_busy_us_total{shard="3"}` | 13779.61 |
| `game_busy_us_total{shard="4"}` | 22301.22 |
| `game_busy_us_total{shard="5"}` | 20923.13 |
| `game_bytes_out_total{shard="0"}` | 1606869.6 |
| `game_bytes_out_total{shard="1"}` | 982320.15 |
| `game_bytes_out_total{shard="2"}` | 1249902.98 |
| `game_bytes_out_total{shard="3"}` | 331268.68 |
| `game_bytes_out_total{shard="4"}` | 988143.49 |
| `game_bytes_out_total{shard="5"}` | 648281.06 |
| `game_frames_total{shard="0"}` | 9648.41 |
| `game_frames_total{shard="1"}` | 6017.52 |
| `game_frames_total{shard="2"}` | 6554.38 |
| `game_frames_total{shard="3"}` | 2562.9 |
| `game_frames_total{shard="4"}` | 6151.53 |
| `game_frames_total{shard="5"}` | 4738.61 |
| `game_input_late_total{shard="0"}` | 4198 |
| `game_input_late_total{shard="1"}` | 2796.06 |
| `game_input_late_total{shard="2"}` | 3392.6 |
| `game_input_late_total{shard="3"}` | 1693.52 |
| `game_input_late_total{shard="4"}` | 2663.17 |
| `game_input_late_total{shard="5"}` | 3247.44 |
| `game_input_missing_total{shard="0"}` | 3831.16 |
| `game_input_missing_total{shard="1"}` | 2548.97 |
| `game_input_missing_total{shard="2"}` | 3091.68 |
| `game_input_missing_total{shard="3"}` | 1544.69 |
| `game_input_missing_total{shard="4"}` | 2429.07 |
| `game_input_missing_total{shard="5"}` | 2959.98 |
| `game_ticks_total{shard="0"}` | 79.33 |
| `game_ticks_total{shard="1"}` | 60 |
| `game_ticks_total{shard="2"}` | 59.5 |
| `game_ticks_total{shard="3"}` | 39.67 |
| `game_ticks_total{shard="4"}` | 39.67 |
| `game_ticks_total{shard="5"}` | 40 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 1.51 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 1.72 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 2.37 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 0.82 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 1.39 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 0.82 |
| `zone_saves_total{shard="0"}` | 8.94 |
| `zone_saves_total{shard="1"}` | 5.22 |
| `zone_saves_total{shard="2"}` | 5.48 |
| `zone_saves_total{shard="3"}` | 3.08 |
| `zone_saves_total{shard="4"}` | 4.93 |
| `zone_saves_total{shard="5"}` | 5.28 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 5873 B/s, up 1424 B/s per client; 20 deltas/s, 294 B per delta
- rtt ms {"count":474863,"max":266.24,"p50":0.06,"p90":0.12,"p99":0.22}; delta gap ms {"count":2399664,"max":245.76,"p50":50.18,"p90":50.43,"p99":50.69}
- transfers {"done":1031,"failed":3,"measured":152}, ms {"count":152,"max":82.43,"p50":59.39,"p90":75.26,"p99":81.41}
- actions {"casts":45130,"invalid":4668,"ok":100057,"rate_limited":0,"sent":105034,"spawn_requests":315,"unsupported":0}; chat {"received":150432,"sent":3909}; market {"browses":574,"ok":0,"refused":0,"sent":0}
- client {"corrections":1525,"decode_errors":0,"max_entities_in_view":180,"resyncs":0}; disconnects {}; errors {"transfer":{"count":2,"first":"/v1/mmo/transfer: error sending request for url (http://127.0.0.1:51704/v1/mmo/transfer) (0)"}}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 211.9 / 231.2 | 213.8 | 496.7 / 522.9 |
| api | 0.4 / 1.3 | 0.9 | 37.2 / 37.4 |
| loadbot | 123.1 / 204.2 | 126.7 | 652.5 / 657.8 |
| postgres | 6.2 / 7.8 | - | 146 / 147.3 |
| redis | 4.5 / 4.9 | - | 35 / 40.4 |

## Redis and Postgres

- Redis 609.3 ops/s, in 190.2 KB/s, out 66.2 KB/s, used 33.1 MB
  - `psetex` 217.2/s, 5.2 µs a call, p50 3.007 / p99 31.103 µs
  - `get` 58.4/s, 5.4 µs a call, p50 4.015 / p99 36.095 µs
  - `del` 56.9/s, 6.2 µs a call, p50 5.023 / p99 47.103 µs
  - `evalsha` 53.1/s, 89.5 µs a call, p50 77.311 / p99 290.815 µs
  - `set` 35.2/s, 10.6 µs a call, p50 10.047 / p99 52.223 µs
  - `rpush` 34.7/s, 7 µs a call, p50 6.015 / p99 39.167 µs
  - `hsetnx` 34.7/s, 16.4 µs a call, p50 13.055 / p99 88.063 µs
  - `lpush` 34.7/s, 4.8 µs a call, p50 4.015 / p99 26.111 µs
- Postgres 14.2 commits/s, rows/s {"inserted":27.5,"updated":36.9,"deleted":1.3,"fetched":282.4}; statements 15307 (753 ms), COMMIT mean 0.001 ms, max 0.0 ms
  - 139 × 1.009 ms (max 4.34, total 140.2): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 710 × 0.147 ms (max 3.21, total 104.3): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 710 × 0.119 ms (max 0.63, total 84.6): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 710 × 0.106 ms (max 0.82, total 75): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 1019 × 0.061 ms (max 1.49, total 62.2): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 602 × 0.074 ms (max 0.51, total 44.7): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 488 × 0.085 ms (max 1.09, total 41.3): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 710 × 0.031 ms (max 0.35, total 22.1): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 710 × 0.028 ms (max 0.42, total 19.8): `DELETE FROM items WHERE ((owner_kind = 0 AND owner_id = $1) OR (owner_kind = 1 AND owner_i`
  - 1753 × 0.011 ms (max 0.35, total 19.1): `SELECT 1 FROM ONLY "public"."characters" x WHERE "id" OPERATOR(pg_catalog.=) $1 FOR KEY SH`
- Tables (rows in the window):
  - `character_quests`: ins 1753, upd 1560, del 0, seq 0, idx 3465
  - `items`: ins 147, upd 1274, del 146, seq 0, idx 4550
  - `characters`: ins 0, upd 854, del 0, seq 0, idx 4774
  - `chat_log`: ins 729, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 73, upd 524, del 0, seq 0, idx 597
  - `character_ledger`: ins 587, upd 0, del 0, seq 0, idx 0
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 1
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 130
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 152
  - `users`: ins 0, upd 0, del 0, seq 0, idx 130
  - `zone_instances`: ins 0, upd 0, del 0, seq 0, idx 152
  - `mail`: ins 0, upd 0, del 0, seq 0, idx 153
