# Zone load run `wanderers-8`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 400 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","GAME_DEBUG_ZONE_SOFT_CAP":"100","LOG_LEVEL":"warn","GAME_SPIN_US":"6000","WANDERERS_KEY":"(random)"}`. Wanderers: 7 in (`WANDERERS_MAX=8`).
Measured 120.1 s after 33.9 s of setup. 400/400 bots ready, 8 zone instances (at most 2 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 400 |
| ready | 400 |
| zoneRooms | 8 |
| roomsPerShardMax | 2 |
| zoneStepP99Us | `{"shard":1,"median":151,"worst":1050}` |
| publishP99Us | `{"shard":2,"median":1115,"worst":1776}` |
| latenessP99Us | `{"shard":4,"median":3,"worst":19311}` |
| workCores | 0.086 |
| shardBusyPctMax | 3.7 |
| egressKbS | 3182.8 |
| ingressKbS | 151.6 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 66.1 |
| savesPerS | 13.9 |
| transfers | `{"done":487,"failed":0,"measured":54}` |
| transferMs | `{"count":54,"max":132.1,"p10":33.28,"p50":49.41,"p90":59.65,"p99":132.1}` |
| disconnects | 0 |
| corrections | 18962 |
| pgCommitsPerS | 14.6 |
| pgActiveMsPerCommit | 1.435 |
| pgCommitMs | `{"mean":0.001,"max":0.2}` |
| pgStatementMsMean | 0.059 |
| redisCmdPerS | 322.5 |
| redisUsecPerCall | 16.31 |
| redisP99Usec | 407.551 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 78 | 106 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 103 | 200 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 105 | 128 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 151 | 1050 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 98 | 174 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 136 | 310 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 87 | 110 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 109 | 231 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 33 | 50 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 56 | 119 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 29 | 40 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 39 | 84 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 5095 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 1 | 19311 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 1 | 19311 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 1267 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 2 | 6023 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 2 | 6023 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 1 | 15559 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1 | 15559 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 5655 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 6099 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 6099 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 4515 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 3 | 11847 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 3 | 11847 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 5443 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 1 | 6023 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 1 | 6023 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 438 | 491 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 457 | 526 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 471 | 953 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 471 | 953 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 800 | 891 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 897 | 1421 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 943 | 1776 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 943 | 1776 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 798 | 1242 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 886 | 1566 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 1115 | 1720 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 1115 | 1720 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 405 | 487 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 424 | 565 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 444 | 868 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 444 | 868 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 98 | 160 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 137 | 184 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 154 | 936 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 154 | 936 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 80 | 96 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 86 | 176 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 90 | 207 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 90 | 207 |
| `game_tick_step_us{shard="0",quantile="0.5"}` | 78 | 106 |
| `game_tick_step_us{shard="0",quantile="0.9"}` | 92 | 126 |
| `game_tick_step_us{shard="0",quantile="0.99"}` | 103 | 200 |
| `game_tick_step_us{shard="0",quantile="0.999"}` | 103 | 200 |
| `game_tick_step_us{shard="1",quantile="0.5"}` | 105 | 128 |
| `game_tick_step_us{shard="1",quantile="0.9"}` | 123 | 210 |
| `game_tick_step_us{shard="1",quantile="0.99"}` | 151 | 1050 |
| `game_tick_step_us{shard="1",quantile="0.999"}` | 151 | 1050 |
| `game_tick_step_us{shard="2",quantile="0.5"}` | 98 | 174 |
| `game_tick_step_us{shard="2",quantile="0.9"}` | 114 | 275 |
| `game_tick_step_us{shard="2",quantile="0.99"}` | 136 | 310 |
| `game_tick_step_us{shard="2",quantile="0.999"}` | 136 | 310 |
| `game_tick_step_us{shard="3",quantile="0.5"}` | 87 | 110 |
| `game_tick_step_us{shard="3",quantile="0.9"}` | 99 | 122 |
| `game_tick_step_us{shard="3",quantile="0.99"}` | 109 | 231 |
| `game_tick_step_us{shard="3",quantile="0.999"}` | 109 | 231 |
| `game_tick_step_us{shard="4",quantile="0.5"}` | 33 | 50 |
| `game_tick_step_us{shard="4",quantile="0.9"}` | 43 | 66 |
| `game_tick_step_us{shard="4",quantile="0.99"}` | 56 | 119 |
| `game_tick_step_us{shard="4",quantile="0.999"}` | 56 | 119 |
| `game_tick_step_us{shard="5",quantile="0.5"}` | 29 | 40 |
| `game_tick_step_us{shard="5",quantile="0.9"}` | 35 | 61 |
| `game_tick_step_us{shard="5",quantile="0.99"}` | 39 | 84 |
| `game_tick_step_us{shard="5",quantile="0.999"}` | 39 | 84 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 10702.17 |
| `game_busy_us_total{shard="1"}` | 37040.65 |
| `game_busy_us_total{shard="2"}` | 19368.5 |
| `game_busy_us_total{shard="3"}` | 10127.37 |
| `game_busy_us_total{shard="4"}` | 5984.43 |
| `game_busy_us_total{shard="5"}` | 2333.19 |
| `game_bytes_out_total{shard="0"}` | 364003.73 |
| `game_bytes_out_total{shard="1"}` | 1619077.32 |
| `game_bytes_out_total{shard="2"}` | 755375.64 |
| `game_bytes_out_total{shard="3"}` | 306604.16 |
| `game_bytes_out_total{shard="4"}` | 153184.2 |
| `game_bytes_out_total{shard="5"}` | 60905.7 |
| `game_chat_delivered_total` | 6.15 |
| `game_frames_total{shard="0"}` | 1876.48 |
| `game_frames_total{shard="1"}` | 7014.2 |
| `game_frames_total{shard="2"}` | 3375.59 |
| `game_frames_total{shard="3"}` | 1149.38 |
| `game_frames_total{shard="4"}` | 993.89 |
| `game_frames_total{shard="5"}` | 364.72 |
| `game_input_late_total{shard="0"}` | 3.35 |
| `game_input_late_total{shard="1"}` | 12.69 |
| `game_input_late_total{shard="2"}` | 10.65 |
| `game_input_late_total{shard="3"}` | 2.24 |
| `game_input_late_total{shard="4"}` | 2.26 |
| `game_input_late_total{shard="5"}` | 1.21 |
| `game_input_missing_total{shard="0"}` | 3.6 |
| `game_input_missing_total{shard="1"}` | 13.04 |
| `game_input_missing_total{shard="2"}` | 11.02 |
| `game_input_missing_total{shard="3"}` | 2.24 |
| `game_input_missing_total{shard="4"}` | 2.64 |
| `game_input_missing_total{shard="5"}` | 1.21 |
| `game_ticks_total{shard="0"}` | 19.99 |
| `game_ticks_total{shard="1"}` | 39.96 |
| `game_ticks_total{shard="2"}` | 19.98 |
| `game_ticks_total{shard="3"}` | 19.98 |
| `game_ticks_total{shard="4"}` | 39.96 |
| `game_ticks_total{shard="5"}` | 19.98 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 0.97 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 1.39 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 0.78 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 0.01 |
| `zone_saves_total{shard="0"}` | 1.86 |
| `zone_saves_total{shard="1"}` | 5.69 |
| `zone_saves_total{shard="2"}` | 3.3 |
| `zone_saves_total{shard="3"}` | 1.5 |
| `zone_saves_total{shard="4"}` | 1.11 |
| `zone_saves_total{shard="5"}` | 0.43 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 8109 B/s, up 388 B/s per client; 20 deltas/s, 405 B per delta
- rtt ms {"count":189606,"max":1.68,"p10":0.05,"p50":0.07,"p90":0.14,"p99":0.23}; delta gap ms {"count":959886,"max":73.22,"p10":49.92,"p50":50.18,"p90":50.43,"p99":52.74}
- transfers {"done":487,"failed":0,"measured":54}, ms {"count":54,"max":132.1,"p10":33.28,"p50":49.41,"p90":59.65,"p99":132.1}
- actions {"casts":19900,"invalid":1591,"ok":83960,"rate_limited":0,"sent":85589,"spawn_requests":21,"unsupported":0}; chat {"received":43964,"sent":1568}; market {"browses":92,"ok":134,"refused":0,"sent":134}
- client {"corrections":18962,"decode_errors":0,"max_entities_in_view":226,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 98.4 / 106.3 | 101 | 158.6 / 167.2 |
| api | 0.1 / 2.4 | 0.9 | 35.7 / 35.8 |
| loadbot | 42.1 / 47.6 | 42.1 | 234.9 / 239.4 |
| wanderers | 1 / 1.6 | 1.2 | 16.8 / 16.8 |
| postgres | 3.5 / 3.7 | - | 117.1 / 118.2 |
| redis | 2.7 / 2.8 | - | 27.2 / 30.5 |

## Redis and Postgres

- Redis 322.5 ops/s, in 156.1 KB/s, out 63.7 KB/s, used 25.2 MB
  - `psetex` 89.3/s, 5.2 µs a call, p50 3.007 / p99 29.055 µs
  - `get` 39.5/s, 6 µs a call, p50 5.023 / p99 39.167 µs
  - `del` 35.8/s, 6.7 µs a call, p50 4.015 / p99 51.199 µs
  - `evalsha` 29.6/s, 95.6 µs a call, p50 76.287 / p99 407.551 µs
  - `set` 16/s, 12.4 µs a call, p50 10.047 / p99 70.143 µs
  - `rpush` 15.5/s, 8.1 µs a call, p50 6.015 / p99 44.031 µs
  - `lpush` 15.4/s, 4.9 µs a call, p50 4.015 / p99 17.023 µs
  - `hsetnx` 15.4/s, 21.2 µs a call, p50 16.063 / p99 91.135 µs
- Postgres 14.6 commits/s, rows/s {"inserted":12.3,"updated":81.9,"deleted":0.1,"fetched":293}; statements 15421 (910 ms), COMMIT mean 0.001 ms, max 0.2 ms
  - 1042 × 0.194 ms (max 2.74, total 202.2): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 270 × 0.503 ms (max 3.45, total 135.9): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 1042 × 0.118 ms (max 1.25, total 123.4): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 1042 × 0.117 ms (max 1.17, total 121.6): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 1133 × 0.073 ms (max 1.54, total 82.8): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 1042 × 0.03 ms (max 0.28, total 31.5): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
  - 1042 × 0.03 ms (max 1.09, total 31.4): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 359 × 0.078 ms (max 0.72, total 28): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 353 × 0.078 ms (max 0.53, total 27.4): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 1042 × 0.021 ms (max 0.34, total 21.9): `DELETE FROM items WHERE ((owner_kind = 0 AND owner_id = $1) OR (owner_kind = 1 AND owner_i`
- Tables (rows in the window):
  - `character_quests`: ins 4, upd 6026, del 0, seq 0, idx 6084
  - `items`: ins 12, upd 2118, del 0, seq 7, idx 6525
  - `characters`: ins 0, upd 1091, del 0, seq 0, idx 3573
  - `chat_log`: ins 1007, upd 0, del 0, seq 0, idx 0
  - `character_ledger`: ins 387, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 1, upd 355, del 0, seq 0, idx 356
  - `users`: ins 0, upd 35, del 0, seq 0, idx 76
  - `mail`: ins 17, upd 0, del 0, seq 34, idx 39
  - `market_listings`: ins 12, upd 4, del 0, seq 46, idx 74
  - `seasons`: ins 1, upd 0, del 0, seq 0, idx 2
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 3
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 41
