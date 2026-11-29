# Zone load run `wanderers-8b`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 400 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","GAME_DEBUG_ZONE_SOFT_CAP":"100","LOG_LEVEL":"warn","GAME_SPIN_US":"6000","WANDERERS_KEY":"(random)"}`. Wanderers: 7 in (`WANDERERS_MAX=8`).
Measured 120 s after 35.9 s of setup. 400/400 bots ready, 9 zone instances (at most 3 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 400 |
| ready | 400 |
| zoneRooms | 9 |
| roomsPerShardMax | 3 |
| zoneStepP99Us | `{"shard":1,"median":106,"worst":181}` |
| publishP99Us | `{"shard":1,"median":848,"worst":963}` |
| latenessP99Us | `{"shard":1,"median":2,"worst":1850}` |
| workCores | 0.073 |
| shardBusyPctMax | 4.9 |
| egressKbS | 3209.3 |
| ingressKbS | 150.9 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 4 |
| savesPerS | 13.9 |
| transfers | `{"done":455,"failed":0,"measured":59}` |
| transferMs | `{"count":59,"max":75.78,"p10":31.74,"p50":50.69,"p90":73.73,"p99":75.78}` |
| disconnects | 0 |
| corrections | 14704 |
| pgCommitsPerS | 14.8 |
| pgActiveMsPerCommit | 1.227 |
| pgCommitMs | `{"mean":0.001,"max":0.1}` |
| pgStatementMsMean | 0.053 |
| redisCmdPerS | 324.4 |
| redisUsecPerCall | 15.92 |
| redisP99Usec | 395.263 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 67 | 77 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 84 | 101 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 77 | 86 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 106 | 181 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 54 | 65 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 70 | 112 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 22 | 25 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 29 | 41 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 24 | 27 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 39 | 61 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 2 | 12 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 2 | 12 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 1 | 2 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1 | 2 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 5 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 5 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 1 | 1850 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 1 | 1850 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 351 | 398 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 370 | 408 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 386 | 426 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 386 | 426 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 713 | 764 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 810 | 870 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 848 | 963 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 848 | 963 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 323 | 342 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 339 | 358 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 347 | 401 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 347 | 401 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 39 | 42 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 42 | 46 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 45 | 58 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 45 | 58 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 78 | 82 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 110 | 140 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 120 | 158 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 120 | 158 |
| `game_tick_step_us{shard="0",quantile="0.5"}` | 67 | 77 |
| `game_tick_step_us{shard="0",quantile="0.9"}` | 78 | 91 |
| `game_tick_step_us{shard="0",quantile="0.99"}` | 84 | 101 |
| `game_tick_step_us{shard="0",quantile="0.999"}` | 84 | 101 |
| `game_tick_step_us{shard="1",quantile="0.5"}` | 77 | 86 |
| `game_tick_step_us{shard="1",quantile="0.9"}` | 89 | 101 |
| `game_tick_step_us{shard="1",quantile="0.99"}` | 106 | 181 |
| `game_tick_step_us{shard="1",quantile="0.999"}` | 106 | 181 |
| `game_tick_step_us{shard="2",quantile="0.5"}` | 54 | 65 |
| `game_tick_step_us{shard="2",quantile="0.9"}` | 63 | 78 |
| `game_tick_step_us{shard="2",quantile="0.99"}` | 70 | 112 |
| `game_tick_step_us{shard="2",quantile="0.999"}` | 70 | 112 |
| `game_tick_step_us{shard="3",quantile="0.5"}` | 22 | 25 |
| `game_tick_step_us{shard="3",quantile="0.9"}` | 26 | 32 |
| `game_tick_step_us{shard="3",quantile="0.99"}` | 29 | 41 |
| `game_tick_step_us{shard="3",quantile="0.999"}` | 29 | 41 |
| `game_tick_step_us{shard="4",quantile="0.5"}` | 24 | 27 |
| `game_tick_step_us{shard="4",quantile="0.9"}` | 31 | 35 |
| `game_tick_step_us{shard="4",quantile="0.99"}` | 39 | 61 |
| `game_tick_step_us{shard="4",quantile="0.999"}` | 39 | 61 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 8535.79 |
| `game_busy_us_total{shard="1"}` | 49206.68 |
| `game_busy_us_total{shard="2"}` | 7650.12 |
| `game_busy_us_total{shard="3"}` | 1291.47 |
| `game_busy_us_total{shard="4"}` | 6721.22 |
| `game_busy_us_total{shard="5"}` | 0.65 |
| `game_bytes_out_total{shard="0"}` | 301473.83 |
| `game_bytes_out_total{shard="1"}` | 2549326.08 |
| `game_bytes_out_total{shard="2"}` | 231869.31 |
| `game_bytes_out_total{shard="3"}` | 16226.25 |
| `game_bytes_out_total{shard="4"}` | 187452.3 |
| `game_chat_delivered_total` | 7.33 |
| `game_frames_total{shard="0"}` | 1800.38 |
| `game_frames_total{shard="1"}` | 11200.98 |
| `game_frames_total{shard="2"}` | 1284.94 |
| `game_frames_total{shard="3"}` | 109.29 |
| `game_frames_total{shard="4"}` | 1255.87 |
| `game_input_late_total{shard="1"}` | 1.23 |
| `game_input_late_total{shard="3"}` | 0.02 |
| `game_input_missing_total{shard="0"}` | 0.23 |
| `game_input_missing_total{shard="1"}` | 2.08 |
| `game_input_missing_total{shard="3"}` | 0.02 |
| `game_input_missing_total{shard="4"}` | 0.4 |
| `game_ticks_total{shard="0"}` | 20 |
| `game_ticks_total{shard="1"}` | 60 |
| `game_ticks_total{shard="2"}` | 20 |
| `game_ticks_total{shard="3"}` | 20 |
| `game_ticks_total{shard="4"}` | 60 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 0.25 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 1.77 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 0.8 |
| `zone_saves_total{shard="0"}` | 1.97 |
| `zone_saves_total{shard="1"}` | 9.06 |
| `zone_saves_total{shard="2"}` | 1.28 |
| `zone_saves_total{shard="3"}` | 0.17 |
| `zone_saves_total{shard="4"}` | 1.47 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 8162 B/s, up 386 B/s per client; 20 deltas/s, 408 B per delta
- rtt ms {"count":190164,"max":0.41,"p10":0.04,"p50":0.07,"p90":0.13,"p99":0.17}; delta gap ms {"count":959877,"max":55.55,"p10":50.18,"p50":50.18,"p90":50.18,"p99":50.43}
- transfers {"done":455,"failed":0,"measured":59}, ms {"count":59,"max":75.78,"p10":31.74,"p50":50.69,"p90":73.73,"p99":75.78}
- actions {"casts":19816,"invalid":1099,"ok":71027,"rate_limited":0,"sent":72165,"spawn_requests":19,"unsupported":0}; chat {"received":50831,"sent":1583}; market {"browses":73,"ok":116,"refused":0,"sent":116}
- client {"corrections":14704,"decode_errors":0,"max_entities_in_view":216,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 116.5 / 119.2 | 118.7 | 240.7 / 241.9 |
| api | 0.5 / 1.7 | 0.7 | 38.6 / 38.7 |
| loadbot | 38.6 / 40.2 | 39.5 | 268.3 / 270.2 |
| wanderers | 0.8 / 0.9 | 0.9 | 24.3 / 24.3 |
| postgres | 3.4 / 3.8 | - | 116.2 / 117.5 |
| redis | 2.7 / 2.8 | - | 24 / 27.5 |

## Redis and Postgres

- Redis 324.1 ops/s, in 155.8 KB/s, out 64.1 KB/s, used 21.9 MB
  - `psetex` 87.7/s, 4 µs a call, p50 3.007 / p99 19.071 µs
  - `get` 40.4/s, 5.9 µs a call, p50 5.023 / p99 40.191 µs
  - `del` 36.1/s, 7 µs a call, p50 5.023 / p99 54.015 µs
  - `evalsha` 29.8/s, 98.2 µs a call, p50 76.287 / p99 395.263 µs
  - `set` 16/s, 10.1 µs a call, p50 10.047 / p99 43.007 µs
  - `rpush` 15.5/s, 8.4 µs a call, p50 6.015 / p99 31.103 µs
  - `hsetnx` 15.5/s, 20.5 µs a call, p50 17.023 / p99 106.495 µs
  - `lpush` 15.5/s, 6.1 µs a call, p50 4.015 / p99 19.071 µs
- Postgres 14.8 commits/s, rows/s {"inserted":12.2,"updated":79.4,"deleted":0.1,"fetched":284.9}; statements 15621 (822 ms), COMMIT mean 0.001 ms, max 0.1 ms
  - 1055 × 0.181 ms (max 1.41, total 191.3): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 255 × 0.468 ms (max 2.29, total 119.4): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 1055 × 0.113 ms (max 0.67, total 118.9): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 1055 × 0.109 ms (max 0.88, total 114.8): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 1142 × 0.061 ms (max 0.83, total 69.8): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 1055 × 0.028 ms (max 0.41, total 29): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
  - 1055 × 0.024 ms (max 0.18, total 25.3): `SELECT count(*) FROM items WHERE uid = ANY($1)`
  - 340 × 0.07 ms (max 0.93, total 23.9): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 1055 × 0.022 ms (max 0.44, total 22.8): `DELETE FROM items WHERE ((owner_kind = 0 AND owner_id = $1) OR (owner_kind = 1 AND owner_i`
  - 335 × 0.062 ms (max 0.48, total 20.6): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
- Tables (rows in the window):
  - `character_quests`: ins 2, upd 5705, del 0, seq 0, idx 5766
  - `items`: ins 12, upd 2140, del 0, seq 0, idx 6709
  - `characters`: ins 0, upd 1105, del 0, seq 0, idx 3670
  - `chat_log`: ins 967, upd 0, del 0, seq 0, idx 0
  - `character_ledger`: ins 404, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 2, upd 331, del 0, seq 0, idx 333
  - `users`: ins 0, upd 31, del 0, seq 0, idx 80
  - `mail`: ins 23, upd 0, del 0, seq 1, idx 82
  - `market_listings`: ins 11, upd 8, del 0, seq 1, idx 114
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 3
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 49
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 59
