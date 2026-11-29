# e2e flow `skill-trees`: passed with gaps

Every creatable class opens its skill tree, learns a skill and sees its mastery boards.

Run 2026-11-29T00:23:36.797Z, 27 s, by `pnpm e2e skill-trees` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Cyborg | **gap** | a locked class: `POST /mmo/characters` answers UNKNOWN_CLASS, so its screens are not walked. |
| 2 | warden: skill tree and mastery | ok | 89 nodes, skill points 19 to 18, boards: edge, binding, wellspring, wayfarer, oathbook ([01](01-warden-tree.jpg) [02](02-warden-mastery.jpg)) |
| 3 | emberwright: skill tree and mastery | ok | 89 nodes, skill points 19 to 18, boards: edge, binding, wellspring, wayfarer, burnt_margin ([03](03-emberwright-tree.jpg) [04](04-emberwright-mastery.jpg)) |
| 4 | strider: skill tree and mastery | ok | 88 nodes, skill points 19 to 18, boards: edge, binding, wellspring, wayfarer, trailbook ([05](05-strider-tree.jpg) [06](06-strider-mastery.jpg)) |
| 5 | tamer: skill tree and mastery | ok | 61 nodes, skill points 19 to 18, boards: edge, binding, wellspring, wayfarer, bestiary ([07](07-tamer-tree.jpg) [08](08-tamer-mastery.jpg)) |
| 6 | glossator: skill tree and mastery | ok | 86 nodes, skill points 19 to 18, boards: edge, binding, wellspring, wayfarer, colophon ([09](09-glossator-tree.jpg) [10](10-glossator-mastery.jpg)) |

## Screenshots

![01-warden-tree.jpg](01-warden-tree.jpg)

![02-warden-mastery.jpg](02-warden-mastery.jpg)

![03-emberwright-tree.jpg](03-emberwright-tree.jpg)

![04-emberwright-mastery.jpg](04-emberwright-mastery.jpg)

![05-strider-tree.jpg](05-strider-tree.jpg)

![06-strider-mastery.jpg](06-strider-mastery.jpg)

![07-tamer-tree.jpg](07-tamer-tree.jpg)

![08-tamer-mastery.jpg](08-tamer-mastery.jpg)

![09-glossator-tree.jpg](09-glossator-tree.jpg)

![10-glossator-mastery.jpg](10-glossator-mastery.jpg)


Ports: web 54331, api 54328, game 54329.

