# e2e flow `power`: passed

What each screen costs: frames drawn, GPU busy, Chrome CPU and energy impact, idle to fighting.

Run 2026-11-29T12:07:30.047Z, 172 s, by `pnpm e2e power` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | The sign-in card | ok | signin: 30 frames/s (rAF 60/s), GPU 75.1 %, Chrome CPU 11.1 % (gpu 6.1, renderer 4.2, browser 0.8), energy 12.2, scale 0.8 ratio 1.5, visible, audio - ([01](01-visitor-signin.jpg)) |
| 2 | The hero list with the live hero preview | ok | heroes: 30 frames/s (rAF 60/s), GPU 91.1 %, Chrome CPU 24.8 % (gpu 5.9, renderer 17.8, browser 0.6), energy 25.8, scale 0.8 ratio 1.5, visible, audio running ([02](02-power-heroes.jpg)) |
| 3 | Standing still in hearthmere | ok | town-idle: 60.1 frames/s (rAF 60.1/s), GPU 67.8 %, Chrome CPU 22.2 % (gpu 7.1, renderer 14, browser 0.4), energy 23.1, scale 0.55 ratio 1, visible, audio running ([03](03-power-town-idle.jpg)) |
| 4 | Walking about the town | ok | town-walk: 59.9 frames/s (rAF 59.9/s), GPU 68.3 %, Chrome CPU 22.5 % (gpu 7.3, renderer 14.1, browser 0.4), energy 23.1, scale 0.55 ratio 1, visible, audio running |
| 5 | The map open over the town | ok | map-open: 30.1 frames/s (rAF 120.1/s), GPU 69.2 %, Chrome CPU 23 % (gpu 8.2, renderer 13.7, browser 0.4), energy 23.8, scale 0.55 ratio 1, visible, audio running ([04](04-power-map-open.jpg)) |
| 6 | The menu open over the town | ok | menu-open: 30 frames/s (rAF 60/s), GPU 67.6 %, Chrome CPU 18.7 % (gpu 4.8, renderer 12.9, browser 0.3), energy 19.2, scale 0.55 ratio 1, visible, audio running ([05](05-power-menu-open.jpg)) |
| 7 | The bag open over the town | ok | bag-open: 60.1 frames/s (rAF 60.1/s), GPU 70.3 %, Chrome CPU 21.1 % (gpu 7.1, renderer 12.8, browser 0.4), energy 21.7, scale 0.55 ratio 1, visible, audio running ([06](06-power-bag-open.jpg)) |
| 8 | A fight in the spill basin | ok | fight: 60 frames/s (rAF 60/s), GPU 70 %, Chrome CPU 30 % (gpu 10.9, renderer 17.6, browser 0.8), energy 30.9, scale 0.55 ratio 1, visible, audio running ([07](07-power-fight.jpg)) |
| 9 | The tab hidden behind another tab | ok | hidden: 0 frames/s (rAF 60/s), GPU 0 %, Chrome CPU 2.7 % (gpu 0.9, renderer 1.6, browser 0.1), energy 3.2, scale 0.55 ratio 1, hidden, audio suspended |

## Notes

- signin: 30 frames/s (rAF 60/s), GPU 75.1 %, Chrome CPU 11.1 % (gpu 6.1, renderer 4.2, browser 0.8), energy 12.2, scale 0.8 ratio 1.5, visible, audio -
heroes: 30 frames/s (rAF 60/s), GPU 91.1 %, Chrome CPU 24.8 % (gpu 5.9, renderer 17.8, browser 0.6), energy 25.8, scale 0.8 ratio 1.5, visible, audio running
town-idle: 60.1 frames/s (rAF 60.1/s), GPU 67.8 %, Chrome CPU 22.2 % (gpu 7.1, renderer 14, browser 0.4), energy 23.1, scale 0.55 ratio 1, visible, audio running
town-walk: 59.9 frames/s (rAF 59.9/s), GPU 68.3 %, Chrome CPU 22.5 % (gpu 7.3, renderer 14.1, browser 0.4), energy 23.1, scale 0.55 ratio 1, visible, audio running
map-open: 30.1 frames/s (rAF 120.1/s), GPU 69.2 %, Chrome CPU 23 % (gpu 8.2, renderer 13.7, browser 0.4), energy 23.8, scale 0.55 ratio 1, visible, audio running
menu-open: 30 frames/s (rAF 60/s), GPU 67.6 %, Chrome CPU 18.7 % (gpu 4.8, renderer 12.9, browser 0.3), energy 19.2, scale 0.55 ratio 1, visible, audio running
bag-open: 60.1 frames/s (rAF 60.1/s), GPU 70.3 %, Chrome CPU 21.1 % (gpu 7.1, renderer 12.8, browser 0.4), energy 21.7, scale 0.55 ratio 1, visible, audio running
fight: 60 frames/s (rAF 60/s), GPU 70 %, Chrome CPU 30 % (gpu 10.9, renderer 17.6, browser 0.8), energy 30.9, scale 0.55 ratio 1, visible, audio running
hidden: 0 frames/s (rAF 60/s), GPU 0 %, Chrome CPU 2.7 % (gpu 0.9, renderer 1.6, browser 0.1), energy 3.2, scale 0.55 ratio 1, hidden, audio suspended

## Screenshots

![01-visitor-signin.jpg](01-visitor-signin.jpg)

![02-power-heroes.jpg](02-power-heroes.jpg)

![03-power-town-idle.jpg](03-power-town-idle.jpg)

![04-power-map-open.jpg](04-power-map-open.jpg)

![05-power-menu-open.jpg](05-power-menu-open.jpg)

![06-power-bag-open.jpg](06-power-bag-open.jpg)

![07-power-fight.jpg](07-power-fight.jpg)


Ports: web 59970, api 59967, game 59968.

