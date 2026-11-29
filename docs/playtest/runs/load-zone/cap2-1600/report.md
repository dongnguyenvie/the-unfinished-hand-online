# Zone load run `cap2-1600`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 1600 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 141.8 s of setup. 1600/1600 bots ready, 25 zone instances (at most 5 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 1600 |
| ready | 1600 |
| zoneRooms | 25 |
| roomsPerShardMax | 5 |
| zoneStepP99Us | `{"shard":1,"median":134,"worst":301}` |
| publishP99Us | `{"shard":1,"median":801,"worst":1394}` |
| latenessP99Us | `{"shard":0,"median":4,"worst":13815}` |
| workCores | 0.284 |
| shardBusyPctMax | 5.5 |
| egressKbS | 13264.4 |
| ingressKbS | 600.4 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 131.6 |
| savesPerS | 54.1 |
| transfers | `{"done":1683,"failed":1,"measured":242}` |
| transferMs | `{"count":242,"max":362.5,"p10":43.01,"p50":64,"p90":88.06,"p99":105.47}` |
| disconnects | 0 |
| corrections | 48623 |
| pgCommitsPerS | 16.9 |
| pgActiveMsPerCommit | 1.286 |
| pgCommitMs | `{"mean":0.001,"max":0}` |
| pgStatementMsMean | 0.062 |
| redisCmdPerS | 912.8 |
| redisUsecPerCall | 15.49 |
| redisP99Usec | 374.783 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 75 | 80 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 112 | 301 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 84 | 91 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 134 | 216 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 69 | 74 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 108 | 137 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 80 | 85 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 119 | 172 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 70 | 73 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 125 | 206 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 72 | 77 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 127 | 263 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 4 | 10 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 4 | 10 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 2 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 3 | 12399 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 3 | 12399 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 3 | 4 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 4 | 6039 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 5 | 16295 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 3 | 3 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 4 | 29 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 4 | 29 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 2 | 3 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 3 | 5371 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 3 | 5371 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 2 | 3 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 2 | 13815 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 2 | 13815 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 572 | 603 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 648 | 677 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 686 | 1021 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 686 | 1021 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 468 | 645 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 775 | 815 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 801 | 1367 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 801 | 1367 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 436 | 485 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 704 | 736 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 733 | 861 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 768 | 1480 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 513 | 568 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 621 | 648 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 678 | 1318 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 678 | 1318 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 449 | 586 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 693 | 756 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 746 | 1351 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 746 | 1351 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 609 | 645 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 730 | 773 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 767 | 1394 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 767 | 1394 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 52165.97 |
| `game_busy_us_total{shard="1"}` | 52169.2 |
| `game_busy_us_total{shard="2"}` | 55271.48 |
| `game_busy_us_total{shard="3"}` | 40264.96 |
| `game_busy_us_total{shard="4"}` | 40182.86 |
| `game_busy_us_total{shard="5"}` | 44203.67 |
| `game_bytes_out_total{shard="0"}` | 2852164.25 |
| `game_bytes_out_total{shard="1"}` | 2259208.57 |
| `game_bytes_out_total{shard="2"}` | 2595227.66 |
| `game_bytes_out_total{shard="3"}` | 1703288.32 |
| `game_bytes_out_total{shard="4"}` | 1756536.25 |
| `game_bytes_out_total{shard="5"}` | 2416281.87 |
| `game_frames_total{shard="0"}` | 11996.02 |
| `game_frames_total{shard="1"}` | 11164.28 |
| `game_frames_total{shard="2"}` | 11614.15 |
| `game_frames_total{shard="3"}` | 8163.32 |
| `game_frames_total{shard="4"}` | 8648.52 |
| `game_frames_total{shard="5"}` | 10348.97 |
| `game_input_late_total{shard="0"}` | 8.21 |
| `game_input_late_total{shard="1"}` | 7.68 |
| `game_input_late_total{shard="2"}` | 16.81 |
| `game_input_late_total{shard="3"}` | 7.35 |
| `game_input_late_total{shard="4"}` | 9.28 |
| `game_input_late_total{shard="5"}` | 13.43 |
| `game_input_missing_total{shard="0"}` | 10.6 |
| `game_input_missing_total{shard="1"}` | 8.26 |
| `game_input_missing_total{shard="2"}` | 17.86 |
| `game_input_missing_total{shard="3"}` | 8.32 |
| `game_input_missing_total{shard="4"}` | 9.71 |
| `game_input_missing_total{shard="5"}` | 14.13 |
| `game_ticks_total{shard="0"}` | 80 |
| `game_ticks_total{shard="1"}` | 80 |
| `game_ticks_total{shard="2"}` | 100 |
| `game_ticks_total{shard="3"}` | 80 |
| `game_ticks_total{shard="4"}` | 80 |
| `game_ticks_total{shard="5"}` | 70.41 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 2.24 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 3.12 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 3.99 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 2.82 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 1.91 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 1.84 |
| `zone_saves_total{shard="0"}` | 10.08 |
| `zone_saves_total{shard="1"}` | 9.97 |
| `zone_saves_total{shard="2"}` | 10.37 |
| `zone_saves_total{shard="3"}` | 7.66 |
| `zone_saves_total{shard="4"}` | 8.05 |
| `zone_saves_total{shard="5"}` | 7.99 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 8518 B/s, up 384 B/s per client; 20 deltas/s, 426 B per delta
- rtt ms {"count":758718,"max":3.87,"p10":0.05,"p50":0.06,"p90":0.1,"p99":0.17}; delta gap ms {"count":3839420,"max":76.8,"p10":49.92,"p50":50.18,"p90":50.43,"p99":51.46}
- transfers {"done":1683,"failed":1,"measured":242}, ms {"count":242,"max":362.5,"p10":43.01,"p50":64,"p90":88.06,"p99":105.47}
- actions {"casts":78626,"invalid":4267,"ok":198792,"rate_limited":0,"sent":203214,"spawn_requests":159,"unsupported":0}; chat {"received":191202,"sent":6255}; market {"browses":289,"ok":351,"refused":0,"sent":351}
- client {"corrections":48623,"decode_errors":0,"max_entities_in_view":192,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 316.9 / 363.9 | 315.9 | 590.9 / 610.6 |
| api | 0.8 / 2.9 | 1.3 | 35.1 / 36.3 |
| loadbot | 168.9 / 173.4 | 167.5 | 905.7 / 941.8 |
| postgres | 9.1 / 11.4 | - | 122 / 124.6 |
| redis | 7.2 / 7.8 | - | 56.9 / 65.8 |

## Redis and Postgres

- Redis 912.9 ops/s, in 288.4 KB/s, out 73.2 KB/s, used 55.8 MB
  - `psetex` 346.3/s, 7.9 µs a call, p50 3.007 / p99 58.111 µs
  - `get` 96.8/s, 6.7 µs a call, p50 5.023 / p99 54.015 µs
  - `del` 79.2/s, 6.4 µs a call, p50 4.015 / p99 49.151 µs
  - `evalsha` 75.4/s, 91.5 µs a call, p50 77.311 / p99 374.783 µs
  - `set` 56.1/s, 11.9 µs a call, p50 10.047 / p99 70.143 µs
  - `lpush` 55.5/s, 4.6 µs a call, p50 4.015 / p99 28.031 µs
  - `rpush` 55.5/s, 6.7 µs a call, p50 5.023 / p99 50.175 µs
  - `hsetnx` 55.5/s, 17.2 µs a call, p50 11.007 / p99 98.303 µs
- Postgres 16.9 commits/s, rows/s {"inserted":24.6,"updated":36.9,"deleted":1.1,"fetched":303.5}; statements 16295 (1014 ms), COMMIT mean 0.001 ms, max 0.0 ms
  - 126 × 1.193 ms (max 5.6, total 150.3): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 675 × 0.171 ms (max 1.44, total 115.7): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 675 × 0.156 ms (max 1.78, total 105.5): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 675 × 0.135 ms (max 3.84, total 91.1): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 1053 × 0.078 ms (max 1.72, total 81.7): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 535 × 0.109 ms (max 3.08, total 58.4): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 485 × 0.095 ms (max 1.02, total 45.9): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 240 × 0.124 ms (max 1.75, total 29.8): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 240 × 0.107 ms (max 1.56, total 25.7): `UPDATE characters SET lease_epoch = lease_epoch + 1, save_seq = 0, updated_at = now() WHER`
  - 675 × 0.038 ms (max 1.7, total 25.6): `SELECT trade_seq, trade_id, strip, gold_in FROM trade_aborts WHERE character_id = $1 AND e`
- Tables (rows in the window):
  - `character_quests`: ins 1444, upd 1536, del 0, seq 0, idx 3220
  - `items`: ins 142, upd 1241, del 116, seq 0, idx 5355
  - `characters`: ins 0, upd 912, del 0, seq 0, idx 5528
  - `chat_log`: ins 687, upd 0, del 0, seq 0, idx 0
  - `character_ledger`: ins 539, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 60, upd 473, del 0, seq 0, idx 533
  - `mail`: ins 38, upd 0, del 0, seq 0, idx 278
  - `market_listings`: ins 26, upd 11, del 0, seq 0, idx 350
  - `zone_instances`: ins 1, upd 0, del 0, seq 0, idx 240
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 1
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 188
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 240
