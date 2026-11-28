# End-to-end playtest of `main` (MMO client, `?mmo`)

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
| Upgrade, craft                          | **not reachable**, see bug 2 | 27                        |
| Shop (buy amulet)                       | ok, gold 700 to 668 | 27                                    |
| GM give (`/admin/characters/{id}/gm/give`) to A and B | ok, mail badge, take gold and items | 11, 12 |
| A lists axe, Mine tab shows it          | ok (fee 10 gold) | 13                                    |
| B buys (vi UI), item arrives by mail    | ok     | 14 to 17                                      |
| A claims sale mail                      | ok (120 minus fee = 111) | 18                              |
| Party invite, accept, party chat, say   | ok in en and vi | 19, 20                               |
| PK duel                                 | **not reachable**, see bug 3; refusal text verified | 21, 28 |
| Dungeon                                 | **not reachable**, see bug 3 | -                           |
| Rift                                    | **not reachable**: obelisk panel shows "Rifts open from world tier Nightmare" | 25 |
| Tier statue panel                       | ok     | 24                                            |
| Ladders panel                           | opens, all tabs empty, see bug 8 | 22, 23                      |
| World boss warning                      | **not reached** (needs a boss event window) | -                |

Not reachable means the walk could not get there with a fresh character and the P31 GM commands (give, teleport and
kick: no GM level or zone change). It does not mean the feature is broken.

## Pencil look against the HUD

The HUD plates (parchment, hand-drawn type, hatched meters) and the pencil world agree: same paper tone, same line
weight, readable at 1280x633, and the night and dusk tints do not wash out the plates. Nameplates ("Bryn Lv 1")
and the target ring match the plate style. Differences worth a look: the bar buttons (Character, Bag, Skill tree,
Journal, Menu) and the right-hand text buttons duplicate each other (bug 6), and bag cells show 3-letter
names with no icons (bug 5).

## Bugs and gaps (not fixed here)

1. **No quest, dialogue or tutorial UI.** Quest-giver NPCs (role 9) do nothing on click. "Journal (J)", "Skill tree
   (K)" and the bar's "Character (C)" show the toast "Not yet available". Chapter 1 cannot be played.
   Repro: enter with a new hero, click Bram near the atelier, press J (shot 29).
2. **Stacked market NPCs.** Smith, alchemist, jeweller and clerk all stand at the market centre (-20, 20), and one
   click picks one of them (the shop that opens had Buy and Sell tabs and no Craft tab). Upgrade, sockets and
   recipes cannot be reached. Repro: walk to (-18, 19) and click the figure; `__mmo.zone.probe().npcs` shows four
   roles at the same point.
3. **Duel and dungeon cannot be tried by a new character.** `hearthmere` is `pvp: safe` for the whole zone
   (`content/zones.json`), so "Duel" always answers "Not here: this is a safe place." (shot 21); the next zone
   needs level 10, the dungeon is in `hoarwood`, rifts need tier 3. Design is fine, but a playtest needs a GM
   command to set level or zone (suggest `gm/level` and `gm/zone` in a later P31 follow-up).
4. **Zone name shows the raw key.** The zone label, the clock box and the arrival toast show `ow:0:0`
   (`ticket.zone.name` is the key). `content/text` has `zone.hearthmere.name`; the client has no map from
   `ow:x:z` to the zone id (the `at` field of `content/zones.json` is not in `content-ids.ts`), so the fix needs
   the generator (or the API) to send the zone id.
5. **Bag and worn cells show 3-letter names** ("Jer", "Swo", "Hoo") and no icons.
6. **Duplicate and stub buttons.** The pencil bar and the right-hand text buttons open the same panels, and the
   stubs (Journal, Skill tree, bar Character) show a toast.
7. **Party invite shows twice** (floating notice and inside the Social panel). The floating copy covers the
   panel copy, so a click on the panel's "Join" is intercepted by the notice (works on the notice). Also, a
   stale "You are not in a party." chat line stays after joining.
8. **Ladders:** the panel opens on "Solo rifts" and "Level race" is empty although A is level 2 and B level 1.
   Probably the hourly snapshot (`character_hourly`), but a fresh character sees "No one is on this ladder yet."
9. **Click-to-move does nothing.** Neither a canvas click nor `__mmo.zone.moveTo` moved the hero; WASD does. Not
   investigated further. Hero also stops dead on house walls with no sliding around the corner.
10. **Market Browse can show a sold listing** until the tab is re-opened (B after buying).
11. Stray text "1 0 1/1 0/1" sits in the body of the title screens (hidden counters; invisible, but it is in
    `innerText`).

## Code change in this PR

`probe()` of `window.__mmo.zone` (headless only, on demand, no per-frame cost) now also returns `mobs`: slot,
generation, kind and position of the monsters and players in view. The runs above needed it to target mobs and to
find the other player.

## How it was run

Mailpit on 1025/8025 (already running), `bash apps/rust-api/scripts/test-stack.sh up`, then API on `PORT=7101`, game
server with `GAME_ZONES=1 GAME_DIRECTORY=redis`, worker, `pnpm --filter web dev`, and
`http://localhost:5173/?mmo&api=http://localhost:7101/v1&lang=en|vi`. Chrome was started with
`--headless=new --remote-debugging-port=9333|9334`, one profile each, and driven with Playwright `connectOverCDP`.
Key steering (WASD at the fixed 45 degree camera) replaced click-to-move because of bug 9.
