# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T20:51:31.938Z, 980 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.88; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; AMD Ryzen 9 8945HS w/ Radeon 780M Graphics |
| 2 | Graphics high: town, 60 s | ok | 60 fps (p5 60), frame p95 17.21 ms p99 17.43 ms max 46.22 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 71.3 %, Chrome CPU 30.9 %; scale 1 ratio 1, 30 figures, 8 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([01](01-bench-high-town.jpg)) |
| 3 | Graphics high: field, 60 s | ok | 60 fps (p5 60), frame p95 17.22 ms p99 17.47 ms max 18.24 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 71.1 %, Chrome CPU 34.3 %; scale 1 ratio 1, 2 figures, 11 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([02](02-bench-high-field.jpg)) |
| 4 | Graphics high: boss, 60 s | ok | 59.8 fps (p5 58), frame p95 19.42 ms p99 20.6 ms max 21.98 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 92.4 %, Chrome CPU 61.6 %; scale 1 ratio 1, 260 figures, 89 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([03](03-bench-high-boss.jpg)) |
| 5 | Graphics medium: town, 60 s | ok | 60 fps (p5 60), frame p95 17.16 ms p99 17.4 ms max 18.26 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.8 %, Chrome CPU 29.2 %; scale 0.75 ratio 1, 29 figures, 4 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([04](04-bench-medium-town.jpg)) |
| 6 | Graphics medium: field, 60 s | ok | 60 fps (p5 60), frame p95 17.1 ms p99 17.45 ms max 18.24 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 71.1 %, Chrome CPU 35.4 %; scale 0.75 ratio 1, 6 figures, 34 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([05](05-bench-medium-field.jpg)) |
| 7 | Graphics medium: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.22 ms p99 17.62 ms max 21.73 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 78.4 %, Chrome CPU 64.9 %; scale 0.75 ratio 1, 482 figures, 113 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([06](06-bench-medium-boss.jpg)) |
| 8 | Graphics low: town, 60 s | ok | 60 fps (p5 60), frame p95 17.14 ms p99 17.43 ms max 18.14 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 71 %, Chrome CPU 30.4 %; scale 0.55 ratio 1, 32 figures, 2 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([07](07-bench-low-town.jpg)) |
| 9 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 17.33 ms p99 17.6 ms max 18.03 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 66.8 %, Chrome CPU 34.9 %; scale 0.55 ratio 1, 3 figures, 36 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([08](08-bench-low-field.jpg)) |
| 10 | Graphics low: boss, 60 s | ok | 59.2 fps (p5 57), frame p95 18.65 ms p99 29.94 ms max 39.19 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 90.3 %, Chrome CPU 65.6 %; scale 0.55 ratio 1, 642 figures, 135 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([09](09-bench-low-boss.jpg)) |
| 11 | Graphics auto: town, 60 s | ok | 60 fps (p5 60), frame p95 17.19 ms p99 17.42 ms max 19.62 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.8 %, Chrome CPU 29.3 %; scale 0.8 ratio 1, 32 figures, 4 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([10](10-bench-auto-town.jpg)) |
| 12 | Graphics auto: field, 60 s | ok | 60 fps (p5 60), frame p95 17.25 ms p99 17.54 ms max 19.09 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.6 %, Chrome CPU 37.3 %; scale 0.5 ratio 1, 56 figures, 38 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([11](11-bench-auto-field.jpg)) |
| 13 | Graphics auto: boss, 60 s | ok | 57.7 fps (p5 52), frame p95 21.03 ms p99 31.06 ms max 37.1 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 90.3 %, Chrome CPU 61.5 %; scale 0.45 ratio 1, 636 figures, 119 particles, cap 60; in the window 2 scale steps, 0 canvas and 2 target resizes ([12](12-bench-auto-boss.jpg)) |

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


Ports: web 54074, api 54071, game 54072.

