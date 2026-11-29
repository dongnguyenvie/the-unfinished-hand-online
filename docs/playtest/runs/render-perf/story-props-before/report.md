# e2e flow `render-perf`: passed

Render performance in a quiet field, a crowded market and a boss fight: GPU ms per pass, CPU ms, scale.

Run 2026-11-29T02:10:40.260Z, 190 s, by `pnpm e2e render-perf` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in a quiet larkmeadow field | ok | scale 1.0: gpu 13.57 ms (world 5.87, ink 0.77, entities 1.74, gear 0.42, fx 0.34, final 4.43); cpu 15.06 ms (p95 15.79); frame 16.67 ms (p95 16.67); scale 1 high; 1 figures, 9 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.1 ms (p95 0.13); frame 16.67 ms (p95 16.67); scale 1 high; 1 figures, 11 particles; adapt reads 0 ms auto passes: gpu 13.58 ms (world 5.88, ink 0.75, entities 1.76, gear 0.44, fx 0.33, final 4.42); cpu 15.07 ms (p95 15.78); frame 16.67 ms (p95 16.67); scale 1 high; 1 figures, 15 particles; adapt reads 0 ms minimap ≈ 0.068 ms ([01](01-perf-field.jpg)) |
| 2 | The hearthmere market with 40 extra figures (avatars and tamer pets) | ok | scale 1.0: gpu 31.67 ms (world 5.79, ink 0.72, entities 19.19, gear 0.45, fx 0.34, final 5.18); cpu 33.77 ms (p95 34.46); frame 33.61 ms (p95 49.99); scale 1 high; 37 figures, 13 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.09 ms (p95 0.15); frame 19.04 ms (p95 33.33); scale 0.8 high; 35 figures, 14 particles; adapt reads 0 ms auto passes: gpu 20.69 ms (world 3.97, ink 0.56, entities 11.43, gear 0.38, fx 0.33, final 4.01); cpu 22.53 ms (p95 22.99); frame 22.56 ms (p95 33.33); scale 0.8 high; 37 figures, 14 particles; adapt reads 0 ms minimap ≈ 0.116 ms ([02](02-perf-market.jpg)) |
| 3 | The same market crowd, every avatar in the hero's worn gear | ok | scale 1.0: gpu 31.59 ms (world 5.82, ink 0.73, entities 16.78, gear 0.91, fx 0.36, final 7); cpu 33.68 ms (p95 33.72); frame 33.52 ms (p95 33.33); scale 1 high; 38 figures, 7 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.09 ms (p95 0.18); frame 17.39 ms (p95 16.67); scale 0.8 high; 39 figures, 9 particles; adapt reads 0 ms auto passes: gpu 20.24 ms (world 3.98, ink 0.57, entities 11.4, gear 0.78, fx 0.35, final 3.16); cpu 22.11 ms (p95 22.33); frame 22.22 ms (p95 33.33); scale 0.8 high; 36 figures, 11 particles; adapt reads 0 ms minimap ≈ 0.483 ms ([03](03-perf-market-geared.jpg)) |
| 4 | Boss fight at the spill basin: the Glossator casts every skill | ok | scale 1.0: gpu 26.38 ms (world 4.69, ink 0.56, entities 13.6, gear 0.27, fx 0.3, final 6.97); cpu 30.26 ms (p95 30.72); frame 30.9 ms (p95 33.33); scale 1 high; 16 figures, 26 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.13 ms (p95 0.24); frame 19.22 ms (p95 33.33); scale 0.85 high; 13 figures, 20 particles; adapt reads 0 ms auto passes: gpu 19.82 ms (world 3.54, ink 0.39, entities 10.14, gear 0.23, fx 0.21, final 5.31); cpu 23.99 ms (p95 24.48); frame 24.72 ms (p95 33.33); scale 0.85 high; 14 figures, 20 particles; adapt reads 0 ms minimap ≈ 0.188 ms ([04](04-perf-boss.jpg)) |
| 5 | Boss fight at the spill basin: a Tamer with its companion | ok | scale 1.0: gpu 34.5 ms (world 4.77, ink 0.61, entities 21.49, gear 0.31, fx 0.41, final 6.9); cpu 38.87 ms (p95 39.84); frame 39.55 ms (p95 50); scale 1 high; 24 figures, 26 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.12 ms (p95 0.21); frame 19.66 ms (p95 33.33); scale 0.8 high; 25 figures, 21 particles; adapt reads 0 ms auto passes: gpu 20.54 ms (world 3.34, ink 0.47, entities 12.03, gear 0.33, fx 0.32, final 4.06); cpu 24.1 ms (p95 24.69); frame 24.86 ms (p95 33.33); scale 0.8 high; 24 figures, 19 particles; adapt reads 0 ms minimap ≈ 0.061 ms ([05](05-tame-boss-tamer.jpg)) |

## Screenshots

![01-perf-field.jpg](01-perf-field.jpg)

![02-perf-market.jpg](02-perf-market.jpg)

![03-perf-market-geared.jpg](03-perf-market-geared.jpg)

![04-perf-boss.jpg](04-perf-boss.jpg)

![05-tame-boss-tamer.jpg](05-tame-boss-tamer.jpg)


Ports: web 60338, api 60335, game 60336.

