# e2e flow `render-perf`: passed

Render performance in a quiet field, a crowded market and a boss fight: GPU ms per pass, CPU ms, scale.

Run 2026-11-29T00:24:32.663Z, 195 s, by `pnpm e2e render-perf` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 30 Glossator in a quiet larkmeadow field | ok | scale 1.0: gpu 26.4 ms (world 14.76, ink 0.6, entities 3.26, gear 0.36, fx 0.23, final 7.19); cpu 28.23 ms (p95 28.3); frame 28.14 ms (p95 33.33); scale 1 high; 26 figures, 27 particles; adapt reads 43.92 ms auto: gpu 0 ms (); cpu 0.09 ms (p95 0.14); frame 16.67 ms (p95 16.67); scale 0.45 high; 28 figures, 27 particles; adapt reads 13.52 ms auto passes: gpu 15.4 ms (world 3.91, ink 0.3, entities 3.34, gear 0.36, fx 0.23, final 7.26); cpu 16.67 ms (p95 20.31); frame 17.05 ms (p95 16.67); scale 0.45 high; 28 figures, 25 particles; adapt reads 13.52 ms minimap ≈ 0.191 ms ([01](01-perf-field.jpg)) |
| 2 | The hearthmere market with 40 extra figures (avatars and tamer pets) | ok | scale 1.0: gpu 74.76 ms (world 15.29, ink 0.61, entities 49.73, gear 0.41, fx 0.25, final 8.47); cpu 80.16 ms (p95 83.44); frame 76.97 ms (p95 83.33); scale 1 high; 91 figures, 14 particles; adapt reads 110.08 ms auto: gpu 0 ms (); cpu 0.13 ms (p95 0.19); frame 61.56 ms (p95 66.67); scale 0.45 low; 91 figures, 20 particles; adapt reads 121.48 ms auto passes: gpu 65.07 ms (world 3.8, ink 0.31, entities 49.59, gear 0.45, fx 0.27, final 10.65); cpu 72.34 ms (p95 69.1); frame 67.85 ms (p95 66.67); scale 0.45 low; 91 figures, 16 particles; adapt reads 121.48 ms minimap ≈ 0.161 ms ([02](02-perf-market.jpg)) |
| 3 | The same market crowd, every avatar in the hero's worn gear | ok | scale 1.0: gpu 68.9 ms (world 14.73, ink 0.64, entities 41.2, gear 1.05, fx 0.27, final 11); cpu 73.67 ms (p95 72.4); frame 71.19 ms (p95 83.33); scale 1 high; 91 figures, 14 particles; adapt reads 126.51 ms auto: gpu 0 ms (); cpu 0.14 ms (p95 0.19); frame 54.2 ms (p95 66.67); scale 0.45 low; 91 figures, 22 particles; adapt reads 103.23 ms auto passes: gpu 47.29 ms (world 3.74, ink 0.34, entities 33.74, gear 0.94, fx 0.29, final 8.25); cpu 51.93 ms (p95 54.57); frame 50 ms (p95 66.67); scale 0.45 low; 91 figures, 20 particles; adapt reads 103.23 ms minimap ≈ 0.466 ms ([03](03-perf-market-geared.jpg)) |
| 4 | Boss fight at the spill basin: the Glossator casts every skill | ok | scale 1.0: gpu 40.92 ms (world 10.72, ink 0.52, entities 18.16, gear 0.31, fx 0.27, final 10.94); cpu 45.75 ms (p95 45.51); frame 46.32 ms (p95 50); scale 1 high; 45 figures, 41 particles; adapt reads 73.73 ms auto: gpu 0 ms (); cpu 0.15 ms (p95 0.2); frame 30.84 ms (p95 33.33); scale 0.45 low; 44 figures, 38 particles; adapt reads 60.04 ms auto passes: gpu 32.02 ms (world 2.51, ink 0.26, entities 17.8, gear 0.35, fx 0.27, final 10.84); cpu 37.71 ms (p95 36.33); frame 37.44 ms (p95 50); scale 0.45 low; 43 figures, 36 particles; adapt reads 60.04 ms minimap ≈ 0.159 ms ([04](04-perf-boss.jpg)) |
| 5 | Boss fight at the spill basin: a Tamer with its companion | ok | scale 1.0: gpu 60.27 ms (world 10.87, ink 0.59, entities 36.89, gear 0.45, fx 0.38, final 11.1); cpu 66.6 ms (p95 65.86); frame 65.73 ms (p95 83.33); scale 1 high; 56 figures, 32 particles; adapt reads 99.1 ms auto: gpu 0 ms (); cpu 0.16 ms (p95 0.22); frame 52.32 ms (p95 66.67); scale 0.45 low; 59 figures, 33 particles; adapt reads 102.61 ms auto passes: gpu 54.06 ms (world 2.54, ink 0.31, entities 39.41, gear 0.41, fx 0.36, final 11.02); cpu 64.01 ms (p95 58.78); frame 59.57 ms (p95 66.67); scale 0.45 low; 59 figures, 28 particles; adapt reads 102.61 ms minimap ≈ 0.269 ms ([05](05-tame-boss-tamer.jpg)) |

## Screenshots

![01-perf-field.jpg](01-perf-field.jpg)

![02-perf-market.jpg](02-perf-market.jpg)

![03-perf-market-geared.jpg](03-perf-market-geared.jpg)

![04-perf-boss.jpg](04-perf-boss.jpg)

![05-tame-boss-tamer.jpg](05-tame-boss-tamer.jpg)


Ports: web 65480, api 65477, game 65478.

