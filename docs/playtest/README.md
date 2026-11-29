# End-to-end playtest of `main` (MMO client, then `?mmo`, now `/play`)

> A manual playtest. The same walk is now scripted: `pnpm e2e <flow>` ([../debug-kit.md](../debug-kit.md)) writes its own
> report and screenshots to [runs/](runs/). `window.__mmo`, used below, is `window.__debug` in a debug-kit build.

Full local stack (Postgres + Redis in Docker, `rb_bin_api`, `rb_bin_game` with zones, `rb_bin_worker`, vite),
driven by two headless Chrome instances over CDP (Playwright), two accounts: **A** "Aria" (en), **B** "Bryn" (vi).
Sign-in used the real e-mail OTP read from Mailpit; `AUTH_EMAIL_BYPASS` was never on. Screenshots are 640 px wide, 32 colours,numbered by step. The setup gaps found on the way are fixed in the root
[README](../../README.md#local-online-stack).

## What was walked

| Step                                    | Result | Screenshot                                    |
| --------------------------------------- | ------ | --------------------------------------------- |
| Login UI, OTP from Mailpit              | ok     | 01, 02                                        |
| Realm, create hero (Warden "Aria")      | ok     | 03, 04, 05                                    |
| Tutorial, chapter 1 start               | **not playable**, see bug 1 | 06, 29                   |
| Kill mobs at a training spot, level up  | ok (1 to 2, +HP, drops, xp) | 07, 08                   |
| Allocate stats                          | ok (5 points spent, sheet updates) | 09                  |
| Equip                                   | ok (hood from bag to worn) | 10, 26                      |
| Upgrade, craft                          | ok after the fix: smith has Buy, Sell, Craft; jeweller Sell, Craft (worn items, upgrade and sockets) | 27, 35, 36 |
| Shop (buy amulet)                       | ok, gold 700 to 668 | 27                                    |
| GM give (`/admin/characters/{id}/gm/give`) to A and B | ok, mail badge, take gold and items | 11, 12 |
| A lists axe, Mine tab shows it          | ok (fee 10 gold) | 13                                    |
| B buys (vi UI), item arrives by mail    | ok     | 14 to 17                                      |
| A claims sale mail                      | ok (120 minus fee = 111) | 18                              |
| Party invite, accept, party chat, say   | ok in en and vi | 19, 20                               |
| PK duel                                 | ok in Larkmeadow after `gm/level` and `gm/zone`: challenge (en), invite and countdown (vi), "Fight!", status "Duelling Bryn"; in town the refusal text stays | 21, 28, 30 to 33 |
| Dungeon                                 | door reached in `cinder_wall` (`ow:-2:-1`): "Finish chapter 2 to open this way." (chapter gate works; chapters need the quest UI, bug 1). The Hoarwood door sits on the zone's west edge, where the gate to the next zone fires first: see "Found in the rerun" | 34 |
| Rift                                    | **not reached again**: needs tier 3 (set in the DB) and the obelisk; in the rerun the obelisk was not found near the market centre | 25 |
| Tier statue panel                       | ok     | 24                                            |
| Ladders panel                           | opens on Level race with a hint text (fixed, bug 8) | 22, 23, 37       |
| World boss warning                      | reached by `pnpm e2e world-boss`: the debug kit `warp` puts the room clock in the event window | -                |

The rerun used the new `gm/level` and `gm/zone` (audited like the other P31 commands) to level both heroes and place
them. "Not reachable" still means the walk could not get there; it does not mean the feature is broken.

## Pencil look against the HUD

The HUD plates (parchment, hand-drawn type, hatched meters) and the pencil world agree: same paper tone, same line
weight, readable at 1280x633, and the night and dusk tints do not wash out the plates. Nameplates ("Bryn Lv 1")
and the target ring match the plate style. Differences worth a look: the bar buttons (Character, Bag, Skill tree,
Journal, Menu) and the right-hand text buttons duplicate each other (bug 6), and bag cells show 3-letter
names with no icons (bug 5).

## Bugs and gaps

Status after the fix PR (the second pass of the playtest):

| #   | Bug                                  | Status |
| --- | ------------------------------------ | ------ |
| 1   | No quest, dialogue or tutorial UI    | fixed: dialogue window, tracker, Journal, tutorial prompts, skill tree and character sheet; chapter 1 played to its end, see [Quest UI](#quest-ui-chapter-1-to-its-end) |
| 2   | Stacked market NPCs                  | fixed: `at` offset per NPC in `content/npcs.json`; smith, alchemist, jeweller and clerk each have a spot and their tabs open |
| 3   | No way to reach duel, dungeon, rift  | fixed: `gm/level` and `gm/zone`; duel walked, dungeon door reached, see below |
| 4   | Zone name shows `ow:0:0`             | fixed: `ZONE_BY_INSTANCE` in `content-ids.ts`; HUD, clock box and toasts show "Hearthmere", "Larkmeadow: The Lea" |
| 5   | Bag cells show 3-letter names        | open, the items worker adds icons |
| 6   | Duplicate and stub buttons           | fixed: Character, Bag, Skill tree and Journal are only on the pencil menu bar; the right-hand text buttons for them are gone |
| 7   | Party invite twice, stale chat line  | fixed in code (notice hidden while Social is open; stale "not in a party" line removed); not walked again |
| 8   | Ladders empty                        | fixed: opens on Level race (level 99 by design, so it stays empty at first), with a hint |
| 9   | Click-to-move does nothing           | fixed: `moveTo` and canvas clicks walk the hero (checked live); wall sliding already exists in the sim (diagonals slide, head-on stops) |
| 10  | Browse shows a sold listing          | fixed in code (the listing is filtered after a buy); not walked again |
| 11  | Stray counter text in the title      | fixed (`body.titled #ui` is hidden); the realm screen text now reads cleanly |

### Found in the rerun

- `gm/zone` takes world metres, so a zone's default spot is its centre, which could sit inside a prop (the waystone
  of Hearthmere, a camp fire in Larkmeadow). Fixed: the zone join snaps the saved spot to the nearest free walkable point.
- The Hoarwood dungeon door was at x=1536, the west edge of `ow:2:-1`, under the zone gate. Fixed: a dungeon site
  exactly on a zone edge is placed 24 m inside.
- Dungeon doors are gated by story chapters (the toast "Finish chapter 2 to open this way."), and no GM command sets
  flags, so a dungeon run needs the quest flow (bug 1) or a new GM command.
- Found by the debug kit's `pk-duel` flow: accepting a duel always named avatar wire id 0 as the challenger
  (`Social.answerDuel` sent `a: 0`), so the accept worked only when the challenger was that avatar. Fixed: it sends the
  challenger's slot from the offer.
- Found by the same flow: a duel could stall with both near 1 hp (`room as u32` truncated the clamp). The `finished`
  flag of the tamer PR (#49) ends it when a blow takes the rest of the life above 1 hp, whatever the fraction;
  `a_duel_ends_on_fractional_life` (`pvp/tests.rs`) now pins it.
- Not reached then, reached now by the kit: rift entry (`pnpm e2e rift`: preset `lvl60-tier3`, the statue panel, a keystone) and the world boss warning and spawn (`pnpm e2e world-boss`: `warp` moves the room clock, see [debug-kit.md](../debug-kit.md)).

## Quest UI: chapter 1 to its end

**Through the UI only.** A new Warden "Juniper" (e-mail code from Mailpit, local stack, vite preview of a frozen
build) played the tutorial and all 22 chapter 1 quests with keys and mouse clicks in headless Chrome: talk, accept,
answer and hand in on the dialogue window, E for objects and puzzle pieces, WASD to walk, the hotbar to fight, the
bag, shop and smith to stay alive, K and C to spend points. The script only read the state (`probe()`, quest state) to
decide what to press. It ran from 21:08 to 22:47 UTC on 28 Nov 2026 with restarts of the script itself, died 10 times
and reached level 11.

| | |
| --- | --- |
| ![tutorial](quest-ui/01-tutorial-move.png) | ![dialogue](quest-ui/02-dialogue-bram.png) |
| ![offer](quest-ui/03-offer.png) | ![tutorial prompt](quest-ui/04-tutorial-skill-tree.png) |
| ![puzzle](quest-ui/05-puzzle.png) | ![night watch](quest-ui/06-night-watch.png) |
| ![escort](quest-ui/07-escort.png) | ![defend](quest-ui/08-defend.png) |
| ![story choice](quest-ui/09-story-choice.png) | ![last talk](quest-ui/10-last-talk.png) |
| ![chapter finished](quest-ui/11-chapter-one-finished.png) | ![character](quest-ui/12-character.png) |
| ![skill tree](quest-ui/13-skill-tree.png) | ![map marks](quest-ui/14-map-marks.png) |
| ![journal](quest-ui/15-journal-active.png) | ![chapter progress](quest-ui/16-journal-story.png) |
| ![done quests](quest-ui/17-journal-done.png) | ![journal, vi](quest-ui/18-vi-journal.png) |
| ![character, vi](quest-ui/19-vi-character.png) | ![skill tree, vi](quest-ui/20-vi-skill-tree.png) |

That build was from before the merges of `main`. On the merged build, `pnpm e2e story-ch1` plays the same chapter
through the dialogue window with the debug kit doing the travel, the quest monsters, the strong hero and the night
clock, and `pnpm e2e skill-trees` opens the skill tree and mastery of the five classes a hero can be made of
(Cyborg is locked: no hero of it can be created, so its screens are not walked).

Found on the way:

- WASD walked the wrong way on the north-south axis (fixed).
- The HUD clock ran its own day, so it could read Midday during the night watch (fixed: the server's clock from the
  zone welcome). In this run the server's world day did not match the machine's wall clock; the cause was not found.
- An NPC whose first details were lost had no name and could not be talked to (fixed: asked again).
- A quest NPC taking a freed slot kept the previous NPC's name and look, so a full run lost Corvin at the escort of
  `m2_02_the_herald` (fixed: NPC slots have generations).
- `m1_10_the_cellar` is on the level 7 to 10 training spot: a level 5 hero dies there over and over. Chapter 1 also
  needs level 10, so a player has to train between quests.
- The night watch is only offered from 18:00 to 04:00 world time, a 50 minute window every two hours.

## Code change in this PR

`probe()` of `window.__mmo.zone` (now `window.__debug.probe()`, and only in a debug-kit build, see [../debug-kit.md](../debug-kit.md); headless only, on demand, no per-frame cost) now also returns `mobs`: slot,
generation, kind and position of the monsters and players in view. The runs above needed it to target mobs and to
find the other player.

## How it was run

Mailpit on 1025/8025 (already running), `bash apps/rust-api/scripts/test-stack.sh up`, then API on `PORT=7101`, game
server with `GAME_ZONES=1 GAME_DIRECTORY=redis`, worker, `pnpm --filter web dev`, and
`http://localhost:5173/play/?api=http://localhost:7101/v1&lang=en|vi`. Chrome was started with
`--headless=new --remote-debugging-port=9333|9334`, one profile each, and driven with Playwright `connectOverCDP`.
Key steering (WASD at the fixed 45 degree camera) replaced click-to-move because of bug 9.
