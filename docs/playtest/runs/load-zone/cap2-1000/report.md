# Zone load run `cap2-1000`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 1000 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 69.5 s of setup. 1000/1000 bots ready, 17 zone instances (at most 3 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 1000 |
| ready | 1000 |
| zoneRooms | 17 |
| roomsPerShardMax | 3 |
| zoneStepP99Us | `{"shard":1,"median":132,"worst":214}` |
| publishP99Us | `{"shard":4,"median":804,"worst":1361}` |
| latenessP99Us | `{"shard":1,"median":463,"worst":768}` |
| workCores | 0.186 |
| shardBusyPctMax | 4.8 |
| egressKbS | 9317.9 |
| ingressKbS | 375 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 36.6 |
| savesPerS | 33.4 |
| transfers | `{"done":947,"failed":0,"measured":149}` |
| transferMs | `{"count":149,"max":81.92,"p10":30.34,"p50":64.51,"p90":76.29,"p99":79.36}` |
| disconnects | 0 |
| corrections | 30393 |
| pgCommitsPerS | 12.9 |
| pgActiveMsPerCommit | 1.08 |
| pgCommitMs | `{"mean":0.001,"max":0}` |
| pgStatementMsMean | 0.05 |
| redisCmdPerS | 603.5 |
| redisUsecPerCall | 14.51 |
| redisP99Usec | 344.063 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 62 | 67 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 111 | 194 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 87 | 98 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 132 | 182 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 61 | 68 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 95 | 164 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 53 | 59 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 98 | 127 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 83 | 90 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 112 | 214 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 32 | 38 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 77 | 106 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 2 | 2 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 114 | 177 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 145 | 768 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 145 | 768 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 2 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 427 | 648 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 463 | 731 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 463 | 731 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 3 | 4 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 3 | 4 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 2 | 27 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 2 | 27 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 2 | 8 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 2 | 8 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 1 | 8 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 1 | 8 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 556 | 632 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 607 | 679 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 634 | 1150 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 634 | 1150 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 700 | 766 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 761 | 899 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 787 | 934 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 787 | 934 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 454 | 499 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 523 | 598 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 578 | 1017 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 578 | 1017 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 409 | 437 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 503 | 543 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 524 | 720 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 524 | 720 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 689 | 753 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 721 | 814 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 804 | 1361 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 804 | 1361 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 75 | 89 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 381 | 410 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 393 | 423 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 393 | 423 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 34336.39 |
| `game_busy_us_total{shard="1"}` | 47795.72 |
| `game_busy_us_total{shard="2"}` | 24194.55 |
| `game_busy_us_total{shard="3"}` | 22494.28 |
| `game_busy_us_total{shard="4"}` | 46024.89 |
| `game_busy_us_total{shard="5"}` | 10766.12 |
| `game_bytes_out_total{shard="0"}` | 1761767.83 |
| `game_bytes_out_total{shard="1"}` | 2558006.75 |
| `game_bytes_out_total{shard="2"}` | 1163235.04 |
| `game_bytes_out_total{shard="3"}` | 1089348.72 |
| `game_bytes_out_total{shard="4"}` | 2598834.69 |
| `game_bytes_out_total{shard="5"}` | 370355.34 |
| `game_frames_total{shard="0"}` | 7749.97 |
| `game_frames_total{shard="1"}` | 10871.46 |
| `game_frames_total{shard="2"}` | 5152.65 |
| `game_frames_total{shard="3"}` | 4982.8 |
| `game_frames_total{shard="4"}` | 10928.16 |
| `game_frames_total{shard="5"}` | 1698.67 |
| `game_input_late_total{shard="0"}` | 1.87 |
| `game_input_late_total{shard="1"}` | 3.78 |
| `game_input_late_total{shard="2"}` | 2.44 |
| `game_input_late_total{shard="3"}` | 2.27 |
| `game_input_late_total{shard="4"}` | 5.21 |
| `game_input_late_total{shard="5"}` | 0.72 |
| `game_input_missing_total{shard="0"}` | 3.69 |
| `game_input_missing_total{shard="1"}` | 4.31 |
| `game_input_missing_total{shard="2"}` | 3.12 |
| `game_input_missing_total{shard="3"}` | 2.42 |
| `game_input_missing_total{shard="4"}` | 5.78 |
| `game_input_missing_total{shard="5"}` | 0.97 |
| `game_ticks_total{shard="0"}` | 60 |
| `game_ticks_total{shard="1"}` | 60 |
| `game_ticks_total{shard="2"}` | 60 |
| `game_ticks_total{shard="3"}` | 59.5 |
| `game_ticks_total{shard="4"}` | 60 |
| `game_ticks_total{shard="5"}` | 40 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 2.32 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 5.92 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 0.9 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 1.29 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 3.28 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 0.42 |
| `zone_saves_total{shard="0"}` | 6.62 |
| `zone_saves_total{shard="1"}` | 7.67 |
| `zone_saves_total{shard="2"}` | 4.74 |
| `zone_saves_total{shard="3"}` | 4.41 |
| `zone_saves_total{shard="4"}` | 7.87 |
| `zone_saves_total{shard="5"}` | 2.07 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 9579 B/s, up 384 B/s per client; 20 deltas/s, 479 B per delta
- rtt ms {"count":472560,"max":1.14,"p10":0.05,"p50":0.07,"p90":0.14,"p99":0.23}; delta gap ms {"count":2399664,"max":77.31,"p10":49.92,"p50":50.18,"p90":50.18,"p99":50.69}
- transfers {"done":947,"failed":0,"measured":149}, ms {"count":149,"max":81.92,"p10":30.34,"p50":64.51,"p90":76.29,"p99":79.36}
- actions {"casts":48669,"invalid":2619,"ok":102420,"rate_limited":0,"sent":105102,"spawn_requests":54,"unsupported":0}; chat {"received":105007,"sent":3937}; market {"browses":96,"ok":148,"refused":0,"sent":148}
- client {"corrections":30393,"decode_errors":0,"max_entities_in_view":223,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 186.3 / 208.6 | 188.8 | 436.1 / 506.7 |
| api | 0.5 / 1.8 | 0.7 | 37.2 / 44.9 |
| loadbot | 108.6 / 115.8 | 108.5 | 671.7 / 772.8 |
| postgres | 8.5 / 12.8 | - | 129.8 / 132.1 |
| redis | 5.6 / 7 | - | 34.4 / 39 |

## Redis and Postgres

- Redis 603.7 ops/s, in 191 KB/s, out 62.3 KB/s, used 30.1 MB
  - `psetex` 217.5/s, 4.9 µs a call, p50 3.007 / p99 29.055 µs
  - `get` 59.9/s, 6 µs a call, p50 5.023 / p99 45.055 µs
  - `del` 57.1/s, 6 µs a call, p50 4.015 / p99 44.031 µs
  - `evalsha` 51.5/s, 92.6 µs a call, p50 77.311 / p99 344.063 µs
  - `set` 35.5/s, 11.5 µs a call, p50 10.047 / p99 59.135 µs
  - `lpush` 34.9/s, 4.9 µs a call, p50 4.015 / p99 21.119 µs
  - `hsetnx` 34.9/s, 18.2 µs a call, p50 14.015 / p99 83.455 µs
  - `rpush` 34.9/s, 7.2 µs a call, p50 6.015 / p99 33.023 µs
- Postgres 12.9 commits/s, rows/s {"inserted":25.5,"updated":18.1,"deleted":1.4,"fetched":256}; statements 11935 (602 ms), COMMIT mean 0.001 ms, max 0.0 ms
  - 96 × 1.265 ms (max 3.69, total 121.4): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 419 × 0.155 ms (max 1.1, total 65): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 827 × 0.068 ms (max 1.08, total 56.1): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 419 × 0.132 ms (max 0.78, total 55.1): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 419 × 0.108 ms (max 0.83, total 45.2): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 328 × 0.089 ms (max 0.57, total 29.1): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 399 × 0.07 ms (max 0.32, total 28): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 1945 × 0.012 ms (max 1.34, total 23.3): `SELECT 1 FROM ONLY "public"."characters" x WHERE "id" OPERATOR(pg_catalog.=) $1 FOR KEY SH`
  - 149 × 0.111 ms (max 0.34, total 16.5): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 419 × 0.039 ms (max 0.73, total 16.2): `SELECT count(*) FROM items WHERE uid = ANY($1)`
- Tables (rows in the window):
  - `character_quests`: ins 1921, upd 360, del 0, seq 0, idx 2429
  - `items`: ins 170, upd 680, del 158, seq 0, idx 2999
  - `characters`: ins 0, upd 566, del 0, seq 0, idx 4338
  - `chat_log`: ins 446, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 80, upd 318, del 0, seq 0, idx 398
  - `character_ledger`: ins 359, upd 0, del 0, seq 0, idx 0
  - `mail`: ins 14, upd 0, del 0, seq 0, idx 163
  - `market_listings`: ins 12, upd 2, del 0, seq 0, idx 200
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 1
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 125
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 148
  - `users`: ins 0, upd 0, del 0, seq 0, idx 125
