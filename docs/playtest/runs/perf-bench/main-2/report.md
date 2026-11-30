# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T10:50:24.880Z, 461 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: town, 60 s | ok | 60 fps (p5 60), frame p95 18.04 ms p99 18.6 ms max 19.16 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.2 % 1.66 W, Chrome CPU 19.4 %; scale 0.55 ratio 1, 28 figures, 4 particles, cap 60 |
| 3 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 18.24 ms p99 18.55 ms max 19.17 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 77.6 % 1.73 W, Chrome CPU 17.5 %; scale 0.55 ratio 1, 1 figures, 2 particles, cap 60 |
| 4 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.24 ms p99 18.69 ms max 38.29 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 81.2 % 2.31 W, Chrome CPU 38.3 %; scale 0.55 ratio 1, 232 figures, 47 particles, cap 60 |
| 5 | Graphics auto: town, 60 s | ok | 59.2 fps (p5 54), frame p95 18.61 ms p99 19.95 ms max 82.98 ms, 4 over 50 ms, 0 over 100 ms, 3 long tasks (185 ms); GPU 88.3 % 7.87 W, Chrome CPU 24.4 %; scale 0.83 ratio 1.75, 32 figures, 4 particles, cap 60 |
| 6 | Graphics auto: field, 60 s | ok | 59.4 fps (p5 55), frame p95 18.39 ms p99 20.81 ms max 87.1 ms, 5 over 50 ms, 0 over 100 ms, 4 long tasks (257 ms); GPU 97.9 % 16.84 W, Chrome CPU 19.5 %; scale 0.91 ratio 1.75, 2 figures, 9 particles, cap 60 |
| 7 | Graphics auto: boss, 60 s | ok | 58.3 fps (p5 49), frame p95 19.69 ms p99 26.92 ms max 133.77 ms, 4 over 50 ms, 4 over 100 ms, 4 long tasks (380 ms); GPU 89.8 % 11.92 W, Chrome CPU 36.2 %; scale 0.56 ratio 1, 447 figures, 12 particles, cap 60 |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).

Ports: web 63575, api 63572, game 63573.

