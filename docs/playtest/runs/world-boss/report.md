# e2e flow `world-boss`: passed

Time warp to the inkwell event: the warning, the boss in the spill basin, and a kill by two heroes.

Run 2026-11-28T22:20:33.698Z, 29 s, by `pnpm e2e world-boss` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Two level 30 heroes with gear, both sent to larkmeadow | ok | both in ow:0:-1 ([01](01-aria-larkmeadow.jpg)) |
| 2 | Time warp to 20 minutes before the next the_inkwell window; the boss warning shows | ok | warped 3.32 h; both heroes see the 20 minute warning ([02](02-aria-warning.jpg)) |
| 3 | Both heroes go to the spill basin; warp into the window; the event boss rises there | ok | the_inkwell boss in slot 135, rose by the event ([03](03-aria-boss.jpg)) |
| 4 | Both heroes fight the boss until it falls | ok | boss fell after 18 s ([04](04-aria-fight.jpg) [05](05-aria-dead.jpg)) |

## Screenshots

![01-aria-larkmeadow.jpg](01-aria-larkmeadow.jpg)

![02-aria-warning.jpg](02-aria-warning.jpg)

![03-aria-boss.jpg](03-aria-boss.jpg)

![04-aria-fight.jpg](04-aria-fight.jpg)

![05-aria-dead.jpg](05-aria-dead.jpg)


Ports: web 54921, api 54918, game 54919.

