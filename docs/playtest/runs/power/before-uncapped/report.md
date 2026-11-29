# e2e flow `power`: passed

What each screen costs: frames drawn, GPU busy, Chrome CPU and energy impact, idle to fighting.

Run 2026-11-29T11:22:49.759Z, 219 s, by `pnpm e2e power` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | The sign-in card | ok | signin: 43.8 frames/s (rAF 43.8/s), GPU 99.9 %, Chrome CPU 66.1 % (gpu 64.3, renderer 1.7, browser 0.1), energy 68.8, scale 0.9 ratio 1.75, visible, audio - ([01](01-visitor-signin.jpg)) |
| 2 | The hero list with the live hero preview | ok | heroes: 29.6 frames/s (rAF 29.6/s), GPU 100 %, Chrome CPU 66.6 % (gpu 54.9, renderer 11.1, browser 0.3), energy 69.2, scale 0.8 ratio 1.5, visible, audio running ([02](02-power-heroes.jpg)) |
| 3 | Standing still in hearthmere | ok | town-idle: 66.8 frames/s (rAF 66.8/s), GPU 100 %, Chrome CPU 103.2 % (gpu 93.6, renderer 9, browser 0.3), energy 103.3, scale 0.8 ratio 1.5, visible, audio running ([03](03-power-town-idle.jpg)) |
| 4 | Walking about the town | ok | town-walk: 61.2 frames/s (rAF 61.2/s), GPU 100 %, Chrome CPU 88.3 % (gpu 77.4, renderer 10.1, browser 0.3), energy 88.4, scale 0.8 ratio 1.5, visible, audio running |
| 5 | The map open over the town | ok | map-open: 54.3 frames/s (rAF 108.7/s), GPU 100 %, Chrome CPU 116.2 % (gpu 104.2, renderer 11.2, browser 0.4), energy 116.2, scale 0.73 ratio 1.5, visible, audio running ([04](04-power-map-open.jpg)) |
| 6 | The menu open over the town | ok | menu-open: 52.5 frames/s (rAF 52.5/s), GPU 100 %, Chrome CPU 111.9 % (gpu 102.7, renderer 8.6, browser 0.3), energy 111.9, scale 0.73 ratio 1.5, visible, audio running ([05](05-power-menu-open.jpg)) |
| 7 | The bag open over the town | ok | bag-open: 45.4 frames/s (rAF 45.4/s), GPU 100 %, Chrome CPU 93.3 % (gpu 83.7, renderer 9, browser 0.3), energy 93.4, scale 0.66 ratio 1.25, visible, audio running ([06](06-power-bag-open.jpg)) |
| 8 | A fight in the spill basin | ok | fight: 54.4 frames/s (rAF 54.4/s), GPU 100 %, Chrome CPU 129.5 % (gpu 92.5, renderer 35.6, browser 0.8), energy 129.5, scale 0.74 ratio 1.5, visible, audio running ([07](07-power-fight.jpg)) |
| 9 | The tab hidden behind another tab | ok | hidden: 54.3 frames/s (rAF 54.3/s), GPU 100 %, Chrome CPU 110.9 % (gpu 102.5, renderer 8, browser 0.1), energy 110.9, scale 0.74 ratio 1.5, hidden, audio running |

## Notes

- signin: 43.8 frames/s (rAF 43.8/s), GPU 99.9 %, Chrome CPU 66.1 % (gpu 64.3, renderer 1.7, browser 0.1), energy 68.8, scale 0.9 ratio 1.75, visible, audio -
heroes: 29.6 frames/s (rAF 29.6/s), GPU 100 %, Chrome CPU 66.6 % (gpu 54.9, renderer 11.1, browser 0.3), energy 69.2, scale 0.8 ratio 1.5, visible, audio running
town-idle: 66.8 frames/s (rAF 66.8/s), GPU 100 %, Chrome CPU 103.2 % (gpu 93.6, renderer 9, browser 0.3), energy 103.3, scale 0.8 ratio 1.5, visible, audio running
town-walk: 61.2 frames/s (rAF 61.2/s), GPU 100 %, Chrome CPU 88.3 % (gpu 77.4, renderer 10.1, browser 0.3), energy 88.4, scale 0.8 ratio 1.5, visible, audio running
map-open: 54.3 frames/s (rAF 108.7/s), GPU 100 %, Chrome CPU 116.2 % (gpu 104.2, renderer 11.2, browser 0.4), energy 116.2, scale 0.73 ratio 1.5, visible, audio running
menu-open: 52.5 frames/s (rAF 52.5/s), GPU 100 %, Chrome CPU 111.9 % (gpu 102.7, renderer 8.6, browser 0.3), energy 111.9, scale 0.73 ratio 1.5, visible, audio running
bag-open: 45.4 frames/s (rAF 45.4/s), GPU 100 %, Chrome CPU 93.3 % (gpu 83.7, renderer 9, browser 0.3), energy 93.4, scale 0.66 ratio 1.25, visible, audio running
fight: 54.4 frames/s (rAF 54.4/s), GPU 100 %, Chrome CPU 129.5 % (gpu 92.5, renderer 35.6, browser 0.8), energy 129.5, scale 0.74 ratio 1.5, visible, audio running
hidden: 54.3 frames/s (rAF 54.3/s), GPU 100 %, Chrome CPU 110.9 % (gpu 102.5, renderer 8, browser 0.1), energy 110.9, scale 0.74 ratio 1.5, hidden, audio running

## Screenshots

![01-visitor-signin.jpg](01-visitor-signin.jpg)

![02-power-heroes.jpg](02-power-heroes.jpg)

![03-power-town-idle.jpg](03-power-town-idle.jpg)

![04-power-map-open.jpg](04-power-map-open.jpg)

![05-power-menu-open.jpg](05-power-menu-open.jpg)

![06-power-bag-open.jpg](06-power-bag-open.jpg)

![07-power-fight.jpg](07-power-fight.jpg)


Ports: web 53294, api 53291, game 53292.

