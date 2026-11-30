# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T21:38:21.658Z, 276 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.88; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; AMD Ryzen 9 8945HS w/ Radeon 780M Graphics |
| 2 | Graphics auto: town, 60 s | ok | 60 fps (p5 60), frame p95 17.2 ms p99 17.4 ms max 17.88 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 71.2 %, Chrome CPU 30.1 %; scale 0.58 ratio 1, 27 figures, 9 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes |
| 3 | Graphics auto: field, 60 s | ok | 60 fps (p5 60), frame p95 17.19 ms p99 17.45 ms max 18.5 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 71 %, Chrome CPU 37.6 %; scale 0.58 ratio 1, 3 figures, 4 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes |
| 4 | Graphics auto: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.19 ms p99 17.52 ms max 26.47 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 71.5 %, Chrome CPU 56.5 %; scale 0.45 ratio 1, 22 figures, 27 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 1): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

Ports: web 51888, api 51885, game 51886.

