# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T23:47:15.084Z, 310 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 18.21 ms p99 18.66 ms max 22.66 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 79.1 % 2.05 W, Chrome CPU 21.2 %; scale 0.55 ratio 1, 2 figures, 4 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.8 MB, +0.2 MB |
| 3 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.24 ms p99 18.66 ms max 28.28 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 81.1 % 2.41 W, Chrome CPU 40.5 %; scale 0.55 ratio 1, 18 figures, 18 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.6 MB, +0.4 MB |
| 4 | Graphics auto: field, 60 s | ok | 60 fps (p5 60), frame p95 18.2 ms p99 18.63 ms max 21.11 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 81.3 % 2.44 W, Chrome CPU 21.6 %; scale 0.6 ratio 1.5, 1 figures, 9 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.1 MB, +0.2 MB |
| 5 | Graphics auto: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.22 ms p99 18.69 ms max 19.98 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 85.1 % 4.53 W, Chrome CPU 40.2 %; scale 0.6 ratio 1.25, 24 figures, 31 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.5 MB, -0.1 MB |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 1): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

Ports: web 64729, api 64726, game 64727.

