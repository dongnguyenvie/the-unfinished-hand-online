# e2e flow `free-kill`: passed

Free-kill on a real player, one below level 20 and a wanderer; a warded boss; a duel with a wanderer.

Run 2026-12-04T19:06:59.019Z, 152 s, by `pnpm e2e free-kill` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | Three heroes on open ground in Larkmeadow: levels 30, 30 and 19; the first in Free-kill | ok | 22.1 s | levels 30, 30, 19 |
| 2 | A real player of level 30 in Peace: key 1 picks them, both pages show the life going | ok | 8.4 s | Bryn's own life 2264 → 720; Aria's target frame down to 32 % ([01](01-aria-player.jpg) [02](02-bryn-hurt.jpg)) |
| 3 | A level 19 hero: no key picks them, and a click and a blow say why nothing happens | ok | 2.1 s | "Cleontfwr chưa đạt cấp 20 nên đòn của bạn không gây sát thương. Tỉ thí thì cấp nào cũng được." ([03](03-aria-below-20.jpg)) |
| 4 | A wanderer: key 1 hurts and kills it, +2 PK points and nothing else; it comes back | ok | 33.2 s | XoiXeo level 28 fell in 2 s; PK points 0 → 2, its blows back took Aria 1710 → 1608, gold 5000 → 5000, xp 0.0100 → 0.0100 ([04](04-aria-wanderer-hits-back.jpg) [05](05-aria-wanderer.jpg) [06](06-aria-wanderer-fell.jpg)) |
| 5 | A boss: its life goes; one with a ward stands still and the target frame says so | ok | 46.3 s | no ward: life 98.4 % after 4 s; ward: life 100 % after 4 s, shown as warded (plain 98.4 %, plain 97.3 %, plain 97.3 %, plain 97.6 %, plain 97.6 %, plain 98.0 %, warded 100.0 %) ([07](07-aria-boss.jpg) [08](08-aria-boss-warded.jpg)) |
| 6 | Duels: a wanderer asked to one takes it or not; one that does fights | ok | 39.4 s | Phuong Nhi: no, Lan Chi: yes; Lan Chi hit Bryn (2264 → 2240); the duel ended after 4 s, Lan Chi's life down to 0 %, Bryn at 2239 ([09](09-bryn-duel-wanderer.jpg)) |

## Screenshots

![01-aria-player.jpg](01-aria-player.jpg)

![02-bryn-hurt.jpg](02-bryn-hurt.jpg)

![03-aria-below-20.jpg](03-aria-below-20.jpg)

![04-aria-wanderer-hits-back.jpg](04-aria-wanderer-hits-back.jpg)

![05-aria-wanderer.jpg](05-aria-wanderer.jpg)

![06-aria-wanderer-fell.jpg](06-aria-wanderer-fell.jpg)

![07-aria-boss.jpg](07-aria-boss.jpg)

![08-aria-boss-warded.jpg](08-aria-boss-warded.jpg)

![09-bryn-duel-wanderer.jpg](09-bryn-duel-wanderer.jpg)


Ports: web 60554, api 60551, game 60552.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| check generated files | 0.1 s |  |
| stack start-up | 7.4 s |  |
| &nbsp;&nbsp;- browser start | 0.4 s |  |
| &nbsp;&nbsp;- web dev | 0.4 s |  |
| &nbsp;&nbsp;- cargo build | 0.9 s |  |
| &nbsp;&nbsp;- containers | 1.1 s |  |
| &nbsp;&nbsp;- migrate and seed | 3.3 s |  |
| &nbsp;&nbsp;- api start | 2.2 s |  |
| &nbsp;&nbsp;- game start | 2.9 s |  |
| teardown | 0.6 s |  |
| **total** | **159.7 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 26.6 s |  |
| &nbsp;&nbsp;- presets, summed over players | 1.9 s |  |
| flow | 151.6 s |  |
| **total** | **152.1 s** | |

