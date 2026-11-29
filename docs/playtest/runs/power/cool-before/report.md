# e2e flow `power`: passed

What each screen costs: frames drawn, GPU busy, Chrome CPU and energy impact, idle to fighting.

Run 2026-11-29T16:00:11.300Z, 174 s, by `pnpm e2e power` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | The sign-in card | ok | signin: 30.1 frames/s (rAF 60.1/s), GPU 74.9 % 2.4 W 938 MHz, Chrome CPU 7.4 % (gpu 4.1, renderer 2.8, browser 0.5), energy 7.4, scale 0.8 ratio 1.5, visible, audio - ([01](01-visitor-signin.jpg)) |
| 2 | The hero list with the live hero preview | ok | heroes: 30 frames/s (rAF 60/s), GPU 91 % 7.5 W 1395 MHz, Chrome CPU 19.6 % (gpu 4.5, renderer 13.9, browser 0.7), energy 19.6, scale 0.8 ratio 1.5, visible, audio running ([02](02-power-heroes.jpg)) |
| 3 | Standing still in hearthmere | ok | town-idle: 59.7 frames/s (rAF 59.7/s), GPU 92.9 % 8.2 W 1396 MHz, Chrome CPU 23.1 % (gpu 7.6, renderer 14.3, browser 0.5), energy 23.2, scale 0.78 ratio 1.5, visible, audio running ([03](03-power-town-idle.jpg)) |
| 4 | Walking about the town | ok | town-walk: 59.1 frames/s (rAF 59.1/s), GPU 98 % 9.3 W 1398 MHz, Chrome CPU 24.2 % (gpu 8.1, renderer 14.9, browser 0.5), energy 24.2, scale 0.78 ratio 1.5, visible, audio running |
| 5 | The map open over the town | ok | map-open: 30 frames/s (rAF 120/s), GPU 69.5 % 4.5 W 1367 MHz, Chrome CPU 25.8 % (gpu 8.6, renderer 15.9, browser 0.5), energy 25.8, scale 0.78 ratio 1.5, visible, audio running ([04](04-power-map-open.jpg)) |
| 6 | The menu open over the town | ok | menu-open: 30.1 frames/s (rAF 60.1/s), GPU 68.3 % 4 W 1341 MHz, Chrome CPU 17.7 % (gpu 4.4, renderer 12.1, browser 0.4), energy 17.7, scale 0.78 ratio 1.5, visible, audio running ([05](05-power-menu-open.jpg)) |
| 7 | The bag open over the town | ok | bag-open: 59.6 frames/s (rAF 59.6/s), GPU 98.9 % 8.7 W 1398 MHz, Chrome CPU 22.4 % (gpu 7.8, renderer 13.3, browser 0.5), energy 22.4, scale 0.78 ratio 1.5, visible, audio running ([06](06-power-bag-open.jpg)) |
| 8 | A fight in the spill basin | ok | fight: 60.1 frames/s (rAF 60.1/s), GPU 89.4 % 8.6 W 1396 MHz, Chrome CPU 36 % (gpu 13.7, renderer 20.8, browser 0.9), energy 36, scale 0.81 ratio 1.5, visible, audio running ([07](07-power-fight.jpg)) |
| 9 | The tab hidden behind another tab | ok | hidden: 0 frames/s (rAF 60/s), GPU 0 % 0 W 444 MHz, Chrome CPU 3 % (gpu 1, renderer 1.8, browser 0.1), energy 3.1, scale 0.81 ratio 1.5, hidden, audio suspended |

## Notes

- signin: 30.1 frames/s (rAF 60.1/s), GPU 74.9 % 2.4 W 938 MHz, Chrome CPU 7.4 % (gpu 4.1, renderer 2.8, browser 0.5), energy 7.4, scale 0.8 ratio 1.5, visible, audio -
heroes: 30 frames/s (rAF 60/s), GPU 91 % 7.5 W 1395 MHz, Chrome CPU 19.6 % (gpu 4.5, renderer 13.9, browser 0.7), energy 19.6, scale 0.8 ratio 1.5, visible, audio running
town-idle: 59.7 frames/s (rAF 59.7/s), GPU 92.9 % 8.2 W 1396 MHz, Chrome CPU 23.1 % (gpu 7.6, renderer 14.3, browser 0.5), energy 23.2, scale 0.78 ratio 1.5, visible, audio running
town-walk: 59.1 frames/s (rAF 59.1/s), GPU 98 % 9.3 W 1398 MHz, Chrome CPU 24.2 % (gpu 8.1, renderer 14.9, browser 0.5), energy 24.2, scale 0.78 ratio 1.5, visible, audio running
map-open: 30 frames/s (rAF 120/s), GPU 69.5 % 4.5 W 1367 MHz, Chrome CPU 25.8 % (gpu 8.6, renderer 15.9, browser 0.5), energy 25.8, scale 0.78 ratio 1.5, visible, audio running
menu-open: 30.1 frames/s (rAF 60.1/s), GPU 68.3 % 4 W 1341 MHz, Chrome CPU 17.7 % (gpu 4.4, renderer 12.1, browser 0.4), energy 17.7, scale 0.78 ratio 1.5, visible, audio running
bag-open: 59.6 frames/s (rAF 59.6/s), GPU 98.9 % 8.7 W 1398 MHz, Chrome CPU 22.4 % (gpu 7.8, renderer 13.3, browser 0.5), energy 22.4, scale 0.78 ratio 1.5, visible, audio running
fight: 60.1 frames/s (rAF 60.1/s), GPU 89.4 % 8.6 W 1396 MHz, Chrome CPU 36 % (gpu 13.7, renderer 20.8, browser 0.9), energy 36, scale 0.81 ratio 1.5, visible, audio running
hidden: 0 frames/s (rAF 60/s), GPU 0 % 0 W 444 MHz, Chrome CPU 3 % (gpu 1, renderer 1.8, browser 0.1), energy 3.1, scale 0.81 ratio 1.5, hidden, audio suspended

## Screenshots

![01-visitor-signin.jpg](01-visitor-signin.jpg)

![02-power-heroes.jpg](02-power-heroes.jpg)

![03-power-town-idle.jpg](03-power-town-idle.jpg)

![04-power-map-open.jpg](04-power-map-open.jpg)

![05-power-menu-open.jpg](05-power-menu-open.jpg)

![06-power-bag-open.jpg](06-power-bag-open.jpg)

![07-power-fight.jpg](07-power-fight.jpg)


Ports: web 62098, api 62095, game 62096.

