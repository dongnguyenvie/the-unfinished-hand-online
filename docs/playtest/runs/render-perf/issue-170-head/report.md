# e2e flow `render-perf`: passed

Render performance in a field, the town (still and walking), a crowded market and boss fights: GPU ms per pass, CPU ms, scale, frame rate, GPU busy, watts, Chrome CPU and energy; each Graphics setting with a PNG.

Run 2026-11-30T20:10:12.546Z, 177 s, by `pnpm e2e render-perf` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in a quiet larkmeadow field | ok | not measured (PERF_ONLY) |
| 2 | Standing still in the hearthmere market | ok | not measured (PERF_ONLY) |
| 3 | Walking to and fro in the hearthmere market | ok | not measured (PERF_ONLY) |
| 4 | The hearthmere market with 40 extra figures (avatars and tamer pets) | ok | scale 1.0: gpu 19.86 ms (world 7.7, ink 0.39, entities 7.23, gear 0.22, fx 0.08, final 4.24); cpu 41.01 ms (p95 29.42); frame 26.39 ms (p95 33.37); scale 1 high; 48 figures, 12 particles; adapt reads 32.99 ms scale 1.0 untimed: 52.7 fps at scale 1; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto: gpu 0 ms (); cpu 0.41 ms (p95 0.64); frame 16.67 ms (p95 16.79); scale 0.75 high; 46 figures, 13 particles; adapt reads 10.64 ms auto host: 60 fps at scale 0.75; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto passes: gpu 10.84 ms (world 5.12, ink 0.19, entities 2.39, gear 0.14, fx 0.06, final 2.94); cpu 16.71 ms (p95 18.8); frame 17.05 ms (p95 16.74); scale 0.75 high; 47 figures, 10 particles; adapt reads 0 ms minimap ≈ -0.005 ms ([01](01-perf-market.jpg)) |
| 5 | The same market crowd, every avatar in the hero's worn gear | ok | not measured (PERF_ONLY) |
| 6 | Boss fight at the spill basin: the Glossator casts every skill | ok | scale 1.0: gpu 18.17 ms (world 6.43, ink 0.32, entities 6.95, gear 0.18, fx 0.51, final 3.79); cpu 26.21 ms (p95 28.09); frame 28.3 ms (p95 33.38); scale 1 high; 13 figures, 49 particles; adapt reads 17.92 ms scale 1.0 untimed: 50 fps at scale 1; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto: gpu 0 ms (); cpu 0.42 ms (p95 0.68); frame 16.67 ms (p95 16.78); scale 0.8 high; 15 figures, 35 particles; adapt reads 10.93 ms auto host: 60 fps at scale 0.8; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto passes: gpu 14.79 ms (world 5.69, ink 0.25, entities 5.75, gear 0.27, fx 0.37, final 2.46); cpu 22.36 ms (p95 25.91); frame 24.39 ms (p95 33.37); scale 0.8 high; 14 figures, 36 particles; adapt reads 0 ms minimap ≈ -0.057 ms ([02](02-perf-boss.jpg)) |
| 7 | Boss fight at the spill basin: a Tamer with its companion | ok | scale 1.0: gpu 26.83 ms (world 7.35, ink 0.41, entities 14.48, gear 0.19, fx 0.93, final 3.47); cpu 37.03 ms (p95 50.88); frame 38.81 ms (p95 50.03); scale 1 high; 25 figures, 20 particles; adapt reads 25.56 ms scale 1.0 untimed: 34.7 fps at scale 1; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto: gpu 0 ms (); cpu 0.4 ms (p95 0.57); frame 16.67 ms (p95 16.75); scale 0.55 low; 26 figures, 17 particles; adapt reads 12.77 ms auto host: 60 fps at scale 0.55; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto passes: gpu 15.47 ms (world 4.05, ink 0.13, entities 10.15, gear 0.27, fx 0.14, final 0.74); cpu 23.66 ms (p95 26.19); frame 25.35 ms (p95 33.39); scale 0.55 low; 26 figures, 20 particles; adapt reads 0 ms minimap ≈ 0.692 ms ([03](03-tame-boss-tamer.jpg)) |

## Screenshots

![01-perf-market.jpg](01-perf-market.jpg)

![02-perf-boss.jpg](02-perf-boss.jpg)

![03-tame-boss-tamer.jpg](03-tame-boss-tamer.jpg)


Ports: web 52144, api 52141, game 52142.

