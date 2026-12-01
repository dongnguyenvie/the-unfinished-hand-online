# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-11-30T22:00:46.593Z, 350 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.88; ANGLE (AMD, AMD Radeon 780M Graphics (0x00001900) Direct3D11 vs_5_0 ps_5_0, D3D11); 1440 x 900 at ratio 1; AMD Ryzen 9 8945HS w/ Radeon 780M Graphics |
| 2 | Graphics high: boss, 60 s | ok | 59.9 fps (p5 60), frame p95 18.7 ms p99 19.68 ms max 25.74 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 89.9 %, Chrome CPU 66.4 %; scale 1 ratio 1, 267 figures, 55 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes |
| 3 | Graphics medium: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.29 ms p99 18.12 ms max 22.08 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 71.2 %, Chrome CPU 65.5 %; scale 0.75 ratio 1, 258 figures, 52 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes |
| 4 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 17.33 ms p99 18.22 ms max 41.86 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 70.9 %, Chrome CPU 72.2 %; scale 0.55 ratio 1, 465 figures, 112 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes |
| 5 | Graphics auto: boss, 60 s | ok | 59.8 fps (p5 59), frame p95 17.4 ms p99 19.96 ms max 33.56 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 83.4 %, Chrome CPU 66 %; scale 0.45 ratio 1, 573 figures, 93 particles, cap 60; in the window 4 scale steps, 0 canvas and 4 target resizes |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).
- Browser errors (first 1): Bench: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

Ports: web 61835, api 61832, game 61833.

