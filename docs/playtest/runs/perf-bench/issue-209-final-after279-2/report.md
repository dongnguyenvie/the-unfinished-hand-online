# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T23:30:27.319Z, 484 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: town, 60 s | ok | 60 fps (p5 60), frame p95 18.28 ms p99 18.61 ms max 18.99 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 72.4 % 1.88 W, Chrome CPU 18.1 %; scale 0.55 ratio 1, 26 figures, 0 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.2 MB, +0.4 MB ([01](01-bench-low-town.jpg)) |
| 3 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 18.03 ms p99 18.55 ms max 19.04 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 79.1 % 2.18 W, Chrome CPU 20.6 %; scale 0.55 ratio 1, 4 figures, 1 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10 MB, +0.1 MB ([02](02-bench-low-field.jpg)) |
| 4 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.23 ms p99 18.61 ms max 19.9 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 84.2 % 2.52 W, Chrome CPU 34.7 %; scale 0.55 ratio 1, 21 figures, 14 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.5 MB, +0.4 MB ([03](03-bench-low-boss.jpg)) |
| 5 | Graphics auto: town, 60 s | ok | 60 fps (p5 60), frame p95 18.05 ms p99 18.67 ms max 19.7 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 84.7 % 4.35 W, Chrome CPU 15 %; scale 0.7 ratio 1.5, 29 figures, 5 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.1 MB, +0.1 MB ([04](04-bench-auto-town.jpg)) |
| 6 | Graphics auto: field, 60 s | ok | 60 fps (p5 60), frame p95 18.23 ms p99 18.69 ms max 19.01 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 84.7 % 6.67 W, Chrome CPU 20.2 %; scale 0.7 ratio 1.5, 1 figures, 15 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.2 MB, -0.2 MB ([05](05-bench-auto-field.jpg)) |
| 7 | Graphics auto: boss, 60 s | ok | 60 fps (p5 59), frame p95 18.34 ms p99 18.68 ms max 20.5 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 92.6 % 12.86 W, Chrome CPU 35.1 %; scale 0.7 ratio 1.5, 19 figures, 30 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.2 MB, +0.1 MB ([06](06-bench-auto-boss.jpg)) |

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


Ports: web 58723, api 58720, game 58721.

