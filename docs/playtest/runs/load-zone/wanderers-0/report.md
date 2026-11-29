# Zone load run `wanderers-0`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 400 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","GAME_DEBUG_ZONE_SOFT_CAP":"100","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 37.8 s of setup. 400/400 bots ready, 8 zone instances (at most 3 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 400 |
| ready | 400 |
| zoneRooms | 8 |
| roomsPerShardMax | 3 |
| zoneStepP99Us | `{"shard":1,"median":180,"worst":369}` |
| publishP99Us | `{"shard":1,"median":1204,"worst":1804}` |
| latenessP99Us | `{"shard":1,"median":40,"worst":477}` |
| workCores | 0.084 |
| shardBusyPctMax | 5.8 |
| egressKbS | 3844.4 |
| ingressKbS | 149.9 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 11.5 |
| savesPerS | 13.1 |
| transfers | `{"done":365,"failed":0,"measured":56}` |
| transferMs | `{"count":56,"max":120.32,"p10":36.86,"p50":49.66,"p90":70.14,"p99":120.32}` |
| disconnects | 0 |
| corrections | 10000 |
| pgCommitsPerS | 13.4 |
| pgActiveMsPerCommit | 1.546 |
| pgCommitMs | `{"mean":0.001,"max":0}` |
| pgStatementMsMean | 0.059 |
| redisCmdPerS | 298.3 |
| redisUsecPerCall | 16.47 |
| redisP99Usec | 364.543 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 72 | 84 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 95 | 180 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 91 | 102 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 180 | 369 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 68 | 97 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 95 | 159 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 25 | 39 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 42 | 84 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 23 | 27 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 37 | 93 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 41 | 53 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 70 | 129 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 1 | 6 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 1 | 6 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 2 | 4 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 40 | 477 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 40 | 477 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 1 | 4 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1 | 4 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 33 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 33 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 2 | 27 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 2 | 27 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 1 | 34 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 1 | 34 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 447 | 553 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 484 | 684 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 529 | 827 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 529 | 827 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 868 | 994 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 1003 | 1133 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 1204 | 1804 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 1204 | 1804 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 327 | 484 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 361 | 576 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 486 | 921 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 486 | 921 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 66 | 96 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 83 | 117 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 91 | 177 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 91 | 177 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 47 | 52 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 54 | 79 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 65 | 156 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 65 | 156 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 116 | 176 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 143 | 260 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 183 | 399 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 183 | 399 |
| `game_tick_step_us{shard="0",quantile="0.5"}` | 72 | 84 |
| `game_tick_step_us{shard="0",quantile="0.9"}` | 85 | 144 |
| `game_tick_step_us{shard="0",quantile="0.99"}` | 95 | 180 |
| `game_tick_step_us{shard="0",quantile="0.999"}` | 95 | 180 |
| `game_tick_step_us{shard="1",quantile="0.5"}` | 91 | 102 |
| `game_tick_step_us{shard="1",quantile="0.9"}` | 117 | 160 |
| `game_tick_step_us{shard="1",quantile="0.99"}` | 180 | 369 |
| `game_tick_step_us{shard="1",quantile="0.999"}` | 180 | 369 |
| `game_tick_step_us{shard="2",quantile="0.5"}` | 68 | 97 |
| `game_tick_step_us{shard="2",quantile="0.9"}` | 80 | 139 |
| `game_tick_step_us{shard="2",quantile="0.99"}` | 95 | 159 |
| `game_tick_step_us{shard="2",quantile="0.999"}` | 95 | 159 |
| `game_tick_step_us{shard="3",quantile="0.5"}` | 25 | 39 |
| `game_tick_step_us{shard="3",quantile="0.9"}` | 35 | 61 |
| `game_tick_step_us{shard="3",quantile="0.99"}` | 42 | 84 |
| `game_tick_step_us{shard="3",quantile="0.999"}` | 42 | 84 |
| `game_tick_step_us{shard="4",quantile="0.5"}` | 23 | 27 |
| `game_tick_step_us{shard="4",quantile="0.9"}` | 30 | 49 |
| `game_tick_step_us{shard="4",quantile="0.99"}` | 37 | 93 |
| `game_tick_step_us{shard="4",quantile="0.999"}` | 37 | 93 |
| `game_tick_step_us{shard="5",quantile="0.5"}` | 41 | 53 |
| `game_tick_step_us{shard="5",quantile="0.9"}` | 52 | 91 |
| `game_tick_step_us{shard="5",quantile="0.99"}` | 70 | 129 |
| `game_tick_step_us{shard="5",quantile="0.999"}` | 70 | 129 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 10736.06 |
| `game_busy_us_total{shard="1"}` | 57799.91 |
| `game_busy_us_total{shard="2"}` | 8655.21 |
| `game_busy_us_total{shard="3"}` | 2045.17 |
| `game_busy_us_total{shard="4"}` | 1525.34 |
| `game_busy_us_total{shard="5"}` | 3526.55 |
| `game_bytes_out_total{shard="0"}` | 422786.59 |
| `game_bytes_out_total{shard="1"}` | 3108393.06 |
| `game_bytes_out_total{shard="2"}` | 249053.27 |
| `game_bytes_out_total{shard="3"}` | 40641.59 |
| `game_bytes_out_total{shard="4"}` | 25685.49 |
| `game_bytes_out_total{shard="5"}` | 90113.82 |
| `game_frames_total{shard="0"}` | 2019.31 |
| `game_frames_total{shard="1"}` | 11846.53 |
| `game_frames_total{shard="2"}` | 1326.64 |
| `game_frames_total{shard="3"}` | 286.64 |
| `game_frames_total{shard="4"}` | 187.92 |
| `game_frames_total{shard="5"}` | 702.15 |
| `game_input_late_total{shard="0"}` | 0.02 |
| `game_input_late_total{shard="1"}` | 4.12 |
| `game_input_late_total{shard="2"}` | 0.6 |
| `game_input_late_total{shard="4"}` | 0.2 |
| `game_input_late_total{shard="5"}` | 0.1 |
| `game_input_missing_total{shard="0"}` | 0.24 |
| `game_input_missing_total{shard="1"}` | 4.82 |
| `game_input_missing_total{shard="2"}` | 0.6 |
| `game_input_missing_total{shard="4"}` | 0.22 |
| `game_input_missing_total{shard="5"}` | 0.55 |
| `game_ticks_total{shard="0"}` | 19.83 |
| `game_ticks_total{shard="1"}` | 59.5 |
| `game_ticks_total{shard="2"}` | 19.83 |
| `game_ticks_total{shard="3"}` | 19.83 |
| `game_ticks_total{shard="4"}` | 19.83 |
| `game_ticks_total{shard="5"}` | 19.83 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 1.29 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 2.93 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 0.58 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 0.12 |
| `zone_saves_total{shard="0"}` | 1.94 |
| `zone_saves_total{shard="1"}` | 8.66 |
| `zone_saves_total{shard="2"}` | 1.3 |
| `zone_saves_total{shard="3"}` | 0.33 |
| `zone_saves_total{shard="4"}` | 0.23 |
| `zone_saves_total{shard="5"}` | 0.67 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 9949 B/s, up 384 B/s per client; 20 deltas/s, 497 B per delta
- rtt ms {"count":189793,"max":1.34,"p10":0.05,"p50":0.08,"p90":0.13,"p99":0.18}; delta gap ms {"count":959882,"max":79.87,"p10":49.92,"p50":50.18,"p90":50.43,"p99":50.94}
- transfers {"done":365,"failed":0,"measured":56}, ms {"count":56,"max":120.32,"p10":36.86,"p50":49.66,"p90":70.14,"p99":120.32}
- actions {"casts":19447,"invalid":843,"ok":35372,"rate_limited":0,"sent":36234,"spawn_requests":8,"unsupported":0}; chat {"received":49500,"sent":1586}; market {"browses":43,"ok":54,"refused":0,"sent":54}
- client {"corrections":10000,"decode_errors":0,"max_entities_in_view":202,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 92 / 96.7 | 93.6 | 207.7 / 262.6 |
| api | 0.1 / 1.5 | 0.7 | 37.8 / 37.9 |
| loadbot | 45.7 / 52.4 | 46.6 | 292.7 / 363.1 |
| postgres | 6.7 / 11.3 | - | 108.7 / 111.9 |
| redis | 3.7 / 5.4 | - | 16.4 / 18.7 |

## Redis and Postgres

- Redis 298.5 ops/s, in 150.6 KB/s, out 62 KB/s, used 11.9 MB
  - `psetex` 88.1/s, 5.1 µs a call, p50 3.007 / p99 28.031 µs
  - `del` 35.3/s, 6.7 µs a call, p50 5.023 / p99 55.039 µs
  - `evalsha` 28.9/s, 93.2 µs a call, p50 75.263 / p99 364.543 µs
  - `get` 20.3/s, 6.8 µs a call, p50 6.015 / p99 45.055 µs
  - `set` 15.4/s, 13.7 µs a call, p50 11.007 / p99 71.167 µs
  - `lpush` 14.8/s, 5 µs a call, p50 4.015 / p99 14.015 µs
  - `rpush` 14.8/s, 7.1 µs a call, p50 6.015 / p99 31.103 µs
  - `hsetnx` 14.8/s, 18.8 µs a call, p50 14.015 / p99 108.031 µs
- Postgres 13.4 commits/s, rows/s {"inserted":33.9,"updated":48.3,"deleted":1.5,"fetched":265.3}; statements 15654 (921 ms), COMMIT mean 0.001 ms, max 0.0 ms
  - 212 × 0.957 ms (max 5.16, total 202.9): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 823 × 0.203 ms (max 1.82, total 167.5): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 823 × 0.124 ms (max 1.04, total 101.9): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 823 × 0.115 ms (max 1.89, total 94.7): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 1005 × 0.072 ms (max 1.44, total 72.4): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 614 × 0.081 ms (max 1.26, total 49.7): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 823 × 0.044 ms (max 1.01, total 36): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 450 × 0.076 ms (max 1.97, total 34): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 823 × 0.032 ms (max 0.7, total 26.5): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
  - 2261 × 0.011 ms (max 0.7, total 25.1): `SELECT $2 FROM ONLY "public"."characters" x WHERE "id" OPERATOR(pg_catalog.=) $1 FOR KEY S`
- Tables (rows in the window):
  - `character_quests`: ins 2261, upd 2834, del 0, seq 0, idx 5151
  - `items`: ins 189, upd 1474, del 178, seq 0, idx 5194
  - `chat_log`: ins 959, upd 0, del 0, seq 0, idx 0
  - `characters`: ins 0, upd 878, del 0, seq 1, idx 5220
  - `character_hourly`: ins 94, upd 519, del 0, seq 0, idx 617
  - `character_ledger`: ins 511, upd 0, del 0, seq 1, idx 9
  - `mail`: ins 23, upd 0, del 0, seq 1, idx 80
  - `market_listings`: ins 11, upd 7, del 0, seq 0, idx 116
  - `economy_daily`: ins 5, upd 0, del 0, seq 0, idx 2
  - `seasons`: ins 1, upd 0, del 0, seq 0, idx 2
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 2
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 47
