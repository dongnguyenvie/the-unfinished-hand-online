# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-12-01T00:03:16.685Z, 310 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 18.25 ms p99 18.59 ms max 18.96 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 77 % 2.04 W, Chrome CPU 19.6 %; scale 0.55 ratio 1, 1 figures, 7 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.1 MB, +0.3 MB |
| 3 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.21 ms p99 18.6 ms max 19.53 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 85.8 % 3.04 W, Chrome CPU 34.2 %; scale 0.55 ratio 1, 22 figures, 17 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.8 MB, +0.4 MB |
| 4 | Graphics auto: field, 60 s | ok | 59.5 fps (p5 55.9), frame p95 18.47 ms p99 20.8 ms max 89.75 ms, 5 over 50 ms, 0 over 100 ms, 4 long tasks (258 ms); GPU 96.1 % 16.47 W, Chrome CPU 19.8 %; scale 0.9 ratio 1.75, 3 figures, 15 particles, cap 60; in the window 10 scale steps, 9 canvas and 19 target resizes; JS heap 10.7 MB, -0.3 MB |
| 5 | Graphics auto: boss, 60 s | ok | 59.1 fps (p5 55), frame p95 18.52 ms p99 19.4 ms max 94.15 ms, 4 over 50 ms, 0 over 100 ms, 4 long tasks (304 ms); GPU 93.3 % 12 W, Chrome CPU 36.9 %; scale 0.74 ratio 1.5, 26 figures, 27 particles, cap 60; in the window 8 scale steps, 6 canvas and 14 target resizes; JS heap 10.6 MB, -0.1 MB |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 1): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

Ports: web 54383, api 54380, game 54381.

