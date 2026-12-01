# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-12-01T02:51:07.248Z, 502 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.88; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; AMD Ryzen 9 8945HS w/ Radeon 780M Graphics |
| 2 | Graphics low: town, 60 s | ok | 60 fps (p5 60), frame p95 17.16 ms p99 17.56 ms max 26.86 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 71.6 %, Chrome CPU 39.8 %; scale 0.55 ratio 1, 28 figures, 1 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.6 MB, +0.4 MB ([01](01-bench-low-town.jpg)) |
| 3 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 17.49 ms p99 18.11 ms max 19.28 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 71.9 %, Chrome CPU 43 %; scale 0.55 ratio 1, 3 figures, 2 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.3 MB, +0.2 MB ([02](02-bench-low-field.jpg)) |
| 4 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.21 ms p99 17.91 ms max 21.59 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 79.5 %, Chrome CPU 74.3 %; scale 0.55 ratio 1, 20 figures, 16 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.8 MB, +0.5 MB ([03](03-bench-low-boss.jpg)) |
| 5 | Graphics auto: town, 60 s | ok | 60 fps (p5 60), frame p95 17.13 ms p99 17.5 ms max 17.95 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 76.2 %, Chrome CPU 39.1 %; scale 0.6 ratio 1, 29 figures, 8 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.4 MB, +0.2 MB ([04](04-bench-auto-town.jpg)) |
| 6 | Graphics auto: field, 60 s | ok | 60 fps (p5 60), frame p95 17.45 ms p99 17.99 ms max 19 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 74 %, Chrome CPU 42.6 %; scale 0.6 ratio 1, 3 figures, 12 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.4 MB, +0 MB ([05](05-bench-auto-field.jpg)) |
| 7 | Graphics auto: boss, 60 s | ok | 59.8 fps (p5 59), frame p95 17.41 ms p99 19.23 ms max 28.38 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 77.9 %, Chrome CPU 71 %; scale 0.75 ratio 1, 19 figures, 22 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.5 MB, +0.1 MB ([06](06-bench-auto-boss.jpg)) |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 1): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

## Screenshots

![01-bench-low-town.jpg](01-bench-low-town.jpg)

![02-bench-low-field.jpg](02-bench-low-field.jpg)

![03-bench-low-boss.jpg](03-bench-low-boss.jpg)

![04-bench-auto-town.jpg](04-bench-auto-town.jpg)

![05-bench-auto-field.jpg](05-bench-auto-field.jpg)

![06-bench-auto-boss.jpg](06-bench-auto-boss.jpg)


Ports: web 65299, api 65296, game 65297.

