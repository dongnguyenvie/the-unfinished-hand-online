# e2e flow `render-perf`: passed

Render performance in a quiet field, a crowded market and a boss fight: GPU ms per pass, CPU ms, scale.

Run 2026-11-29T02:36:19.700Z, 223 s, by `pnpm e2e render-perf` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: an external Postgres and Redis (`E2E_DATABASE_URL`, `E2E_REDIS_URL`), `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in a quiet larkmeadow field | ok | scale 1.0: gpu 29.63 ms (world 18.5, ink 0.68, entities 1.6, gear 0.37, fx 0.23, final 8.26); cpu 32.08 ms (p95 34.17); frame 32.08 ms (p95 33.33); scale 1 high; 1 figures, 5 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.21 ms (p95 0.32); frame 16.85 ms (p95 16.67); scale 0.78 high; 1 figures, 7 particles; adapt reads 0 ms auto passes: gpu 19.48 ms (world 12.01, ink 0.56, entities 1.07, gear 0.35, fx 0.24, final 5.26); cpu 22.06 ms (p95 23.05); frame 22.22 ms (p95 33.33); scale 0.78 high; 1 figures, 5 particles; adapt reads 0 ms minimap ≈ 0.114 ms ([01](01-perf-field.jpg)) |
| 2 | The hearthmere market with 40 extra figures (avatars and tamer pets) | ok | scale 1.0: gpu 38.58 ms (world 18.72, ink 0.7, entities 9.33, gear 0.42, fx 0.27, final 9.14); cpu 41.21 ms (p95 42.32); frame 40.87 ms (p95 50); scale 1 high; 37 figures, 6 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.11 ms (p95 0.2); frame 16.67 ms (p95 16.67); scale 0.68 high; 36 figures, 4 particles; adapt reads 0 ms auto passes: gpu 17.94 ms (world 9.65, ink 0.46, entities 2.83, gear 0.37, fx 0.29, final 4.35); cpu 19.23 ms (p95 20.42); frame 19.63 ms (p95 33.33); scale 0.68 high; 39 figures, 5 particles; adapt reads 0 ms minimap ≈ 0.137 ms ([02](02-perf-market.jpg)) |
| 3 | The same market crowd, every avatar in the hero's worn gear | ok | scale 1.0: gpu 42.23 ms (world 18.55, ink 0.68, entities 11.12, gear 1.13, fx 0.29, final 10.46); cpu 44.93 ms (p95 47.92); frame 44.36 ms (p95 50); scale 1 high; 38 figures, 3 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.12 ms (p95 0.16); frame 16.67 ms (p95 16.67); scale 0.68 high; 38 figures, 6 particles; adapt reads 0 ms auto passes: gpu 17.84 ms (world 9.78, ink 0.47, entities 2.56, gear 0.8, fx 0.29, final 3.93); cpu 19.09 ms (p95 21.97); frame 19.74 ms (p95 33.33); scale 0.68 high; 36 figures, 3 particles; adapt reads 0 ms minimap ≈ 0.093 ms ([03](03-perf-market-geared.jpg)) |
| 4 | Boss fight at the spill basin: the Glossator casts every skill | ok | scale 1.0: gpu 43.42 ms (world 13.32, ink 0.47, entities 21.76, gear 0.27, fx 0.26, final 7.34); cpu 49.01 ms (p95 49.18); frame 49.72 ms (p95 66.67); scale 1 high; 14 figures, 21 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.12 ms (p95 0.16); frame 18.74 ms (p95 33.33); scale 0.68 high; 15 figures, 12 particles; adapt reads 0 ms auto passes: gpu 19.31 ms (world 6.7, ink 0.25, entities 8.91, gear 0.21, fx 0.16, final 3.08); cpu 23.53 ms (p95 23.68); frame 24.65 ms (p95 33.33); scale 0.68 high; 14 figures, 9 particles; adapt reads 0 ms minimap ≈ -0.103 ms ([04](04-perf-boss.jpg)) |
| 5 | Boss fight at the spill basin: a Tamer with its companion | ok | scale 1.0: gpu 50.11 ms (world 13.17, ink 0.53, entities 30.33, gear 0.29, fx 0.34, final 5.45); cpu 55.75 ms (p95 55.88); frame 55.55 ms (p95 66.67); scale 1 high; 24 figures, 32 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.1 ms (p95 0.14); frame 16.67 ms (p95 16.67); scale 0.56 high; 25 figures, 18 particles; adapt reads 0 ms auto passes: gpu 14.63 ms (world 4.73, ink 0.1, entities 8.2, gear 0.09, fx 0.08, final 1.44); cpu 18.45 ms (p95 21.78); frame 19.35 ms (p95 33.33); scale 0.56 high; 24 figures, 12 particles; adapt reads 0 ms minimap ≈ 0.243 ms ([05](05-tame-boss-tamer.jpg)) |

## Screenshots

![01-perf-field.jpg](01-perf-field.jpg)

![02-perf-market.jpg](02-perf-market.jpg)

![03-perf-market-geared.jpg](03-perf-market-geared.jpg)

![04-perf-boss.jpg](04-perf-boss.jpg)

![05-tame-boss-tamer.jpg](05-tame-boss-tamer.jpg)


Ports: web 62155, api 62152, game 62153.

