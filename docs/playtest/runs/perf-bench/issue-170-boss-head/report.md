# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T21:32:07.893Z, 353 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.88; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; AMD Ryzen 9 8945HS w/ Radeon 780M Graphics |
| 2 | Graphics high: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.15 ms p99 17.39 ms max 17.91 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 85.3 %, Chrome CPU 60.3 %; scale 1 ratio 1, 21 figures, 34 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([01](01-bench-high-boss.jpg)) |
| 3 | Graphics medium: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.2 ms p99 17.45 ms max 21.4 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 71.8 %, Chrome CPU 57.9 %; scale 0.75 ratio 1, 18 figures, 18 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([02](02-bench-medium-boss.jpg)) |
| 4 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.2 ms p99 17.5 ms max 26.44 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 71.5 %, Chrome CPU 56.6 %; scale 0.55 ratio 1, 27 figures, 21 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([03](03-bench-low-boss.jpg)) |
| 5 | Graphics auto: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.18 ms p99 17.48 ms max 18.18 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 71.6 %, Chrome CPU 57 %; scale 0.7 ratio 1, 26 figures, 73 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes ([04](04-bench-auto-boss.jpg)) |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 1): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

## Screenshots

![01-bench-high-boss.jpg](01-bench-high-boss.jpg)

![02-bench-medium-boss.jpg](02-bench-medium-boss.jpg)

![03-bench-low-boss.jpg](03-bench-low-boss.jpg)

![04-bench-auto-boss.jpg](04-bench-auto-boss.jpg)


Ports: web 53691, api 53688, game 53689.

