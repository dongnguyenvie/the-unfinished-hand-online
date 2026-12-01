# e2e flow `perf-bench`: passed

Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.

Run 2026-12-01T00:22:21.764Z, 83 s, by `pnpm e2e perf-bench` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headed Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in gear, the frame probe on | ok | chromium 158.0.8127.38; ANGLE (Apple, ANGLE Metal Renderer: Apple M4, Unspecified Version); 1440 x 900 at ratio 2; Apple M4 |
| 2 | Graphics low: boss, 60 s | ok | 60 fps (p5 60), frame p95 18.31 ms p99 18.71 ms max 21.27 ms, 0 over 50 ms, 0 over 100 ms, 0 long tasks (0 ms); GPU 85.4 % 3.15 W, Chrome CPU 41.4 %; scale 0.55 ratio 1, 19 figures, 22 particles, cap 60; in the window 0 scale steps, 0 canvas and 0 target resizes; 89.9 MB allocated (sampled) |

## Notes

- Numbers: [bench.json](bench.json), [bench.md](bench.md).

Ports: web 61472, api 61469, game 61470.

