# e2e flow `power`: passed

What each screen costs: frames drawn, GPU busy, Chrome CPU and energy impact, idle to fighting.

Run 2026-11-29T11:50:22.650Z, 174 s, by `pnpm e2e power` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | The sign-in card | ok | signin: 30.1 frames/s (rAF 59.9/s), GPU 40.6 %, Chrome CPU 11.3 % (gpu 6.3, renderer 4.1, browser 0.9), energy 12, scale 0.45 ratio 1, visible, audio - ([01](01-visitor-signin.jpg)) |
| 2 | The hero list with the live hero preview | ok | heroes: 30.1 frames/s (rAF 60.1/s), GPU 73.5 %, Chrome CPU 26 % (gpu 6.7, renderer 18.3, browser 0.4), energy 27.2, scale 0.45 ratio 1, visible, audio running ([02](02-power-heroes.jpg)) |
| 3 | Standing still in hearthmere | ok | town-idle: 60 frames/s (rAF 60/s), GPU 69.1 %, Chrome CPU 22.1 % (gpu 7.1, renderer 13.8, browser 0.4), energy 23.3, scale 0.45 ratio 1, visible, audio running ([03](03-power-town-idle.jpg)) |
| 4 | Walking about the town | ok | town-walk: 60 frames/s (rAF 60/s), GPU 70.6 %, Chrome CPU 22.7 % (gpu 7.1, renderer 14.5, browser 0.4), energy 24.1, scale 0.45 ratio 1, visible, audio running |
| 5 | The map open over the town | ok | map-open: 30 frames/s (rAF 119.8/s), GPU 62.5 %, Chrome CPU 23.8 % (gpu 8.3, renderer 14.3, browser 0.4), energy 25, scale 0.45 ratio 1, visible, audio running ([04](04-power-map-open.jpg)) |
| 6 | The menu open over the town | ok | menu-open: 30 frames/s (rAF 60/s), GPU 59.9 %, Chrome CPU 18 % (gpu 4.6, renderer 12.2, browser 0.4), energy 18.6, scale 0.45 ratio 1, visible, audio running ([05](05-power-menu-open.jpg)) |
| 7 | The bag open over the town | ok | bag-open: 60 frames/s (rAF 60/s), GPU 73.2 %, Chrome CPU 21.5 % (gpu 7, renderer 13.3, browser 0.5), energy 22.8, scale 0.45 ratio 1, visible, audio running ([06](06-power-bag-open.jpg)) |
| 8 | A fight in the spill basin | ok | fight: 60 frames/s (rAF 60/s), GPU 74.9 %, Chrome CPU 36.4 % (gpu 13.9, renderer 20.8, browser 0.9), energy 37.7, scale 0.45 ratio 1, visible, audio running ([07](07-power-fight.jpg)) |
| 9 | The tab hidden behind another tab | ok | hidden: 0 frames/s (rAF 60/s), GPU 0.1 %, Chrome CPU 3.6 % (gpu 1.2, renderer 2.1, browser 0.2), energy 4.7, scale 0.45 ratio 1, hidden, audio suspended |

## Notes

- signin: 30.1 frames/s (rAF 59.9/s), GPU 40.6 %, Chrome CPU 11.3 % (gpu 6.3, renderer 4.1, browser 0.9), energy 12, scale 0.45 ratio 1, visible, audio -
heroes: 30.1 frames/s (rAF 60.1/s), GPU 73.5 %, Chrome CPU 26 % (gpu 6.7, renderer 18.3, browser 0.4), energy 27.2, scale 0.45 ratio 1, visible, audio running
town-idle: 60 frames/s (rAF 60/s), GPU 69.1 %, Chrome CPU 22.1 % (gpu 7.1, renderer 13.8, browser 0.4), energy 23.3, scale 0.45 ratio 1, visible, audio running
town-walk: 60 frames/s (rAF 60/s), GPU 70.6 %, Chrome CPU 22.7 % (gpu 7.1, renderer 14.5, browser 0.4), energy 24.1, scale 0.45 ratio 1, visible, audio running
map-open: 30 frames/s (rAF 119.8/s), GPU 62.5 %, Chrome CPU 23.8 % (gpu 8.3, renderer 14.3, browser 0.4), energy 25, scale 0.45 ratio 1, visible, audio running
menu-open: 30 frames/s (rAF 60/s), GPU 59.9 %, Chrome CPU 18 % (gpu 4.6, renderer 12.2, browser 0.4), energy 18.6, scale 0.45 ratio 1, visible, audio running
bag-open: 60 frames/s (rAF 60/s), GPU 73.2 %, Chrome CPU 21.5 % (gpu 7, renderer 13.3, browser 0.5), energy 22.8, scale 0.45 ratio 1, visible, audio running
fight: 60 frames/s (rAF 60/s), GPU 74.9 %, Chrome CPU 36.4 % (gpu 13.9, renderer 20.8, browser 0.9), energy 37.7, scale 0.45 ratio 1, visible, audio running
hidden: 0 frames/s (rAF 60/s), GPU 0.1 %, Chrome CPU 3.6 % (gpu 1.2, renderer 2.1, browser 0.2), energy 4.7, scale 0.45 ratio 1, hidden, audio suspended

## Screenshots

![01-visitor-signin.jpg](01-visitor-signin.jpg)

![02-power-heroes.jpg](02-power-heroes.jpg)

![03-power-town-idle.jpg](03-power-town-idle.jpg)

![04-power-map-open.jpg](04-power-map-open.jpg)

![05-power-menu-open.jpg](05-power-menu-open.jpg)

![06-power-bag-open.jpg](06-power-bag-open.jpg)

![07-power-fight.jpg](07-power-fight.jpg)


Ports: web 57200, api 57197, game 57198.

