# e2e flow `transfer`: passed

A hero walks through a road gate into the next zone and back; zone, level, gold and bag carry over.

Run 2026-11-28T22:23:09.194Z, 30 s, by `pnpm e2e transfer` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: an external Postgres and Redis (`E2E_DATABASE_URL`, `E2E_REDIS_URL`), `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 10 hero with some gold and an axe stands inside the east gate of ow:0:0 | ok | zone ow:0:0, 2 items from creation ([01](01-aria-start.jpg)) |
| 2 | East through the gate: the client travels to ow:1:0 | ok | page in ow:1:0; database: saved in ow:0:0, level 10, 1234 gold, 3 items ([02](02-aria-east.jpg)) |
| 3 | West through the gate: the client travels back to ow:0:0 | ok | page in ow:0:0; database: saved in ow:1:0, level 10, 1234 gold, 3 items ([03](03-aria-back.jpg)) |
| 4 | East once more, then a reload: /mmo/enter puts the hero where it was | ok | page in ow:1:0; database: saved in ow:1:0, level 10, 1234 gold, 3 items ([04](04-aria-reloaded.jpg)) |

## Screenshots

![01-aria-start.jpg](01-aria-start.jpg)

![02-aria-east.jpg](02-aria-east.jpg)

![03-aria-back.jpg](03-aria-back.jpg)

![04-aria-reloaded.jpg](04-aria-reloaded.jpg)


Ports: web 55820, api 55817, game 55818.

