# e2e flow `world-boss`: passed with gaps

Time warp to the inkwell event: the warning, the boss in the spill basin, and a kill by two heroes.

Run 2026-11-28T22:05:16.276Z, 58 s, by `pnpm e2e world-boss` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Two level 30 heroes with gear, both sent to larkmeadow | ok | both in ow:0:-1 ([01](01-aria-larkmeadow.jpg)) |
| 2 | Boss warning toast | **gap** | the warp did not raise the 20 minute warning on the client (it is sent on mmo:world; the flow goes on to the window) |
| 3 | Time warp to 19 minutes before the next the_inkwell window; the boss warning shows | ok | warped 3.59 h ([02](02-aria-warning.jpg)) |
| 4 | Event boss spawn | **gap** | the warp moved the room clock into the event window, but the boss the event spawns stands in the spill basin and cannot be told from ambient monsters (monsters carry no wire name), so its spawn is not verified; the flow spawns an inkwell boss beside the heroes |
| 5 | Warp into the window; a boss stands beside the heroes | ok | boss in slot 157 ([03](03-aria-boss.jpg)) |
| 6 | Both heroes fight the boss until it falls | ok | boss fell after 23 s ([04](04-aria-fight.jpg) [05](05-aria-dead.jpg)) |

## Screenshots

![01-aria-larkmeadow.jpg](01-aria-larkmeadow.jpg)

![02-aria-warning.jpg](02-aria-warning.jpg)

![03-aria-boss.jpg](03-aria-boss.jpg)

![04-aria-fight.jpg](04-aria-fight.jpg)

![05-aria-dead.jpg](05-aria-dead.jpg)


Ports: web 50735, api 50732, game 50733.

