# e2e flow `render-perf`: passed

Render performance in a field, the town (still and walking), a crowded market and boss fights: GPU ms per pass, CPU ms, scale, frame rate, GPU busy, watts, Chrome CPU and energy; each Graphics setting with a PNG.

Run 2026-11-30T20:20:26.874Z, 193 s, by `pnpm e2e render-perf` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in a quiet larkmeadow field | ok | not measured (PERF_ONLY) |
| 2 | Standing still in the hearthmere market | ok | not measured (PERF_ONLY) |
| 3 | Walking to and fro in the hearthmere market | ok | not measured (PERF_ONLY) |
| 4 | The hearthmere market with 40 extra figures (avatars and tamer pets) | ok | scale 1.0: gpu 40.01 ms (world 9.26, ink 0.3, entities 25.72, gear 0.18, fx 0.06, final 4.49); cpu 46.97 ms (p95 33.85); frame 30.84 ms (p95 33.44); scale 1 high; 43 figures, 12 particles; adapt reads 24.16 ms scale 1.0 untimed: 43 fps at scale 1; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto: gpu 0 ms (); cpu 0.41 ms (p95 0.6); frame 16.67 ms (p95 16.77); scale 0.75 high; 46 figures, 11 particles; adapt reads 10.88 ms auto host: 60 fps at scale 0.75; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto passes: gpu 11.42 ms (world 5.73, ink 0.31, entities 2.29, gear 0.27, fx 0.13, final 2.7); cpu 16.07 ms (p95 17.5); frame 16.67 ms (p95 16.73); scale 0.75 high; 45 figures, 10 particles; adapt reads 0 ms minimap ≈ -0.017 ms ([01](01-perf-market.jpg)) |
| 5 | The same market crowd, every avatar in the hero's worn gear | ok | not measured (PERF_ONLY) |
| 6 | Boss fight at the spill basin: the Glossator casts every skill | ok | scale 1.0: gpu 18.82 ms (world 6.93, ink 0.32, entities 7.37, gear 0.19, fx 0.44, final 3.59); cpu 27.04 ms (p95 28.99); frame 28.9 ms (p95 33.38); scale 1 high; 15 figures, 26 particles; adapt reads 19.09 ms scale 1.0 untimed: 47.4 fps at scale 1; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto: gpu 0 ms (); cpu 0.43 ms (p95 0.66); frame 16.67 ms (p95 16.79); scale 0.8 high; 16 figures, 28 particles; adapt reads 11.38 ms auto host: 60 fps at scale 0.8; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 57 % of tiles auto passes: gpu 14.76 ms (world 6.02, ink 0.23, entities 5.65, gear 0.3, fx 0.32, final 2.24); cpu 22.76 ms (p95 24.96); frame 24.59 ms (p95 33.37); scale 0.8 high; 15 figures, 30 particles; adapt reads 0 ms minimap ≈ 0.158 ms ([02](02-perf-boss.jpg)) |
| 7 | Boss fight at the spill basin: a Tamer with its companion | ok | scale 1.0: gpu 25.27 ms (world 8.06, ink 0.36, entities 12.36, gear 0.19, fx 0.95, final 3.36); cpu 34.34 ms (p95 46.7); frame 36.18 ms (p95 50); scale 1 high; 22 figures, 22 particles; adapt reads 23.57 ms scale 1.0 untimed: 37.5 fps at scale 1; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto: gpu 0 ms (); cpu 0.38 ms (p95 0.52); frame 16.67 ms (p95 16.73); scale 0.55 low; 26 figures, 19 particles; adapt reads 12.6 ms auto host: 60 fps at scale 0.55; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto passes: gpu 16.28 ms (world 4.87, ink 0.18, entities 8.89, gear 0.34, fx 0.42, final 1.59); cpu 23.99 ms (p95 26.94); frame 25.78 ms (p95 33.38); scale 0.55 low; 24 figures, 24 particles; adapt reads 0 ms minimap ≈ 0.291 ms ([03](03-tame-boss-tamer.jpg)) |

## Screenshots

![01-perf-market.jpg](01-perf-market.jpg)

![02-perf-boss.jpg](02-perf-boss.jpg)

![03-tame-boss-tamer.jpg](03-tame-boss-tamer.jpg)


Ports: web 61249, api 61246, game 61247.

