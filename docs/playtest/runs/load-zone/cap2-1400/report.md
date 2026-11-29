# Zone load run `cap2-1400`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 1400 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 115.2 s of setup. 1400/1400 bots ready, 22 zone instances (at most 5 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 1400 |
| ready | 1400 |
| zoneRooms | 22 |
| roomsPerShardMax | 5 |
| zoneStepP99Us | `{"shard":4,"median":133,"worst":245}` |
| publishP99Us | `{"shard":1,"median":877,"worst":1652}` |
| latenessP99Us | `{"shard":0,"median":698,"worst":777}` |
| workCores | 0.262 |
| shardBusyPctMax | 5.3 |
| egressKbS | 12497.2 |
| ingressKbS | 525.3 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 93.2 |
| savesPerS | 47 |
| transfers | `{"done":1428,"failed":0,"measured":209}` |
| transferMs | `{"count":209,"max":89.6,"p10":34.82,"p50":57.09,"p90":80.9,"p99":87.04}` |
| disconnects | 0 |
| corrections | 48800 |
| pgCommitsPerS | 15.5 |
| pgActiveMsPerCommit | 1.159 |
| pgCommitMs | `{"mean":0.001,"max":0.1}` |
| pgStatementMsMean | 0.057 |
| redisCmdPerS | 801.8 |
| redisUsecPerCall | 15.13 |
| redisP99Usec | 317.439 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 52 | 65 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 108 | 128 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 83 | 90 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 120 | 245 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 78 | 81 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 119 | 220 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 77 | 82 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 116 | 225 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 67 | 74 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 133 | 212 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 84 | 88 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 122 | 213 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 672 | 738 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 698 | 777 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 707 | 799 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 2 | 3 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 4 | 5 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 4 | 5 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 2 | 10 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 2 | 10 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 2 | 3 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 2 | 3 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 3 | 25 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 3 | 25 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 1 | 15 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 1 | 15 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 250 | 288 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 664 | 715 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 687 | 1014 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 705 | 1318 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 705 | 775 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 814 | 867 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 877 | 1652 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 877 | 1652 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 557 | 591 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 630 | 679 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 664 | 1156 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 664 | 1156 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 627 | 666 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 663 | 712 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 702 | 1384 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 702 | 1384 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 530 | 561 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 727 | 768 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 776 | 1392 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 776 | 1392 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 739 | 800 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 797 | 852 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 837 | 1475 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 837 | 1475 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 39688.73 |
| `game_busy_us_total{shard="1"}` | 52656.28 |
| `game_busy_us_total{shard="2"}` | 39193.45 |
| `game_busy_us_total{shard="3"}` | 42200.44 |
| `game_busy_us_total{shard="4"}` | 49418.27 |
| `game_busy_us_total{shard="5"}` | 38911.04 |
| `game_bytes_out_total{shard="0"}` | 1505142.4 |
| `game_bytes_out_total{shard="1"}` | 2607398 |
| `game_bytes_out_total{shard="2"}` | 1952686.06 |
| `game_bytes_out_total{shard="3"}` | 2241404.84 |
| `game_bytes_out_total{shard="4"}` | 2571242.39 |
| `game_bytes_out_total{shard="5"}` | 1919303.39 |
| `game_frames_total{shard="0"}` | 7593.84 |
| `game_frames_total{shard="1"}` | 11318.95 |
| `game_frames_total{shard="2"}` | 8441.5 |
| `game_frames_total{shard="3"}` | 9302.9 |
| `game_frames_total{shard="4"}` | 11658.24 |
| `game_frames_total{shard="5"}` | 8267.44 |
| `game_input_late_total{shard="0"}` | 7.58 |
| `game_input_late_total{shard="1"}` | 8.97 |
| `game_input_late_total{shard="2"}` | 4.11 |
| `game_input_late_total{shard="3"}` | 6.57 |
| `game_input_late_total{shard="4"}` | 6.45 |
| `game_input_late_total{shard="5"}` | 6.63 |
| `game_input_missing_total{shard="0"}` | 9.38 |
| `game_input_missing_total{shard="1"}` | 11.07 |
| `game_input_missing_total{shard="2"}` | 5.77 |
| `game_input_missing_total{shard="3"}` | 8.72 |
| `game_input_missing_total{shard="4"}` | 9.89 |
| `game_input_missing_total{shard="5"}` | 8.08 |
| `game_ticks_total{shard="0"}` | 99.16 |
| `game_ticks_total{shard="1"}` | 79.33 |
| `game_ticks_total{shard="2"}` | 60 |
| `game_ticks_total{shard="3"}` | 59.5 |
| `game_ticks_total{shard="4"}` | 79.33 |
| `game_ticks_total{shard="5"}` | 59.5 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 2.74 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 5.16 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 1.73 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 3.36 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 1.12 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 2.92 |
| `zone_saves_total{shard="0"}` | 7.2 |
| `zone_saves_total{shard="1"}` | 8.62 |
| `zone_saves_total{shard="2"}` | 7.52 |
| `zone_saves_total{shard="3"}` | 7.53 |
| `zone_saves_total{shard="4"}` | 9.72 |
| `zone_saves_total{shard="5"}` | 6.4 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 9238 B/s, up 384 B/s per client; 20 deltas/s, 462 B per delta
- rtt ms {"count":662722,"max":1.67,"p10":0.05,"p50":0.07,"p90":0.12,"p99":0.19}; delta gap ms {"count":3359563,"max":92.67,"p10":49.92,"p50":50.18,"p90":50.43,"p99":51.2}
- transfers {"done":1428,"failed":0,"measured":209}, ms {"count":209,"max":89.6,"p10":34.82,"p50":57.09,"p90":80.9,"p99":87.04}
- actions {"casts":68321,"invalid":4107,"ok":167452,"rate_limited":0,"sent":171693,"spawn_requests":120,"unsupported":0}; chat {"received":153935,"sent":5523}; market {"browses":213,"ok":281,"refused":0,"sent":281}
- client {"corrections":48800,"decode_errors":0,"max_entities_in_view":225,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 284 / 300.4 | 286.9 | 539.5 / 610.1 |
| api | 0.7 / 2.4 | 1 | 35.5 / 37.3 |
| loadbot | 147.5 / 154 | 147.6 | 833.8 / 932.2 |
| postgres | 9.1 / 12 | - | 129.3 / 131 |
| redis | 6.8 / 7.6 | - | 48.1 / 56 |

## Redis and Postgres

- Redis 802 ops/s, in 255.8 KB/s, out 70 KB/s, used 46.6 MB
  - `psetex` 298.4/s, 6.7 µs a call, p50 3.007 / p99 46.079 µs
  - `get` 84.5/s, 6.1 µs a call, p50 5.023 / p99 47.103 µs
  - `del` 71.8/s, 7.1 µs a call, p50 5.023 / p99 41.215 µs
  - `evalsha` 66.6/s, 93 µs a call, p50 79.359 / p99 317.439 µs
  - `set` 49.2/s, 10.5 µs a call, p50 10.047 / p99 61.183 µs
  - `rpush` 48.6/s, 8.4 µs a call, p50 7.007 / p99 51.199 µs
  - `lpush` 48.6/s, 4.4 µs a call, p50 4.015 / p99 19.071 µs
  - `hsetnx` 48.6/s, 17.4 µs a call, p50 12.031 / p99 87.039 µs
- Postgres 15.5 commits/s, rows/s {"inserted":21.8,"updated":31.2,"deleted":0.9,"fetched":270.1}; statements 14334 (811 ms), COMMIT mean 0.001 ms, max 0.1 ms
  - 116 × 1.049 ms (max 3.38, total 121.7): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 567 × 0.161 ms (max 1.56, total 91.3): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 567 × 0.134 ms (max 1.53, total 75.9): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 567 × 0.118 ms (max 1.25, total 66.7): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 983 × 0.067 ms (max 1.17, total 66.2): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 455 × 0.084 ms (max 0.73, total 38.3): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 420 × 0.081 ms (max 0.63, total 34.1): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 209 × 0.135 ms (max 1.61, total 28.3): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 24 × 1.06 ms (max 6.98, total 25.4): `SELECT id, realm, seller, item_uid, price, status, expires_at FROM market_listings WHERE i`
  - 567 × 0.039 ms (max 0.68, total 22.1): `SELECT count(*) FROM items WHERE uid = ANY($1)`
- Tables (rows in the window):
  - `character_quests`: ins 1298, upd 1368, del 0, seq 0, idx 2874
  - `items`: ins 129, upd 1025, del 106, seq 0, idx 4442
  - `characters`: ins 0, upd 769, del 0, seq 0, idx 4805
  - `chat_log`: ins 626, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 54, upd 396, del 0, seq 0, idx 450
  - `character_ledger`: ins 449, upd 0, del 0, seq 0, idx 0
  - `mail`: ins 29, upd 0, del 0, seq 0, idx 238
  - `market_listings`: ins 23, upd 5, del 0, seq 0, idx 303
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 1
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 168
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 208
  - `users`: ins 0, upd 0, del 0, seq 0, idx 169
