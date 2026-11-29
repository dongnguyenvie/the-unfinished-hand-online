# Zone load run `t2-400x4-fixed`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 400 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s`.
Measured 120 s after 49.8 s of setup. 400/400 bots ready, 8 instances.

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 81 | 104 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 107 | 171 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 76 | 101 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 104 | 286 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 49 | 58 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 60 | 167 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 26 | 31 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 34 | 46 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 18 | 27 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 25 | 44 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 19 | 25 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 26 | 65 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 1 | 24 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 1 | 24 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 2 | 23 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 2 | 23 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 1 | 3 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1 | 3 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 3 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 3 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 2 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 1 | 3 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 1 | 3 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 3 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 1 | 3 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 1 | 3 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 481 | 585 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 510 | 618 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 530 | 643 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 530 | 643 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 739 | 827 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 808 | 945 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 843 | 1753 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 843 | 1753 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 203 | 224 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 215 | 239 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 224 | 512 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 224 | 512 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 90 | 134 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 95 | 142 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 101 | 165 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 101 | 165 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 34 | 41 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 37 | 46 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 40 | 51 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 40 | 51 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 37 | 43 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 40 | 49 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 45 | 53 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 45 | 53 |

| Counter | per s |
| --- | ---: |
| `game_bytes_out_total{shard="0"}` | 492762.07 |
| `game_bytes_out_total{shard="1"}` | 2816006.42 |
| `game_bytes_out_total{shard="2"}` | 179063.86 |
| `game_bytes_out_total{shard="3"}` | 81017.32 |
| `game_bytes_out_total{shard="4"}` | 17281.46 |
| `game_bytes_out_total{shard="5"}` | 24255.76 |
| `game_frames_total{shard="0"}` | 2185.66 |
| `game_frames_total{shard="1"}` | 10903.97 |
| `game_frames_total{shard="2"}` | 1023.57 |
| `game_frames_total{shard="3"}` | 559.49 |
| `game_frames_total{shard="4"}` | 119.84 |
| `game_frames_total{shard="5"}` | 160.27 |
| `game_input_late_total{shard="0"}` | 9.85 |
| `game_input_late_total{shard="1"}` | 36.96 |
| `game_input_late_total{shard="2"}` | 4.6 |
| `game_input_late_total{shard="3"}` | 3.65 |
| `game_input_late_total{shard="4"}` | 0.54 |
| `game_input_late_total{shard="5"}` | 0.9 |
| `game_input_missing_total{shard="0"}` | 10.1 |
| `game_input_missing_total{shard="1"}` | 37.76 |
| `game_input_missing_total{shard="2"}` | 4.6 |
| `game_input_missing_total{shard="3"}` | 4.04 |
| `game_input_missing_total{shard="4"}` | 0.54 |
| `game_input_missing_total{shard="5"}` | 0.9 |
| `game_ticks_total{shard="0"}` | 20 |
| `game_ticks_total{shard="1"}` | 60 |
| `game_ticks_total{shard="2"}` | 20 |
| `game_ticks_total{shard="3"}` | 20 |
| `game_ticks_total{shard="4"}` | 20 |
| `game_ticks_total{shard="5"}` | 20 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 1.15 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 1.85 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 0.29 |
| `zone_saves_total{shard="0"}` | 2.25 |
| `zone_saves_total{shard="1"}` | 9.02 |
| `zone_saves_total{shard="2"}` | 1.01 |
| `zone_saves_total{shard="3"}` | 0.67 |
| `zone_saves_total{shard="4"}` | 0.17 |
| `zone_saves_total{shard="5"}` | 0.2 |

Stayed at 0 on every shard: `game_arena_grew_total`, `game_outbox_drops_total`, `game_kicks_total`, `game_ticks_dropped_total`, `game_room_panics_total`, `game_input_overflow_total`.

## Clients

- down 9054 B/s, up 387 B/s per client; 20 deltas/s, 453 B per delta
- rtt ms {"count":189487,"max":811.01,"p50":0.09,"p90":0.16,"p99":0.28}; delta gap ms {"count":959884,"max":228.35,"p50":50.18,"p90":50.18,"p99":50.43}
- transfers {"done":372,"failed":0,"measured":57}, ms {"count":57,"max":88.06,"p50":46.85,"p90":65.54,"p99":88.06}
- actions {"casts":19871,"invalid":585,"ok":35933,"rate_limited":0,"sent":36557,"spawn_requests":20,"unsupported":0}; chat {"received":56091,"sent":1575}; market {"browses":42,"ok":58,"refused":0,"sent":58}
- client {"corrections":263992,"decode_errors":0,"max_entities_in_view":208,"resyncs":0}; disconnects {}; errors {"lost_before_ready":{"count":2,"first":"send"}}

## Resources (median / worst over the window)

| Process | CPU % | MB |
| --- | ---: | ---: |
| game | 96.1 / 102.8 | 322.5 / 323.4 |
| api | 0.1 / 1.5 | 46.6 / 46.8 |
| loadbot | 42.9 / 98.3 | 462.3 / 462.3 |
| postgres | 2.9 / 3.3 | 97.4 / 99.3 |
| redis | 2.2 / 2.2 | 16.3 / 18.5 |

## Redis and Postgres

- Redis 296.4 ops/s, in 98.7 KB/s, out 61.7 KB/s; top: psetex 87.8/s, del 35.3/s, evalsha 29/s, get 19.9/s, set 15.4/s, hsetnx 14.9/s, lpush 14.9/s, rpush 14.9/s
- Postgres 13.8 commits/s, rows/s {"inserted":31.5,"updated":56.1,"deleted":1.5,"fetched":258}
  - `character_quests`: ins 2019, upd 3458, del 0, seq 0, idx 5535
  - `items`: ins 183, upd 1587, del 168, seq 0, idx 5534
  - `chat_log`: ins 978, upd 0, del 0, seq 0, idx 0
  - `characters`: ins 0, upd 932, del 0, seq 0, idx 5152
  - `character_hourly`: ins 84, upd 498, del 0, seq 0, idx 582
  - `character_ledger`: ins 454, upd 0, del 0, seq 0, idx 0
  - `market_listings`: ins 15, upd 6, del 0, seq 0, idx 121
  - `mail`: ins 19, upd 0, del 0, seq 0, idx 78
  - `users`: ins 0, upd 0, del 0, seq 0, idx 50
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 58
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 50
  - `guild_members`: ins 0, upd 0, del 0, seq 0, idx 58
