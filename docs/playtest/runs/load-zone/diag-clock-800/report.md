# Zone load run `diag-clock-800`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 800 --zones 0:0,0:-1,1:0,-1:0 --duration 60s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 60 s after 96.9 s of setup. 800/800 bots ready, 14 zone instances (at most 3 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 800 |
| ready | 800 |
| zoneRooms | 14 |
| roomsPerShardMax | 3 |
| zoneStepP99Us | `{"shard":1,"median":124,"worst":216}` |
| publishP99Us | `{"shard":2,"median":732,"worst":1073}` |
| latenessP99Us | `{"shard":4,"median":3,"worst":5}` |
| workCores | 0.126 |
| shardBusyPctMax | 2.9 |
| egressKbS | 5374.4 |
| ingressKbS | 1134.4 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 28275.5 |
| savesPerS | 26.2 |
| transfers | `{"done":734,"failed":1,"measured":61}` |
| transferMs | `{"count":61,"max":83.97,"p10":34.05,"p50":55.55,"p90":68.1,"p99":83.97}` |
| disconnects | 0 |
| corrections | 1025 |
| pgCommitsPerS | 13 |
| pgActiveMsPerCommit | 1.223 |
| pgCommitMs | `{"mean":0.001,"max":0}` |
| pgStatementMsMean | 0.047 |
| redisCmdPerS | 507.3 |
| redisUsecPerCall | 14.14 |
| redisP99Usec | 301.055 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 55 | 61 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 90 | 109 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 68 | 84 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 124 | 216 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 79 | 84 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 110 | 203 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 44 | 52 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 95 | 135 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 34 | 43 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 56 | 62 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 64 | 71 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 97 | 131 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 2 | 4 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 2 | 4 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 1 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 1 | 2 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 1 | 3 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1 | 3 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 4 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 4 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 3 | 5 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 3 | 5 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 2 | 3 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 2 | 3 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 438 | 484 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 525 | 555 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 541 | 575 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 541 | 575 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 363 | 454 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 680 | 714 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 710 | 1073 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 710 | 1073 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 633 | 690 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 669 | 724 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 732 | 955 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 732 | 955 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 173 | 374 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 542 | 614 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 592 | 906 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 592 | 906 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 204 | 233 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 265 | 299 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 280 | 316 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 280 | 316 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 496 | 542 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 570 | 626 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 595 | 644 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 595 | 644 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 23904.6 |
| `game_busy_us_total{shard="1"}` | 23031.18 |
| `game_busy_us_total{shard="2"}` | 28794.06 |
| `game_busy_us_total{shard="3"}` | 15504.62 |
| `game_busy_us_total{shard="4"}` | 11686.31 |
| `game_busy_us_total{shard="5"}` | 22679.63 |
| `game_bytes_out_total{shard="0"}` | 911715.34 |
| `game_bytes_out_total{shard="1"}` | 852654.68 |
| `game_bytes_out_total{shard="2"}` | 1641884.22 |
| `game_bytes_out_total{shard="3"}` | 780453.18 |
| `game_bytes_out_total{shard="4"}` | 383622.73 |
| `game_bytes_out_total{shard="5"}` | 933056.51 |
| `game_frames_total{shard="0"}` | 6096.46 |
| `game_frames_total{shard="1"}` | 5167.13 |
| `game_frames_total{shard="2"}` | 6880.22 |
| `game_frames_total{shard="3"}` | 3777.84 |
| `game_frames_total{shard="4"}` | 2726.98 |
| `game_frames_total{shard="5"}` | 5633.28 |
| `game_input_late_total{shard="0"}` | 3094.25 |
| `game_input_late_total{shard="1"}` | 2809.37 |
| `game_input_late_total{shard="2"}` | 3246.63 |
| `game_input_late_total{shard="3"}` | 1523.52 |
| `game_input_late_total{shard="4"}` | 1062.28 |
| `game_input_late_total{shard="5"}` | 3051.76 |
| `game_input_missing_total{shard="0"}` | 2821.41 |
| `game_input_missing_total{shard="1"}` | 2562.6 |
| `game_input_missing_total{shard="2"}` | 2959.2 |
| `game_input_missing_total{shard="3"}` | 1391.84 |
| `game_input_missing_total{shard="4"}` | 971.17 |
| `game_input_missing_total{shard="5"}` | 2781.49 |
| `game_ticks_total{shard="0"}` | 60 |
| `game_ticks_total{shard="1"}` | 40 |
| `game_ticks_total{shard="2"}` | 40 |
| `game_ticks_total{shard="3"}` | 39.33 |
| `game_ticks_total{shard="4"}` | 60 |
| `game_ticks_total{shard="5"}` | 39.33 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 1.07 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 1.83 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 3.03 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 1.38 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 0.2 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 1.77 |
| `zone_saves_total{shard="0"}` | 5.32 |
| `zone_saves_total{shard="1"}` | 4.83 |
| `zone_saves_total{shard="2"}` | 5.28 |
| `zone_saves_total{shard="3"}` | 3.08 |
| `zone_saves_total{shard="4"}` | 2.63 |
| `zone_saves_total{shard="5"}` | 5.02 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 6954 B/s, up 1452 B/s per client; 20 deltas/s, 348 B per delta
- rtt ms {"count":189413,"max":237.57,"p10":0.04,"p50":0.06,"p90":0.1,"p99":0.16}; delta gap ms {"count":959872,"max":66.05,"p10":49.92,"p50":50.18,"p90":50.18,"p99":50.94}
- transfers {"done":734,"failed":1,"measured":61}, ms {"count":61,"max":83.97,"p10":34.05,"p50":55.55,"p90":68.1,"p99":83.97}
- actions {"casts":18519,"invalid":3369,"ok":52920,"rate_limited":0,"sent":56467,"spawn_requests":139,"unsupported":0}; chat {"received":60936,"sent":1588}; market {"browses":306,"ok":0,"refused":0,"sent":0}
- client {"corrections":1025,"decode_errors":0,"max_entities_in_view":182,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 163.3 / 173.1 | 163.7 | 494.3 / 518.3 |
| api | 0.5 / 2.2 | 0.7 | 45.1 / 45.2 |
| loadbot | 95.9 / 145.3 | 100.2 | 721.9 / 756.6 |
| postgres | 6.7 / 7.8 | - | 141.4 / 142.7 |
| redis | 4.2 / 4.5 | - | 26.9 / 29.9 |

## Redis and Postgres

- Redis 507.4 ops/s, in 160.6 KB/s, out 63.6 KB/s, used 23.2 MB
  - `psetex` 174.4/s, 4.5 µs a call, p50 3.007 / p99 25.087 µs
  - `del` 49.6/s, 6 µs a call, p50 4.015 / p99 43.007 µs
  - `get` 48.2/s, 5.7 µs a call, p50 5.023 / p99 42.239 µs
  - `evalsha` 44.9/s, 87.8 µs a call, p50 76.287 / p99 301.055 µs
  - `set` 28.3/s, 11.5 µs a call, p50 10.047 / p99 55.039 µs
  - `hsetnx` 27.8/s, 17.1 µs a call, p50 15.039 / p99 81.407 µs
  - `rpush` 27.8/s, 7.3 µs a call, p50 6.015 / p99 32.127 µs
  - `lpush` 27.8/s, 4.3 µs a call, p50 4.015 / p99 10.047 µs
- Postgres 13 commits/s, rows/s {"inserted":26.4,"updated":29,"deleted":1.3,"fetched":323}; statements 6667 (313 ms), COMMIT mean 0.001 ms, max 0.0 ms
  - 179 × 0.406 ms (max 2.56, total 72.6): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 279 × 0.128 ms (max 0.54, total 35.7): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 279 × 0.122 ms (max 0.57, total 34): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 457 × 0.063 ms (max 0.88, total 28.9): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 279 × 0.1 ms (max 0.48, total 28): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 258 × 0.065 ms (max 0.43, total 16.9): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 226 × 0.068 ms (max 0.72, total 15.4): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 279 × 0.049 ms (max 0.48, total 13.7): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 905 × 0.012 ms (max 0.55, total 10.6): `SELECT 1 FROM ONLY "public"."characters" x WHERE "id" OPERATOR(pg_catalog.=) $1 FOR KEY SH`
  - 279 × 0.026 ms (max 0.19, total 7.3): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
- Tables (rows in the window):
  - `character_quests`: ins 905, upd 522, del 0, seq 0, idx 1488
  - `items`: ins 64, upd 503, del 64, seq 0, idx 1814
  - `characters`: ins 0, upd 340, del 0, seq 0, idx 2164
  - `chat_log`: ins 299, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 32, upd 226, del 0, seq 0, idx 258
  - `character_ledger`: ins 257, upd 0, del 0, seq 0, idx 0
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 47
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 61
  - `users`: ins 0, upd 0, del 0, seq 0, idx 47
  - `zone_instances`: ins 0, upd 0, del 0, seq 0, idx 61
  - `mail`: ins 0, upd 0, del 0, seq 0, idx 61
  - `pk_vendettas`: ins 0, upd 0, del 0, seq 0, idx 340
