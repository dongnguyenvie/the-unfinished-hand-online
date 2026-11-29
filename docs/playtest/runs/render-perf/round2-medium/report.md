# e2e flow `render-perf`: passed

Render performance in a quiet field, a crowded market and a boss fight: GPU ms per pass, CPU ms, scale.

Run 2026-11-29T02:40:51.234Z, 199 s, by `pnpm e2e render-perf` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: an external Postgres and Redis (`E2E_DATABASE_URL`, `E2E_REDIS_URL`), `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in a quiet larkmeadow field | ok | scale 1.0: gpu 27.81 ms (world 16.82, ink 0.76, entities 1.54, gear 0.46, fx 0.3, final 7.93); cpu 30.23 ms (p95 31.74); frame 30.22 ms (p95 33.33); scale 1 high; 1 figures, 3 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.1 ms (p95 0.16); frame 16.67 ms (p95 16.67); scale 0.75 medium; 1 figures, 2 particles; adapt reads 0 ms auto passes: gpu 17.65 ms (world 10.56, ink 0.63, entities 1.02, gear 0.42, fx 0.3, final 4.72); cpu 19.32 ms (p95 21.18); frame 19.78 ms (p95 33.33); scale 0.75 medium; 1 figures, 3 particles; adapt reads 0 ms minimap ≈ 0.133 ms ([01](01-perf-field.jpg)) |
| 2 | The hearthmere market with 40 extra figures (avatars and tamer pets) | ok | scale 1.0: gpu 42.45 ms (world 17.46, ink 0.79, entities 14.61, gear 0.5, fx 0.35, final 8.75); cpu 45.61 ms (p95 48.67); frame 45.04 ms (p95 50); scale 1 high; 38 figures, 3 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.14 ms (p95 0.18); frame 19.28 ms (p95 33.33); scale 0.75 medium; 38 figures, 3 particles; adapt reads 0 ms auto passes: gpu 21.43 ms (world 10.63, ink 0.54, entities 3.51, gear 0.41, fx 0.31, final 6.03); cpu 23.64 ms (p95 24.06); frame 23.68 ms (p95 33.33); scale 0.75 medium; 36 figures, 4 particles; adapt reads 0 ms minimap ≈ 0.086 ms ([02](02-perf-market.jpg)) |
| 3 | The same market crowd, every avatar in the hero's worn gear | ok | scale 1.0: gpu 42.03 ms (world 17.26, ink 0.68, entities 12.22, gear 1.01, fx 0.28, final 10.57); cpu 44.93 ms (p95 47.13); frame 44.28 ms (p95 50.01); scale 1 high; 36 figures, 5 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.12 ms (p95 0.25); frame 18.46 ms (p95 33.33); scale 0.75 medium; 37 figures, 1 particles; adapt reads 0 ms auto passes: gpu 20.14 ms (world 10.52, ink 0.5, entities 3.28, gear 0.79, fx 0.11, final 4.94); cpu 21.9 ms (p95 23.19); frame 22.06 ms (p95 33.33); scale 0.75 medium; 38 figures, 1 particles; adapt reads 0 ms minimap ≈ 0.378 ms ([03](03-perf-market-geared.jpg)) |
| 4 | Boss fight at the spill basin: the Glossator casts every skill | ok | scale 1.0: gpu 85.06 ms (world 22.12, ink 3.57, entities 37.72, gear 4.35, fx 3.63, final 13.67); cpu 101.07 ms (p95 136.27); frame 90.35 ms (p95 100); scale 1 high; 17 figures, 22 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.14 ms (p95 0.24); frame 31.16 ms (p95 50.01); scale 0.75 medium; 16 figures, 16 particles; adapt reads 0 ms auto passes: gpu 35.9 ms (world 8.39, ink 2.38, entities 17.05, gear 2.13, fx 0.97, final 4.98); cpu 44.07 ms (p95 45.47); frame 42.78 ms (p95 50); scale 0.75 medium; 16 figures, 20 particles; adapt reads 0 ms minimap ≈ -4.524 ms ([04](04-perf-boss.jpg)) |
| 5 | Boss fight at the spill basin: a Tamer with its companion | ok | scale 1.0: gpu 52.07 ms (world 11.96, ink 0.52, entities 32.48, gear 0.3, fx 0.32, final 6.48); cpu 57.74 ms (p95 57.69); frame 57.59 ms (p95 66.67); scale 1 high; 24 figures, 12 particles; adapt reads 0 ms auto: gpu 0 ms (); cpu 0.19 ms (p95 0.37); frame 40.11 ms (p95 50.01); scale 0.75 medium; 26 figures, 11 particles; adapt reads 0 ms auto passes: gpu 45.49 ms (world 8.29, ink 2.26, entities 27.57, gear 1.85, fx 1.04, final 4.49); cpu 55.86 ms (p95 70.43); frame 54.81 ms (p95 83.33); scale 0.75 medium; 26 figures, 12 particles; adapt reads 0 ms minimap ≈ -0.055 ms ([05](05-tame-boss-tamer.jpg)) |

## Screenshots

![01-perf-field.jpg](01-perf-field.jpg)

![02-perf-market.jpg](02-perf-market.jpg)

![03-perf-market-geared.jpg](03-perf-market-geared.jpg)

![04-perf-boss.jpg](04-perf-boss.jpg)

![05-tame-boss-tamer.jpg](05-tame-boss-tamer.jpg)


Ports: web 62861, api 62858, game 62859.

