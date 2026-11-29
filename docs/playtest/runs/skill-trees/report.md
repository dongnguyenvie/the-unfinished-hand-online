# e2e flow `skill-trees`: passed

All six classes open their skill tree, learn a skill and see their mastery boards.

Run 2026-11-29T01:44:21.286Z, 27 s, by `pnpm e2e skill-trees` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | warden: skill tree and mastery | ok | 89 nodes, skill points 19 to 18, boards: edge, binding, wellspring, wayfarer, oathbook ([01](01-warden-tree.jpg) [02](02-warden-mastery.jpg)) |
| 2 | emberwright: skill tree and mastery | ok | 89 nodes, skill points 19 to 18, boards: edge, binding, wellspring, wayfarer, burnt_margin ([03](03-emberwright-tree.jpg) [04](04-emberwright-mastery.jpg)) |
| 3 | strider: skill tree and mastery | ok | 88 nodes, skill points 19 to 18, boards: edge, binding, wellspring, wayfarer, trailbook ([05](05-strider-tree.jpg) [06](06-strider-mastery.jpg)) |
| 4 | Cyborg: refused as the game ships it, then opened by the debug kit | ok | UNKNOWN_CLASS before the unlock |
| 5 | cyborg: skill tree and mastery | ok | 86 nodes, skill points 98 to 97, boards: edge, binding, wellspring, wayfarer ([07](07-cyborg-tree.jpg) [08](08-cyborg-mastery.jpg)) |
| 6 | tamer: skill tree and mastery | ok | 61 nodes, skill points 19 to 18, boards: edge, binding, wellspring, wayfarer, bestiary ([09](09-tamer-tree.jpg) [10](10-tamer-mastery.jpg)) |
| 7 | glossator: skill tree and mastery | ok | 86 nodes, skill points 19 to 18, boards: edge, binding, wellspring, wayfarer, colophon ([11](11-glossator-tree.jpg) [12](12-glossator-mastery.jpg)) |

## Screenshots

![01-warden-tree.jpg](01-warden-tree.jpg)

![02-warden-mastery.jpg](02-warden-mastery.jpg)

![03-emberwright-tree.jpg](03-emberwright-tree.jpg)

![04-emberwright-mastery.jpg](04-emberwright-mastery.jpg)

![05-strider-tree.jpg](05-strider-tree.jpg)

![06-strider-mastery.jpg](06-strider-mastery.jpg)

![07-cyborg-tree.jpg](07-cyborg-tree.jpg)

![08-cyborg-mastery.jpg](08-cyborg-mastery.jpg)

![09-tamer-tree.jpg](09-tamer-tree.jpg)

![10-tamer-mastery.jpg](10-tamer-mastery.jpg)

![11-glossator-tree.jpg](11-glossator-tree.jpg)

![12-glossator-mastery.jpg](12-glossator-mastery.jpg)


Ports: web 58022, api 58019, game 58020.

