# Zone load run `cap2-800`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 800 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 56.4 s of setup. 800/800 bots ready, 14 zone instances (at most 4 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 800 |
| ready | 800 |
| zoneRooms | 14 |
| roomsPerShardMax | 4 |
| zoneStepP99Us | `{"shard":1,"median":113,"worst":179}` |
| publishP99Us | `{"shard":5,"median":754,"worst":1178}` |
| latenessP99Us | `{"shard":2,"median":3,"worst":7347}` |
| workCores | 0.137 |
| shardBusyPctMax | 3.7 |
| egressKbS | 6583.9 |
| ingressKbS | 299.6 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 14.4 |
| savesPerS | 26.8 |
| transfers | `{"done":752,"failed":0,"measured":117}` |
| transferMs | `{"count":117,"max":77.82,"p10":37.12,"p50":52.48,"p90":66.05,"p99":76.29}` |
| disconnects | 0 |
| corrections | 17044 |
| pgCommitsPerS | 12.6 |
| pgActiveMsPerCommit | 1.029 |
| pgCommitMs | `{"mean":0.001,"max":0.1}` |
| pgStatementMsMean | 0.046 |
| redisCmdPerS | 501.7 |
| redisUsecPerCall | 15.31 |
| redisP99Usec | 329.727 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 65 | 75 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 91 | 142 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 75 | 82 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 113 | 176 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 49 | 59 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 90 | 165 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 40 | 55 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 81 | 99 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 67 | 70 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 91 | 179 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 79 | 86 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 98 | 160 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 1 | 584 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 1 | 584 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 2 | 322 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 2 | 322 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 2 | 3 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 3 | 5259 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 3 | 5259 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 2 | 5135 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 2 | 5135 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 1 | 7347 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 1 | 7347 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 1 | 5 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 1 | 5 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 273 | 397 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 508 | 603 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 523 | 688 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 523 | 688 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 544 | 616 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 596 | 657 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 640 | 1047 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 640 | 1047 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 266 | 284 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 428 | 529 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 455 | 748 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 455 | 748 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 85 | 124 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 371 | 390 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 381 | 421 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 381 | 421 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 604 | 653 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 639 | 681 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 660 | 777 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 660 | 777 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 719 | 806 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 737 | 823 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 754 | 1178 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 754 | 1178 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 17772.96 |
| `game_busy_us_total{shard="1"}` | 37396.16 |
| `game_busy_us_total{shard="2"}` | 28543.27 |
| `game_busy_us_total{shard="3"}` | 10636.56 |
| `game_busy_us_total{shard="4"}` | 26901.64 |
| `game_busy_us_total{shard="5"}` | 15614.48 |
| `game_bytes_out_total{shard="0"}` | 687900.79 |
| `game_bytes_out_total{shard="1"}` | 1802717.11 |
| `game_bytes_out_total{shard="2"}` | 1324272.98 |
| `game_bytes_out_total{shard="3"}` | 353659.61 |
| `game_bytes_out_total{shard="4"}` | 1639529.06 |
| `game_bytes_out_total{shard="5"}` | 933786.07 |
| `game_frames_total{shard="0"}` | 3603.89 |
| `game_frames_total{shard="1"}` | 9277.22 |
| `game_frames_total{shard="2"}` | 6006.99 |
| `game_frames_total{shard="3"}` | 1851.95 |
| `game_frames_total{shard="4"}` | 6805.83 |
| `game_frames_total{shard="5"}` | 3448.21 |
| `game_input_late_total{shard="0"}` | 0.77 |
| `game_input_late_total{shard="1"}` | 1.93 |
| `game_input_late_total{shard="2"}` | 2.19 |
| `game_input_late_total{shard="3"}` | 0.82 |
| `game_input_late_total{shard="4"}` | 0.04 |
| `game_input_missing_total{shard="0"}` | 1.27 |
| `game_input_missing_total{shard="1"}` | 2.76 |
| `game_input_missing_total{shard="2"}` | 3.17 |
| `game_input_missing_total{shard="3"}` | 1.07 |
| `game_input_missing_total{shard="4"}` | 0.34 |
| `game_input_missing_total{shard="5"}` | 0.07 |
| `game_ticks_total{shard="0"}` | 40 |
| `game_ticks_total{shard="1"}` | 60 |
| `game_ticks_total{shard="2"}` | 80 |
| `game_ticks_total{shard="3"}` | 40 |
| `game_ticks_total{shard="4"}` | 39.67 |
| `game_ticks_total{shard="5"}` | 19.83 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 1.22 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 2.61 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 1.02 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 0.67 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 0.84 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 0.95 |
| `zone_saves_total{shard="0"}` | 3.48 |
| `zone_saves_total{shard="1"}` | 7.48 |
| `zone_saves_total{shard="2"}` | 6.19 |
| `zone_saves_total{shard="3"}` | 2.04 |
| `zone_saves_total{shard="4"}` | 5.07 |
| `zone_saves_total{shard="5"}` | 2.57 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 8483 B/s, up 384 B/s per client; 20 deltas/s, 424 B per delta
- rtt ms {"count":379071,"max":0.58,"p10":0.05,"p50":0.07,"p90":0.11,"p99":0.15}; delta gap ms {"count":1919798,"max":66.56,"p10":49.92,"p50":50.18,"p90":50.18,"p99":50.43}
- transfers {"done":752,"failed":0,"measured":117}, ms {"count":117,"max":77.82,"p10":37.12,"p50":52.48,"p90":66.05,"p99":76.29}
- actions {"casts":39292,"invalid":1298,"ok":72591,"rate_limited":0,"sent":73940,"spawn_requests":29,"unsupported":0}; chat {"received":96052,"sent":3152}; market {"browses":109,"ok":120,"refused":0,"sent":120}
- client {"corrections":17044,"decode_errors":0,"max_entities_in_view":217,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 163.8 / 177.9 | 165.7 | 376.5 / 531.3 |
| api | 0.4 / 1.7 | 0.6 | 37.1 / 47.9 |
| loadbot | 86.1 / 90.1 | 85.8 | 530.3 / 931 |
| postgres | 7.7 / 12.7 | - | 135.4 / 138.8 |
| redis | 5 / 6.6 | - | 27.3 / 31.3 |

## Redis and Postgres

- Redis 501.9 ops/s, in 160.3 KB/s, out 62 KB/s, used 22.9 MB
  - `psetex` 174.2/s, 4.5 µs a call, p50 3.007 / p99 25.087 µs
  - `del` 50/s, 6.4 µs a call, p50 5.023 / p99 47.103 µs
  - `get` 47.1/s, 6.5 µs a call, p50 5.023 / p99 51.199 µs
  - `evalsha` 43.9/s, 98.3 µs a call, p50 82.431 / p99 329.727 µs
  - `set` 28.9/s, 11.3 µs a call, p50 10.047 / p99 57.087 µs
  - `hsetnx` 28.4/s, 18.9 µs a call, p50 15.039 / p99 111.103 µs
  - `lpush` 28.4/s, 5.7 µs a call, p50 4.015 / p99 49.151 µs
  - `rpush` 28.4/s, 8.5 µs a call, p50 6.015 / p99 58.111 µs
- Postgres 12.6 commits/s, rows/s {"inserted":26.2,"updated":19.9,"deleted":1.3,"fetched":217.1}; statements 11598 (532 ms), COMMIT mean 0.001 ms, max 0.1 ms
  - 112 × 1.004 ms (max 3.66, total 112.5): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 847 × 0.069 ms (max 0.82, total 58.6): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 428 × 0.13 ms (max 0.74, total 55.7): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 428 × 0.119 ms (max 0.78, total 50.8): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 428 × 0.094 ms (max 0.71, total 40.1): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 389 × 0.063 ms (max 0.29, total 24.6): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 281 × 0.084 ms (max 0.62, total 23.5): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 1948 × 0.009 ms (max 0.24, total 17.3): `SELECT 1 FROM ONLY "public"."characters" x WHERE "id" OPERATOR(pg_catalog.=) $1 FOR KEY SH`
  - 428 × 0.038 ms (max 0.41, total 16.1): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 117 × 0.113 ms (max 0.3, total 13.2): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
- Tables (rows in the window):
  - `character_quests`: ins 1948, upd 720, del 0, seq 0, idx 2785
  - `items`: ins 167, upd 705, del 156, seq 0, idx 3036
  - `chat_log`: ins 564, upd 0, del 0, seq 0, idx 0
  - `characters`: ins 0, upd 545, del 0, seq 0, idx 4308
  - `character_hourly`: ins 81, upd 308, del 0, seq 0, idx 389
  - `character_ledger`: ins 336, upd 0, del 0, seq 0, idx 0
  - `mail`: ins 16, upd 0, del 0, seq 0, idx 134
  - `market_listings`: ins 11, upd 3, del 0, seq 0, idx 171
  - `seasons`: ins 1, upd 0, del 0, seq 0, idx 2
  - `zone_state`: ins 0, upd 1, del 0, seq 0, idx 1
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 2
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 107
