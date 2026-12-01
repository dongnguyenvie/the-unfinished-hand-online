# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T23:05:45.636Z, 486 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: town, 60 s | ok | 60 fps (p5 60), frame p95 18.45 ms p99 18.8 ms max 20.8 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.1 % 1.8 W, Chrome CPU 20.9 %; scale 0.55 ratio 1, 26 figures, 6 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.3 MB, +0.4 MB ([01](01-bench-low-town.jpg)) |
| 3 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 17.96 ms p99 18.63 ms max 19.76 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 76 % 1.76 W, Chrome CPU 18.3 %; scale 0.55 ratio 1, 5 figures, 1 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10 MB, +0.1 MB ([02](02-bench-low-field.jpg)) |
| 4 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.29 ms p99 18.74 ms max 19.62 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 82.4 % 2.53 W, Chrome CPU 37.6 %; scale 0.55 ratio 1, 27 figures, 19 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.5 MB, +0.5 MB ([03](03-bench-low-boss.jpg)) |
| 5 | Graphics auto: town, 60 s | ok | 60 fps (p5 60), frame p95 18.19 ms p99 18.7 ms max 19.62 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 85 % 3.4 W, Chrome CPU 17.1 %; scale 0.7 ratio 1.5, 30 figures, 10 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.1 MB, +0.1 MB ([04](04-bench-auto-town.jpg)) |
| 6 | Graphics auto: field, 60 s | ok | 60 fps (p5 60), frame p95 18.18 ms p99 18.7 ms max 21.24 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 80 % 2.45 W, Chrome CPU 18.9 %; scale 0.55 ratio 1.5, 1 figures, 1 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.2 MB, -0.2 MB ([05](05-bench-auto-field.jpg)) |
| 7 | Graphics auto: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.3 ms p99 18.78 ms max 19.64 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 84 % 2.77 W, Chrome CPU 36.4 %; scale 0.6 ratio 1, 25 figures, 23 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.2 MB, +0.1 MB ([06](06-bench-auto-boss.jpg)) |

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


Ports: web 49860, api 49857, game 49858.

