# Zone load run `probe-wander`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 20 --duration 20s --warmup 3s --fight 0 --market 0 --transfer 0`.
Measured 20 s after 2.5 s of setup. 20/20 bots ready, 1 instances.

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 117 | 164 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 165 | 201 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 2 | 3 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 3 | 4 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 4 | 5 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 4 | 5 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 395 | 530 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 514 | 570 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 569 | 3357 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 569 | 3357 |

| Counter | per s |
| --- | ---: |
| `game_bytes_out_total{shard="0"}` | 63022 |
| `game_frames_total{shard="0"}` | 444.71 |
| `game_input_late_total{shard="0"}` | 5.35 |
| `game_input_missing_total{shard="0"}` | 5.15 |
| `game_ticks_total{shard="0"}` | 20 |

## Clients

- down 3290 B/s, up 386 B/s per client; 20 deltas/s, 165 B per delta
- rtt ms {"count":1590,"max":0.13,"p50":0.05,"p90":0.09,"p99":0.12}; delta gap ms {"count":8000,"max":53.25,"p50":50.18,"p90":50.18,"p99":50.69}
- transfers {"done":0,"failed":0,"measured":0}, ms null
- actions {"casts":0,"invalid":0,"ok":0,"rate_limited":0,"sent":0,"spawn_requests":0,"unsupported":0}; chat {"received":81,"sent":6}; market {"browses":0,"ok":0,"refused":0,"sent":0}
- client {"corrections":4,"decode_errors":0,"max_entities_in_view":89,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % | MB |
| --- | ---: | ---: |
| game | 58.4 / 61 | 24 / 29.4 |
| api | 0 / 0.1 | 30.7 / 35 |
| loadbot | 4.6 / 5.3 | 17.5 / 46.7 |
| postgres | 1.5 / 1.6 | 58.7 / 58.8 |
| redis | 1 / 1.1 | 5.2 / 5.4 |

## Redis and Postgres

- Redis 45.3 ops/s, in 3.7 KB/s, out 1.5 KB/s; top: evalsha 5.5/s, ping 5.3/s, unwatch 5.3/s, psetex 5/s, del 4.6/s, hmget 2.2/s, set 2.2/s, zrangebyscore 2/s
- Postgres 3.9 commits/s, rows/s {"inserted":0.3,"updated":0,"deleted":0,"fetched":51.5}
  - `chat_log`: ins 6, upd 0, del 0, seq 0, idx 0
  - `mail`: ins 0, upd 0, del 0, seq 0, idx 1
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 1
  - `matchmaking_requests`: ins 0, upd 0, del 0, seq 0, idx 42
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 1
  - `outbox_events`: ins 0, upd 0, del 0, seq 0, idx 20
  - `market_listings`: ins 0, upd 0, del 0, seq 0, idx 1
