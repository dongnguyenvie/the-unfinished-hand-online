# Zone load ramp: cap3

Apple M4, 10 cores, 16 GB, Darwin 25.1.0. Each step is its own `pnpm load:zone` run (`cap3-<bots>/report.md`): 120.1 s measured, load bots `--zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s --setup 32`, env `TRUST_PROXY_HOPS=1 GAME_ZONES_PER_SHARD=8 LOG_LEVEL=warn GAME_SPIN_US=6000`.

|  | 2000 | 2500 |
| --- | ---: | ---: |
| rooms | 29 (≤5/shard) | 45 (≤9/shard) |
| step p99 µs | 272 | 310 |
| publish p99 µs | 1528 | 1647 |
| lateness p99 µs | 1185 | 1357 |
| shard busy max % | 8.1 | 12.2 |
| work cores | 0.428 | 0.607 |
| game CPU % | 345.1 | 447.3 |
| game MB | 616.8 | 866.7 |
| api CPU % | 1.6 | 1.9 |
| api MB | 35.8 | 34.9 |
| pg CPU % | 8.9 | 11.7 |
| pg MB | 159.3 | 153.5 |
| redis CPU % | 7.1 | 10 |
| redis MB | 86.7 | 121.9 |
| bots CPU % | 204.9 | 230.7 |
| egress KB/s | 17403.9 | 19952 |
| ingress KB/s | 760.8 | 986.9 |
| down B/s/client | 8996 | 8301 |
| pg commits/s | 19.4 | 23.6 |
| pg ms/commit | 1.901 | 2.501 |
| redis cmd/s | 1113.8 | 1315.1 |
| redis µs/cmd | 19.95 | 27.09 |
| redis p99 µs | 622.591 | 782.335 |
| saves/s | 67.3 | 84.9 |
| transfers | 2205/2205 | 2918/2946 |
| transfer p99 ms | 152.57 | 1236.99 |
| drops/s (tick, outbox) | 0, 0 | 0, 0 |
| late inputs/s | 1059.6 | 3039.4 |
| bot wake late p99 ms | 10.3 | 41.73 |
| deltas with lead < 0 % | 25.5 | 39.3 |
| disconnects | 0 | 7 |

- 2000: **broke**: lateness p99 1185 µs
- 2500: **broke**: lateness p99 1357 µs; 7 disconnects; 8 bots not ready
- 3000: stopped during setup: the machine was already saturated at 2500
