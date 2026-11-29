# e2e flow `render-perf`: passed

Render performance in a field, the town (still and walking), a crowded market and boss fights: GPU ms per pass, CPU ms, scale, frame rate, GPU busy, watts, Chrome CPU and energy; each Graphics setting with a PNG.

Run 2026-11-29T16:21:32.857Z, 174 s, by `pnpm e2e render-perf` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in a quiet larkmeadow field | ok | not measured (PERF_ONLY) |
| 2 | Standing still in the hearthmere market | ok | not measured (PERF_ONLY) |
| 3 | Walking to and fro in the hearthmere market | ok | not measured (PERF_ONLY) |
| 4 | Graphics auto, standing still in the market: frame rate, a PNG, held against whole | ok | auto: 60 fps at scale 0.78; GPU busy 97.2 %, 8.45 W, 1396 MHz; Chrome CPU 17.9 %, energy 17.9 no heldCheck in this build |
| 5 | Graphics high, standing still in the market: frame rate, a PNG, held against whole | ok | high: 32.3 fps at scale 1; GPU busy 100 %, 9.69 W, 1398 MHz; Chrome CPU 14.5 %, energy 14.5 no heldCheck in this build |
| 6 | Graphics medium, standing still in the market: frame rate, a PNG, held against whole | ok | medium: 58.5 fps at scale 0.75; GPU busy 100 %, 9.37 W, 1398 MHz; Chrome CPU 16.2 %, energy 16.2 no heldCheck in this build |
| 7 | Graphics low, standing still in the market: frame rate, a PNG, held against whole | ok | low: 60 fps at scale 0.55; GPU busy 72.2 %, 3.35 W, 1111 MHz; Chrome CPU 17.7 %, energy 17.7 no heldCheck in this build |
| 8 | The hearthmere market with 40 extra figures (avatars and tamer pets) | ok | not measured (PERF_ONLY) |
| 9 | The same market crowd, every avatar in the hero's worn gear | ok | not measured (PERF_ONLY) |
| 10 | Boss fight at the spill basin: the Glossator casts every skill | ok | scale 1.0: gpu 42.31 ms (world 11.72, ink 0.61, entities 21.86, gear 0.37, fx 0.35, final 7.39); cpu 47.06 ms (p95 47.43); frame 47.85 ms (p95 50); scale 1 high; 15 figures, 31 particles; adapt reads 0 ms scale 1.0 untimed: 24.6 fps at scale 1; GPU busy 100 %, 11.06 W, 1398 MHz; Chrome CPU 26.7 %, energy 26.7 auto: gpu 0 ms (); cpu 0.72 ms (p95 0.23); frame 17.65 ms (p95 16.67); scale 0.66 high; 18 figures, 17 particles; adapt reads 0 ms auto host: 56.7 fps at scale 0.66; GPU busy 99.8 %, 10.69 W, 1398 MHz; Chrome CPU 40.2 %, energy 40.2 auto passes: gpu 19.42 ms (world 5.93, ink 0.38, entities 9.36, gear 0.33, fx 0.25, final 3.18); cpu 22.86 ms (p95 26.02); frame 24 ms (p95 33.33); scale 0.66 high; 17 figures, 23 particles; adapt reads 0 ms minimap ≈ 0.017 ms ([01](01-perf-boss.jpg)) |
| 11 | Boss fight at the spill basin: a Tamer with its companion | ok | scale 1.0: gpu 52.61 ms (world 11.98, ink 0.64, entities 32.86, gear 0.43, fx 0.43, final 6.28); cpu 58.67 ms (p95 59.01); frame 59 ms (p95 66.67); scale 1 high; 24 figures, 29 particles; adapt reads 0 ms scale 1.0 untimed: 19.7 fps at scale 1; GPU busy 100 %, 11.2 W, 1398 MHz; Chrome CPU 24.9 %, energy 24.9 auto: gpu 0 ms (); cpu 0.16 ms (p95 0.23); frame 16.67 ms (p95 16.67); scale 0.56 high; 27 figures, 17 particles; adapt reads 0 ms auto host: 60 fps at scale 0.56; GPU busy 93.4 %, 9.18 W, 1397 MHz; Chrome CPU 40.3 %, energy 40.3 auto passes: gpu 17.61 ms (world 4.9, ink 0.3, entities 9.76, gear 0.3, fx 0.23, final 2.11); cpu 20.52 ms (p95 25.78); frame 21.74 ms (p95 33.33); scale 0.56 high; 28 figures, 18 particles; adapt reads 0 ms minimap ≈ -0.461 ms ([02](02-tame-boss-tamer.jpg)) |

## Screenshots

![01-perf-boss.jpg](01-perf-boss.jpg)

![02-tame-boss-tamer.jpg](02-tame-boss-tamer.jpg)


Ports: web 49156, api 49153, game 49154.

