# e2e flow `power`: passed

What each screen costs: frames drawn, GPU busy, Chrome CPU and energy impact, idle to fighting.

Run 2026-11-29T16:36:48.694Z, 171 s, by `pnpm e2e power` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | The sign-in card | ok | signin: 30 frames/s (rAF 60/s), GPU 76.6 % 2.3 W 899 MHz, Chrome CPU 7.7 % (gpu 4.2, renderer 3, browser 0.5), energy 7.7, scale 0.8 ratio 1.5, held 0 %, visible, audio - ([01](01-visitor-signin.jpg)) |
| 2 | The hero list with the live hero preview | ok | heroes: 30 frames/s (rAF 60/s), GPU 70.9 % 2.9 W 1132 MHz, Chrome CPU 15.7 % (gpu 3.3, renderer 11.4, browser 0.5), energy 15.7, scale 0.8 ratio 1.5, held 100 %, visible, audio running ([02](02-power-heroes.jpg)) |
| 3 | Standing still in hearthmere | ok | town-idle: 60 frames/s (rAF 60/s), GPU 66.9 % 1 W 616 MHz, Chrome CPU 15.9 % (gpu 4.8, renderer 10.3, browser 0.3), energy 15.9, scale 0.68 ratio 1.25, held 100 %, visible, audio running ([03](03-power-town-idle.jpg)) |
| 4 | Walking about the town | ok | town-walk: 60 frames/s (rAF 60/s), GPU 93.6 % 7.5 W 1362 MHz, Chrome CPU 17.9 % (gpu 5, renderer 12, browser 0.3), energy 17.9, scale 0.68 ratio 1.25, held 0 %, visible, audio running |
| 5 | The map open over the town | ok | map-open: 30 frames/s (rAF 120/s), GPU 48.7 % 0.6 W 609 MHz, Chrome CPU 17.8 % (gpu 5.6, renderer 11.3, browser 0.3), energy 17.8, scale 0.68 ratio 1.25, held 100 %, visible, audio running ([04](04-power-map-open.jpg)) |
| 6 | The menu open over the town | ok | menu-open: 30.1 frames/s (rAF 60.1/s), GPU 38 % 0.5 W 666 MHz, Chrome CPU 12.5 % (gpu 2.8, renderer 9, browser 0.2), energy 12.5, scale 0.68 ratio 1.25, held 100 %, visible, audio running ([05](05-power-menu-open.jpg)) |
| 7 | The bag open over the town | ok | bag-open: 60 frames/s (rAF 60/s), GPU 67.5 % 1.1 W 657 MHz, Chrome CPU 15.8 % (gpu 4.7, renderer 10.2, browser 0.4), energy 15.8, scale 0.68 ratio 1.25, held 100 %, visible, audio running ([06](06-power-bag-open.jpg)) |
| 8 | A fight in the spill basin | ok | fight: 60 frames/s (rAF 60/s), GPU 97 % 9.4 W 1397 MHz, Chrome CPU 31.8 % (gpu 11.6, renderer 18.7, browser 0.8), energy 31.8, scale 0.83 ratio 1.75, held 22 %, visible, audio running ([07](07-power-fight.jpg)) |
| 9 | The tab hidden behind another tab | ok | hidden: 0 frames/s (rAF 60/s), GPU 0 % 0 W 444 MHz, Chrome CPU 2.4 % (gpu 0.6, renderer 1.7, browser 0.1), energy 2.4, scale 0.83 ratio 1.75, held 0 %, hidden, audio suspended |

## Notes

- signin: 30 frames/s (rAF 60/s), GPU 76.6 % 2.3 W 899 MHz, Chrome CPU 7.7 % (gpu 4.2, renderer 3, browser 0.5), energy 7.7, scale 0.8 ratio 1.5, held 0 %, visible, audio -
heroes: 30 frames/s (rAF 60/s), GPU 70.9 % 2.9 W 1132 MHz, Chrome CPU 15.7 % (gpu 3.3, renderer 11.4, browser 0.5), energy 15.7, scale 0.8 ratio 1.5, held 100 %, visible, audio running
town-idle: 60 frames/s (rAF 60/s), GPU 66.9 % 1 W 616 MHz, Chrome CPU 15.9 % (gpu 4.8, renderer 10.3, browser 0.3), energy 15.9, scale 0.68 ratio 1.25, held 100 %, visible, audio running
town-walk: 60 frames/s (rAF 60/s), GPU 93.6 % 7.5 W 1362 MHz, Chrome CPU 17.9 % (gpu 5, renderer 12, browser 0.3), energy 17.9, scale 0.68 ratio 1.25, held 0 %, visible, audio running
map-open: 30 frames/s (rAF 120/s), GPU 48.7 % 0.6 W 609 MHz, Chrome CPU 17.8 % (gpu 5.6, renderer 11.3, browser 0.3), energy 17.8, scale 0.68 ratio 1.25, held 100 %, visible, audio running
menu-open: 30.1 frames/s (rAF 60.1/s), GPU 38 % 0.5 W 666 MHz, Chrome CPU 12.5 % (gpu 2.8, renderer 9, browser 0.2), energy 12.5, scale 0.68 ratio 1.25, held 100 %, visible, audio running
bag-open: 60 frames/s (rAF 60/s), GPU 67.5 % 1.1 W 657 MHz, Chrome CPU 15.8 % (gpu 4.7, renderer 10.2, browser 0.4), energy 15.8, scale 0.68 ratio 1.25, held 100 %, visible, audio running
fight: 60 frames/s (rAF 60/s), GPU 97 % 9.4 W 1397 MHz, Chrome CPU 31.8 % (gpu 11.6, renderer 18.7, browser 0.8), energy 31.8, scale 0.83 ratio 1.75, held 22 %, visible, audio running
hidden: 0 frames/s (rAF 60/s), GPU 0 % 0 W 444 MHz, Chrome CPU 2.4 % (gpu 0.6, renderer 1.7, browser 0.1), energy 2.4, scale 0.83 ratio 1.75, held 0 %, hidden, audio suspended

## Screenshots

![01-visitor-signin.jpg](01-visitor-signin.jpg)

![02-power-heroes.jpg](02-power-heroes.jpg)

![03-power-town-idle.jpg](03-power-town-idle.jpg)

![04-power-map-open.jpg](04-power-map-open.jpg)

![05-power-menu-open.jpg](05-power-menu-open.jpg)

![06-power-bag-open.jpg](06-power-bag-open.jpg)

![07-power-fight.jpg](07-power-fight.jpg)


Ports: web 51430, api 51427, game 51428.

