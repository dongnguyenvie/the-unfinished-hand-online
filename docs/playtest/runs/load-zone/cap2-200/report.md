# Zone load run `cap2-200`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 200 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 16.1 s of setup. 200/200 bots ready, 6 zone instances (at most 3 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 200 |
| ready | 200 |
| zoneRooms | 6 |
| roomsPerShardMax | 3 |
| zoneStepP99Us | `{"shard":1,"median":70,"worst":167}` |
| publishP99Us | `{"shard":1,"median":435,"worst":672}` |
| latenessP99Us | `{"shard":1,"median":2,"worst":426}` |
| workCores | 0.031 |
| shardBusyPctMax | 2.3 |
| egressKbS | 1438.2 |
| ingressKbS | 74.8 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 3.8 |
| savesPerS | 6.8 |
| transfers | `{"done":181,"failed":0,"measured":31}` |
| transferMs | `{"count":31,"max":76.29,"p10":26.62,"p50":38.4,"p90":62.98,"p99":76.29}` |
| disconnects | 0 |
| corrections | 3440 |
| pgCommitsPerS | 13.3 |
| pgActiveMsPerCommit | 1.168 |
| pgCommitMs | `{"mean":0,"max":0}` |
| pgStatementMsMean | 0.051 |
| redisCmdPerS | 193 |
| redisUsecPerCall | 18.49 |
| redisP99Usec | 432.127 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 36 | 42 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 55 | 164 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 42 | 47 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 70 | 167 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 29 | 38 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 44 | 87 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 25 | 29 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 39 | 58 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 1 | 10 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 1 | 10 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 2 | 426 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 2 | 426 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 1 | 19 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1 | 19 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 2 | 3 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 2 | 3 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 126 | 146 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 141 | 160 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 149 | 357 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 149 | 357 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 321 | 359 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 390 | 430 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 435 | 672 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 435 | 672 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 94 | 103 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 104 | 122 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 113 | 172 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 113 | 172 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 72 | 81 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 79 | 90 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 85 | 119 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 85 | 119 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 3415.87 |
| `game_busy_us_total{shard="1"}` | 23030.3 |
| `game_busy_us_total{shard="2"}` | 2565.2 |
| `game_busy_us_total{shard="3"}` | 2049.52 |
| `game_busy_us_total{shard="4"}` | 0.12 |
| `game_busy_us_total{shard="5"}` | 0.12 |
| `game_bytes_out_total{shard="0"}` | 93793.48 |
| `game_bytes_out_total{shard="1"}` | 1266090.78 |
| `game_bytes_out_total{shard="2"}` | 67179.43 |
| `game_bytes_out_total{shard="3"}` | 45698.82 |
| `game_frames_total{shard="0"}` | 643.94 |
| `game_frames_total{shard="1"}` | 6255.77 |
| `game_frames_total{shard="2"}` | 491.81 |
| `game_frames_total{shard="3"}` | 341.75 |
| `game_input_late_total{shard="0"}` | 0.19 |
| `game_input_late_total{shard="1"}` | 1.16 |
| `game_input_late_total{shard="2"}` | 0.08 |
| `game_input_late_total{shard="3"}` | 0.1 |
| `game_input_missing_total{shard="0"}` | 0.29 |
| `game_input_missing_total{shard="1"}` | 1.83 |
| `game_input_missing_total{shard="2"}` | 0.08 |
| `game_input_missing_total{shard="3"}` | 0.1 |
| `game_ticks_total{shard="0"}` | 20 |
| `game_ticks_total{shard="1"}` | 60 |
| `game_ticks_total{shard="2"}` | 20 |
| `game_ticks_total{shard="3"}` | 20 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 0.22 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 1.04 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 0.35 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 0.07 |
| `zone_saves_total{shard="0"}` | 0.86 |
| `zone_saves_total{shard="1"}` | 5.09 |
| `zone_saves_total{shard="2"}` | 0.48 |
| `zone_saves_total{shard="3"}` | 0.4 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 7388 B/s, up 383 B/s per client; 20 deltas/s, 369 B per delta
- rtt ms {"count":94034,"max":0.77,"p10":0.04,"p50":0.07,"p90":0.11,"p99":0.15}; delta gap ms {"count":479939,"max":60.16,"p10":50.18,"p50":50.18,"p90":50.18,"p99":50.18}
- transfers {"done":181,"failed":0,"measured":31}, ms {"count":31,"max":76.29,"p10":26.62,"p50":38.4,"p90":62.98,"p99":76.29}
- actions {"casts":9691,"invalid":270,"ok":14773,"rate_limited":0,"sent":15057,"spawn_requests":2,"unsupported":0}; chat {"received":14173,"sent":764}; market {"browses":20,"ok":25,"refused":0,"sent":25}
- client {"corrections":3440,"decode_errors":0,"max_entities_in_view":142,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 82.6 / 85.3 | 84.4 | 181.2 / 228.3 |
| api | 0.1 / 0.6 | 0.5 | 43.9 / 47.9 |
| loadbot | 17.4 / 21 | 18.3 | 206.7 / 296.3 |
| postgres | 4.7 / 8.9 | - | 115.8 / 118.2 |
| redis | 2.4 / 3.5 | - | 10.4 / 12.2 |

## Redis and Postgres

- Redis 193 ops/s, in 64.2 KB/s, out 51.9 KB/s, used 6.6 MB
  - `psetex` 45.2/s, 4.3 µs a call, p50 3.007 / p99 21.119 µs
  - `del` 26.8/s, 7.6 µs a call, p50 5.023 / p99 54.015 µs
  - `evalsha` 21.1/s, 101.2 µs a call, p50 71.167 / p99 432.127 µs
  - `hmget` 10.1/s, 8.8 µs a call, p50 6.015 / p99 63.231 µs
  - `get` 9.2/s, 8 µs a call, p50 5.023 / p99 64.255 µs
  - `hmset` 9.1/s, 6.8 µs a call, p50 5.023 / p99 49.151 µs
  - `zadd` 9.1/s, 12.1 µs a call, p50 9.023 / p99 73.215 µs
  - `hset` 9.1/s, 8.1 µs a call, p50 6.015 / p99 60.159 µs
- Postgres 13.3 commits/s, rows/s {"inserted":23.8,"updated":56.8,"deleted":0.8,"fetched":303}; statements 13721 (697 ms), COMMIT mean 0.000 ms, max 0.0 ms
  - 207 × 0.643 ms (max 2.39, total 133.1): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 822 × 0.134 ms (max 0.98, total 110.3): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 822 × 0.114 ms (max 0.96, total 93.4): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 822 × 0.106 ms (max 0.87, total 87.5): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 891 × 0.068 ms (max 0.83, total 60.5): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 822 × 0.039 ms (max 3.51, total 31.8): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 361 × 0.082 ms (max 0.9, total 29.8): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 822 × 0.03 ms (max 0.74, total 24.4): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
  - 423 × 0.057 ms (max 0.34, total 24): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 822 × 0.023 ms (max 0.73, total 19.1): `DELETE FROM items WHERE ((owner_kind = 0 AND owner_id = $1) OR (owner_kind = 1 AND owner_i`
- Tables (rows in the window):
  - `character_quests`: ins 1204, upd 3772, del 0, seq 0, idx 5007
  - `items`: ins 112, upd 1558, del 96, seq 0, idx 5099
  - `characters`: ins 0, upd 853, del 0, seq 0, idx 3901
  - `chat_log`: ins 810, upd 0, del 0, seq 0, idx 0
  - `character_ledger`: ins 429, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 50, upd 373, del 0, seq 0, idx 423
  - `market_listings`: ins 16, upd 8, del 0, seq 0, idx 90
  - `mail`: ins 17, upd 0, del 0, seq 0, idx 50
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 4
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 22
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 31
  - `users`: ins 0, upd 0, del 0, seq 0, idx 22
