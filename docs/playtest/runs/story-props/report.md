# e2e flow `story-props`: passed

The chapter 1 story objects stand where the quests use them and change with the hero’s story.

Run 2026-11-29T03:09:27.340Z, 71 s, by `pnpm e2e story-props` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A new hero: every place of the chapter has its object | ok | 19 objects: atelierDoor, sweptDoorway, stashCounter, noticeBoard, still, standingStone, ghostRing, keyholeDoor, seal, inkStain, cellarHatch, redStair, mural, redDoor, banner, banner, banner, hogPen, bristlehog ([01](01-aria-atelier-steps.jpg) [02](02-aria-swept-step.jpg) [03](03-aria-stash-counter.jpg) [04](04-aria-bram-board.jpg) [05](05-aria-odette-counter.jpg) [06](06-aria-commons-stone.jpg) [07](07-aria-ghost-fountain.jpg) [08](08-aria-masters-door.jpg) [09](09-aria-cellar-seal.jpg) [10](10-aria-plaza-ink-stain.jpg) [11](11-aria-cellar-door.jpg) [12](12-aria-cellar-red-stair.jpg) [13](13-aria-cellar-mural.jpg) [14](14-aria-cellar-heart-door.jpg) [15](15-aria-scriptorium.jpg) [16](16-aria-south-road-pen.jpg)) |
| 2 | The memory at the standing stone draws the town that was, for as long as it plays | ok | chalk houses, well and washing during the cutscene, gone after ([17](17-aria-memory.jpg)) |
| 3 | Odette’s words lie on the counter while they are being warmed | ok | 9 scraps ([18](18-aria-scraps.jpg)) |
| 4 | The mend: three torn lines, and the one mended through the quest UI stays mended | ok | torn_line_ink:tornLine:1 ([21](21-aria-torn.jpg) [24](24-aria-mended.jpg)) |
| 5 | After Act I: the plaza lines stay, the stain is gone, the bench and the settled ink are there | ok | 38 objects stand ([25](25-aria-plaza-after.jpg) [26](26-aria-bench.jpg) [27](27-aria-ink-pool.jpg) [28](28-aria-ward-ink.jpg) [29](29-aria-ghost-cross.jpg)) |
| 6 | No shader or page error | ok | clean console |

## Screenshots

![01-aria-atelier-steps.jpg](01-aria-atelier-steps.jpg)

![02-aria-swept-step.jpg](02-aria-swept-step.jpg)

![03-aria-stash-counter.jpg](03-aria-stash-counter.jpg)

![04-aria-bram-board.jpg](04-aria-bram-board.jpg)

![05-aria-odette-counter.jpg](05-aria-odette-counter.jpg)

![06-aria-commons-stone.jpg](06-aria-commons-stone.jpg)

![07-aria-ghost-fountain.jpg](07-aria-ghost-fountain.jpg)

![08-aria-masters-door.jpg](08-aria-masters-door.jpg)

![09-aria-cellar-seal.jpg](09-aria-cellar-seal.jpg)

![10-aria-plaza-ink-stain.jpg](10-aria-plaza-ink-stain.jpg)

![11-aria-cellar-door.jpg](11-aria-cellar-door.jpg)

![12-aria-cellar-red-stair.jpg](12-aria-cellar-red-stair.jpg)

![13-aria-cellar-mural.jpg](13-aria-cellar-mural.jpg)

![14-aria-cellar-heart-door.jpg](14-aria-cellar-heart-door.jpg)

![15-aria-scriptorium.jpg](15-aria-scriptorium.jpg)

![16-aria-south-road-pen.jpg](16-aria-south-road-pen.jpg)

![17-aria-memory.jpg](17-aria-memory.jpg)

![18-aria-scraps.jpg](18-aria-scraps.jpg)

![21-aria-torn.jpg](21-aria-torn.jpg)

![24-aria-mended.jpg](24-aria-mended.jpg)

![25-aria-plaza-after.jpg](25-aria-plaza-after.jpg)

![26-aria-bench.jpg](26-aria-bench.jpg)

![27-aria-ink-pool.jpg](27-aria-ink-pool.jpg)

![28-aria-ward-ink.jpg](28-aria-ward-ink.jpg)

![29-aria-ghost-cross.jpg](29-aria-ghost-cross.jpg)


Ports: web 62787, api 62784, game 62785.

