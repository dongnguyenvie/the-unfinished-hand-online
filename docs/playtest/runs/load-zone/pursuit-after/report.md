# Zone load run `pursuit-after`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 400 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s`.
Measured 120 s after 61.4 s of setup. 400/400 bots ready, 8 instances.

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 79 | 95 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 109 | 334 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 81 | 96 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 118 | 223 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 45 | 53 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 60 | 256 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 27 | 36 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 38 | 71 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 19 | 26 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 28 | 53 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 16 | 24 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 25 | 64 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 2 | 1578 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 2 | 1578 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 75 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 2 | 1116 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 2 | 1116 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 1 | 8639 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1 | 8639 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 31 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 31 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 1 | 4 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 1 | 4 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 1 | 34 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 1 | 34 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 561 | 640 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 589 | 1995 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 609 | 2795 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 609 | 2795 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 828 | 884 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 914 | 1066 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 963 | 1579 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 963 | 1579 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 163 | 180 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 175 | 527 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 183 | 1967 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 183 | 1967 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 99 | 142 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 107 | 639 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 113 | 1510 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 113 | 1510 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 35 | 39 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 38 | 46 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 42 | 83 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 42 | 83 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 23 | 28 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 27 | 32 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 31 | 350 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 31 | 350 |

| Counter | per s |
| --- | ---: |
| `game_bytes_out_total{shard="0"}` | 505110.98 |
| `game_bytes_out_total{shard="1"}` | 3158996.63 |
| `game_bytes_out_total{shard="2"}` | 139442.86 |
| `game_bytes_out_total{shard="3"}` | 94709.14 |
| `game_bytes_out_total{shard="4"}` | 19148.91 |
| `game_bytes_out_total{shard="5"}` | 10443.03 |
| `game_frames_total{shard="0"}` | 2484.29 |
| `game_frames_total{shard="1"}` | 11781.22 |
| `game_frames_total{shard="2"}` | 803.9 |
| `game_frames_total{shard="3"}` | 627.7 |
| `game_frames_total{shard="4"}` | 135.86 |
| `game_frames_total{shard="5"}` | 78.65 |
| `game_input_late_total{shard="0"}` | 2.77 |
| `game_input_late_total{shard="1"}` | 14.47 |
| `game_input_late_total{shard="2"}` | 1.49 |
| `game_input_late_total{shard="3"}` | 1.05 |
| `game_input_late_total{shard="4"}` | 0.17 |
| `game_input_late_total{shard="5"}` | 0.12 |
| `game_input_missing_total{shard="0"}` | 3.09 |
| `game_input_missing_total{shard="1"}` | 15.42 |
| `game_input_missing_total{shard="2"}` | 1.49 |
| `game_input_missing_total{shard="3"}` | 1.35 |
| `game_input_missing_total{shard="4"}` | 0.17 |
| `game_input_missing_total{shard="5"}` | 0.12 |
| `game_ticks_total{shard="0"}` | 20 |
| `game_ticks_total{shard="1"}` | 60 |
| `game_ticks_total{shard="2"}` | 20 |
| `game_ticks_total{shard="3"}` | 20 |
| `game_ticks_total{shard="4"}` | 20 |
| `game_ticks_total{shard="5"}` | 20 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 1.39 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 3.28 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 0.07 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 0.05 |
| `zone_saves_total{shard="0"}` | 2.44 |
| `zone_saves_total{shard="1"}` | 9.31 |
| `zone_saves_total{shard="2"}` | 0.9 |
| `zone_saves_total{shard="3"}` | 0.67 |
| `zone_saves_total{shard="4"}` | 0.17 |
| `zone_saves_total{shard="5"}` | 0.1 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 9845 B/s, up 385 B/s per client; 20 deltas/s, 492 B per delta
- rtt ms {"count":188970,"max":222.21,"p50":0.08,"p90":0.13,"p99":0.19}; delta gap ms {"count":959872,"max":223.23,"p50":50.18,"p90":50.18,"p99":50.43}
- transfers {"done":381,"failed":1,"measured":63}, ms {"count":63,"max":91.14,"p50":47.87,"p90":57.34,"p99":91.14}
- actions {"casts":19509,"invalid":1022,"ok":37037,"rate_limited":0,"sent":38141,"spawn_requests":35,"unsupported":0}; chat {"received":51346,"sent":1564}; market {"browses":43,"ok":63,"refused":0,"sent":63}
- client {"corrections":9545,"decode_errors":0,"max_entities_in_view":198,"resyncs":0}; disconnects {}; errors {"lost_before_ready":{"count":4,"first":"send"}}

## Resources (median / worst over the window)

| Process | CPU % | MB |
| --- | ---: | ---: |
| game | 90.1 / 98.2 | 167.5 / 170.8 |
| api | 0.2 / 1.9 | 34.1 / 34.2 |
| loadbot | 42.9 / 122.8 | 234.2 / 240.4 |
| postgres | 2.5 / 2.7 | 87.2 / 88.9 |
| redis | 1.9 / 2 | 16.5 / 18.1 |

## Redis and Postgres

- Redis 299.1 ops/s, in 100.4 KB/s, out 62.8 KB/s; top: psetex 88.1/s, del 35.7/s, evalsha 29.3/s, get 19.9/s, set 15.7/s, hsetnx 15.1/s, lpush 15.1/s, rpush 15.1/s
- Postgres 14 commits/s, rows/s {"inserted":31.6,"updated":60.4,"deleted":1.3,"fetched":240.9}
  - `character_quests`: ins 1856, upd 3774, del 0, seq 0, idx 5692
  - `items`: ins 171, upd 1702, del 154, seq 0, idx 5826
  - `chat_log`: ins 1004, upd 0, del 0, seq 0, idx 0
  - `characters`: ins 0, upd 985, del 0, seq 0, idx 5099
  - `character_hourly`: ins 77, upd 580, del 0, seq 0, idx 657
  - `character_ledger`: ins 635, upd 0, del 0, seq 0, idx 0
  - `market_listings`: ins 17, upd 9, del 0, seq 0, idx 132
  - `mail`: ins 25, upd 0, del 0, seq 0, idx 88
  - `seasons`: ins 1, upd 0, del 0, seq 0, idx 2
  - `users`: ins 0, upd 0, del 0, seq 0, idx 52
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 62
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 52
