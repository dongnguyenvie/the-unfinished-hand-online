# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T10:59:12.443Z, 460 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: town, 60 s | ok | 58.1 fps (p5 51), frame p95 19.87 ms p99 21.01 ms max 23.24 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 97.9 % 17.5 W, Chrome CPU 19.9 %; scale 1 ratio 2, 28 figures, 8 particles, cap 60 |
| 3 | Graphics low: field, 60 s | ok | 53 fps (p5 50), frame p95 21.81 ms p99 22.27 ms max 24.48 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 98.3 % 16.46 W, Chrome CPU 18.2 %; scale 1 ratio 2, 1 figures, 4 particles, cap 60 |
| 4 | Graphics low: boss, 60 s | ok | 42.3 fps (p5 30), frame p95 33.29 ms p99 40.56 ms max 47.11 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 100 % 16.13 W, Chrome CPU 34.1 %; scale 1 ratio 2, 242 figures, 51 particles, cap 60 |
| 5 | Graphics auto: town, 60 s | ok | 59.7 fps (p5 56.9), frame p95 18.59 ms p99 19.48 ms max 81.6 ms, 4 over 50 ms, 0 over 100 ms, 3 long tasks (188 ms); GPU 88.6 % 8.24 W, Chrome CPU 19.8 %; scale 1.03 ratio 2, 32 figures, 5 particles, cap 60 |
| 6 | Graphics auto: field, 60 s | ok | 58.5 fps (p5 54), frame p95 19.66 ms p99 20.58 ms max 85.54 ms, 5 over 50 ms, 0 over 100 ms, 5 long tasks (281 ms); GPU 96.4 % 15.31 W, Chrome CPU 20.8 %; scale 0.91 ratio 1.75, 12 figures, 7 particles, cap 60 |
| 7 | Graphics auto: boss, 60 s | ok | 58.4 fps (p5 50.9), frame p95 19.15 ms p99 25.75 ms max 127.93 ms, 6 over 50 ms, 5 over 100 ms, 6 long tasks (501 ms); GPU 89.2 % 11.02 W, Chrome CPU 36.1 %; scale 0.63 ratio 1.25, 477 figures, 9 particles, cap 60 |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).

Ports: web 50340, api 50337, game 50338.

