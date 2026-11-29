# Zone load run `t2-400x4`

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Bots: `--bots 400 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s`.
Measured 120 s after 51.6 s of setup. 400/400 bots ready, 8 instances.

## Game node (per-period quantiles over the window: median / worst)

| Series | median | worst |
| --- | ---: | ---: |
| `game_room_step_us{shard="0",kind="zone",quantile="0.5"}` | 74 | 94 |
| `game_room_step_us{shard="0",kind="zone",quantile="0.99"}` | 97 | 187 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.5"}` | 85 | 104 |
| `game_room_step_us{shard="1",kind="zone",quantile="0.99"}` | 124 | 390 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.5"}` | 49 | 66 |
| `game_room_step_us{shard="2",kind="zone",quantile="0.99"}` | 67 | 129 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.5"}` | 32 | 46 |
| `game_room_step_us{shard="3",kind="zone",quantile="0.99"}` | 44 | 118 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.5"}` | 20 | 32 |
| `game_room_step_us{shard="4",kind="zone",quantile="0.99"}` | 30 | 64 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.5"}` | 21 | 34 |
| `game_room_step_us{shard="5",kind="zone",quantile="0.99"}` | 30 | 96 |
| `game_tick_lateness_us{shard="0",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="0",quantile="0.9"}` | 1 | 2505 |
| `game_tick_lateness_us{shard="0",quantile="0.99"}` | 1 | 6047 |
| `game_tick_lateness_us{shard="0",quantile="0.999"}` | 1 | 6047 |
| `game_tick_lateness_us{shard="1",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="1",quantile="0.9"}` | 2 | 1312 |
| `game_tick_lateness_us{shard="1",quantile="0.99"}` | 3 | 16895 |
| `game_tick_lateness_us{shard="1",quantile="0.999"}` | 3 | 16895 |
| `game_tick_lateness_us{shard="2",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="2",quantile="0.9"}` | 1 | 4403 |
| `game_tick_lateness_us{shard="2",quantile="0.99"}` | 1 | 18127 |
| `game_tick_lateness_us{shard="2",quantile="0.999"}` | 1 | 18127 |
| `game_tick_lateness_us{shard="3",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="3",quantile="0.99"}` | 1 | 11567 |
| `game_tick_lateness_us{shard="3",quantile="0.999"}` | 1 | 11567 |
| `game_tick_lateness_us{shard="4",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="4",quantile="0.99"}` | 1 | 6019 |
| `game_tick_lateness_us{shard="4",quantile="0.999"}` | 1 | 6019 |
| `game_tick_lateness_us{shard="5",quantile="0.5"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.9"}` | 1 | 1 |
| `game_tick_lateness_us{shard="5",quantile="0.99"}` | 1 | 16031 |
| `game_tick_lateness_us{shard="5",quantile="0.999"}` | 1 | 16031 |
| `game_tick_publish_us{shard="0",quantile="0.5"}` | 475 | 532 |
| `game_tick_publish_us{shard="0",quantile="0.9"}` | 504 | 618 |
| `game_tick_publish_us{shard="0",quantile="0.99"}` | 537 | 960 |
| `game_tick_publish_us{shard="0",quantile="0.999"}` | 537 | 960 |
| `game_tick_publish_us{shard="1",quantile="0.5"}` | 734 | 840 |
| `game_tick_publish_us{shard="1",quantile="0.9"}` | 873 | 993 |
| `game_tick_publish_us{shard="1",quantile="0.99"}` | 931 | 2177 |
| `game_tick_publish_us{shard="1",quantile="0.999"}` | 931 | 2177 |
| `game_tick_publish_us{shard="2",quantile="0.5"}` | 232 | 257 |
| `game_tick_publish_us{shard="2",quantile="0.9"}` | 245 | 312 |
| `game_tick_publish_us{shard="2",quantile="0.99"}` | 255 | 477 |
| `game_tick_publish_us{shard="2",quantile="0.999"}` | 255 | 477 |
| `game_tick_publish_us{shard="3",quantile="0.5"}` | 105 | 161 |
| `game_tick_publish_us{shard="3",quantile="0.9"}` | 112 | 174 |
| `game_tick_publish_us{shard="3",quantile="0.99"}` | 128 | 300 |
| `game_tick_publish_us{shard="3",quantile="0.999"}` | 128 | 300 |
| `game_tick_publish_us{shard="4",quantile="0.5"}` | 35 | 43 |
| `game_tick_publish_us{shard="4",quantile="0.9"}` | 39 | 49 |
| `game_tick_publish_us{shard="4",quantile="0.99"}` | 43 | 87 |
| `game_tick_publish_us{shard="4",quantile="0.999"}` | 43 | 87 |
| `game_tick_publish_us{shard="5",quantile="0.5"}` | 40 | 49 |
| `game_tick_publish_us{shard="5",quantile="0.9"}` | 44 | 53 |
| `game_tick_publish_us{shard="5",quantile="0.99"}` | 47 | 121 |
| `game_tick_publish_us{shard="5",quantile="0.999"}` | 47 | 121 |

| Counter | per s |
| --- | ---: |
| `game_bytes_out_total{shard="0"}` | 540621.02 |
| `game_bytes_out_total{shard="1"}` | 3439208.22 |
| `game_bytes_out_total{shard="2"}` | 240807.8 |
| `game_bytes_out_total{shard="3"}` | 122259.75 |
| `game_bytes_out_total{shard="4"}` | 25213.37 |
| `game_bytes_out_total{shard="5"}` | 32078.75 |
| `game_frames_total{shard="0"}` | 3370.88 |
| `game_frames_total{shard="1"}` | 15887.36 |
| `game_frames_total{shard="2"}` | 1542.12 |
| `game_frames_total{shard="3"}` | 945.65 |
| `game_frames_total{shard="4"}` | 209.71 |
| `game_frames_total{shard="5"}` | 257.52 |
| `game_input_late_total{shard="0"}` | 8.46 |
| `game_input_late_total{shard="1"}` | 34.96 |
| `game_input_late_total{shard="2"}` | 2.78 |
| `game_input_late_total{shard="3"}` | 3.02 |
| `game_input_late_total{shard="4"}` | 0.57 |
| `game_input_late_total{shard="5"}` | 1.04 |
| `game_input_missing_total{shard="0"}` | 8.69 |
| `game_input_missing_total{shard="1"}` | 35.83 |
| `game_input_missing_total{shard="2"}` | 2.78 |
| `game_input_missing_total{shard="3"}` | 3.42 |
| `game_input_missing_total{shard="4"}` | 0.57 |
| `game_input_missing_total{shard="5"}` | 1.04 |
| `game_outbox_drops_total{shard="0"}` | 3.84 |
| `game_outbox_drops_total{shard="1"}` | 19.37 |
| `game_outbox_drops_total{shard="2"}` | 1.17 |
| `game_outbox_drops_total{shard="3"}` | 0.23 |
| `game_outbox_drops_total{shard="5"}` | 0.01 |
| `game_ticks_total{shard="0"}` | 20 |
| `game_ticks_total{shard="1"}` | 60 |
| `game_ticks_total{shard="2"}` | 20 |
| `game_ticks_total{shard="3"}` | 20 |
| `game_ticks_total{shard="4"}` | 20 |
| `game_ticks_total{shard="5"}` | 20 |
| `zone_action_rejected_total{shard="0",reason="invalid"}` | 1.1 |
| `zone_action_rejected_total{shard="1",reason="invalid"}` | 2.96 |
| `zone_action_rejected_total{shard="2",reason="invalid"}` | 0.19 |
| `zone_action_rejected_total{shard="3",reason="invalid"}` | 0.03 |
| `zone_saves_total{shard="0"}` | 2.29 |
| `zone_saves_total{shard="1"}` | 9.07 |
| `zone_saves_total{shard="2"}` | 1.07 |
| `zone_saves_total{shard="3"}` | 0.68 |
| `zone_saves_total{shard="4"}` | 0.17 |
| `zone_saves_total{shard="5"}` | 0.2 |

## Clients

- down 11030 B/s, up 386 B/s per client; 20 deltas/s, 552 B per delta
- rtt ms {"count":189403,"max":333.82,"p50":0.07,"p90":0.13,"p99":0.19}; delta gap ms {"count":959860,"max":223.23,"p50":50.18,"p90":50.18,"p99":51.97}
- transfers {"done":377,"failed":0,"measured":60}, ms {"count":60,"max":185.34,"p50":61.95,"p90":75.78,"p99":185.34}
- actions {"casts":19740,"invalid":717,"ok":37534,"rate_limited":0,"sent":38287,"spawn_requests":20,"unsupported":0}; chat {"received":44560,"sent":1581}; market {"browses":44,"ok":68,"refused":0,"sent":68}
- client {"corrections":306434,"decode_errors":0,"max_entities_in_view":208,"resyncs":0}; disconnects {}; errors {}

## Resources (median / worst over the window)

| Process | CPU % | MB |
| --- | ---: | ---: |
| game | 96.7 / 110.3 | 176.6 / 322 |
| api | 0.4 / 2.7 | 36 / 47.8 |
| loadbot | 45.1 / 128 | 250 / 463.9 |
| postgres | 5 / 7.4 | 91.9 / 93.5 |
| redis | 4.5 / 5.9 | 17.3 / 19.3 |

## Redis and Postgres

- Redis 521.9 ops/s, in 104.4 KB/s, out 64 KB/s; top: ping 111.8/s, unwatch 111.8/s, psetex 88/s, del 35.5/s, evalsha 29.3/s, get 20.1/s, set 15.6/s, rpush 15/s
- Postgres 14 commits/s, rows/s {"inserted":33.8,"updated":55.5,"deleted":1.4,"fetched":250.6}
  - `character_quests`: ins 2001, upd 3604, del 0, seq 0, idx 5665
  - `items`: ins 184, upd 1631, del 166, seq 0, idx 5677
  - `chat_log`: ins 988, upd 0, del 0, seq 0, idx 0
  - `characters`: ins 0, upd 954, del 0, seq 0, idx 5192
  - `character_hourly`: ins 323, upd 271, del 0, seq 0, idx 594
  - `character_ledger`: ins 489, upd 0, del 0, seq 0, idx 0
  - `market_listings`: ins 18, upd 8, del 0, seq 0, idx 135
  - `mail`: ins 25, upd 0, del 0, seq 0, idx 86
  - `seasons`: ins 1, upd 0, del 0, seq 0, idx 2
  - `territory_wars`: ins 0, upd 0, del 0, seq 0, idx 3
  - `sessions`: ins 0, upd 0, del 0, seq 0, idx 55
  - `character_houses`: ins 0, upd 0, del 0, seq 0, idx 60
