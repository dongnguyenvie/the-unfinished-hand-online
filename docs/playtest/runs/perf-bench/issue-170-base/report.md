# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T19:46:39.941Z, 988 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.88; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; AMD Ryzen 9 8945HS w/ Radeon 780M Graphics |
| 2 | Graphics high: town, 60 s | ok | 60 fps (p5 60), frame p95 17.04 ms p99 17.38 ms max 35.85 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 77.7 %, Chrome CPU 30 %; scale 1 ratio 1, 27 figures, 12 particles, cap 60 ([01](01-bench-high-town.jpg)) |
| 3 | Graphics high: field, 60 s | ok | 60 fps (p5 60), frame p95 18.04 ms p99 27.44 ms max 29.01 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 72.3 %, Chrome CPU 34.3 %; scale 1 ratio 1, 7 figures, 8 particles, cap 60 ([02](02-bench-high-field.jpg)) |
| 4 | Graphics high: boss, 60 s | ok | 57.2 fps (p5 52), frame p95 20.78 ms p99 22.15 ms max 63.72 ms, 3 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 93.6 %, Chrome CPU 58 %; scale 1 ratio 1, 261 figures, 58 particles, cap 60 ([03](03-bench-high-boss.jpg)) |
| 5 | Graphics medium: town, 60 s | ok | 60 fps (p5 60), frame p95 17.13 ms p99 17.38 ms max 17.99 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.7 %, Chrome CPU 28.7 %; scale 0.75 ratio 1, 30 figures, 11 particles, cap 60 ([04](04-bench-medium-town.jpg)) |
| 6 | Graphics medium: field, 60 s | ok | 60 fps (p5 60), frame p95 17.2 ms p99 17.46 ms max 17.92 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.9 %, Chrome CPU 33.6 %; scale 0.75 ratio 1, 2 figures, 10 particles, cap 60 ([05](05-bench-medium-field.jpg)) |
| 7 | Graphics medium: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.11 ms p99 17.53 ms max 23.1 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 81.3 %, Chrome CPU 60 %; scale 0.75 ratio 1, 474 figures, 63 particles, cap 60 ([06](06-bench-medium-boss.jpg)) |
| 8 | Graphics low: town, 60 s | ok | 60 fps (p5 60), frame p95 17.2 ms p99 17.42 ms max 17.8 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.6 %, Chrome CPU 28.4 %; scale 0.55 ratio 1, 32 figures, 6 particles, cap 60 ([07](07-bench-low-town.jpg)) |
| 9 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 17.22 ms p99 17.47 ms max 18.87 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 68.7 %, Chrome CPU 34.1 %; scale 0.55 ratio 1, 4 figures, 39 particles, cap 60 ([08](08-bench-low-field.jpg)) |
| 10 | Graphics low: boss, 60 s | ok | 49.3 fps (p5 42), frame p95 26.53 ms p99 34.02 ms max 38.35 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 95.4 %, Chrome CPU 51.4 %; scale 0.55 ratio 1, 606 figures, 44 particles, cap 60 ([09](09-bench-low-boss.jpg)) |
| 11 | Graphics auto: town, 60 s | ok | 60 fps (p5 60), frame p95 17.16 ms p99 17.42 ms max 18.15 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.7 %, Chrome CPU 28.3 %; scale 0.7 ratio 1, 30 figures, 7 particles, cap 60 ([10](10-bench-auto-town.jpg)) |
| 12 | Graphics auto: field, 60 s | ok | 51.1 fps (p5 49), frame p95 26.32 ms p99 33.24 ms max 44.7 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 96.3 %, Chrome CPU 35.3 %; scale 0.45 ratio 1, 592 figures, 41 particles, cap 60 ([11](11-bench-auto-field.jpg)) |
| 13 | Graphics auto: boss, 60 s | ok | 43.2 fps (p5 37), frame p95 31.56 ms p99 37.66 ms max 47.25 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 96.3 %, Chrome CPU 49.9 %; scale 0.45 ratio 1, 736 figures, 46 particles, cap 60 ([12](12-bench-auto-boss.jpg)) |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 3): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep | Bench: console: Failed to load resource: the server responded with a status of 401 (Unauthorized) | Bench: console: Failed to load resource: the server responded with a status of 401 (Unauthorized)

## Screenshots

![01-bench-high-town.jpg](01-bench-high-town.jpg)

![02-bench-high-field.jpg](02-bench-high-field.jpg)

![03-bench-high-boss.jpg](03-bench-high-boss.jpg)

![04-bench-medium-town.jpg](04-bench-medium-town.jpg)

![05-bench-medium-field.jpg](05-bench-medium-field.jpg)

![06-bench-medium-boss.jpg](06-bench-medium-boss.jpg)

![07-bench-low-town.jpg](07-bench-low-town.jpg)

![08-bench-low-field.jpg](08-bench-low-field.jpg)

![09-bench-low-boss.jpg](09-bench-low-boss.jpg)

![10-bench-auto-town.jpg](10-bench-auto-town.jpg)

![11-bench-auto-field.jpg](11-bench-auto-field.jpg)

![12-bench-auto-boss.jpg](12-bench-auto-boss.jpg)


Ports: web 61184, api 61181, game 61182.

