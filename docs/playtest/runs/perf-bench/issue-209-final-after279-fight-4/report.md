# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-12-01T00:08:36.518Z, 310 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 18.42 ms p99 18.78 ms max 19.52 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 75.6 % 2.14 W, Chrome CPU 24.4 %; scale 0.55 ratio 1, 1 figures, 3 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.3 MB, +0.3 MB |
| 3 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.34 ms p99 18.69 ms max 19.96 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 84.7 % 3.03 W, Chrome CPU 41.7 %; scale 0.55 ratio 1, 26 figures, 14 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10 MB, +0.4 MB |
| 4 | Graphics auto: field, 60 s | ok | 60 fps (p5 60), frame p95 18.37 ms p99 18.93 ms max 19.87 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 82.3 % 5.49 W, Chrome CPU 24.6 %; scale 0.65 ratio 1.5, 1 figures, 18 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.6 MB, +0.1 MB |
| 5 | Graphics auto: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.26 ms p99 18.6 ms max 21.24 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 85.4 % 5.49 W, Chrome CPU 40.3 %; scale 0.65 ratio 1.25, 33 figures, 28 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.9 MB, -0.1 MB |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 1): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

Ports: web 56356, api 56353, game 56354.

