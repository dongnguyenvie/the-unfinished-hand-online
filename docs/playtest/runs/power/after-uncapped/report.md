# e2e flow `power`: passed

What each screen costs: frames drawn, GPU busy, Chrome CPU and energy impact, idle to fighting.

Run 2026-11-29T12:01:28.678Z, 175 s, by `pnpm e2e power` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | The sign-in card | ok | signin: 30 frames/s (rAF 76.6/s), GPU 71.6 %, Chrome CPU 11 % (gpu 6, renderer 4.3, browser 0.7), energy 11.9, scale 0.8 ratio 1.5, visible, audio - ([01](01-visitor-signin.jpg)) |
| 2 | The hero list with the live hero preview | ok | heroes: 30 frames/s (rAF 77.1/s), GPU 92.7 %, Chrome CPU 25.6 % (gpu 6.2, renderer 18.2, browser 0.6), energy 27.2, scale 0.8 ratio 1.5, visible, audio running ([02](02-power-heroes.jpg)) |
| 3 | Standing still in hearthmere | ok | town-idle: 48.9 frames/s (rAF 91.7/s), GPU 100 %, Chrome CPU 99.3 % (gpu 90, renderer 8.6, browser 0.3), energy 99.4, scale 0.85 ratio 1.75, visible, audio running ([03](03-power-town-idle.jpg)) |
| 4 | Walking about the town | ok | town-walk: 56.2 frames/s (rAF 92.9/s), GPU 100 %, Chrome CPU 112.4 % (gpu 102.2, renderer 9.5, browser 0.3), energy 112.4, scale 0.73 ratio 1.5, visible, audio running |
| 5 | The map open over the town | ok | map-open: 30 frames/s (rAF 170.9/s), GPU 75.2 %, Chrome CPU 21.4 % (gpu 7.3, renderer 12.9, browser 0.4), energy 22.2, scale 0.73 ratio 1.5, visible, audio running ([04](04-power-map-open.jpg)) |
| 6 | The menu open over the town | ok | menu-open: 30 frames/s (rAF 76.7/s), GPU 73.3 %, Chrome CPU 18.7 % (gpu 4.5, renderer 13, browser 0.5), energy 19.4, scale 0.73 ratio 1.5, visible, audio running ([05](05-power-menu-open.jpg)) |
| 7 | The bag open over the town | ok | bag-open: 58.5 frames/s (rAF 106.7/s), GPU 92.4 %, Chrome CPU 21 % (gpu 7.2, renderer 12.7, browser 0.5), energy 22, scale 0.73 ratio 1.5, visible, audio running ([06](06-power-bag-open.jpg)) |
| 8 | A fight in the spill basin | ok | fight: 55.3 frames/s (rAF 1839.5/s), GPU 99.1 %, Chrome CPU 215 % (gpu 144.4, renderer 69, browser 0.9), energy 215.1, scale 0.66 ratio 1.25, visible, audio running ([07](07-power-fight.jpg)) |
| 9 | The tab hidden behind another tab | ok | hidden: 0 frames/s (rAF 6282.3/s), GPU 0 %, Chrome CPU 82.3 % (gpu 46.2, renderer 35.9, browser 0.1), energy 82.6, scale 0.66 ratio 1.25, hidden, audio suspended |

## Notes

- signin: 30 frames/s (rAF 76.6/s), GPU 71.6 %, Chrome CPU 11 % (gpu 6, renderer 4.3, browser 0.7), energy 11.9, scale 0.8 ratio 1.5, visible, audio -
heroes: 30 frames/s (rAF 77.1/s), GPU 92.7 %, Chrome CPU 25.6 % (gpu 6.2, renderer 18.2, browser 0.6), energy 27.2, scale 0.8 ratio 1.5, visible, audio running
town-idle: 48.9 frames/s (rAF 91.7/s), GPU 100 %, Chrome CPU 99.3 % (gpu 90, renderer 8.6, browser 0.3), energy 99.4, scale 0.85 ratio 1.75, visible, audio running
town-walk: 56.2 frames/s (rAF 92.9/s), GPU 100 %, Chrome CPU 112.4 % (gpu 102.2, renderer 9.5, browser 0.3), energy 112.4, scale 0.73 ratio 1.5, visible, audio running
map-open: 30 frames/s (rAF 170.9/s), GPU 75.2 %, Chrome CPU 21.4 % (gpu 7.3, renderer 12.9, browser 0.4), energy 22.2, scale 0.73 ratio 1.5, visible, audio running
menu-open: 30 frames/s (rAF 76.7/s), GPU 73.3 %, Chrome CPU 18.7 % (gpu 4.5, renderer 13, browser 0.5), energy 19.4, scale 0.73 ratio 1.5, visible, audio running
bag-open: 58.5 frames/s (rAF 106.7/s), GPU 92.4 %, Chrome CPU 21 % (gpu 7.2, renderer 12.7, browser 0.5), energy 22, scale 0.73 ratio 1.5, visible, audio running
fight: 55.3 frames/s (rAF 1839.5/s), GPU 99.1 %, Chrome CPU 215 % (gpu 144.4, renderer 69, browser 0.9), energy 215.1, scale 0.66 ratio 1.25, visible, audio running
hidden: 0 frames/s (rAF 6282.3/s), GPU 0 %, Chrome CPU 82.3 % (gpu 46.2, renderer 35.9, browser 0.1), energy 82.6, scale 0.66 ratio 1.25, hidden, audio suspended

## Screenshots

![01-visitor-signin.jpg](01-visitor-signin.jpg)

![02-power-heroes.jpg](02-power-heroes.jpg)

![03-power-town-idle.jpg](03-power-town-idle.jpg)

![04-power-map-open.jpg](04-power-map-open.jpg)

![05-power-menu-open.jpg](05-power-menu-open.jpg)

![06-power-bag-open.jpg](06-power-bag-open.jpg)

![07-power-fight.jpg](07-power-fight.jpg)


Ports: web 58967, api 58964, game 58965.

