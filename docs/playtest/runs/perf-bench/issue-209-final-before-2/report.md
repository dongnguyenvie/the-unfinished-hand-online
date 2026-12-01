# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T23:38:41.214Z, 482 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: town, 60 s | ok | 60 fps (p5 60), frame p95 17.66 ms p99 18.51 ms max 19 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 75.2 % 1.81 W, Chrome CPU 14.8 %; scale 0.55 ratio 1, 27 figures, 1 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 8.9 MB, +0.4 MB ([01](01-bench-low-town.jpg)) |
| 3 | Graphics low: field, 60 s | ok | 60 fps (p5 59), frame p95 18.41 ms p99 18.6 ms max 19.57 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 80.4 % 2.37 W, Chrome CPU 17 %; scale 0.55 ratio 1, 1 figures, 4 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.7 MB, +0.1 MB ([02](02-bench-low-field.jpg)) |
| 4 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.54 ms p99 18.7 ms max 18.89 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 83.7 % 2.64 W, Chrome CPU 32.2 %; scale 0.55 ratio 1, 27 figures, 23 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.2 MB, +0.5 MB ([03](03-bench-low-boss.jpg)) |
| 5 | Graphics auto: town, 60 s | ok | 59.5 fps (p5 56), frame p95 18.62 ms p99 19.97 ms max 79.62 ms, 3 over 50 ms, 0 over 100 ms, 3 long tasks (175 ms); GPU 92.5 % 13.29 W, Chrome CPU 13.6 %; scale 0.93 ratio 1.75, 29 figures, 9 particles, cap 60; in the window 7 scale steps, 6 canvas and 13 target resizes; JS heap 10.8 MB, -0.1 MB ([04](04-bench-auto-town.jpg)) |
| 6 | Graphics auto: field, 60 s | ok | 58.5 fps (p5 54), frame p95 19.13 ms p99 20.82 ms max 74.58 ms, 3 over 50 ms, 0 over 100 ms, 3 long tasks (160 ms); GPU 97.9 % 15.51 W, Chrome CPU 21.1 %; scale 0.98 ratio 2, 2 figures, 6 particles, cap 60; in the window 13 scale steps, 1 canvas and 14 target resizes; JS heap 10.8 MB, +0.1 MB ([05](05-bench-auto-field.jpg)) |
| 7 | Graphics auto: boss, 60 s | ok | 59.3 fps (p5 54), frame p95 18.26 ms p99 20.93 ms max 107.77 ms, 5 over 50 ms, 4 over 100 ms, 4 long tasks (340 ms); GPU 99.3 % 15.89 W, Chrome CPU 33.3 %; scale 0.79 ratio 1.5, 28 figures, 25 particles, cap 60; in the window 9 scale steps, 8 canvas and 17 target resizes; JS heap 10.9 MB, +0.1 MB ([06](06-bench-auto-boss.jpg)) |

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


Ports: web 61666, api 61663, game 61664.

