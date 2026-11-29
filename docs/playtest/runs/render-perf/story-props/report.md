# e2e flow `render-perf`: passed

Render performance in a quiet field, a crowded market and a boss fight: GPU ms per pass, CPU ms, scale.

Run 2026-11-29T03:12:05.325Z, 190 s, by `pnpm e2e render-perf` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in a quiet larkmeadow field | ok | scale 1.0: gpu 12.98 ms (world 6.01, ink 0.71, entities 1.18, gear 0.39, fx 0.32, final 4.38); cpu 14.44 ms (p95 15.32); frame 16.67 ms (p95 16.67); scale 1 high; 1 figures, 9 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.09 ms (p95 0.15); frame 16.67 ms (p95 16.67); scale 1 high; 1 figures, 5 particles; adapt reads 0 ms auto passes: gpu 15.01 ms (world 7.26, ink 0.72, entities 1.18, gear 0.39, fx 0.31, final 5.15); cpu 16.37 ms (p95 18.33); frame 17.04 ms (p95 16.67); scale 1 high; 1 figures, 3 particles; adapt reads 0 ms minimap ≈ 0.043 ms ([01](01-perf-field.jpg)) |
| 2 | The hearthmere market with 40 extra figures (avatars and tamer pets) | ok | scale 1.0: gpu 19.12 ms (world 5.71, ink 0.7, entities 7.25, gear 0.41, fx 0.32, final 4.73); cpu 20.73 ms (p95 22.31); frame 20.98 ms (p95 33.33); scale 1 high; 50 figures, 9 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.1 ms (p95 0.17); frame 18.4 ms (p95 33.33); scale 0.95 high; 48 figures, 5 particles; adapt reads 0 ms auto passes: gpu 19.52 ms (world 5.23, ink 0.67, entities 6.55, gear 0.41, fx 0.35, final 6.31); cpu 21.28 ms (p95 22.47); frame 21.46 ms (p95 33.33); scale 0.95 high; 48 figures, 6 particles; adapt reads 0 ms minimap ≈ 0.01 ms ([02](02-perf-market.jpg)) |
| 3 | The same market crowd, every avatar in the hero's worn gear | ok | scale 1.0: gpu 21.18 ms (world 5.71, ink 0.7, entities 7.17, gear 0.83, fx 0.33, final 6.44); cpu 22.81 ms (p95 24.99); frame 23.05 ms (p95 33.33); scale 1 high; 47 figures, 4 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.12 ms (p95 0.16); frame 16.67 ms (p95 16.67); scale 1 high; 47 figures, 6 particles; adapt reads 0 ms auto passes: gpu 18.88 ms (world 5.71, ink 0.72, entities 6.51, gear 0.84, fx 0.34, final 4.76); cpu 20.47 ms (p95 21.43); frame 20.69 ms (p95 33.33); scale 1 high; 49 figures, 8 particles; adapt reads 0 ms minimap ≈ 0.216 ms ([03](03-perf-market-geared.jpg)) |
| 4 | Boss fight at the spill basin: the Glossator casts every skill | ok | scale 1.0: gpu 20.21 ms (world 4.63, ink 0.55, entities 9.22, gear 0.26, fx 0.26, final 5.28); cpu 23.56 ms (p95 24.08); frame 24.35 ms (p95 33.33); scale 1 high; 15 figures, 16 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.34 ms (p95 0.17); frame 17 ms (p95 16.67); scale 0.9 high; 15 figures, 12 particles; adapt reads 0 ms auto passes: gpu 16.2 ms (world 4.01, ink 0.44, entities 7.19, gear 0.22, fx 0.2, final 4.14); cpu 19.27 ms (p95 20.06); frame 20.41 ms (p95 33.33); scale 0.9 high; 14 figures, 14 particles; adapt reads 0 ms minimap ≈ -0.058 ms ([04](04-perf-boss.jpg)) |
| 5 | Boss fight at the spill basin: a Tamer with its companion | ok | scale 1.0: gpu 26.19 ms (world 4.75, ink 0.63, entities 15.03, gear 0.32, fx 0.42, final 5.05); cpu 29.45 ms (p95 30.6); frame 30.29 ms (p95 33.33); scale 1 high; 28 figures, 21 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.12 ms (p95 0.21); frame 19.35 ms (p95 33.33); scale 0.85 high; 28 figures, 12 particles; adapt reads 0 ms auto passes: gpu 19.43 ms (world 3.65, ink 0.46, entities 10.98, gear 0.3, fx 0.34, final 3.71); cpu 22.93 ms (p95 23.54); frame 23.68 ms (p95 33.33); scale 0.85 high; 27 figures, 23 particles; adapt reads 0 ms minimap ≈ 0.283 ms ([05](05-tame-boss-tamer.jpg)) |

## Screenshots

![01-perf-field.jpg](01-perf-field.jpg)

![02-perf-market.jpg](02-perf-market.jpg)

![03-perf-market-geared.jpg](03-perf-market-geared.jpg)

![04-perf-boss.jpg](04-perf-boss.jpg)

![05-tame-boss-tamer.jpg](05-tame-boss-tamer.jpg)


Ports: web 62933, api 62930, game 62931.

