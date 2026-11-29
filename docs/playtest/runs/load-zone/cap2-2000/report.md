# Zone load run `cap2-2000`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 2000 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 211.1 s of setup. 1943/2000 bots ready, 25 zone instances (at most 5 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 2000 |
| ready | 1943 |
| zoneRooms | 25 |
| roomsPerShardMax | 5 |
| zoneStepP99Us | `{"shard":0,"median":144,"worst":3005}` |
| publishP99Us | `{"shard":4,"median":1077,"worst":5703}` |
| latenessP99Us | `{"shard":0,"median":429,"worst":12175}` |
| workCores | 0.365 |
| shardBusyPctMax | 7.2 |
| egressKbS | 16522.2 |
| ingressKbS | 735.6 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 549.2 |
| savesPerS | 65.6 |
| transfers | `{"done":2266,"failed":0,"measured":290}` |
| transferMs | `{"count":290,"max":4259.84,"p10":48.38,"p50":73.22,"p90":145.41,"p99":4259.84}` |
| disconnects | 28 |
| corrections | 88329 |
| pgCommitsPerS | 20.5 |
| pgActiveMsPerCommit | 1.629 |
| pgCommitMs | `{"mean":0.001,"max":0.4}` |
| pgStatementMsMean | 0.074 |
| redisCmdPerS | 1096.8 |
| redisUsecPerCall | 17.13 |
| redisP99Usec | 540.671 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 96 | 104 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 144 | 2789 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 80 | 87 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 128 | 366 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 91 | 96 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 144 | 3005 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 84 | 92 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 137 | 1767 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 76 | 86 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 125 | 1000 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 80 | 89 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 138 | 805 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 2 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 365 | 416 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 429 | 12175 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 429 | 12175 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 3 | 3 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 4 | 9 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 4 | 894 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 2 | 3 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 4 | 4603 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 4 | 4603 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 3 | 8183 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 3 | 8183 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 2 | 3 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 3 | 4195 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 3 | 4195 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 3 | 3 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 4 | 7783 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 4 | 7783 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 670 | 708 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 754 | 1197 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 1063 | 3227 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 1063 | 3227 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 583 | 632 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 771 | 974 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 810 | 1565 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 881 | 7623 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 717 | 766 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 786 | 859 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 866 | 3589 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 866 | 3589 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 596 | 649 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 731 | 929 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 903 | 5703 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 903 | 5703 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 590 | 639 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 765 | 971 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 1077 | 1943 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 1077 | 1943 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 618 | 684 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 721 | 980 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 1016 | 2119 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 1016 | 2119 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 61512.37 |
| `game_busy_us_total{shard="1"}` | 71993.43 |
| `game_busy_us_total{shard="2"}` | 62611.29 |
| `game_busy_us_total{shard="3"}` | 56528.42 |
| `game_busy_us_total{shard="4"}` | 56183.71 |
| `game_busy_us_total{shard="5"}` | 56515.32 |
| `game_bytes_out_total{shard="0"}` | 2384866.01 |
| `game_bytes_out_total{shard="1"}` | 3403424.13 |
| `game_bytes_out_total{shard="2"}` | 2805347.94 |
| `game_bytes_out_total{shard="3"}` | 2777038.46 |
| `game_bytes_out_total{shard="4"}` | 2730581.01 |
| `game_bytes_out_total{shard="5"}` | 2817443.38 |
| `game_frames_total{shard="0"}` | 11166.49 |
| `game_frames_total{shard="1"}` | 15252.35 |
| `game_frames_total{shard="2"}` | 12413.73 |
| `game_frames_total{shard="3"}` | 11888.56 |
| `game_frames_total{shard="4"}` | 11784.6 |
| `game_frames_total{shard="5"}` | 12125.51 |
| `game_input_late_total{shard="0"}` | 44.27 |
| `game_input_late_total{shard="1"}` | 56.32 |
| `game_input_late_total{shard="2"}` | 45.59 |
| `game_input_late_total{shard="3"}` | 40.22 |
| `game_input_late_total{shard="4"}` | 43.16 |
| `game_input_late_total{shard="5"}` | 41.48 |
| `game_input_missing_total{shard="0"}` | 45.27 |
| `game_input_missing_total{shard="1"}` | 57.04 |
| `game_input_missing_total{shard="2"}` | 47.64 |
| `game_input_missing_total{shard="3"}` | 41.49 |
| `game_input_missing_total{shard="4"}` | 43.53 |
| `game_input_missing_total{shard="5"}` | 43.23 |
| `game_rejects_total{code="busy"}` | 0.23 |
| `game_ticks_total{shard="0"}` | 79.33 |
| `game_ticks_total{shard="1"}` | 99.17 |
| `game_ticks_total{shard="2"}` | 79.33 |
| `game_ticks_total{shard="3"}` | 79.33 |
| `game_ticks_total{shard="4"}` | 79.33 |
| `game_ticks_total{shard="5"}` | 79.33 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 4.94 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 4.01 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 6.05 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 3.05 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 2.56 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 2.19 |
| `zone_saves_total{shard="0"}` | 10.44 |
| `zone_saves_total{shard="1"}` | 13.36 |
| `zone_saves_total{shard="2"}` | 10.81 |
| `zone_saves_total{shard="3"}` | 10.26 |
| `zone_saves_total{shard="4"}` | 10.65 |
| `zone_saves_total{shard="5"}` | 10.11 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 8815 B/s, up 388 B/s per client; 20 deltas/s, 441 B per delta
- rtt ms {"count":920083,"max":2.94,"p10":0.05,"p50":0.07,"p90":0.11,"p99":0.19}; delta gap ms {"count":4657052,"max":149.5,"p10":49.66,"p50":50.18,"p90":50.69,"p99":53.25}
- transfers {"done":2266,"failed":0,"measured":290}, ms {"count":290,"max":4259.84,"p10":48.38,"p50":73.22,"p90":145.41,"p99":4259.84}
- actions {"casts":98956,"invalid":7471,"ok":326008,"rate_limited":0,"sent":333700,"spawn_requests":196,"unsupported":0}; chat {"received":244565,"sent":7568}; market {"browses":413,"ok":544,"refused":0,"sent":544}
- client {"corrections":88329,"decode_errors":0,"max_entities_in_view":232,"resyncs":0}; disconnects {"rejected":28}; errors {"lost_before_ready":{"count":951,"first":"rejected"},"rejected":{"count":1066,"first":"busy"},"session":{"count":57,"first":"closed before it was ready"}}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 329.2 / 347.4 | 328.8 | 599.1 / 620.5 |
| api | 1.1 / 3.5 | 1.6 | 35.1 / 35.6 |
| loadbot | 198.4 / 211.9 | 198.7 | 1044.3 / 1067.9 |
| postgres | 10.4 / 12.1 | - | 137.6 / 140.8 |
| redis | 8.7 / 9 | - | 81.7 / 93.6 |

## Redis and Postgres

- Redis 1097 ops/s, in 345.4 KB/s, out 78.8 KB/s, used 81.8 MB
  - `psetex` 418.1/s, 9.1 µs a call, p50 4.015 / p99 63.231 µs
  - `get` 123.6/s, 7.1 µs a call, p50 4.015 / p99 56.063 µs
  - `del` 92.1/s, 7 µs a call, p50 4.015 / p99 52.223 µs
  - `evalsha` 89.8/s, 99.6 µs a call, p50 78.335 / p99 540.671 µs
  - `set` 68/s, 12.3 µs a call, p50 10.047 / p99 71.167 µs
  - `lpush` 67.5/s, 4.3 µs a call, p50 3.007 / p99 28.031 µs
  - `hsetnx` 67.5/s, 20.4 µs a call, p50 13.055 / p99 109.055 µs
  - `rpush` 67.5/s, 6.7 µs a call, p50 5.023 / p99 48.127 µs
- Postgres 20.5 commits/s, rows/s {"inserted":29.4,"updated":42,"deleted":1.3,"fetched":338.4}; statements 19805 (1464 ms), COMMIT mean 0.001 ms, max 0.4 ms
  - 141 × 1.538 ms (max 6.14, total 216.8): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 817 × 0.196 ms (max 2.1, total 160.5): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 817 × 0.159 ms (max 3.27, total 129.8): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 817 × 0.151 ms (max 3.18, total 123.8): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 1158 × 0.102 ms (max 5.51, total 118.2): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 652 × 0.116 ms (max 1.22, total 75.6): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 584 × 0.111 ms (max 1.35, total 64.8): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 317 × 0.162 ms (max 1.95, total 51.2): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 317 × 0.144 ms (max 2.93, total 45.7): `UPDATE characters SET lease_epoch = lease_epoch + 1, save_seq = 0, updated_at = now() WHER`
  - 317 × 0.119 ms (max 1.91, total 37.8): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
- Tables (rows in the window):
  - `character_quests`: ins 1802, upd 1512, del 0, seq 0, idx 3631
  - `items`: ins 164, upd 1497, del 144, seq 14, idx 5953
  - `characters`: ins 0, upd 1130, del 0, seq 0, idx 6538
  - `chat_log`: ins 701, upd 0, del 0, seq 0, idx 0
  - `character_ledger`: ins 678, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 75, upd 576, del 0, seq 0, idx 651
  - `users`: ins 0, upd 111, del 0, seq 0, idx 356
  - `mail`: ins 40, upd 0, del 0, seq 160, idx 200
  - `market_listings`: ins 20, upd 14, del 0, seq 18, idx 436
  - `zone_instances`: ins 4, upd 5, del 0, seq 0, idx 327
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 1
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 245
