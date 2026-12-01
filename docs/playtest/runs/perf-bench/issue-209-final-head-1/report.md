# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T23:14:01.889Z, 481 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: town, 60 s | ok | 60 fps (p5 60), frame p95 18.27 ms p99 18.67 ms max 20.42 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.5 % 1.8 W, Chrome CPU 21.8 %; scale 0.55 ratio 1, 27 figures, 3 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.6 MB, +0.4 MB ([01](01-bench-low-town.jpg)) |
| 3 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 18.22 ms p99 18.63 ms max 23.3 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 77.4 % 2.17 W, Chrome CPU 17 %; scale 0.55 ratio 1, 3 figures, 6 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.4 MB, +0.1 MB ([02](02-bench-low-field.jpg)) |
| 4 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.38 ms p99 18.66 ms max 21.51 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 80.5 % 2.63 W, Chrome CPU 38.1 %; scale 0.55 ratio 1, 28 figures, 26 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.8 MB, +0.6 MB ([03](03-bench-low-boss.jpg)) |
| 5 | Graphics auto: town, 60 s | ok | 60 fps (p5 60), frame p95 18.38 ms p99 18.59 ms max 19.64 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 84.1 % 3.65 W, Chrome CPU 15.3 %; scale 0.7 ratio 1.5, 29 figures, 8 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.6 MB, +0.2 MB ([04](04-bench-auto-town.jpg)) |
| 6 | Graphics auto: field, 60 s | ok | 60 fps (p5 60), frame p95 18.51 ms p99 18.67 ms max 22.72 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 80.1 % 2.7 W, Chrome CPU 16 %; scale 0.6 ratio 1.25, 1 figures, 10 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.7 MB, -0.2 MB ([05](05-bench-auto-field.jpg)) |
| 7 | Graphics auto: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.43 ms p99 18.68 ms max 20.14 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 83.3 % 4.61 W, Chrome CPU 35.2 %; scale 0.65 ratio 1.25, 33 figures, 20 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.6 MB, +0.2 MB ([06](06-bench-auto-boss.jpg)) |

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


Ports: web 52866, api 52863, game 52864.

