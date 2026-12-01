# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T23:22:13.260Z, 484 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: town, 60 s | ok | 60 fps (p5 60), frame p95 18.5 ms p99 18.89 ms max 21.19 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.9 % 1.83 W, Chrome CPU 22.6 %; scale 0.55 ratio 1, 30 figures, 5 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.6 MB, +0.5 MB ([01](01-bench-low-town.jpg)) |
| 3 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 18.55 ms p99 19.48 ms max 21.56 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 75.7 % 2.07 W, Chrome CPU 27.4 %; scale 0.55 ratio 1, 1 figures, 1 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.4 MB, +0.1 MB ([02](02-bench-low-field.jpg)) |
| 4 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.37 ms p99 18.88 ms max 20.69 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 82 % 2.57 W, Chrome CPU 47.7 %; scale 0.55 ratio 1, 31 figures, 20 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.9 MB, +0.5 MB ([03](03-bench-low-boss.jpg)) |
| 5 | Graphics auto: town, 60 s | ok | 60 fps (p5 60), frame p95 18.63 ms p99 19.32 ms max 21.26 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 81.8 % 3.89 W, Chrome CPU 23.6 %; scale 0.7 ratio 1.5, 28 figures, 5 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.6 MB, +0.1 MB ([04](04-bench-auto-town.jpg)) |
| 6 | Graphics auto: field, 60 s | ok | 60 fps (p5 60), frame p95 18.42 ms p99 19.11 ms max 22.02 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 82.1 % 3.17 W, Chrome CPU 24.8 %; scale 0.7 ratio 1.5, 1 figures, 7 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.4 MB, +0.1 MB ([05](05-bench-auto-field.jpg)) |
| 7 | Graphics auto: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.44 ms p99 18.87 ms max 23.33 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 86.1 % 8.13 W, Chrome CPU 43.4 %; scale 0.7 ratio 1.5, 28 figures, 28 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.6 MB, +0.2 MB ([06](06-bench-auto-boss.jpg)) |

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


Ports: web 55787, api 55784, game 55785.

