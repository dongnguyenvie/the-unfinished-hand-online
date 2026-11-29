# e2e flow `power`: passed

What each screen costs: frames drawn, GPU busy, Chrome CPU and energy impact, idle to fighting.

Run 2026-11-29T16:10:14.095Z, 171 s, by `pnpm e2e power` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | The sign-in card | ok | signin: 30 frames/s (rAF 60/s), GPU 67.8 % 2.7 W 1095 MHz, Chrome CPU 7.3 % (gpu 4, renderer 2.8, browser 0.5), energy 7.3, scale 0.8 ratio 1.5, held 0 %, visible, audio - ([01](01-visitor-signin.jpg)) |
| 2 | The hero list with the live hero preview | ok | heroes: 30 frames/s (rAF 60/s), GPU 69.2 % 3 W 1157 MHz, Chrome CPU 18.9 % (gpu 4.6, renderer 13.2, browser 0.6), energy 18.9, scale 0.8 ratio 1.5, held 100 %, visible, audio running ([02](02-power-heroes.jpg)) |
| 3 | Standing still in hearthmere | ok | town-idle: 60 frames/s (rAF 60/s), GPU 69.7 % 1.3 W 676 MHz, Chrome CPU 21.1 % (gpu 6.9, renderer 13.1, browser 0.4), energy 21.1, scale 0.8 ratio 1.5, held 100 %, visible, audio running ([03](03-power-town-idle.jpg)) |
| 4 | Walking about the town | ok | town-walk: 58.5 frames/s (rAF 58.5/s), GPU 99.1 % 9.3 W 1398 MHz, Chrome CPU 19.6 % (gpu 6.4, renderer 12.4, browser 0.3), energy 19.6, scale 0.73 ratio 1.5, held 0 %, visible, audio running |
| 5 | The map open over the town | ok | map-open: 30 frames/s (rAF 120/s), GPU 49.8 % 0.7 W 627 MHz, Chrome CPU 20.1 % (gpu 6.5, renderer 12.6, browser 0.4), energy 20.1, scale 0.73 ratio 1.5, held 100 %, visible, audio running ([04](04-power-map-open.jpg)) |
| 6 | The menu open over the town | ok | menu-open: 30.1 frames/s (rAF 60.1/s), GPU 45.1 % 0.6 W 657 MHz, Chrome CPU 14.9 % (gpu 3.5, renderer 10.5, browser 0.3), energy 14.9, scale 0.73 ratio 1.5, held 100 %, visible, audio running ([05](05-power-menu-open.jpg)) |
| 7 | The bag open over the town | ok | bag-open: 60 frames/s (rAF 60/s), GPU 69.1 % 1.2 W 675 MHz, Chrome CPU 17.7 % (gpu 5.5, renderer 11.1, browser 0.4), energy 17.7, scale 0.73 ratio 1.5, held 100 %, visible, audio running ([06](06-power-bag-open.jpg)) |
| 8 | A fight in the spill basin | ok | fight: 57 frames/s (rAF 57/s), GPU 99.9 % 10.1 W 1398 MHz, Chrome CPU 33 % (gpu 12.9, renderer 18.7, browser 0.8), energy 33, scale 0.76 ratio 1.5, held 0 %, visible, audio running ([07](07-power-fight.jpg)) |
| 9 | The tab hidden behind another tab | ok | hidden: 0 frames/s (rAF 60/s), GPU 0 % 0 W 444 MHz, Chrome CPU 2.5 % (gpu 0.9, renderer 1.5, browser 0.1), energy 2.5, scale 0.76 ratio 1.5, held 0 %, hidden, audio suspended |

## Notes

- signin: 30 frames/s (rAF 60/s), GPU 67.8 % 2.7 W 1095 MHz, Chrome CPU 7.3 % (gpu 4, renderer 2.8, browser 0.5), energy 7.3, scale 0.8 ratio 1.5, held 0 %, visible, audio -
heroes: 30 frames/s (rAF 60/s), GPU 69.2 % 3 W 1157 MHz, Chrome CPU 18.9 % (gpu 4.6, renderer 13.2, browser 0.6), energy 18.9, scale 0.8 ratio 1.5, held 100 %, visible, audio running
town-idle: 60 frames/s (rAF 60/s), GPU 69.7 % 1.3 W 676 MHz, Chrome CPU 21.1 % (gpu 6.9, renderer 13.1, browser 0.4), energy 21.1, scale 0.8 ratio 1.5, held 100 %, visible, audio running
town-walk: 58.5 frames/s (rAF 58.5/s), GPU 99.1 % 9.3 W 1398 MHz, Chrome CPU 19.6 % (gpu 6.4, renderer 12.4, browser 0.3), energy 19.6, scale 0.73 ratio 1.5, held 0 %, visible, audio running
map-open: 30 frames/s (rAF 120/s), GPU 49.8 % 0.7 W 627 MHz, Chrome CPU 20.1 % (gpu 6.5, renderer 12.6, browser 0.4), energy 20.1, scale 0.73 ratio 1.5, held 100 %, visible, audio running
menu-open: 30.1 frames/s (rAF 60.1/s), GPU 45.1 % 0.6 W 657 MHz, Chrome CPU 14.9 % (gpu 3.5, renderer 10.5, browser 0.3), energy 14.9, scale 0.73 ratio 1.5, held 100 %, visible, audio running
bag-open: 60 frames/s (rAF 60/s), GPU 69.1 % 1.2 W 675 MHz, Chrome CPU 17.7 % (gpu 5.5, renderer 11.1, browser 0.4), energy 17.7, scale 0.73 ratio 1.5, held 100 %, visible, audio running
fight: 57 frames/s (rAF 57/s), GPU 99.9 % 10.1 W 1398 MHz, Chrome CPU 33 % (gpu 12.9, renderer 18.7, browser 0.8), energy 33, scale 0.76 ratio 1.5, held 0 %, visible, audio running
hidden: 0 frames/s (rAF 60/s), GPU 0 % 0 W 444 MHz, Chrome CPU 2.5 % (gpu 0.9, renderer 1.5, browser 0.1), energy 2.5, scale 0.76 ratio 1.5, held 0 %, hidden, audio suspended

## Screenshots

![01-visitor-signin.jpg](01-visitor-signin.jpg)

![02-power-heroes.jpg](02-power-heroes.jpg)

![03-power-town-idle.jpg](03-power-town-idle.jpg)

![04-power-map-open.jpg](04-power-map-open.jpg)

![05-power-menu-open.jpg](05-power-menu-open.jpg)

![06-power-bag-open.jpg](06-power-bag-open.jpg)

![07-power-fight.jpg](07-power-fight.jpg)


Ports: web 63640, api 63637, game 63638.

