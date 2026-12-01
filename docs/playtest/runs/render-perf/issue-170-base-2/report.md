# e2e flow `render-perf`: passed

Render performance in a field, the town (still and walking), a crowded market and boss fights: GPU ms per pass, CPU ms, scale, frame rate, GPU busy, watts, Chrome CPU and energy; each Graphics setting with a PNG.

Run 2026-11-30T20:17:06.714Z, 182 s, by `pnpm e2e render-perf` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in a quiet larkmeadow field | ok | not measured (PERF_ONLY) |
| 2 | Standing still in the hearthmere market | ok | not measured (PERF_ONLY) |
| 3 | Walking to and fro in the hearthmere market | ok | not measured (PERF_ONLY) |
| 4 | The hearthmere market with 40 extra figures (avatars and tamer pets) | ok | scale 1.0: gpu 22.44 ms (world 8.15, ink 0.36, entities 9.39, gear 0.23, fx 0.09, final 4.22); cpu 40.69 ms (p95 32.74); frame 28.88 ms (p95 33.38); scale 1 high; 48 figures, 15 particles; adapt reads 23.93 ms scale 1.0 untimed: 47.8 fps at scale 1; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto: gpu 0 ms (); cpu 0.4 ms (p95 0.63); frame 16.67 ms (p95 16.79); scale 0.75 high; 48 figures, 11 particles; adapt reads 11.21 ms auto host: 60 fps at scale 0.75; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto passes: gpu 11.31 ms (world 5.53, ink 0.24, entities 2.27, gear 0.21, fx 0.1, final 2.97); cpu 16.81 ms (p95 19.29); frame 17.24 ms (p95 16.75); scale 0.75 high; 46 figures, 8 particles; adapt reads 0 ms minimap ≈ -0.009 ms ([01](01-perf-market.jpg)) |
| 5 | The same market crowd, every avatar in the hero's worn gear | ok | not measured (PERF_ONLY) |
| 6 | Boss fight at the spill basin: the Glossator casts every skill | ok | scale 1.0: gpu 21.68 ms (world 6.62, ink 0.31, entities 10.79, gear 0.17, fx 0.37, final 3.42); cpu 30.37 ms (p95 33.24); frame 32.17 ms (p95 33.4); scale 1 high; 15 figures, 26 particles; adapt reads 20.31 ms scale 1.0 untimed: 41.5 fps at scale 1; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto: gpu 0 ms (); cpu 0.4 ms (p95 0.62); frame 16.67 ms (p95 16.8); scale 0.65 high; 14 figures, 21 particles; adapt reads 10.04 ms auto host: 60 fps at scale 0.65; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto passes: gpu 14.29 ms (world 4.67, ink 0.16, entities 7.38, gear 0.17, fx 0.23, final 1.68); cpu 22.81 ms (p95 26.81); frame 25.07 ms (p95 33.37); scale 0.65 high; 14 figures, 24 particles; adapt reads 0 ms minimap ≈ -0.057 ms ([02](02-perf-boss.jpg)) |
| 7 | Boss fight at the spill basin: a Tamer with its companion | ok | scale 1.0: gpu 30.79 ms (world 7.41, ink 0.36, entities 19.25, gear 0.22, fx 0.7, final 2.86); cpu 41.41 ms (p95 59.97); frame 42.82 ms (p95 66.61); scale 1 high; 29 figures, 23 particles; adapt reads 30.09 ms scale 1.0 untimed: 30.5 fps at scale 1; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto: gpu 0 ms (); cpu 0.41 ms (p95 0.58); frame 16.67 ms (p95 16.74); scale 0.55 low; 33 figures, 22 particles; adapt reads 13.29 ms auto host: 60 fps at scale 0.55; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto passes: gpu 16.42 ms (world 3.66, ink 0.22, entities 10.88, gear 0.3, fx 0.28, final 1.08); cpu 24.63 ms (p95 28.08); frame 26.49 ms (p95 33.38); scale 0.55 low; 33 figures, 22 particles; adapt reads 0 ms minimap ≈ -0.445 ms ([03](03-tame-boss-tamer.jpg)) |

## Screenshots

![01-perf-market.jpg](01-perf-market.jpg)

![02-perf-boss.jpg](02-perf-boss.jpg)

![03-tame-boss-tamer.jpg](03-tame-boss-tamer.jpg)


Ports: web 61029, api 61026, game 61027.

