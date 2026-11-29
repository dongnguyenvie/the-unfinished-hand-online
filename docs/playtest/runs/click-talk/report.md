# e2e flow `click-talk`: passed

A click on Bram and on the stash keeper Pell from 10+ units walks up and opens the talk, with no E.

Run 2026-11-29T19:21:06.917Z, 23 s, by `pnpm e2e click-talk` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A new warden in Vietnamese in Hearthmere | ok | in the square |
| 2 | Click Bram from afar: the hero walks up and the talk opens without E | ok | clicked from 11.4, talk opened at 3.3 ([01](01-aria-bram-clicked.jpg) [02](02-aria-bram-talk.jpg)) |
| 3 | Click Pell from afar: the hero walks up and the talk opens without E | ok | clicked from 11.4, talk opened at 3.3 ([03](03-aria-pell-clicked.jpg) [04](04-aria-pell-talk.jpg)) |

## Screenshots

![01-aria-bram-clicked.jpg](01-aria-bram-clicked.jpg)

![02-aria-bram-talk.jpg](02-aria-bram-talk.jpg)

![03-aria-pell-clicked.jpg](03-aria-pell-clicked.jpg)

![04-aria-pell-talk.jpg](04-aria-pell-talk.jpg)


Ports: web 63963, api 63960, game 63961.

