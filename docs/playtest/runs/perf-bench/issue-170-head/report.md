# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T20:24:14.284Z, 979 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.88; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; AMD Ryzen 9 8945HS w/ Radeon 780M Graphics |
| 2 | Graphics high: town, 60 s | ok | 60 fps (p5 60), frame p95 18.37 ms p99 18.99 ms max 33.3 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 88.9 %, Chrome CPU 29.4 %; scale 1 ratio 1, 29 figures, 17 particles, cap 60 ([01](01-bench-high-town.jpg)) |
| 3 | Graphics high: field, 60 s | ok | 60 fps (p5 60), frame p95 17.05 ms p99 17.39 ms max 18.47 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 78.8 %, Chrome CPU 33 %; scale 1 ratio 1, 1 figures, 12 particles, cap 60 ([02](02-bench-high-field.jpg)) |
| 4 | Graphics high: boss, 60 s | ok | 53.5 fps (p5 50), frame p95 22.52 ms p99 23.76 ms max 66.96 ms, 2 over 50 ms, 0 over 100 ms, 1 long tasks (52 ms); GPU 94.9 %, Chrome CPU 53 %; scale 1 ratio 1, 252 figures, 57 particles, cap 60 ([03](03-bench-high-boss.jpg)) |
| 5 | Graphics medium: town, 60 s | ok | 60 fps (p5 60), frame p95 17.18 ms p99 17.43 ms max 18.03 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.8 %, Chrome CPU 27.6 %; scale 0.75 ratio 1, 34 figures, 7 particles, cap 60 ([04](04-bench-medium-town.jpg)) |
| 6 | Graphics medium: field, 60 s | ok | 60 fps (p5 60), frame p95 17.18 ms p99 17.48 ms max 17.97 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.9 %, Chrome CPU 34 %; scale 0.75 ratio 1, 6 figures, 34 particles, cap 60 ([05](05-bench-medium-field.jpg)) |
| 7 | Graphics medium: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.22 ms p99 17.73 ms max 21.33 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 74.8 %, Chrome CPU 61.7 %; scale 0.75 ratio 1, 489 figures, 110 particles, cap 60 ([06](06-bench-medium-boss.jpg)) |
| 8 | Graphics low: town, 60 s | ok | 60 fps (p5 60), frame p95 17.06 ms p99 17.33 ms max 17.88 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.7 %, Chrome CPU 27.8 %; scale 0.55 ratio 1, 30 figures, 3 particles, cap 60 ([07](07-bench-low-town.jpg)) |
| 9 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 17.15 ms p99 17.45 ms max 18.8 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.7 %, Chrome CPU 32.8 %; scale 0.55 ratio 1, 1 figures, 36 particles, cap 60 ([08](08-bench-low-field.jpg)) |
| 10 | Graphics low: boss, 60 s | ok | 59.7 fps (p5 58), frame p95 17.48 ms p99 19.69 ms max 31.83 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 81.8 %, Chrome CPU 58 %; scale 0.55 ratio 1, 538 figures, 42 particles, cap 60 ([09](09-bench-low-boss.jpg)) |
| 11 | Graphics auto: town, 60 s | ok | 60 fps (p5 60), frame p95 17.15 ms p99 17.39 ms max 17.86 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.8 %, Chrome CPU 28.2 %; scale 0.7 ratio 1, 28 figures, 8 particles, cap 60 ([10](10-bench-auto-town.jpg)) |
| 12 | Graphics auto: field, 60 s | ok | 60 fps (p5 60), frame p95 17.26 ms p99 17.57 ms max 20.27 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.9 %, Chrome CPU 33.8 %; scale 0.45 ratio 1, 4 figures, 37 particles, cap 60 ([11](11-bench-auto-field.jpg)) |
| 13 | Graphics auto: boss, 60 s | ok | 53.2 fps (p5 45.9), frame p95 25.3 ms p99 30.51 ms max 35.02 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 94.7 %, Chrome CPU 54.8 %; scale 0.45 ratio 1, 680 figures, 44 particles, cap 60 ([12](12-bench-auto-boss.jpg)) |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 2): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep | Bench: console: Failed to load resource: the server responded with a status of 401 (Unauthorized)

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


Ports: web 59537, api 59534, game 59535.

