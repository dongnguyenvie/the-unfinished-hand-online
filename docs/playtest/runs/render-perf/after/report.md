# e2e flow `render-perf`: passed

Render performance in a quiet field, a crowded market and a boss fight: GPU ms per pass, CPU ms, scale.

Run 2026-11-29T00:59:49.224Z, 190 s, by `pnpm e2e render-perf` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in a quiet larkmeadow field | ok | scale 1.0: gpu 26.85 ms (world 14.98, ink 0.74, entities 3.09, gear 0.46, fx 0.29, final 7.29); cpu 29.3 ms (p95 29.6); frame 29.33 ms (p95 33.33); scale 1 high; 1 figures, 5 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.15 ms (p95 0.3); frame 16.67 ms (p95 16.67); scale 0.8 high; 1 figures, 6 particles; adapt reads 0 ms auto passes: gpu 18.13 ms (world 10.04, ink 0.6, entities 2.4, gear 0.43, fx 0.32, final 4.34); cpu 19.86 ms (p95 22); frame 20.16 ms (p95 33.33); scale 0.8 high; 1 figures, 5 particles; adapt reads 0 ms minimap ≈ 0.119 ms ([01](01-perf-field.jpg)) |
| 2 | The hearthmere market with 40 extra figures (avatars and tamer pets) | ok | scale 1.0: gpu 71.31 ms (world 15.56, ink 0.77, entities 45.52, gear 0.55, fx 0.36, final 8.56); cpu 77.39 ms (p95 81.44); frame 74.02 ms (p95 83.33); scale 1 high; 36 figures, 4 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.14 ms (p95 0.18); frame 22.96 ms (p95 33.33); scale 0.45 high; 36 figures, 5 particles; adapt reads 0 ms auto passes: gpu 24.84 ms (world 4.17, ink 0.39, entities 16.44, gear 0.46, fx 0.34, final 3.04); cpu 27.39 ms (p95 27.51); frame 27.37 ms (p95 33.33); scale 0.45 high; 34 figures, 5 particles; adapt reads 0 ms minimap ≈ 0.166 ms ([02](02-perf-market.jpg)) |
| 3 | The same market crowd, every avatar in the hero's worn gear | ok | scale 1.0: gpu 70.07 ms (world 14.87, ink 0.65, entities 42.27, gear 1.03, fx 0.29, final 10.97); cpu 75.13 ms (p95 74.57); frame 72.29 ms (p95 83.33); scale 1 high; 35 figures, 4 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.11 ms (p95 0.29); frame 21.68 ms (p95 33.33); scale 0.45 high; 37 figures, 4 particles; adapt reads 0 ms auto passes: gpu 21.59 ms (world 3.96, ink 0.31, entities 14.16, gear 0.61, fx 0.24, final 2.31); cpu 23.34 ms (p95 23.8); frame 23.57 ms (p95 33.33); scale 0.45 high; 34 figures, 4 particles; adapt reads 0 ms minimap ≈ 0.592 ms ([03](03-perf-market-geared.jpg)) |
| 4 | Boss fight at the spill basin: the Glossator casts every skill | ok | scale 1.0: gpu 40 ms (world 10.79, ink 0.55, entities 17.12, gear 0.32, fx 0.27, final 10.94); cpu 44.07 ms (p95 43.93); frame 44.48 ms (p95 50); scale 1 high; 16 figures, 20 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.12 ms (p95 0.18); frame 17 ms (p95 16.67); scale 0.68 high; 16 figures, 13 particles; adapt reads 0 ms auto passes: gpu 17.84 ms (world 5.36, ink 0.29, entities 7.36, gear 0.25, fx 0.18, final 4.4); cpu 21.06 ms (p95 22.47); frame 21.86 ms (p95 33.33); scale 0.68 high; 15 figures, 17 particles; adapt reads 0 ms minimap ≈ 0.194 ms ([04](04-perf-boss.jpg)) |
| 5 | Boss fight at the spill basin: a Tamer with its companion | ok | scale 1.0: gpu 58.89 ms (world 10.75, ink 0.51, entities 36.09, gear 0.3, fx 0.3, final 10.93); cpu 65.28 ms (p95 65.14); frame 64.28 ms (p95 66.67); scale 1 high; 28 figures, 24 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.65 ms (p95 0.19); frame 17.65 ms (p95 16.67); scale 0.47 high; 28 figures, 14 particles; adapt reads 0 ms auto passes: gpu 17.34 ms (world 2.85, ink 0.19, entities 11.07, gear 0.22, fx 0.16, final 2.85); cpu 20.44 ms (p95 23.38); frame 21.31 ms (p95 33.33); scale 0.47 high; 27 figures, 9 particles; adapt reads 0 ms minimap ≈ 0.076 ms ([05](05-tame-boss-tamer.jpg)) |

## Screenshots

![01-perf-field.jpg](01-perf-field.jpg)

![02-perf-market.jpg](02-perf-market.jpg)

![03-perf-market-geared.jpg](03-perf-market-geared.jpg)

![04-perf-boss.jpg](04-perf-boss.jpg)

![05-tame-boss-tamer.jpg](05-tame-boss-tamer.jpg)


Ports: web 56667, api 56664, game 56665.

