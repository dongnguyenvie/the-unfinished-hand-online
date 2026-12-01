# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-12-01T00:13:55.576Z, 311 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: field, 60 s | ok | 59.7 fps (p5 60), frame p95 18.28 ms p99 18.68 ms max 348.18 ms, 1 over 50 ms, 1 over 100 ms, 0 long tasks (0 ms); GPU 77.7 % 2.23 W, Chrome CPU 17.6 %; scale 0.55 ratio 1, 1 figures, 6 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.8 MB, +0.3 MB |
| 3 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.34 ms p99 18.67 ms max 19.44 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 83.3 % 3.39 W, Chrome CPU 36.4 %; scale 0.55 ratio 1, 17 figures, 23 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.7 MB, +0.4 MB |
| 4 | Graphics auto: field, 60 s | ok | 60 fps (p5 60), frame p95 17.98 ms p99 18.62 ms max 19.24 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 85.5 % 6.63 W, Chrome CPU 16.9 %; scale 0.75 ratio 1.5, 3 figures, 19 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.1 MB, +0.1 MB |
| 5 | Graphics auto: boss, 60 s | ok | 59.1 fps (p5 58), frame p95 18.41 ms p99 18.85 ms max 19.84 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 99.9 % 16.54 W, Chrome CPU 37.4 %; scale 0.75 ratio 1.5, 31 figures, 38 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.5 MB, -0.1 MB |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 1): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

Ports: web 58292, api 58289, game 58290.

