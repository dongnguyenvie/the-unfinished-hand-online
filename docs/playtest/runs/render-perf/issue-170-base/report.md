# e2e flow `render-perf`: passed

Render performance in a field, the town (still and walking), a crowded market and boss fights: GPU ms per pass, CPU ms, scale, frame rate, GPU busy, watts, Chrome CPU and energy; each Graphics setting with a PNG.

Run 2026-11-30T20:13:35.351Z, 180 s, by `pnpm e2e render-perf` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in a quiet larkmeadow field | ok | not measured (PERF_ONLY) |
| 2 | Standing still in the hearthmere market | ok | not measured (PERF_ONLY) |
| 3 | Walking to and fro in the hearthmere market | ok | not measured (PERF_ONLY) |
| 4 | The hearthmere market with 40 extra figures (avatars and tamer pets) | ok | scale 1.0: gpu 29.45 ms (world 8.06, ink 0.26, entities 16.8, gear 0.17, fx 0.05, final 4.12); cpu 40 ms (p95 32.78); frame 29.17 ms (p95 33.38); scale 1 high; 45 figures, 8 particles; adapt reads 28.36 ms scale 1.0 untimed: 49.8 fps at scale 1; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto: gpu 0 ms (); cpu 0.39 ms (p95 0.62); frame 16.67 ms (p95 16.8); scale 0.75 high; 48 figures, 9 particles; adapt reads 11.06 ms auto host: 60 fps at scale 0.75; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto passes: gpu 11.46 ms (world 5.26, ink 0.33, entities 2.44, gear 0.27, fx 0.14, final 3.01); cpu 16.01 ms (p95 17.56); frame 16.67 ms (p95 16.72); scale 0.75 high; 46 figures, 13 particles; adapt reads 0 ms minimap ≈ 0.208 ms ([01](01-perf-market.jpg)) |
| 5 | The same market crowd, every avatar in the hero's worn gear | ok | not measured (PERF_ONLY) |
| 6 | Boss fight at the spill basin: the Glossator casts every skill | ok | scale 1.0: gpu 21.85 ms (world 6.46, ink 0.33, entities 11.23, gear 0.19, fx 0.36, final 3.28); cpu 30.41 ms (p95 32.56); frame 32.43 ms (p95 33.39); scale 1 high; 14 figures, 38 particles; adapt reads 20.28 ms scale 1.0 untimed: 41.3 fps at scale 1; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto: gpu 0 ms (); cpu 0.46 ms (p95 0.68); frame 16.67 ms (p95 16.75); scale 0.65 high; 16 figures, 21 particles; adapt reads 9.88 ms auto host: 60 fps at scale 0.65; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto passes: gpu 15.44 ms (world 4.83, ink 0.17, entities 8.29, gear 0.28, fx 0.23, final 1.63); cpu 23.37 ms (p95 26.07); frame 25.5 ms (p95 33.38); scale 0.65 high; 17 figures, 22 particles; adapt reads 0 ms minimap ≈ 0.062 ms ([02](02-perf-boss.jpg)) |
| 7 | Boss fight at the spill basin: a Tamer with its companion | ok | scale 1.0: gpu 29.26 ms (world 7.51, ink 0.39, entities 17.66, gear 0.2, fx 0.52, final 2.99); cpu 38.58 ms (p95 56.26); frame 40.25 ms (p95 50.08); scale 1 high; 25 figures, 17 particles; adapt reads 28.79 ms scale 1.0 untimed: 34.8 fps at scale 1; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto: gpu 0 ms (); cpu 0.41 ms (p95 0.59); frame 16.67 ms (p95 16.75); scale 0.55 low; 29 figures, 20 particles; adapt reads 13.99 ms auto host: 60 fps at scale 0.55; GPU busy - %, - W, - MHz; Chrome CPU - %, energy -; held 0 % of frames, 0 % of tiles auto passes: gpu 18.34 ms (world 4.61, ink 0.19, entities 11.37, gear 0.38, fx 0.37, final 1.42); cpu 26.71 ms (p95 30.73); frame 28.53 ms (p95 33.38); scale 0.55 low; 28 figures, 22 particles; adapt reads 0 ms minimap ≈ -0.249 ms ([03](03-tame-boss-tamer.jpg)) |

## Screenshots

![01-perf-market.jpg](01-perf-market.jpg)

![02-perf-boss.jpg](02-perf-boss.jpg)

![03-tame-boss-tamer.jpg](03-tame-boss-tamer.jpg)


Ports: web 50834, api 50831, game 50832.

