# e2e flow `own-hero`: passed

The own hero runs and rolls without rubber-banding, on the local link and on a slow one.

Run 2026-12-02T11:05:49.774Z, 295 s, by `pnpm e2e own-hero` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 hero with a mount on open ground | ok | ([01](01-run-start.jpg)) |
| 2 | running back and forth, the local link | ok | round trip 0 ms, lead 11 ms; per 10 s: 0 corrections, 0 units backwards (largest 0 in a frame); 110 units at a speed of 7.3, 62 frames/s, 0 % of them an uneven step |
| 3 | running in a circle, the local link | ok | round trip 0 ms, lead 5 ms; per 10 s: 0 corrections, 0 units backwards (largest 0 in a frame); 112 units at a speed of 7.3, 62 frames/s |
| 4 | standing, mashing Space, the local link | ok | round trip 0 ms, lead 8 ms; per 10 s: 0 corrections, 0 units backwards (largest 0 in a frame); 17 units at a speed of 7.3, 62 frames/s |
| 5 | running, mashing Space, the local link | ok | round trip 0 ms, lead 9 ms; per 10 s: 0 corrections, 0 units backwards (largest 0 in a frame); 120 units at a speed of 7.3, 62 frames/s |
| 6 | running back and forth, 20 ms slower | ok | round trip 30 ms, lead 9 ms; per 10 s: 0 corrections, 0 units backwards (largest 0 in a frame); 109 units at a speed of 7.3, 62 frames/s, 1.2 % of them an uneven step |
| 7 | running in a circle, 20 ms slower | ok | round trip 31 ms, lead 13 ms; per 10 s: 0 corrections, 0 units backwards (largest 0 in a frame); 109 units at a speed of 7.3, 62 frames/s |
| 8 | standing, mashing Space, 20 ms slower | ok | round trip 31 ms, lead 14 ms; per 10 s: 0 corrections, 0 units backwards (largest 0 in a frame); 17 units at a speed of 7.3, 62 frames/s |
| 9 | running, mashing Space, 20 ms slower | ok | round trip 26 ms, lead 14 ms; per 10 s: 0 corrections, 0 units backwards (largest 0 in a frame); 120 units at a speed of 7.3, 62 frames/s |
| 10 | running back and forth, 100 ms slower | ok | round trip 130 ms, lead 8 ms; per 10 s: 0 corrections, 0 units backwards (largest 0 in a frame); 109 units at a speed of 7.3, 62 frames/s, 0.3 % of them an uneven step |
| 11 | running in a circle, 100 ms slower | ok | round trip 117 ms, lead 16 ms; per 10 s: 0 corrections, 0 units backwards (largest 0 in a frame); 112 units at a speed of 7.3, 62 frames/s |
| 12 | standing, mashing Space, 100 ms slower | ok | round trip 118 ms, lead 15 ms; per 10 s: 0 corrections, 0 units backwards (largest 0 in a frame); 17 units at a speed of 7.3, 62 frames/s |
| 13 | running, mashing Space, 100 ms slower | ok | round trip 102 ms, lead 15 ms; per 10 s: 0 corrections, 0 units backwards (largest 0 in a frame); 120 units at a speed of 7.3, 62 frames/s |

## Screenshots

![01-run-start.jpg](01-run-start.jpg)


Ports: web 54062, api 54059, game 54060.

