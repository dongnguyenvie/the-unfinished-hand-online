# Zone load run `diag-lvl-400`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 400 --zones 0:0,0:-1,1:0,-1:0 --duration 60s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 60 s after 68.5 s of setup. 400/400 bots ready, 11 zone instances (at most 3 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 400 |
| ready | 400 |
| zoneRooms | 11 |
| roomsPerShardMax | 3 |
| zoneStepP99Us | `{"shard":1,"median":118,"worst":241}` |
| publishP99Us | `{"shard":1,"median":694,"worst":1450}` |
| latenessP99Us | `{"shard":5,"median":3,"worst":14471}` |
| workCores | 0.075 |
| shardBusyPctMax | 4.1 |
| egressKbS | 3233.3 |
| ingressKbS | 150.3 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 80.9 |
| savesPerS | 13.7 |
| transfers | `{"done":322,"failed":354,"measured":24}` |
| transferMs | `{"count":24,"max":141.31,"p10":26.24,"p50":57.34,"p90":73.73,"p99":141.31}` |
| disconnects | 0 |
| corrections | 8429 |
| pgCommitsPerS | 13.6 |
| pgActiveMsPerCommit | 1.551 |
| pgCommitMs | `{"mean":0.001,"max":0}` |
| pgStatementMsMean | 0.062 |
| redisCmdPerS | 296.5 |
| redisUsecPerCall | 17.63 |
| redisP99Usec | 425.983 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 37 | 57 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 65 | 122 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 76 | 90 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 118 | 241 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 42 | 66 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 78 | 106 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 40 | 63 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 63 | 140 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 44 | 63 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 57 | 111 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 16 | 32 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 21 | 50 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 1 | 6023 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 1 | 6023 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 2 | 12479 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 2 | 12479 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 1 | 6499 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1 | 6499 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 3039 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 6023 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 6023 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 4919 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 1 | 14471 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 1 | 14471 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 4107 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 3 | 6019 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 3 | 6019 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 148 | 234 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 228 | 265 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 246 | 511 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 246 | 511 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 596 | 676 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 677 | 731 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 694 | 1450 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 694 | 1450 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 124 | 143 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 359 | 374 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 372 | 396 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 372 | 396 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 173 | 199 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 190 | 217 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 202 | 408 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 202 | 408 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 144 | 157 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 152 | 165 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 157 | 303 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 157 | 303 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 16 | 23 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 17 | 27 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 19 | 47 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 19 | 47 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 8975.12 |
| `game_busy_us_total{shard="1"}` | 40952.4 |
| `game_busy_us_total{shard="2"}` | 11246.2 |
| `game_busy_us_total{shard="3"}` | 8726.17 |
| `game_busy_us_total{shard="4"}` | 3893.54 |
| `game_busy_us_total{shard="5"}` | 720.04 |
| `game_bytes_out_total{shard="0"}` | 332330.66 |
| `game_bytes_out_total{shard="1"}` | 2164881.15 |
| `game_bytes_out_total{shard="2"}` | 412517.59 |
| `game_bytes_out_total{shard="3"}` | 292914.08 |
| `game_bytes_out_total{shard="4"}` | 105307.21 |
| `game_bytes_out_total{shard="5"}` | 2949.97 |
| `game_frames_total{shard="0"}` | 1788.84 |
| `game_frames_total{shard="1"}` | 9476.26 |
| `game_frames_total{shard="2"}` | 2265.53 |
| `game_frames_total{shard="3"}` | 1760.82 |
| `game_frames_total{shard="4"}` | 552.06 |
| `game_frames_total{shard="5"}` | 20.68 |
| `game_input_late_total{shard="0"}` | 2.15 |
| `game_input_late_total{shard="1"}` | 25.03 |
| `game_input_late_total{shard="2"}` | 6.58 |
| `game_input_late_total{shard="3"}` | 4.62 |
| `game_input_late_total{shard="4"}` | 1.3 |
| `game_input_late_total{shard="5"}` | 0.1 |
| `game_input_missing_total{shard="0"}` | 2.15 |
| `game_input_missing_total{shard="1"}` | 25.98 |
| `game_input_missing_total{shard="2"}` | 6.93 |
| `game_input_missing_total{shard="3"}` | 4.62 |
| `game_input_missing_total{shard="4"}` | 1.3 |
| `game_input_missing_total{shard="5"}` | 0.1 |
| `game_ticks_total{shard="0"}` | 40 |
| `game_ticks_total{shard="1"}` | 60 |
| `game_ticks_total{shard="2"}` | 40 |
| `game_ticks_total{shard="3"}` | 40 |
| `game_ticks_total{shard="4"}` | 20 |
| `game_ticks_total{shard="5"}` | 20 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 1.03 |
| `zone_action_rejected_total{shard="0",reason="refused"}` | 0.02 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 2.98 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 1.58 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 0.55 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 0.05 |
| `zone_saves_total{shard="0"}` | 1.97 |
| `zone_saves_total{shard="1"}` | 6.97 |
| `zone_saves_total{shard="2"}` | 2.17 |
| `zone_saves_total{shard="3"}` | 1.87 |
| `zone_saves_total{shard="4"}` | 0.7 |
| `zone_saves_total{shard="5"}` | 0.03 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 8306 B/s, up 385 B/s per client; 20 deltas/s, 415 B per delta
- rtt ms {"count":94221,"max":1.54,"p10":0.05,"p50":0.07,"p90":0.11,"p99":0.14}; delta gap ms {"count":479939,"max":65.28,"p10":50.18,"p50":50.18,"p90":50.18,"p99":51.2}
- transfers {"done":322,"failed":354,"measured":24}, ms {"count":24,"max":141.31,"p10":26.24,"p50":57.34,"p90":73.73,"p99":141.31}
- actions {"casts":9867,"invalid":726,"ok":29670,"rate_limited":0,"sent":30432,"spawn_requests":4,"unsupported":0}; chat {"received":14468,"sent":741}; market {"browses":57,"ok":39,"refused":2,"sent":41}
- client {"corrections":8429,"decode_errors":0,"max_entities_in_view":180,"resyncs":0}; disconnects {}; errors {"transfer":{"count":326,"first":"/v1/mmo/transfer: {\"title\":\"Forbidden\",\"status\":403,\"code\":\"FORBIDDEN\",\"detail\":\"the zone needs a higher level\",\"requestId\":\"01a22503-c243-75d6-aba7-71e2096fff6"}}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 113.8 / 119.3 | 114.9 | 258.7 / 259.3 |
| api | 0.5 / 1.1 | 0.6 | 41.3 / 41.4 |
| loadbot | 41 / 45.5 | 41.2 | 324.2 / 328.3 |
| postgres | 6.2 / 7.7 | - | 126.7 / 128.8 |
| redis | 3.7 / 4.1 | - | 18.1 / 19.4 |

## Redis and Postgres

- Redis 296.8 ops/s, in 97.9 KB/s, out 58.2 KB/s, used 13.9 MB
  - `psetex` 88.9/s, 4.2 µs a call, p50 3.007 / p99 23.039 µs
  - `del` 35.4/s, 7.3 µs a call, p50 5.023 / p99 54.015 µs
  - `evalsha` 29.1/s, 104.9 µs a call, p50 82.431 / p99 425.983 µs
  - `get` 18.8/s, 6.6 µs a call, p50 5.023 / p99 51.199 µs
  - `set` 15.7/s, 13 µs a call, p50 11.007 / p99 65.023 µs
  - `lpush` 15.2/s, 6 µs a call, p50 4.015 / p99 17.023 µs
  - `rpush` 15.2/s, 9.3 µs a call, p50 6.015 / p99 66.047 µs
  - `hsetnx` 15.2/s, 23.2 µs a call, p50 19.071 / p99 137.215 µs
- Postgres 13.6 commits/s, rows/s {"inserted":43.4,"updated":23.7,"deleted":2.3,"fetched":289.9}; statements 7674 (475 ms), COMMIT mean 0.001 ms, max 0.0 ms
  - 546 × 0.274 ms (max 20.05, total 149.4): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 99 × 0.923 ms (max 2.85, total 91.3): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 324 × 0.139 ms (max 0.94, total 45): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 324 × 0.13 ms (max 1.33, total 42.2): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 324 × 0.106 ms (max 0.69, total 34.2): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 283 × 0.068 ms (max 0.5, total 19.2): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 1760 × 0.01 ms (max 0.31, total 16.7): `SELECT 1 FROM ONLY "public"."characters" x WHERE "id" OPERATOR(pg_catalog.=) $1 FOR KEY SH`
  - 185 × 0.088 ms (max 0.97, total 16.2): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 324 × 0.028 ms (max 0.64, total 9.1): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
  - 324 × 0.027 ms (max 0.24, total 8.8): `SELECT count(*) FROM items WHERE uid = ANY($1)`
- Tables (rows in the window):
  - `character_quests`: ins 1736, upd 294, del 0, seq 0, idx 2058
  - `items`: ins 143, upd 495, del 138, seq 0, idx 1998
  - `chat_log`: ins 403, upd 0, del 0, seq 0, idx 0
  - `characters`: ins 0, upd 344, del 0, seq 0, idx 3048
  - `character_hourly`: ins 76, upd 202, del 0, seq 0, idx 278
  - `character_ledger`: ins 219, upd 0, del 0, seq 0, idx 0
  - `mail`: ins 6, upd 0, del 0, seq 0, idx 35
  - `market_listings`: ins 5, upd 1, del 0, seq 0, idx 50
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 2
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 21
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 28
  - `users`: ins 0, upd 0, del 0, seq 0, idx 21
