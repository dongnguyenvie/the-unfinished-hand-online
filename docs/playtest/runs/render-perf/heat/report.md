# e2e flow `render-perf`: passed

Render performance in a quiet field, a crowded market and a boss fight: GPU ms per pass, CPU ms, scale.

Run 2026-11-29T13:34:23.873Z, 196 s, by `pnpm e2e render-perf` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in a quiet larkmeadow field | ok | scale 1.0: gpu 32.76 ms (world 18.74, ink 0.71, entities 1.52, gear 0.47, fx 0.31, final 11.01); cpu 35.29 ms (p95 36.43); frame 35.21 ms (p95 50); scale 1 high; 1 figures, 6 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.1 ms (p95 0.14); frame 16.67 ms (p95 16.67); scale 0.68 high; 1 figures, 3 particles; adapt reads 0 ms auto passes: gpu 17.03 ms (world 10.27, ink 0.5, entities 0.78, gear 0.42, fx 0.31, final 4.76); cpu 18.53 ms (p95 22.55); frame 18.75 ms (p95 33.33); scale 0.68 high; 1 figures, 3 particles; adapt reads 0 ms minimap ≈ 0.08 ms ([01](01-perf-field.jpg)) |
| 2 | The hearthmere market with 40 extra figures (avatars and tamer pets) | ok | scale 1.0: gpu 41.84 ms (world 17.53, ink 0.75, entities 12.44, gear 0.51, fx 0.35, final 10.25); cpu 44.74 ms (p95 49.59); frame 44.11 ms (p95 50); scale 1 high; 46 figures, 8 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.16 ms (p95 0.25); frame 16.67 ms (p95 16.67); scale 0.68 high; 51 figures, 5 particles; adapt reads 0 ms auto passes: gpu 18.75 ms (world 9.74, ink 0.53, entities 3.09, gear 0.45, fx 0.33, final 4.61); cpu 20.38 ms (p95 25.24); frame 20.57 ms (p95 33.33); scale 0.68 high; 46 figures, 6 particles; adapt reads 0 ms minimap ≈ 0.112 ms ([02](02-perf-market.jpg)) |
| 3 | The same market crowd, every avatar in the hero's worn gear | ok | scale 1.0: gpu 44.69 ms (world 17.49, ink 0.8, entities 14.58, gear 1.13, fx 0.37, final 10.31); cpu 47.83 ms (p95 50.4); frame 47.2 ms (p95 50); scale 1 high; 46 figures, 6 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.18 ms (p95 0.23); frame 16.67 ms (p95 16.67); scale 0.68 high; 46 figures, 3 particles; adapt reads 0 ms auto passes: gpu 19.37 ms (world 9.98, ink 0.54, entities 2.94, gear 0.92, fx 0.35, final 4.64); cpu 20.97 ms (p95 27.84); frame 21.16 ms (p95 33.33); scale 0.68 high; 47 figures, 6 particles; adapt reads 0 ms minimap ≈ 0.157 ms ([03](03-perf-market-geared.jpg)) |
| 4 | Boss fight at the spill basin: the Glossator casts every skill | ok | scale 1.0: gpu 37.52 ms (world 12.2, ink 0.65, entities 15.5, gear 0.44, fx 0.35, final 8.39); cpu 42 ms (p95 43.01); frame 43.31 ms (p95 50); scale 1 high; 14 figures, 21 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.38 ms (p95 0.26); frame 17.19 ms (p95 16.67); scale 0.59 high; 15 figures, 14 particles; adapt reads 0 ms auto passes: gpu 18.24 ms (world 5.62, ink 0.32, entities 7.83, gear 0.32, fx 0.23, final 3.93); cpu 21.48 ms (p95 26.62); frame 22.9 ms (p95 33.33); scale 0.59 high; 14 figures, 12 particles; adapt reads 0 ms minimap ≈ 0.002 ms ([04](04-perf-boss.jpg)) |
| 5 | Boss fight at the spill basin: a Tamer with its companion | ok | scale 1.0: gpu 54.17 ms (world 12.23, ink 0.7, entities 35.64, gear 0.46, fx 0.41, final 4.73); cpu 60.47 ms (p95 61.83); frame 61.28 ms (p95 66.67); scale 1 high; 28 figures, 17 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.37 ms (p95 0.21); frame 17.24 ms (p95 16.67); scale 0.47 high; 29 figures, 11 particles; adapt reads 0 ms auto passes: gpu 16.79 ms (world 3.51, ink 0.3, entities 10.98, gear 0.35, fx 0.25, final 1.4); cpu 19.73 ms (p95 23.67); frame 21.06 ms (p95 33.33); scale 0.47 high; 32 figures, 10 particles; adapt reads 0 ms minimap ≈ 0.542 ms ([05](05-tame-boss-tamer.jpg)) |

## Screenshots

![01-perf-field.jpg](01-perf-field.jpg)

![02-perf-market.jpg](02-perf-market.jpg)

![03-perf-market-geared.jpg](03-perf-market-geared.jpg)

![04-perf-boss.jpg](04-perf-boss.jpg)

![05-tame-boss-tamer.jpg](05-tame-boss-tamer.jpg)


Ports: web 58327, api 58324, game 58325.

