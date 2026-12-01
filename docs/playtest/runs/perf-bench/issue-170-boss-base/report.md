# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T21:25:53.962Z, 354 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.88; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; AMD Ryzen 9 8945HS w/ Radeon 780M Graphics |
| 2 | Graphics high: boss, 60 s | ok | 60 fps (p5 59), frame p95 17.59 ms p99 18.93 ms max 43.51 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 84.6 %, Chrome CPU 61.5 %; scale 1 ratio 1, 38 figures, 28 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([01](01-bench-high-boss.jpg)) |
| 3 | Graphics medium: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.21 ms p99 17.52 ms max 22.63 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 72.4 %, Chrome CPU 59 %; scale 0.75 ratio 1, 44 figures, 24 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([02](02-bench-medium-boss.jpg)) |
| 4 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.21 ms p99 17.49 ms max 23.24 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 71.6 %, Chrome CPU 58.6 %; scale 0.55 ratio 1, 44 figures, 28 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([03](03-bench-low-boss.jpg)) |
| 5 | Graphics auto: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.18 ms p99 17.48 ms max 28.68 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 72.7 %, Chrome CPU 58.7 %; scale 0.7 ratio 1, 36 figures, 35 particles, cap 60; in the window 1 scale steps, 0 canvas and 1 target resizes ([04](04-bench-auto-boss.jpg)) |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 1): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

## Screenshots

![01-bench-high-boss.jpg](01-bench-high-boss.jpg)

![02-bench-medium-boss.jpg](02-bench-medium-boss.jpg)

![03-bench-low-boss.jpg](03-bench-low-boss.jpg)

![04-bench-auto-boss.jpg](04-bench-auto-boss.jpg)


Ports: web 50730, api 50727, game 50728.

