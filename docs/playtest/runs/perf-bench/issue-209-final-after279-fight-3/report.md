# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T23:52:34.929Z, 310 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 18.33 ms p99 18.61 ms max 18.75 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 78.5 % 2.22 W, Chrome CPU 16.1 %; scale 0.55 ratio 1, 1 figures, 5 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.4 MB, +0.3 MB |
| 3 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.36 ms p99 18.64 ms max 19.28 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 85 % 3.2 W, Chrome CPU 34.9 %; scale 0.55 ratio 1, 33 figures, 23 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.1 MB, +0.5 MB |
| 4 | Graphics auto: field, 60 s | ok | 59.9 fps (p5 59), frame p95 18 ms p99 18.67 ms max 168.38 ms, 1 over 50 ms, 1 over 100 ms, 0 long tasks (0 ms); GPU 84.7 % 5.69 W, Chrome CPU 15.2 %; scale 0.7 ratio 1.5, 3 figures, 15 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.6 MB, +0.1 MB |
| 5 | Graphics auto: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.43 ms p99 18.7 ms max 19.64 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 87.6 % 8.66 W, Chrome CPU 34.7 %; scale 0.7 ratio 1.5, 29 figures, 28 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.7 MB, +0.1 MB |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 1): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

Ports: web 50283, api 50280, game 50281.

