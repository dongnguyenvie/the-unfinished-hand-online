# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T22:57:23.707Z, 485 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: town, 60 s | ok | 60 fps (p5 60), frame p95 18.31 ms p99 18.66 ms max 19.42 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.6 % 1.8 W, Chrome CPU 21 %; scale 0.55 ratio 1, 26 figures, 5 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 8.9 MB, +0.4 MB ([01](01-bench-low-town.jpg)) |
| 3 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 18.23 ms p99 18.71 ms max 19.3 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 76.8 % 2.08 W, Chrome CPU 22.3 %; scale 0.55 ratio 1, 2 figures, 2 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.7 MB, +0.1 MB ([02](02-bench-low-field.jpg)) |
| 4 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.32 ms p99 18.69 ms max 47.9 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 83.1 % 2.56 W, Chrome CPU 40.1 %; scale 0.55 ratio 1, 35 figures, 23 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.2 MB, +0.5 MB ([03](03-bench-low-boss.jpg)) |
| 5 | Graphics auto: town, 60 s | ok | 58.9 fps (p5 54), frame p95 18.85 ms p99 20.22 ms max 95.88 ms, 3 over 50 ms, 0 over 100 ms, 3 long tasks (193 ms); GPU 89.7 % 11.09 W, Chrome CPU 17 %; scale 1.04 ratio 2, 32 figures, 4 particles, cap 60; in the window 10 scale steps, 5 canvas and 15 target resizes; JS heap 10.8 MB, +0.1 MB ([04](04-bench-auto-town.jpg)) |
| 6 | Graphics auto: field, 60 s | ok | 58.1 fps (p5 52), frame p95 20.15 ms p99 21.56 ms max 82.84 ms, 9 over 50 ms, 0 over 100 ms, 7 long tasks (398 ms); GPU 98.3 % 16.02 W, Chrome CPU 19.3 %; scale 0.84 ratio 1.75, 1 figures, 8 particles, cap 60; in the window 13 scale steps, 1 canvas and 14 target resizes; JS heap 10.7 MB, +0.1 MB ([05](05-bench-auto-field.jpg)) |
| 7 | Graphics auto: boss, 60 s | ok | 59.3 fps (p5 52), frame p95 18.36 ms p99 21.3 ms max 108.06 ms, 4 over 50 ms, 3 over 100 ms, 4 long tasks (323 ms); GPU 98.3 % 15.69 W, Chrome CPU 38.8 %; scale 0.77 ratio 1.5, 35 figures, 34 particles, cap 60; in the window 8 scale steps, 8 canvas and 16 target resizes; JS heap 10.8 MB, +0.1 MB ([06](06-bench-auto-boss.jpg)) |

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


Ports: web 62305, api 62302, game 62303.

