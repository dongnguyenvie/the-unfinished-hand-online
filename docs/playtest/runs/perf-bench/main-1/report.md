# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T10:42:33.722Z, 461 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: town, 60 s | ok | 60 fps (p5 60), frame p95 18.44 ms p99 18.79 ms max 19.95 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 75.5 % 2.25 W, Chrome CPU 16.9 %; scale 0.55 ratio 1, 29 figures, 0 particles, cap 60 ([01](01-bench-low-town.jpg)) |
| 3 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 18.4 ms p99 18.64 ms max 26.77 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 74.6 % 1.83 W, Chrome CPU 17.4 %; scale 0.55 ratio 1, 1 figures, 4 particles, cap 60 ([02](02-bench-low-field.jpg)) |
| 4 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.31 ms p99 18.73 ms max 45.55 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 83.4 % 2.84 W, Chrome CPU 45.8 %; scale 0.55 ratio 1, 224 figures, 37 particles, cap 60 ([03](03-bench-low-boss.jpg)) |
| 5 | Graphics auto: town, 60 s | ok | 59.4 fps (p5 54), frame p95 18.43 ms p99 19.54 ms max 163.41 ms, 4 over 50 ms, 1 over 100 ms, 3 long tasks (185 ms); GPU 88.9 % 8.69 W, Chrome CPU 18.9 %; scale 1.08 ratio 2, 29 figures, 10 particles, cap 60 ([04](04-bench-auto-town.jpg)) |
| 6 | Graphics auto: field, 60 s | ok | 58.6 fps (p5 53), frame p95 18.91 ms p99 22.05 ms max 103.02 ms, 7 over 50 ms, 1 over 100 ms, 6 long tasks (395 ms); GPU 96.1 % 13.19 W, Chrome CPU 28.6 %; scale 0.9 ratio 1.75, 1 figures, 5 particles, cap 60 ([05](05-bench-auto-field.jpg)) |
| 7 | Graphics auto: boss, 60 s | ok | 57.8 fps (p5 51), frame p95 19.63 ms p99 31.81 ms max 130.88 ms, 5 over 50 ms, 1 over 100 ms, 5 long tasks (392 ms); GPU 93.4 % 14.44 W, Chrome CPU 35.6 %; scale 0.53 ratio 1, 442 figures, 9 particles, cap 60 ([06](06-bench-auto-boss.jpg)) |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).

## Screenshots

![01-bench-low-town.jpg](01-bench-low-town.jpg)

![02-bench-low-field.jpg](02-bench-low-field.jpg)

![03-bench-low-boss.jpg](03-bench-low-boss.jpg)

![04-bench-auto-town.jpg](04-bench-auto-town.jpg)

![05-bench-auto-field.jpg](05-bench-auto-field.jpg)

![06-bench-auto-boss.jpg](06-bench-auto-boss.jpg)


Ports: web 60824, api 60821, game 60822.

