# Zone load run `cap3-2500`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 2500 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32` in 1 process(es) at nice 0; env `{"TRUST_PROXY_HOPS":"1","GAME_ZONES_PER_SHARD":"8","LOG_LEVEL":"warn","GAME_SPIN_US":"6000"}`.
Measured 120 s after 256.5 s of setup. 2492/2500 bots ready, 45 zone instances (at most 9 on a shard).

## Summary

| Measure | Value |
| --- | ---: |
| bots | 2500 |
| ready | 2492 |
| zoneRooms | 45 |
| roomsPerShardMax | 9 |
| zoneStepP99Us | `{"shard":5,"median":310,"worst":2547}` |
| publishP99Us | `{"shard":1,"median":1647,"worst":7075}` |
| latenessP99Us | `{"shard":1,"median":1357,"worst":36447}` |
| workCores | 0.607 |
| shardBusyPctMax | 12.2 |
| egressKbS | 19952 |
| ingressKbS | 986.9 |
| outboxDropsPerS | 0 |
| ticksDroppedPerS | 0 |
| inputLatePerS | 3039.4 |
| savesPerS | 84.9 |
| transfers | `{"done":2918,"failed":28,"measured":346}` |
| transferMs | `{"count":346,"max":3227.65,"p10":93.7,"p50":134.14,"p90":239.62,"p99":1236.99}` |
| disconnects | 7 |
| corrections | 132423 |
| pgCommitsPerS | 23.6 |
| pgActiveMsPerCommit | 2.501 |
| pgCommitMs | `{"mean":0.002,"max":0.2}` |
| pgStatementMsMean | 0.115 |
| redisCmdPerS | 1315.1 |
| redisUsecPerCall | 27.09 |
| redisP99Usec | 782.335 |

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 98 | 115 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 298 | 679 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 87 | 110 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 290 | 374 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 87 | 100 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 264 | 381 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 104 | 121 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 294 | 2547 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 98 | 113 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 292 | 1595 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 79 | 100 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 310 | 483 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 3 | 214 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 62 | 23151 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 901 | 32799 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 3929 | 34911 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 3 | 4507 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 7 | 26143 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 1357 | 34015 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 2769 | 34495 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 4 | 1032 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 380 | 22127 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 830 | 35263 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1330 | 35743 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 2 | 5 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 7 | 14367 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 410 | 27407 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 4531 | 33503 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 3 | 6 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 47 | 18783 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 790 | 36447 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 1712 | 41983 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 2 | 5 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 8 | 22655 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 1141 | 33567 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 1370 | 37343 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 601 | 681 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 1138 | 1388 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 1475 | 1634 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 1506 | 2497 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 502 | 667 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 964 | 1563 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 1647 | 1813 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 1703 | 2009 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 595 | 711 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 1052 | 1354 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 1462 | 1678 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 1512 | 2001 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 660 | 803 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 1343 | 1550 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 1626 | 5271 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 1672 | 19951 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 539 | 741 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 1196 | 1572 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 1542 | 7075 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 1592 | 17599 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 459 | 597 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 1005 | 1352 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 1576 | 1797 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 1665 | 2479 |

| Counter | per s |
| --- | ---: |
| `game_busy_us_total{shard="0"}` | 104141.12 |
| `game_busy_us_total{shard="1"}` | 104451.74 |
| `game_busy_us_total{shard="2"}` | 94564.85 |
| `game_busy_us_total{shard="3"}` | 122181.28 |
| `game_busy_us_total{shard="4"}` | 98391.66 |
| `game_busy_us_total{shard="5"}` | 82954.41 |
| `game_bytes_out_total{shard="0"}` | 3273331.96 |
| `game_bytes_out_total{shard="1"}` | 3897371.33 |
| `game_bytes_out_total{shard="2"}` | 3308071.04 |
| `game_bytes_out_total{shard="3"}` | 4113863.46 |
| `game_bytes_out_total{shard="4"}` | 2887159.19 |
| `game_bytes_out_total{shard="5"}` | 2951029.73 |
| `game_frames_total{shard="0"}` | 15046.88 |
| `game_frames_total{shard="1"}` | 17461.83 |
| `game_frames_total{shard="2"}` | 15596.39 |
| `game_frames_total{shard="3"}` | 18675.27 |
| `game_frames_total{shard="4"}` | 14227.21 |
| `game_frames_total{shard="5"}` | 13362.33 |
| `game_input_late_total{shard="0"}` | 268.06 |
| `game_input_late_total{shard="1"}` | 255.39 |
| `game_input_late_total{shard="2"}` | 243.84 |
| `game_input_late_total{shard="3"}` | 299.74 |
| `game_input_late_total{shard="4"}` | 234.91 |
| `game_input_late_total{shard="5"}` | 215.56 |
| `game_input_missing_total{shard="0"}` | 267.91 |
| `game_input_missing_total{shard="1"}` | 255.93 |
| `game_input_missing_total{shard="2"}` | 245.29 |
| `game_input_missing_total{shard="3"}` | 300.88 |
| `game_input_missing_total{shard="4"}` | 235.74 |
| `game_input_missing_total{shard="5"}` | 216.18 |
| `game_rejects_total{code="busy"}` | 0.06 |
| `game_ticks_total{shard="0"}` | 150.4 |
| `game_ticks_total{shard="1"}` | 158.24 |
| `game_ticks_total{shard="2"}` | 144.24 |
| `game_ticks_total{shard="3"}` | 140.83 |
| `game_ticks_total{shard="4"}` | 139.27 |
| `game_ticks_total{shard="5"}` | 135.52 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 5.78 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 4.82 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 2.89 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 4.75 |
| `zone_action_rejected_total{shard="4",reason="invalid"}` | 1.78 |
| `zone_action_rejected_total{shard="5",reason="invalid"}` | 2.14 |
| `zone_saves_total{shard="0"}` | 14.78 |
| `zone_saves_total{shard="1"}` | 14.41 |
| `zone_saves_total{shard="2"}` | 14.03 |
| `zone_saves_total{shard="3"}` | 16.4 |
| `zone_saves_total{shard="4"}` | 13.24 |
| `zone_saves_total{shard="5"}` | 12.02 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 8301 B/s, up 406 B/s per client; 19.9 deltas/s, 416 B per delta
- rtt ms {"count":1161476,"max":29.95,"p10":0.04,"p50":0.07,"p90":0.16,"p99":0.33}; delta gap ms {"count":5963941,"max":299.01,"p10":45.57,"p50":50.18,"p90":54.53,"p99":76.29}
- transfers {"done":2918,"failed":28,"measured":346}, ms {"count":346,"max":3227.65,"p10":93.7,"p50":134.14,"p90":239.62,"p99":1236.99}
- actions {"casts":121158,"invalid":10265,"ok":430193,"rate_limited":0,"sent":440791,"spawn_requests":321,"unsupported":0}; chat {"received":280328,"sent":9744}; market {"browses":513,"ok":770,"refused":1,"sent":771}
- client {"corrections":132423,"decode_errors":0,"max_entities_in_view":222,"resyncs":0}; disconnects {"rejected":7}; errors {"enter":{"count":8,"first":"/v1/mmo/enter: {\"title\":\"Service Unavailable\",\"status\":503,\"code\":\"TEMPORARILY_UNAVAILABLE\",\"detail\":\"no zone instance available\",\"requestId\":\"01a2254c-feed-708"},"rejected":{"count":7,"first":"busy"},"transfer":{"count":28,"first":"/v1/mmo/transfer: {\"title\":\"Service Unavailable\",\"status\":503,\"code\":\"TEMPORARILY_UNAVAILABLE\",\"detail\":\"no zone instance available\",\"requestId\":\"01a2254d-51aa-"}}

## Resources (median / worst over the window)

| Process | CPU % (sampled) | CPU % (window mean) | MB |
| --- | ---: | ---: | ---: |
| game | 451.7 / 536.6 | 447.3 | 740.1 / 866.7 |
| api | 1.5 / 3.8 | 1.9 | 34.4 / 34.9 |
| loadbot | 237.8 / 253.9 | 230.7 | 1283 / 1322.9 |
| postgres | 11.7 / 12.5 | - | 145.1 / 153.5 |
| redis | 10 / 10.3 | - | 105.3 / 121.9 |

## Redis and Postgres

- Redis 1315.3 ops/s, in 428.3 KB/s, out 82 KB/s, used 109 MB
  - `psetex` 535.4/s, 19.5 µs a call, p50 11.007 / p99 179.199 µs
  - `get` 113.5/s, 12.4 µs a call, p50 5.023 / p99 141.311 µs
  - `del` 111.6/s, 8.4 µs a call, p50 4.015 / p99 92.159 µs
  - `evalsha` 106.3/s, 138.5 µs a call, p50 96.255 / p99 782.335 µs
  - `set` 86.4/s, 19.6 µs a call, p50 11.007 / p99 201.727 µs
  - `rpush` 85.8/s, 10.2 µs a call, p50 6.015 / p99 87.039 µs
  - `hsetnx` 85.8/s, 30.9 µs a call, p50 20.095 / p99 270.335 µs
  - `lpush` 85.8/s, 5.6 µs a call, p50 4.015 / p99 56.063 µs
- Postgres 23.6 commits/s, rows/s {"inserted":29.9,"updated":51.5,"deleted":1.2,"fetched":350}; statements 22659 (2605 ms), COMMIT mean 0.002 ms, max 0.2 ms
  - 926 × 0.309 ms (max 2.97, total 285.7): `UPDATE characters SET level = $4, xp = $5, gold = $6, skill_ranks = $7, bonus_points = $8,`
  - 154 × 1.789 ms (max 10.93, total 275.5): `INSERT INTO character_quests (character_id, quest, state, stage, counters, completions, av`
  - 926 × 0.235 ms (max 3.63, total 217.4): `INSERT INTO items AS i (uid, realm, owner_kind, owner_id, place, slot, base, rarity, ilvl,`
  - 1272 × 0.15 ms (max 2.07, total 191.2): `SELECT user_id, realm, lease_epoch, save_seq FROM characters WHERE id = $1 AND deleted_at `
  - 926 × 0.202 ms (max 2.01, total 187.3): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 808 × 0.197 ms (max 3.3, total 159.2): `INSERT INTO character_hourly AS h (character_id, hour, level, xp, levels, gold, items, kil`
  - 723 × 0.179 ms (max 6.35, total 129.6): `INSERT INTO character_ledger (character_id, epoch, seq, kind, amount, item_uid, ref) SELEC`
  - 396 × 0.289 ms (max 5.03, total 114.3): `SELECT id, user_id, name, class, look, level, xp, gold, skill_ranks, bonus_points, stat_po`
  - 396 × 0.23 ms (max 3.62, total 91): `UPDATE characters SET lease_epoch = lease_epoch + 1, save_seq = 0, updated_at = now() WHER`
  - 926 × 0.085 ms (max 2.14, total 78.5): `SELECT count(*) FROM items WHERE uid = ANY($1)`
- Tables (rows in the window):
  - `character_quests`: ins 1682, upd 1968, del 0, seq 0, idx 4042
  - `items`: ins 158, upd 1708, del 134, seq 18, idx 6506
  - `characters`: ins 0, upd 1309, del 0, seq 0, idx 7059
  - `character_ledger`: ins 819, upd 0, del 0, seq 0, idx 0
  - `character_hourly`: ins 70, upd 729, del 0, seq 0, idx 799
  - `chat_log`: ins 748, upd 0, del 0, seq 0, idx 0
  - `users`: ins 0, upd 208, del 0, seq 0, idx 490
  - `zone_instances`: ins 13, upd 20, del 0, seq 327, idx 98
  - `market_listings`: ins 24, upd 6, del 0, seq 20, idx 512
  - `mail`: ins 29, upd 0, del 0, seq 308, idx 114
  - `zone_state`: ins 0, upd 13, del 0, seq 0, idx 26
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 1
