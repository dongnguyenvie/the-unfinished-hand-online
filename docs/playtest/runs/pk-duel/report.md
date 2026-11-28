# e2e flow `pk-duel`: passed

Two geared accounts duel: challenge, accept, countdown, fight, the duel ends.

Run 2026-11-28T22:03:29.278Z, 30 s, by `pnpm e2e pk-duel` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Two accounts at level 30 with gear; the debug kit sends both to larkmeadow (hearthmere is a safe zone) | ok | Ariahxzkf sees Brynhxzkf ([01](01-aria-arena.jpg)) |
| 2 | A challenges B to a duel; B sees the offer and accepts; the countdown runs | ok | phase 2 on both sides ([02](02-bryn-offer.jpg) [03](03-aria-countdown.jpg)) |
| 3 | Both fight with the hotbar until the duel ends | ok | ended after 18 s; lowest hp A 51, B 634; now 3 and 513 ([04](04-aria-fight.jpg) [05](05-aria-after.jpg) [06](06-bryn-after.jpg)) |

## Screenshots

![01-aria-arena.jpg](01-aria-arena.jpg)

![02-bryn-offer.jpg](02-bryn-offer.jpg)

![03-aria-countdown.jpg](03-aria-countdown.jpg)

![04-aria-fight.jpg](04-aria-fight.jpg)

![05-aria-after.jpg](05-aria-after.jpg)

![06-bryn-after.jpg](06-bryn-after.jpg)


Ports: web 50004, api 50001, game 50002.

