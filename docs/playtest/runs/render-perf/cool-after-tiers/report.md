# e2e flow `render-perf`: passed

Render performance in a field, the town (still and walking), a crowded market and boss fights: GPU ms per pass, CPU ms, scale, frame rate, GPU busy, watts, Chrome CPU and energy; each Graphics setting with a PNG.

Run 2026-11-29T16:25:35.113Z, 196 s, by `pnpm e2e render-perf` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in a quiet larkmeadow field | ok | not measured (PERF_ONLY) |
| 2 | Standing still in the hearthmere market | ok | not measured (PERF_ONLY) |
| 3 | Walking to and fro in the hearthmere market | ok | not measured (PERF_ONLY) |
| 4 | Graphics auto, standing still in the market: frame rate, a PNG, held against whole | ok | auto: 60 fps at scale 0.68; GPU busy 59.8 %, 1.01 W, 660 MHz; Chrome CPU 22.3 %, energy 22.4; held 100 % of frames, 17 % of tiles held against whole over 30 frames: mean 0.092 of 255, 0.276 % of pixels over 8, max 178 |
| 5 | Graphics high, standing still in the market: frame rate, a PNG, held against whole | ok | high: 60 fps at scale 1; GPU busy 82.6 %, 5.3 W, 1304 MHz; Chrome CPU 22.2 %, energy 22.2; held 100 % of frames, 17 % of tiles held against whole over 30 frames: mean 0.08 of 255, 0.208 % of pixels over 8, max 178 |
| 6 | Graphics medium, standing still in the market: frame rate, a PNG, held against whole | ok | medium: 60 fps at scale 0.75; GPU busy 75.6 %, 1.43 W, 681 MHz; Chrome CPU 21.7 %, energy 21.8; held 100 % of frames, 18 % of tiles held against whole over 30 frames: mean 0.075 of 255, 0.226 % of pixels over 8, max 184 |
| 7 | Graphics low, standing still in the market: frame rate, a PNG, held against whole | ok | low: 60 fps at scale 0.55; GPU busy 53.8 %, 0.57 W, 465 MHz; Chrome CPU 19.1 %, energy 19.1; held 100 % of frames, 17 % of tiles held against whole over 30 frames: mean 0.061 of 255, 0.168 % of pixels over 8, max 178 |
| 8 | The hearthmere market with 40 extra figures (avatars and tamer pets) | ok | not measured (PERF_ONLY) |
| 9 | The same market crowd, every avatar in the hero's worn gear | ok | not measured (PERF_ONLY) |
| 10 | Boss fight at the spill basin: the Glossator casts every skill | ok | scale 1.0: gpu 37.17 ms (world 12.54, ink 0.59, entities 14.81, gear 0.38, fx 0.34, final 8.51); cpu 41.81 ms (p95 42.92); frame 42.75 ms (p95 50); scale 1 high; 17 figures, 25 particles; adapt reads 0 ms scale 1.0 untimed: 28.1 fps at scale 1; GPU busy 100 %, 10.59 W, 1398 MHz; Chrome CPU 30.1 %, energy 30.1; held 0 % of frames, 0 % of tiles auto: gpu 0 ms (); cpu 0.19 ms (p95 0.31); frame 16.67 ms (p95 16.67); scale 0.68 high; 17 figures, 12 particles; adapt reads 0 ms auto host: 60 fps at scale 0.68; GPU busy 98 %, 9.74 W, 1398 MHz; Chrome CPU 41.4 %, energy 41.4; held 0 % of frames, 0 % of tiles auto passes: gpu 17.59 ms (world 6.67, ink 0.26, entities 6.54, gear 0.25, fx 0.17, final 3.69); cpu 21.33 ms (p95 28.97); frame 22.6 ms (p95 33.33); scale 0.68 high; 16 figures, 14 particles; adapt reads 0 ms minimap ≈ 0.044 ms ([01](01-perf-boss.jpg)) |
| 11 | Boss fight at the spill basin: a Tamer with its companion | ok | scale 1.0: gpu 46.08 ms (world 14.47, ink 0.63, entities 22.79, gear 0.43, fx 0.42, final 7.33); cpu 51.02 ms (p95 51.18); frame 51.75 ms (p95 66.67); scale 1 high; 25 figures, 18 particles; adapt reads 0 ms scale 1.0 untimed: 22.3 fps at scale 1; GPU busy 100 %, 10.79 W, 1398 MHz; Chrome CPU 29.2 %, energy 29.2; held 0 % of frames, 0 % of tiles auto: gpu 0 ms (); cpu 0.17 ms (p95 0.24); frame 16.67 ms (p95 16.67); scale 0.56 high; 26 figures, 15 particles; adapt reads 0 ms auto host: 60 fps at scale 0.56; GPU busy 90 %, 8.22 W, 1396 MHz; Chrome CPU 42.6 %, energy 42.6; held 0 % of frames, 0 % of tiles auto passes: gpu 17.8 ms (world 6.32, ink 0.3, entities 8.25, gear 0.31, fx 0.23, final 2.39); cpu 20.92 ms (p95 31.27); frame 22.22 ms (p95 33.33); scale 0.56 high; 26 figures, 13 particles; adapt reads 0 ms minimap ≈ -0.014 ms ([02](02-tame-boss-tamer.jpg)) |

## Screenshots

![01-perf-boss.jpg](01-perf-boss.jpg)

![02-tame-boss-tamer.jpg](02-tame-boss-tamer.jpg)


Ports: web 49883, api 49880, game 49881.

