# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T12:33:23.676Z, 457 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: town, 60 s | ok | 60 fps (p5 60), frame p95 17.6 ms p99 18.49 ms max 18.88 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 75 % 1.77 W, Chrome CPU 17 %; scale 0.55 ratio 1, 28 figures, 2 particles, cap 60 |
| 3 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 17.6 ms p99 18.49 ms max 18.85 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 80 % 1.89 W, Chrome CPU 16 %; scale 0.55 ratio 1, 1 figures, 3 particles, cap 60 |
| 4 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.37 ms p99 18.73 ms max 19.04 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 84.5 % 2.8 W, Chrome CPU 34.3 %; scale 0.55 ratio 1, 242 figures, 48 particles, cap 60 |
| 5 | Graphics auto: town, 60 s | ok | 59.6 fps (p5 56), frame p95 18.44 ms p99 19.76 ms max 81.18 ms, 4 over 50 ms, 0 over 100 ms, 3 long tasks (182 ms); GPU 88.3 % 8.55 W, Chrome CPU 15 %; scale 0.95 ratio 2, 32 figures, 5 particles, cap 60 |
| 6 | Graphics auto: field, 60 s | ok | 59 fps (p5 57), frame p95 18.71 ms p99 20.88 ms max 89.83 ms, 5 over 50 ms, 0 over 100 ms, 4 long tasks (249 ms); GPU 93.9 % 13.96 W, Chrome CPU 16.7 %; scale 0.89 ratio 1.75, 7 figures, 6 particles, cap 60 |
| 7 | Graphics auto: boss, 60 s | ok | 58.7 fps (p5 52), frame p95 18.69 ms p99 26.66 ms max 136.82 ms, 3 over 50 ms, 2 over 100 ms, 3 long tasks (281 ms); GPU 90.9 % 10.94 W, Chrome CPU 35.9 %; scale 0.51 ratio 1, 453 figures, 11 particles, cap 60 |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 1): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

Ports: web 50023, api 50020, game 50021.

