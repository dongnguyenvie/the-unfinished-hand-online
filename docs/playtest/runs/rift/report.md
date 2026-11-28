# e2e flow `rift`: passed

A level 60 hero at world tier 3 opens a rift with a keystone, fights inside and leaves.

Run 2026-11-28T21:15:30.216Z, 43 s, by `pnpm e2e rift` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Level 60 hero at world tier 3 (preset lvl60-tier3), in hearthmere | ok | zone ow:0:0, tier 1, tier open 3 ([01](01-aria-town.jpg)) |
| 2 | Open the rift panel at the statue and open a rift with the keystone | ok | zone rf:0:0:3:3209283255, rift level 3, 0 s left ([02](02-aria-panel.jpg) [03](03-aria-inside.jpg)) |
| 3 | Kill a monster inside the rift | ok | monster in slot 128 died; rift 2% ([04](04-aria-killed.jpg)) |
| 4 | Leave the rift | ok | back in ow:0:0 ([05](05-aria-outside.jpg)) |

## Screenshots

![01-aria-town.jpg](01-aria-town.jpg)

![02-aria-panel.jpg](02-aria-panel.jpg)

![03-aria-inside.jpg](03-aria-inside.jpg)

![04-aria-killed.jpg](04-aria-killed.jpg)

![05-aria-outside.jpg](05-aria-outside.jpg)


Ports: web 49924, api 49921, game 49922.

