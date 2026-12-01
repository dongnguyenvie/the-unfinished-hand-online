# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T23:57:54.335Z, 313 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 18.15 ms p99 18.6 ms max 19.45 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 78 % 2.03 W, Chrome CPU 20.6 %; scale 0.55 ratio 1, 1 figures, 4 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.1 MB, +0.3 MB |
| 3 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.03 ms p99 18.5 ms max 20.16 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 85.5 % 2.94 W, Chrome CPU 38.6 %; scale 0.55 ratio 1, 29 figures, 20 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.8 MB, +0.5 MB |
| 4 | Graphics auto: field, 60 s | ok | 59.6 fps (p5 54), frame p95 18.2 ms p99 20.78 ms max 95.46 ms, 4 over 50 ms, 0 over 100 ms, 4 long tasks (263 ms); GPU 96.4 % 16.68 W, Chrome CPU 21.1 %; scale 0.9 ratio 1.75, 1 figures, 21 particles, cap 60; in the window 10 scale steps, 9 canvas and 19 target resizes; JS heap 10.2 MB, +0.1 MB |
| 5 | Graphics auto: boss, 60 s | ok | 59 fps (p5 55), frame p95 18.53 ms p99 21.32 ms max 107.73 ms, 4 over 50 ms, 2 over 100 ms, 4 long tasks (320 ms); GPU 99.6 % 16.36 W, Chrome CPU 39.3 %; scale 0.78 ratio 1.5, 29 figures, 32 particles, cap 60; in the window 6 scale steps, 6 canvas and 12 target resizes; JS heap 10.6 MB, -0.1 MB |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 1): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

Ports: web 52239, api 52236, game 52237.

