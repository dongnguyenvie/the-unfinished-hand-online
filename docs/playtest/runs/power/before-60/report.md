# e2e flow `power`: passed

What each screen costs: frames drawn, GPU busy, Chrome CPU and energy impact, idle to fighting.

Run 2026-11-29T11:19:46.054Z, 176 s, by `pnpm e2e power` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | The sign-in card | ok | signin: 59.4 frames/s (rAF 59.4/s), GPU 98.7 %, Chrome CPU 15.6 % (gpu 9.8, renderer 5.7, browser 0.1), energy 18.2, scale 0.9 ratio 1.75, visible, audio - ([01](01-visitor-signin.jpg)) |
| 2 | The hero list with the live hero preview | ok | heroes: 35.6 frames/s (rAF 35.6/s), GPU 100 %, Chrome CPU 24 % (gpu 6.8, renderer 16.1, browser 0.7), energy 28.8, scale 0.8 ratio 1.5, visible, audio running ([02](02-power-heroes.jpg)) |
| 3 | Standing still in hearthmere | ok | town-idle: 59.4 frames/s (rAF 59.4/s), GPU 97.8 %, Chrome CPU 23.4 % (gpu 8.1, renderer 14.1, browser 0.5), energy 24.3, scale 0.8 ratio 1.5, visible, audio running ([03](03-power-town-idle.jpg)) |
| 4 | Walking about the town | ok | town-walk: 57.1 frames/s (rAF 57.1/s), GPU 99.9 %, Chrome CPU 21.5 % (gpu 7.3, renderer 13.2, browser 0.4), energy 22, scale 0.8 ratio 1.5, visible, audio running |
| 5 | The map open over the town | ok | map-open: 52.8 frames/s (rAF 105.6/s), GPU 100 %, Chrome CPU 24.4 % (gpu 10.7, renderer 12.8, browser 0.4), energy 25, scale 0.8 ratio 1.5, visible, audio running ([04](04-power-map-open.jpg)) |
| 6 | The menu open over the town | ok | menu-open: 56.2 frames/s (rAF 56.2/s), GPU 100 %, Chrome CPU 19.7 % (gpu 7.3, renderer 11.4, browser 0.4), energy 20.4, scale 0.8 ratio 1.5, visible, audio running ([05](05-power-menu-open.jpg)) |
| 7 | The bag open over the town | ok | bag-open: 54.3 frames/s (rAF 54.3/s), GPU 100 %, Chrome CPU 19 % (gpu 7.1, renderer 11, browser 0.4), energy 19.8, scale 0.8 ratio 1.5, visible, audio running ([06](06-power-bag-open.jpg)) |
| 8 | A fight in the spill basin | ok | fight: 59.4 frames/s (rAF 59.4/s), GPU 94.6 %, Chrome CPU 38.2 % (gpu 14.8, renderer 21.6, browser 0.9), energy 38.8, scale 0.8 ratio 1.5, visible, audio running ([07](07-power-fight.jpg)) |
| 9 | The tab hidden behind another tab | ok | hidden: 59.7 frames/s (rAF 59.7/s), GPU 92.9 %, Chrome CPU 19.9 % (gpu 8, renderer 11.1, browser 0.3), energy 20.4, scale 0.8 ratio 1.5, hidden, audio running |

## Notes

- signin: 59.4 frames/s (rAF 59.4/s), GPU 98.7 %, Chrome CPU 15.6 % (gpu 9.8, renderer 5.7, browser 0.1), energy 18.2, scale 0.9 ratio 1.75, visible, audio -
heroes: 35.6 frames/s (rAF 35.6/s), GPU 100 %, Chrome CPU 24 % (gpu 6.8, renderer 16.1, browser 0.7), energy 28.8, scale 0.8 ratio 1.5, visible, audio running
town-idle: 59.4 frames/s (rAF 59.4/s), GPU 97.8 %, Chrome CPU 23.4 % (gpu 8.1, renderer 14.1, browser 0.5), energy 24.3, scale 0.8 ratio 1.5, visible, audio running
town-walk: 57.1 frames/s (rAF 57.1/s), GPU 99.9 %, Chrome CPU 21.5 % (gpu 7.3, renderer 13.2, browser 0.4), energy 22, scale 0.8 ratio 1.5, visible, audio running
map-open: 52.8 frames/s (rAF 105.6/s), GPU 100 %, Chrome CPU 24.4 % (gpu 10.7, renderer 12.8, browser 0.4), energy 25, scale 0.8 ratio 1.5, visible, audio running
menu-open: 56.2 frames/s (rAF 56.2/s), GPU 100 %, Chrome CPU 19.7 % (gpu 7.3, renderer 11.4, browser 0.4), energy 20.4, scale 0.8 ratio 1.5, visible, audio running
bag-open: 54.3 frames/s (rAF 54.3/s), GPU 100 %, Chrome CPU 19 % (gpu 7.1, renderer 11, browser 0.4), energy 19.8, scale 0.8 ratio 1.5, visible, audio running
fight: 59.4 frames/s (rAF 59.4/s), GPU 94.6 %, Chrome CPU 38.2 % (gpu 14.8, renderer 21.6, browser 0.9), energy 38.8, scale 0.8 ratio 1.5, visible, audio running
hidden: 59.7 frames/s (rAF 59.7/s), GPU 92.9 %, Chrome CPU 19.9 % (gpu 8, renderer 11.1, browser 0.3), energy 20.4, scale 0.8 ratio 1.5, hidden, audio running

## Screenshots

![01-visitor-signin.jpg](01-visitor-signin.jpg)

![02-power-heroes.jpg](02-power-heroes.jpg)

![03-power-town-idle.jpg](03-power-town-idle.jpg)

![04-power-map-open.jpg](04-power-map-open.jpg)

![05-power-menu-open.jpg](05-power-menu-open.jpg)

![06-power-bag-open.jpg](06-power-bag-open.jpg)

![07-power-fight.jpg](07-power-fight.jpg)


Ports: web 52811, api 52808, game 52809.

