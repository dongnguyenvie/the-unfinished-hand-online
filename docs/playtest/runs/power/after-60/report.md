# e2e flow `power`: passed

What each screen costs: frames drawn, GPU busy, Chrome CPU and energy impact, idle to fighting.

Run 2026-11-29T12:12:59.417Z, 171 s, by `pnpm e2e power` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | The sign-in card | ok | signin: 30.1 frames/s (rAF 60.1/s), GPU 75.7 %, Chrome CPU 11 % (gpu 6.1, renderer 4.2, browser 0.7), energy 12.1, scale 0.8 ratio 1.5, visible, audio - ([01](01-visitor-signin.jpg)) |
| 2 | The hero list with the live hero preview | ok | heroes: 30 frames/s (rAF 60/s), GPU 90.9 %, Chrome CPU 20.9 % (gpu 5.2, renderer 14.7, browser 0.6), energy 21.9, scale 0.8 ratio 1.5, visible, audio running ([02](02-power-heroes.jpg)) |
| 3 | Standing still in hearthmere | ok | town-idle: 59.6 frames/s (rAF 59.6/s), GPU 94.5 %, Chrome CPU 17.4 % (gpu 5.8, renderer 10.7, browser 0.3), energy 18.5, scale 0.78 ratio 1.5, visible, audio running ([03](03-power-town-idle.jpg)) |
| 4 | Walking about the town | ok | town-walk: 58.3 frames/s (rAF 58.3/s), GPU 98.9 %, Chrome CPU 19.9 % (gpu 6.4, renderer 12.5, browser 0.3), energy 20.9, scale 0.78 ratio 1.5, visible, audio running |
| 5 | The map open over the town | ok | map-open: 30 frames/s (rAF 120/s), GPU 75 %, Chrome CPU 19.2 % (gpu 6.3, renderer 11.9, browser 0.4), energy 20.3, scale 0.78 ratio 1.5, visible, audio running ([04](04-power-map-open.jpg)) |
| 6 | The menu open over the town | ok | menu-open: 30 frames/s (rAF 59.9/s), GPU 75.1 %, Chrome CPU 13.8 % (gpu 3.2, renderer 9.7, browser 0.3), energy 14.7, scale 0.78 ratio 1.5, visible, audio running ([05](05-power-menu-open.jpg)) |
| 7 | The bag open over the town | ok | bag-open: 57.9 frames/s (rAF 57.9/s), GPU 100 %, Chrome CPU 17.3 % (gpu 6.2, renderer 10.3, browser 0.4), energy 18.5, scale 0.78 ratio 1.5, visible, audio running ([06](06-power-bag-open.jpg)) |
| 8 | A fight in the spill basin | ok | fight: 59.5 frames/s (rAF 59.5/s), GPU 99.3 %, Chrome CPU 30 % (gpu 10.7, renderer 17.8, browser 0.7), energy 30.5, scale 0.83 ratio 1.75, visible, audio running ([07](07-power-fight.jpg)) |
| 9 | The tab hidden behind another tab | ok | hidden: 0 frames/s (rAF 60/s), GPU 0.7 %, Chrome CPU 1.8 % (gpu 0.7, renderer 1.1, browser 0.1), energy 2.8, scale 0.83 ratio 1.75, hidden, audio suspended |

## Notes

- signin: 30.1 frames/s (rAF 60.1/s), GPU 75.7 %, Chrome CPU 11 % (gpu 6.1, renderer 4.2, browser 0.7), energy 12.1, scale 0.8 ratio 1.5, visible, audio -
heroes: 30 frames/s (rAF 60/s), GPU 90.9 %, Chrome CPU 20.9 % (gpu 5.2, renderer 14.7, browser 0.6), energy 21.9, scale 0.8 ratio 1.5, visible, audio running
town-idle: 59.6 frames/s (rAF 59.6/s), GPU 94.5 %, Chrome CPU 17.4 % (gpu 5.8, renderer 10.7, browser 0.3), energy 18.5, scale 0.78 ratio 1.5, visible, audio running
town-walk: 58.3 frames/s (rAF 58.3/s), GPU 98.9 %, Chrome CPU 19.9 % (gpu 6.4, renderer 12.5, browser 0.3), energy 20.9, scale 0.78 ratio 1.5, visible, audio running
map-open: 30 frames/s (rAF 120/s), GPU 75 %, Chrome CPU 19.2 % (gpu 6.3, renderer 11.9, browser 0.4), energy 20.3, scale 0.78 ratio 1.5, visible, audio running
menu-open: 30 frames/s (rAF 59.9/s), GPU 75.1 %, Chrome CPU 13.8 % (gpu 3.2, renderer 9.7, browser 0.3), energy 14.7, scale 0.78 ratio 1.5, visible, audio running
bag-open: 57.9 frames/s (rAF 57.9/s), GPU 100 %, Chrome CPU 17.3 % (gpu 6.2, renderer 10.3, browser 0.4), energy 18.5, scale 0.78 ratio 1.5, visible, audio running
fight: 59.5 frames/s (rAF 59.5/s), GPU 99.3 %, Chrome CPU 30 % (gpu 10.7, renderer 17.8, browser 0.7), energy 30.5, scale 0.83 ratio 1.75, visible, audio running
hidden: 0 frames/s (rAF 60/s), GPU 0.7 %, Chrome CPU 1.8 % (gpu 0.7, renderer 1.1, browser 0.1), energy 2.8, scale 0.83 ratio 1.75, hidden, audio suspended

## Screenshots

![01-visitor-signin.jpg](01-visitor-signin.jpg)

![02-power-heroes.jpg](02-power-heroes.jpg)

![03-power-town-idle.jpg](03-power-town-idle.jpg)

![04-power-map-open.jpg](04-power-map-open.jpg)

![05-power-menu-open.jpg](05-power-menu-open.jpg)

![06-power-bag-open.jpg](06-power-bag-open.jpg)

![07-power-fight.jpg](07-power-fight.jpg)


Ports: web 60818, api 60815, game 60816.

