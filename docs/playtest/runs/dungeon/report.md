# e2e flow `dungeon`: passed

A level 30 hero enters a dungeon, kills a monster in it and walks out.

Run 2026-11-28T21:14:49.010Z, 15 s, by `pnpm e2e dungeon` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Level 30 hero with gear, sent to hoarwood by the debug kit | ok | zone ow:2:-1 ([01](01-aria-hoarwood.jpg)) |
| 2 | The debug kit opens the dungeon behind the nearest door; the hero arrives in a dungeon zone | ok | zone ow:2:-1 to dg:2:-1:1:1 ([02](02-aria-inside.jpg)) |
| 3 | Spawn a sproutling beside the hero and kill it with the hotbar | ok | monster (slot 128) died ([03](03-aria-killed.jpg)) |
| 4 | Leave by the exit; the hero is back in the overworld | ok | back in ow:2:-1 ([04](04-aria-outside.jpg)) |

## Screenshots

![01-aria-hoarwood.jpg](01-aria-hoarwood.jpg)

![02-aria-inside.jpg](02-aria-inside.jpg)

![03-aria-killed.jpg](03-aria-killed.jpg)

![04-aria-outside.jpg](04-aria-outside.jpg)


Ports: web 49686, api 49683, game 49684.

