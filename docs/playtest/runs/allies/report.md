# e2e flow `allies`: passed

Linnet and Dunstan follow the hero into the cellar and fight beside them.

Run 2026-11-29T01:46:10.493Z, 82 s, by `pnpm e2e allies` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | The cellar is unlocked and Grisaille sends the hero down | ok | linnet_ally 1.2 away, dunstan 1.1 away ([03](03-aria-companions.jpg)) |
| 2 | At the red stair they fight; the hero casts nothing | ok | kill counter 0 to 3 with no cast by the hero ([04](04-aria-fighting.jpg)) |
| 3 | They follow to the mural | ok | linnet_ally 7.1 away, dunstan 7.1 away ([05](05-aria-mural.jpg)) |
| 4 | Into the Cellar to its end: the mural, then down to the door | ok | done in 18 s ([09](09-aria-done.jpg)) |
| 5 | The Heart of the Cellar, with them; then they are gone | ok | 2 companions at the boss; done in 26 s ([10](10-aria-boss.jpg) [12](12-aria-alone.jpg)) |

## Screenshots

![03-aria-companions.jpg](03-aria-companions.jpg)

![04-aria-fighting.jpg](04-aria-fighting.jpg)

![05-aria-mural.jpg](05-aria-mural.jpg)

![09-aria-done.jpg](09-aria-done.jpg)

![10-aria-boss.jpg](10-aria-boss.jpg)

![12-aria-alone.jpg](12-aria-alone.jpg)


Ports: web 58283, api 58280, game 58281.

