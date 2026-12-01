# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-12-01T02:59:57.617Z, 495 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.88; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; AMD Ryzen 9 8945HS w/ Radeon 780M Graphics |
| 2 | Graphics low: town, 60 s | ok | 60 fps (p5 60), frame p95 17.28 ms p99 18.13 ms max 22.91 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 71.8 %, Chrome CPU 38.1 %; scale 0.55 ratio 1, 28 figures, 5 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 9.7 MB, +0.3 MB |
| 3 | Graphics low: field, 60 s | ok | 60 fps (p5 60), frame p95 17.42 ms p99 17.95 ms max 18.73 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 73.2 %, Chrome CPU 44 %; scale 0.55 ratio 1, 2 figures, 2 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.5 MB, +0.1 MB |
| 4 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.36 ms p99 18.46 ms max 20.46 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 73.7 %, Chrome CPU 77.2 %; scale 0.55 ratio 1, 26 figures, 21 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 10.9 MB, +0.3 MB |
| 5 | Graphics auto: town, 60 s | ok | 60 fps (p5 60), frame p95 17.13 ms p99 17.55 ms max 21.05 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 75.6 %, Chrome CPU 40 %; scale 0.7 ratio 1, 29 figures, 8 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.4 MB, +0.1 MB |
| 6 | Graphics auto: field, 60 s | ok | 60 fps (p5 60), frame p95 17.54 ms p99 17.95 ms max 18.63 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 73.8 %, Chrome CPU 43.3 %; scale 0.7 ratio 1, 1 figures, 7 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.5 MB, +0 MB |
| 7 | Graphics auto: boss, 60 s | ok | 59.9 fps (p5 60), frame p95 17.4 ms p99 19.08 ms max 27.67 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 80.1 %, Chrome CPU 76.3 %; scale 0.75 ratio 1, 26 figures, 30 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; JS heap 11.5 MB, +0.2 MB |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 1): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

Ports: web 53970, api 53967, game 53968.

