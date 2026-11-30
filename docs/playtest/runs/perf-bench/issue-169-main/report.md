# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T12:41:42.676Z, 460 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: town, 60 s | ok | 60 fps (p5 60), frame p95 18.49 ms p99 18.69 ms max 19.24 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 68.2 % 1.72 W, Chrome CPU 16.4 %; scale 0.55 ratio 1, 28 figures, 2 particles, cap 60 |
| 3 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 17.33 ms p99 18.48 ms max 18.82 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 78.3 % 1.88 W, Chrome CPU 15.4 %; scale 0.55 ratio 1, 1 figures, 2 particles, cap 60 |
| 4 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.72 ms p99 18.54 ms max 19.31 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 85.3 % 2.58 W, Chrome CPU 34.4 %; scale 0.55 ratio 1, 263 figures, 9 particles, cap 60 |
| 5 | Graphics auto: town, 60 s | ok | 58.7 fps (p5 54), frame p95 18.77 ms p99 20.18 ms max 82.94 ms, 6 over 50 ms, 0 over 100 ms, 5 long tasks (285 ms); GPU 91.1 % 12.41 W, Chrome CPU 14.8 %; scale 0.98 ratio 2, 30 figures, 5 particles, cap 60 |
| 6 | Graphics auto: field, 60 s | ok | 58.8 fps (p5 54.9), frame p95 18.82 ms p99 21.68 ms max 91.87 ms, 6 over 50 ms, 0 over 100 ms, 6 long tasks (371 ms); GPU 98.8 % 16.53 W, Chrome CPU 17.2 %; scale 0.89 ratio 1.75, 1 figures, 6 particles, cap 60 |
| 7 | Graphics auto: boss, 60 s | ok | 58.5 fps (p5 53), frame p95 18.96 ms p99 26.78 ms max 132.63 ms, 4 over 50 ms, 2 over 100 ms, 4 long tasks (371 ms); GPU 91.9 % 11.63 W, Chrome CPU 39.3 %; scale 0.56 ratio 1, 445 figures, 12 particles, cap 60 |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 1): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

Ports: web 52803, api 52800, game 52801.

