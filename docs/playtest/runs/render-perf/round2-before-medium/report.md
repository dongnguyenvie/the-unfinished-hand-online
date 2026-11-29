# e2e flow `render-perf`: passed

Render performance in a quiet field, a crowded market and a boss fight: GPU ms per pass, CPU ms, scale.

Run 2026-11-29T01:26:28.996Z, 195 s, by `pnpm e2e render-perf` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: an external Postgres and Redis (`E2E_DATABASE_URL`, `E2E_REDIS_URL`), `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in a quiet larkmeadow field | ok | scale 1.0: gpu 27.14 ms (world 15.35, ink 0.66, entities 3.16, gear 0.4, fx 0.23, final 7.35); cpu 29.63 ms (p95 30.48); frame 29.6 ms (p95 33.33); scale 1 high; 1 figures, 4 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.14 ms (p95 0.29); frame 16.67 ms (p95 16.67); scale 0.75 medium; 1 figures, 8 particles; adapt reads 0 ms auto passes: gpu 17.87 ms (world 9.68, ink 0.51, entities 2.45, gear 0.42, fx 0.29, final 4.52); cpu 19.53 ms (p95 22.69); frame 19.87 ms (p95 33.33); scale 0.75 medium; 1 figures, 5 particles; adapt reads 0 ms minimap ≈ 0.18 ms ([01](01-perf-field.jpg)) |
| 2 | The hearthmere market with 40 extra figures (avatars and tamer pets) | ok | scale 1.0: gpu 75.38 ms (world 15.79, ink 0.82, entities 48.86, gear 0.64, fx 0.4, final 8.87); cpu 81.78 ms (p95 80.28); frame 78.6 ms (p95 83.33); scale 1 high; 37 figures, 4 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.16 ms (p95 0.21); frame 47.37 ms (p95 50); scale 0.75 medium; 42 figures, 5 particles; adapt reads 0 ms auto passes: gpu 45.11 ms (world 9.59, ink 0.61, entities 27.59, gear 0.56, fx 0.37, final 6.39); cpu 50.23 ms (p95 48.93); frame 48.36 ms (p95 50.01); scale 0.75 medium; 36 figures, 3 particles; adapt reads 0 ms minimap ≈ 0.197 ms ([02](02-perf-market.jpg)) |
| 3 | The same market crowd, every avatar in the hero's worn gear | ok | scale 1.0: gpu 67.43 ms (world 15.87, ink 0.79, entities 38.24, gear 1.1, fx 0.35, final 11.08); cpu 72.92 ms (p95 74.46); frame 70.48 ms (p95 83.33); scale 1 high; 35 figures, 3 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.17 ms (p95 0.23); frame 41.38 ms (p95 50); scale 0.75 medium; 37 figures, 2 particles; adapt reads 0 ms auto passes: gpu 44.89 ms (world 9.64, ink 0.61, entities 28.01, gear 1.04, fx 0.35, final 5.25); cpu 49.93 ms (p95 48.68); frame 48.33 ms (p95 66.67); scale 0.75 medium; 35 figures, 2 particles; adapt reads 0 ms minimap ≈ 0.621 ms ([03](03-perf-market-geared.jpg)) |
| 4 | Boss fight at the spill basin: the Glossator casts every skill | ok | scale 1.0: gpu 47.44 ms (world 12.1, ink 0.52, entities 23.27, gear 0.33, fx 0.3, final 10.92); cpu 53.44 ms (p95 53.37); frame 53.94 ms (p95 66.67); scale 1 high; 14 figures, 20 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.17 ms (p95 0.22); frame 26.09 ms (p95 33.33); scale 0.75 medium; 10 figures, 14 particles; adapt reads 0 ms auto passes: gpu 26.91 ms (world 6.78, ink 0.37, entities 12.92, gear 0.36, fx 0.25, final 6.23); cpu 31.81 ms (p95 31.87); frame 32.78 ms (p95 33.34); scale 0.75 medium; 9 figures, 15 particles; adapt reads 0 ms minimap ≈ 0.256 ms ([04](04-perf-boss.jpg)) |
| 5 | Boss fight at the spill basin: a Tamer with its companion | ok | scale 1.0: gpu 58.13 ms (world 12.6, ink 0.62, entities 32.98, gear 0.42, fx 0.41, final 11.1); cpu 64.79 ms (p95 65.78); frame 64.47 ms (p95 66.67); scale 1 high; 21 figures, 13 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.18 ms (p95 0.22); frame 36.03 ms (p95 50); scale 0.75 medium; 19 figures, 11 particles; adapt reads 0 ms auto passes: gpu 35.76 ms (world 6.75, ink 0.4, entities 21.61, gear 0.38, fx 0.28, final 6.32); cpu 41.59 ms (p95 40.92); frame 41.54 ms (p95 50); scale 0.75 medium; 17 figures, 10 particles; adapt reads 0 ms minimap ≈ 0.318 ms ([05](05-tame-boss-tamer.jpg)) |

## Screenshots

![01-perf-field.jpg](01-perf-field.jpg)

![02-perf-market.jpg](02-perf-market.jpg)

![03-perf-market-geared.jpg](03-perf-market-geared.jpg)

![04-perf-boss.jpg](04-perf-boss.jpg)

![05-tame-boss-tamer.jpg](05-tame-boss-tamer.jpg)


Ports: web 61473, api 61470, game 61471.

