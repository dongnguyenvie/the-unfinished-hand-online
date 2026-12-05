# Decisions

## A toast shows over open windows (2026-12-06)

The HUD's toast sits in `#ui`, a stacking context under every window, so a shop's "cannot buy" was hidden by the shop.
The toast now has a second copy on `body` (`#toast-top`), and `ui.css` shows it in place of the HUD's while a window or
dialog is open (`body:has(...)`, so it follows a window that opens or closes while the toast is up). It takes no clicks.
The copy's words are CSS content: the page's text and the live region hold each toast once, in `#toast`. A new kind of
window has to be added to the selector list.

## Direct trade UI (2026-12-06)

Direct trade (P20) worked in the sim but the client had no way to start or see one. The player menu now has a Trade
button, and the asked hero gets an Accept/Decline dialog (put away after 30 s; the server never expires an ask). The
open table shows both sides, the gold field, the bag (a click offers or withdraws, bound items are dimmed) and Lock,
Confirm and Cancel. The client could not see the partner's offer, so two things were added on the wire:

- `OwnerGear` item slots 80..88 hold the own offer and 88..96 the partner's, read from both trade tables and the
  current bags (`GEAR_SLOTS` 96; a compile-time check keeps it within the 128-bit touched mask).
- The `Trade` event's `OFFER` step carries the sender's offered gold in `a` (low 16 bits) and `b` (high 16 bits).
- `ZONE_WIRE_FINGERPRINT` …002e: server and web ship together.

The events reach only the two sides (scope Pair), so nobody else sees the table. `pnpm e2e trade` drives it through the UI with two heroes.

On the client, an ask nobody answers is withdrawn after 35 s; closing the table takes the panel away at once, and so
does a "no trade is open" refusal (a table closed while the link was down tells nobody again); a table opening ends the
auto hunt.

## Auto hunt goes back after a death, and a timer (2026-12-06)

The auto hunt can now walk back to its spot after a death and hunt on, and end by itself after 30 min, 1 or 2 hours
(client.md §9.9). Both are off by default.

- **Respawn stays the server's.** The server already raises the hero at the waystone after 3.2 s; the client only
  waits for `AvatarRespawned` and auto-walks back by path. No new rule, no new message.
- **At most three returns.** A spot that kills the hero again and again would wear gear down to nothing while the
  player is away: the fourth death stops the hunt and says so.
- **A hidden tab pauses, it does not stop.** A hidden page runs no frames (the engine's rule), so nothing is sent;
  the hunt stays on and goes on when the tab is shown, with one line telling the player it was paused. The timer
  counts wall time from the start, hidden time included: it is a limit on the session, not on fighting.

## Auto hunt settings (2026-12-06)

The auto hunt's radius, tonic shares and skills were fixed. They are now settings (client.md §9.9), per device like
the loot filter: range, health and mana tonic shares, which skills, pickup on or off, which monsters to leave alone
(bosses by default, and monsters more than 5 levels above), and whether to stop with no tonics left or a full bag.

- **Left alone is not ignored.** A monster the settings leave alone that strikes first is fought back: walking on
  while a boss hits the hero would kill it. The player is told once.
- **Stop with no tonics, on by default.** Low health with nothing to drink is the one moment the hunt would most
  likely end in a death, which costs durability; handing control back is safer than going on.
- **Durability is only named.** Gear wears on death alone, and a death already ends the hunt, so it is not checked
  while hunting: the hunt names gear at 20 or less when it starts.

## Auto hunt picks up the hero's drops (2026-12-06)

The auto hunt (client.md §9.9) left every drop on the ground, ran dry of mana and showed nothing of what it did. It now
goes for the hero's own drops between two monsters, drinks a mana tonic below 25 %, and its badge counts kills,
experience an hour, gold and items.

- **Own drops only.** It never takes a public drop: another player's kill can leave one, and a bot sweeping it up
  would be rude. The `PERSONAL` flag the client already gets says which drops are the hero's.
- **The loot filter decides the gear.** No setting of its own: gear the filter hides is gear the player said they do
  not want, so the hunt leaves it. Gold, materials and tonics are always fetched.
- **Still client-only.** The pickup is the click's own `pickUp` sent for the player, and the counts come from events the
  client already gets. No wire, sim or server change.

## The select screen draws the hero's own gear (2026-12-05)

The hero on character select wore its class's starter gear whatever it had found since. `GET /v1/mmo/characters` now
lists each character's worn weapons and armour (`worn`: slot, base, unique, rarity, item level, upgrade), read in one
query for the account, and the preview dresses the hero in them with their upgrade glow. Jewels are too small to see and
the mount is left off so the hero keeps the same framing. Only the list carries `worn`: one character's read and
creation do not need it (a new hero wears its starter gear).

## Auto hunt (2026-12-05)

mmo.md §13.2 said "no auto-combat, ever". The owner asked for an auto hunt with a key, so the client now has one
(client.md §9.9): Z, or a touch menu row, hunts the monsters within 18 u of the spot it was turned on at, casts the
bar's skills as they come ready, drinks a tonic below 35 % health, and walks back to the spot.

- **On the client, not the server.** It sends the same target, pursue and cast actions a player sends, so the server
  checks it as any input, and nothing in the sim, the wire or the contract changed. It runs only while the game is open
  and in the zone; there is still no offline or server-side combat.
- **Monsters only.** It never picks a player, in PK too, and a duel turns it off.
- **Any manual move ends it** (keys, the stick, a click on the ground, a walk up to a person or a quest object, an
  auto-walk), so the player always takes the hero back at once.

## The bag's paper doll is the hero's own 3D picture (2026-12-05)

- The doll in the bag was a pencil sketch, the same for every class and gear. It is now a picture of the own hero drawn by
  the world's renderer, in the gear worn and its upgrade glow (client.md §10.3), seen from a three-quarter view at its
  place, in a midday light whatever the hour.
- **A picture, not a live view.** A second canvas would need a second WebGL context with every program compiled
  again, too heavy for phones. Moving the game camera onto the hero while the bag is open would change what the player
  sees in a fight. Instead `PencilView.portrait` renders one extra frame of the hero alone into the game's canvas,
  copies the middle into the doll's 2D canvas, and the real frame is drawn over it in the same task, so it is never
  shown. It runs when the doll opens or resizes and when worn gear changes: 1 to 2 ms on an M2 (performance.md).
- The player turns the hero by dragging across the picture or with its ◀ ▶ buttons (45° a press); a double click
  faces it back. A turn draws a new picture, at most one a frame while the drag moves, and nothing once it stops: the
  hero never spins by itself, so an open bag costs nothing. The turn is kept while the page lives.
- The sketch stays as the fallback until the first picture.
- Only the hero is drawn, with no ground, trees or sky behind it: the trees and rocks around the hero filled the small
  picture and hid the gear. The picture's background is the panel's own paper colour, so the hero stands on the page.
  A transparent picture would need the game canvas to have an alpha channel, or a read back of the pixels; a flat
  colour needs neither, and the frame is cheaper (no ground or props).

## No overworld quest marks inside a dungeon (2026-12-05)

The quest log counted every mark as in this zone whenever the zone key was not an overworld cell. That was meant for
the jail's own mark, but in a dungeon it drew overworld marks (a red "1") at their overworld x, z on the dungeon's
sheet, listed them with "Go to" and led the arrow and auto-walk to that point. The jail now maps to its story zone (the
one with no cell), and outside a story zone no mark is here: the marks wait in the other-zone list until the hero is out.

## Only the boss ends a world boss event (2026-12-05)

At half life a world boss summons copies of its own kind (`summon_around`). Killing one of them met the event's kill
objective, so the event ended and took the living boss away, without its loot. A `world_boss` quest now counts a kill of
the boss rank only. The golden hour plate moved from the middle of the screen to the minimap: it covered the target's
plate and the toasts for the whole hour.

## Achievements and the collection book (2026-12-05)

Goals for players who do not like PK: 25 achievements and a collection book, rewarded with titles and a little gold.
Rules: mmo.md §12.8.

- **A log of its own, not `QuestLog`.** `QuestLog` is `Copy` and copied often; the 128 kill counts would have added 256
  bytes to each copy. `BookLog` sits beside it and is saved in the journey JSON by content key, so there is no migration.
- **A message of its own, not `Journal` or `OwnerState`.** Kills change every few seconds. `Book` goes out at most every
  5 s while only kills change, so an open panel may be 5 s behind.
- **One toast per check.** A title that comes with an achievement or a page has no toast of its own. The login check waits
  3 s, because events of the join tick are cleared before they are sent.
- **No rift level from the keystone.** A keystone may stand higher than the best clear, so `rift_depth` counts clears from
  now on. An owned +N item does count, also a bought one: the goal says "own".
- **Quest foes and one-off monsters have no page to complete.** Some come only once, so such a page could never be
  finished. They are listed once met.
- `CONTENT_FORMAT_VERSION` 54 (`content/achievements.json`); the zone wire fingerprint moved.

## Act II part 4 main quests: m4_06 to m4_10 (2026-12-05)

Appended the last five new Term 4 quests (`m4_06_brinewick` to `m4_10_sir_brannoc`, levels 22–24) to `content/quests/main_act2.json`; the story then leads to the existing capstone `m4_11_odette_on_the_step`, whose requirements are unchanged. Per quest notes: `docs/story/quests/main-act-2.md`.

- **Missing mechanics:** the `craft` objective is declared but never fired (`Ev::Crafted` has no sender), so m4.09 teaches re-inking and inlays through talks and cues; making it fire is engine work for another task. No story instance, tide clock or Brinewick Deep dungeon exists: Brinewick and the Deep are story areas in `tidestones`. Sir Brannoc is a normal-rank monster, so no random elite affix can lock a solo hero out.
- **Pacing:** no level gate in m4.06–m4.10. `xp_pct` is raised over the script (0.5, 0.3, 0.5, 0.3, 0.6) so that a hero who only does the story from the bottom of level 17 reaches the capstone's level 24 gate with ~29 minutes of hunting left (`pace.rs`, `term_fours_level_gates`; the other gate, level 20, leaves ~15). Quests are one-time with no upper level, so a returner at 30 or 60 plays them (`story_act2_part4.rs`). `CONTENT_FORMAT_VERSION` unchanged.

## Act II part 3 main quests: m4_01 to m4_05 (2026-12-05)

Appended the first five Term 4 quests (`m4_01_field_trial`, `m4_02_sallow_ferry`, `m4_03_grandmother_blot`, `m4_04_the_withy_fens`, `m4_05_ghost_roads`, levels 17–20) to `content/quests/main_act2.json`, chained after `m3_10_aldos_road`.

- **Reused systems & distinct beats:** `m4_01` uses `mode: any` across Gall/Plumb/Whiting so every Studio (and unaligned heroes) gets its brief; `m4_02` pairs `Kill shellsnap ×10` with `Interact lever ×3` on the eel weirs; `m4_03` reuses the `blot_grandmother` archetype for a soloable `grandmother_blot_story` without altering the world boss `grandmother_blot`; `m4_04` reuses `wall_withy_fens` with `mode: any` (`KillPlayer enemy_house ×1` or `Kill inkbound ×12`) so Peace and PvP players alike finish cleanly; `m4_05_ghost_roads` (distinct from side quest `ghost_roads`) is given by area at the head of `strand_aldos_road` (m4_04 ends by walking there) and uses a 14-minute `timer_s: 840` race without a real-clock tide lock. New story areas stand clear of the training spots' packs.
- **Pacing:** Only one level gate (`level_ge(20)` on `m4_04`, where PK modes unlock); with doubled ≤20 quest XP (`0.10 + 0.25 + 0.35` = `1.40 L` plus kills), a hero who starts `m4_01` at the bottom of level 17 has ~15 minutes of hunting left at that gate (`pace.rs`, `term_fours_level_gates`). Works at level 30/60 as well. `CONTENT_FORMAT_VERSION` unchanged.

## Season ladder item rewards are delivered by mail (2026-12-05)

Season 1 (`content/seasons.json`) awards `quillwing` (a unique mount) alongside the `ember_racer` title to the top 10
of `level_race`, but `freeze_season` previously mailed titles only. Rules: mmo.md §13.3, §14.5.

- **Same mail, same `season_rewards` row, same transaction.** `mail::try_op` already claims attached items and a
  `title:` reference from one mail, so `freeze_season` attaches the item (`OwnerKind::Mail`, `owner_id = mail.id`,
  `realm = season`) to the title mail inside the same transaction as `insert_season_reward` and `set_frozen`. A repeated
  or crashed-and-retried job never duplicates or drops the item; a deleted character skipped by `insert_season_reward`
  gets no mail, item or ledger row.
- **Soulbound unique mount (`ladder_item`).** Rolled with a globally unique UID reserved from `self.uids` before opening
  the transaction (avoiding nested DB pool checkouts), `rarity = 4` (`Rarity::Unique`, +40% speed), `ilvl = 1`,
  `bound = true`, `source = ItemSource::Quest`, no affixes or sockets. Decodes cleanly in rooms via `convert::item_of`.
- **Ledger and merge.** Appends one `LedgerKind::ItemIn` (`amount = 1`, `item_uid`, `ref = "season:{season}:{reward}"`)
  row to `character_ledger` in the same transaction; no schema migration needed. During `merge_account`, `move_to_eternal`
  already moves `OwnerKind::Mail` items attached to a character's mail to `realm = 0`, so the mount travels intact into
  the eternal realm.
- **Content check.** `rb_bin_content_gen` (`validate::seasons`) already validates `ladder[].item` as a mount `ItemBaseId`,
  and `domain::season::tests::seasons_match_content` now verifies `ladder[].item` matches `content/seasons.json` and
  exists in `ITEM_BASES`.

## The Register: 28-box daily login rewards (2026-12-05)

A simpler version of the Register attendance sheet in `docs/story/quests/grind.md` is built so players have a daily
reason to return, especially in their first week.

- **No late slips; missed days keep the place.** A sheet has 28 boxes. Being present ticks the next box and pays at
  once; skipping days simply picks up at the next box on the next present day. After box 28 a new sheet begins.
- **Active play, not idle.** A character is present once per UTC day (`day_of`) after 10 minutes (`600 s`) of active
  play. Movement or any player command (excluding `Stop`, clearing target, or starting meditation) keeps an avatar
  active for a 30-second grace window (`grace_seconds`); standing still and idle does not count. Arena matches do not
  advance or pay the Register.
- **No database migration.** State lives in three existing character counters (`register_present_today` daily,
  `register_box` never, `register_active_s` daily) saved in `journey.counters` atomically alongside gold, materials,
  items and titles in the same save transaction. Ticking a box sets `s.priority = true` in `ZoneRoom` so the save runs
  immediately; a crash before save leaves neither counter nor reward committed, and a save + reload on the same day
  never pays twice.
- **Welcome week and existing content only.** First sheet boxes 1–7 give Minor Tonics, starter gold, upgrade/craft
  materials (`soot`, `scrap`, `thread`), `fresh_ink`, an Inlay Grain, a Sitting Slip, and a bound Rare weapon rolled
  for the hero's class and level on box 7. Boxes 8–28 and later sheets use existing materials, gems and boons in place
  of unbuilt items/cosmetics; box 28 of the first sheet grants the title `on_the_register`. Full bag drops rolled gear
  at the hero's feet as a personal drop, matching quests.
- **Wire & UI.** `Journal` appends 4 bytes (`register_box u16`, `register_flags u8`, `register_mins_left u8`) and
  `quest_code::REGISTER` (31) fires the toast. The 28-box panel lives in a new Register tab of the Journal and can
  also be opened directly from Clerk Mottram's dialogue.
- `CONTENT_FORMAT_VERSION` 53 (`content/register.json`).

## Act II part 2 main quests: m3_06 to m3_10 (2026-12-05)

Appended the remaining five Term 3 main quests (`m3_06_the_pressing`, `m3_07_not_him`, `m3_08_marrowby_inn`, `m3_09_the_flower_press`, `m3_10_aldos_road`, levels 14–16) to `content/quests/main_act2.json`, finishing Term 3 at `m3_10_aldos_road` (which sets character flag `saw_aldos_road` for Part 3 / Term 4).

- **Varied mechanics:** `m3_06` uses an order puzzle (`order_of_flowers`, 6 `plate` elements, `reset_on_fail: false`); `m3_07` uses `Survive 30` against 3 personally spawned Scrapers that despawn into `cue.not_him_pip`; `m3_08` is a quiet branching dialogue with Linnet at Marrowby Inn (using `{player_name}`); `m3_09` spawns Bindweed (`bindweed`, reusing the `cellar_heart` archetype with a 50 % sproutling phase) as a `party` boss in `the_pressing` (replacing unbuilt `dn.flower_press`, gap Q2) followed by `Deliver` to Hen; `m3_10` uses `Deliver` (`field_term_map` to Grisaille) + `Interact board` at `atelier` + `mark_map(strand_aldos_road)`.
- **Pacing:** Level gates are 14 (`m3_06`) and 16 (`m3_09`), each leaving under 10 minutes of hunting (~4.5 min and ~8 min by `pace.rs`) with doubled ≤20 quest XP. `CONTENT_FORMAT_VERSION` unchanged.

## Server news in World chat and short toasts (2026-12-05)

Notable realm events announce one line to everyone online on `mmo:world` (mmo.md §11.1):

- **Three triggers only**: world or lair boss kills (naming the top-credit real player and how many other real players
  helped), fresh legendary or unique finds (picked up from a monster, boss or chest drop with no earlier holder; not
  trade, market, mail, craft, thrown-out or PK drops), and real-player duel streaks at multiples of 5 (5, 10, 15, ...;
  a loss ends the streak). Wanderers and Scrapers never count for streaks, never appear in news and change nothing.
- **Same control-character wire pattern as `LOGIN_TAG`**: `NEWS_TAG` (`\u{1}news`) in `rb_game_ticket::mmo` carries a
  short `|`-delimited machine payload of content keys and numbers (never prose). Players cannot type control
  characters, and the client drops unknown or malformed payloads cleanly without showing raw text.
- **Zero allocation in the sim and room loops**: `ZoneWorld` records into a fixed `[NewsEvent; 16]` buffer; `ZoneRoom`
  copies into `ZoneEffect::News` (dropped if the effect queue is half full so news never causes backpressure). All
  gating, duel-streak tracking, formatting and Redis publish/history happen on the side runtime in `rb_game_host`.
- **Limits and streak lifetime**: per-player per-kind 5-minute window and a node-wide burst cap of 6 lines per minute.
  Duel streaks live in node memory (`SocialHub`), so they survive zone changes on the same node and reset on a node
  restart or moving to another node.
- **Client presentation**: one line in World chat (rare-find item names coloured with `--r-legendary` / `--r-unique`),
  plus a short non-blocking `#toast` for boss kills and rare finds only (which already sits clear of phone controls).
  A `newsToasts` setting (default on) turns the banners off while keeping the World chat lines.

## Daily golden hour (2026-12-05)

A shared daily peak hour to bring players together: every day 13:00–14:00 UTC (20:00–21:00 Vietnam time). Rules: mmo.md
§14.12.

- **Kill XP only, ×1.5 at every level.** Quest XP, gold, drop rates, discovery XP and meditation XP do not change.
  `golden_hour::xp_mul_at` is a pure function of the clock and `content/golden_hour.json`, so every room, channel and
  world tier agrees and a room created mid-hour applies it immediately.
- **Additive with rested XP (2.5× total, 1:1 drain).** Instead of multiplying rested XP to 3.0× and draining the rested
  pool 50% faster, golden hour adds `(xp_mul - 1.0) × base` and rested adds `min(base, rested_xp)` drawn 1:1 from the
  pool. Both bonuses stay rewarding without runaway stacking.
- **World boss: The Inkwell (`the_inkwell`) in Larkmeadow at 13:15 and 13:40 UTC.** Reuses the existing low/mid-level
  world boss (level 10, `level_ge: 5`, `pvp: "normal"`), in an open normal-PK zone directly north of Hearthmere
  reachable by road or waystone from level 10. Triggered via `events::minute_due` (`start_scheduled`), spawning once per
  scheduled minute. If the 13:40 run expires at 14:00:00, `events::schedule` falls through so `the_inkwell`'s regular
  4-hour 14:00 UTC run still starts.
- **Known overlaps (preserved untouched):** Sunday 13:00–14:00 UTC **The Hanging** (15 territory zones, none of which is
  Larkmeadow); Saturday 13:00–13:30 UTC **The Wall Holds** (`cinder_wall`); daily 13:00–13:30 Band 2 **Ink Flood** and
  13:45–14:15 Band 3 **Ink Flood** (Ring 2/3 zones, never Larkmeadow); 13:00 `the_rub_out` and 13:30 `spill_square_i`
  (instanced); 13:10 `hush_poser` (`the_hush`).
- **Wire & client.** `OwnerEndgame.golden_hour_end` (u32 tick, 0 outside the hour; `OWNER_STATE_MAX` 704,
  `ZONE_WIRE_FINGERPRINT` `0x7262_7a6f_6e03_002c`), quest code 30 (`GOLDEN_HOUR`: warn, started, ended, boss). Every
  room emits the 10-minute warning, start, end and boss-appearance notices; times render in the player's local time zone.
  The HUD sign is non-interactive (`pointer-events: none`) and single-line on phones (`body.touch`). Active kill XP
  bonus is also shown in the Character sheet's Fortune section, and the daily window is listed in the Journal's
  Repeatable tab and on the site guide.
- `CONTENT_FORMAT_VERSION` 52 (`content/golden_hour.json`).

## Act II part 1 main quests: m3_02 to m3_05 (2026-12-05)

Added the first four Act II (Term 3) main quests in `content/quests/main_act2.json` (`m3_02_fallowgate`, `m3_03_the_child_waved`, `m3_04_kitefield_spill`, `m3_05_marrowby`, levels 10–13) with supporting areas, NPCs, spawn groups, cues, escort path, flags, dialogues, and English/Vietnamese text.

- **Engine-native replacements:** `Discover site.land` and `Discover site.standing_stone` use `Interact stone` (`m3_02`, `m3_03`); the depth-0 overworld Spill (`ClearRift tag.spill_barrow`) uses a 3-wave `Defend` ending in an elite Inkblot pour (`m3_04`); `Collect mat.pressed_bellflower` uses `Interact dig ×6` beside `Kill puffcap ×8` so global Puffcap drop tables are untouched (`m3_05`); Hen's escort stays inside `petalwood_verge` to `verge_pressing_edge` (single-zone `PathDef`) after a `return_hen` handoff so the escort timer starts beside the player.
- **Compatibility:** Existing quest ids, flags, and `m4_11_odette_on_the_step` requirements are unchanged; level 25+ characters can skip or play the chain freely. `CONTENT_FORMAT_VERSION` unchanged (no table schema changes).

## Quest xp is doubled to level 20 (2026-12-05)

The owner: level 20 should be easy to reach. Rules: mmo.md §12.6b.

- **Every quest pays twice its xp to a character of level 1–20**, one-time or repeatable, bounties and event tiers
  included. The level is the one at the hand-in. From 21 nothing changed; monster xp, gold and the five paid bounties a
  day did not either.
- **The band is 1–20, not 1–19.** Level 20 used to have the 0.7 of 20–44.
- **`once` beside `mul` in `repeat_xp.bands`**, so one table and one reward preview hold both. Both may be up to 2.
- **A bounty taken at 20 and handed in at 21 pays the share of 21** (the smaller of the two, as before); one taken before
  this change keeps its old, smaller xp.
- **The story's gates**, by the model of `pace.rs`: with the side quests 6.6 minutes of hunting are left at level 4, 0.2 at 5
  and none after; the story alone leaves 8.5, 2.2, 0, 2.4, 3.6 and 0 at levels 4, 5, 6, 7, 9 and 10.
- **Known cost:** repeatable quests drop from 2.0 to 0.7 at level 21.
- `CONTENT_FORMAT_VERSION` 51.

## A trade waits for a save of what it gives (2026-12-05)

An item traded before any save told the database about it was lost: the stored pair was refused (`not_owned`), the
receiver's later saves had it stripped, and the giver had no row to get back by mail.

- **Mostly monsters' drops.** They have no row until their taker's next save, up to 30 s later. A thrown item was safe in
  the normal case (its pick-up saves at once and the pair waits for that save) and lost only when a save was deferred.
- **The room saves the giver first**, not a looser check in the database. With the row there, the refusal of uids a side
  does not own, aborts and refund mails work as they are. It costs one more save per trade with items and one tick (50 ms).
  The player sees nothing of it, so there is no new text.
- **No trade while saves are queued unwritten.** A queued save is written from the world as it is when a record is free.
  One from before the trade, written after it, deleted the item's row before the pair could move it.
- **Who picked it up decides, not who holds it now.** The thrower's late save, and a late older pick-up, looked only at a
  holder that had picked the item up itself. After a trade or a listing the first was refused and flagged
  (`foreign_item`) and the second took the item back. The `pk-loot` rows of the uid answer both now. They have a partial
  index, because the ledger had none by uid.

## Free-kill reaches wanderers, and the client says why a blow does nothing (2026-12-05)

The owner's report: in Free-kill, bosses and people above level 20 seem to lose no life. A real player of level 20 or more
loses it as designed, in every class. Four other things looked like the bug:

- **Wanderers.** `pvp::can_damage` refused every blow with a wanderer in it, and nothing on the wire tells one from a
  player. Now a player in Free-kill may hurt one, under the rules of a player in Peace, with the same price and no pay
  (mmo.md §11.7). It hits back at the last attacker for 10 s. The memory is a pair of fields in its `PvpSlot`, not an
  aggressor rule: a wanderer stays in Peace, and only its own attacker is its business.
- **No kill record.** `pk_kills` rows feed the kill-trading check, where a bot as victim would look like a farmed friend.
- **The aim.** In Free-kill, Attack, Tab and the skill keys took whoever stood nearest, also a hero below level 20 or a
  calm Scraper, whom no blow hurts, before the boss the player was at; and a targeted player kept the aim for good. The
  client knows both levels, so it leaves those out now. A blow aimed by hand at one below level 20 gets a line.
- **Warded bosses.** The Warded affix is a barrier of 30 % of the life. Until it is gone the life stands still, and it is
  back 6 s after the last hit. Nothing but the small "Absorbed" numbers said so. The target frame tells now.
  A day later the owner had a boss's barrier halved to 15 % (`spawner::ward_share`), and a world boss's is counted from
  its life for one player, not for the crowd; elites keep 30 %, and the 6 s stay. The flag is the bit of `SAFE`, which only avatars set, so the wire layout is the same
  and an older web client ignores it.
- **Wanderers take duels**, about half of the invites (the owner, the same day). The die is the service's: the sim only
  lets a plain wanderer accept, so every other duel rule is the players'. The answer is remembered by the player's name
  for 10 min, or asking again would be a second roll. It fights as it hits back, by the place the other stands on, as the
  web client does, and drinks no tonic in a duel so that an equal player can win.

## The new strokes are on every figure (2026-12-05)

The owner asked whether the new hero's pencil strokes are faster than the old ones, and if so to have them everywhere. They
are: the pass that draws the figures takes 27 to 60 % less time where figures are meshes
([performance](performance.md#the-new-strokes-against-the-old-2026-12-05)). So townsfolk, classic heroes, monsters, bosses,
pets, drops, worn gear and the raymarched figures have them now. Drawing only: no wire, sim, content or server change.

- **The cheapest of eight variants that looks like the hero** (`pencil/strokes.js`): the colour (`formLay`) and the hatching
  (`formHatch`) share one wander and one pressure of the hand, and the paper's grain is one noise, not two. That is three
  reads where the hero had nine, from the low pencil's noise texture (now made in every quality). The hero has it too and
  looks the same. Mending `pencilLay` by asking the neighbouring strokes is **slower** than the old strokes; its soft lay
  alone is hardly faster on Windows and is not the hero's look.
- **Raymarched figures work the same three noises out from hashes** (`STROKES_HASHED`): in that long shader the texture took
  the whole gain away on Metal, which is what iPhones have.
- **They lie on the figure.** They are slices of it by slanted planes. A mesh is cut at rest, so the strokes stay on the
  cloth as it moves; the creatures' meshes got an attribute for it (`aRest`, 8 bytes a vertex, made at load). A raymarched
  figure has no rest, so it is cut as it stands.
- **The world: only what is laid hard** (walls, stones, posts, trunks), where the world's stripes were, because it was free
  on both machines. The ground, the trees' crowns and the sky keep the old strokes to the pixel: with the new ones a meadow
  went flat, and its grain is most of the game's look. So the shadows on the ground still show some of the old stripes.
- **Hero style "Classic" gives the old strokes back, for everything, after a reload.** The hero changes at once, as before;
  the strokes are a define in every program of the page (`FORM_STROKES`, `PencilViewOptions.classicStrokes`), so there is
  never a second set of programs. Where the setting is not shown (iPhones and iPads) the new strokes are on, unless the
  link has `?hero=old`.
- **Known differences.** Figures are calmer and their colours fuller than under the stripes, which let half the paper
  through. Ink lines that the stripes hid show now (the folds in a townsman's hair). The strokes are laid again at each 45°
  of a turn, as the hero's.

## What monsters drop and what players throw out is for everyone (2026-12-04)

- **The owner changed M9.** Loot was personal: B saw neither what A's kill dropped nor what A threw out of the bag. The
  owner's words: everybody should see what monsters drop, and whoever picks it up owns it. Unbound items of a monster
  (bosses, dungeons, rifts) and thrown ones are public at once, with no priority time. Who rolls, and how much, is as
  before.
- **Still personal:** gold, materials and tonics (they fly to their owner, so public ones would go to whoever runs
  past), bound items (a trade refuses the same ones and nothing else), chests, caches, the satchel, and the rewards of
  quests, rifts and nemeses. A red name's gear keeps its killer's 30 s.
- **No new pick-up rule.** An item was never taken by walking over it: the server takes one only for the avatar that
  asked (`PickUp`, a click or a tap). That is already the deliberate pick-up shared loot needs, on a phone too, so own
  and other drops work alike. Of several askers the nearest has it. An asker with a full bag is told once per request
  and no longer holds the item.
- **Bots.** Wanderers and Scrapers may not ask for a public item (checked in the sim, not only in their service), and
  what their kills drop is theirs alone, or players would farm the kills of bots.
- **The pool.** A drop counts for the avatar it fell for (`Drop::by`), public or not: 80 each, and only its own are
  evicted. The public drops of an avatar that left stay for the others, and are the first to go when the pool of 1024
  is full, so leaving and coming back does not fill it. A thrown item lasts by its rarity.
- **The `pk-loot` row is written at last.** The spec and the API knew it, but no game server ever sent one: a red name's
  gear could be saved by its taker only once the victim's save had deleted the row, and was refused as `foreign_item`
  (the whole save) before that. Now every item that had an owner brings its row when another takes it (mmo.md §15.5).
  Its `ref` is the time of the pick-up and the character that had it.
- **An old save no longer fails over an item that moved.** A save that lists a uid another character holds by a
  `pk-loot` row applies without it instead of being refused and flagged: it is older than the throw. Any other foreign
  uid is refused as before.
- **Wire.** No layout change and no new fingerprint. On a drop the `PERSONAL` flag now means "fell for you"; only the
  "about to vanish" toast reads it. Other heroes' drops have the lowest send priority (0.5).
- **Known limits.** The ground is not saved. A node crash within the moment between a pick-up's save being queued and
  applied, with the thrower back in the world before it, gives the thrower a copy for that session that no save keeps,
  though it could be sold to a vendor for gold.

## The heroes are modelled (2026-12-04)

The owner found the hero dated and its strokes striped, and chose one of two prototypes, for everybody. Every player's
avatar (wanderers and Scrapers too) is now a modelled, skinned mesh with strokes of its own; townsfolk, monsters and the
world are as they were. Drawing only: no wire, sim, content or server change.

- **Modelled in code, not baked from the SDF.** `pnpm bake:hero` runs Blender on `apps/web/tools/hero/hero.py` and
  writes `hero.bin`: 55 parts on one skeleton (five kits, eight hair styles, the cloaks), two levels of detail. The SDF's
  shape was what looked dated, so a finer bake of it would not have helped. `pnpm hero:sheet` draws it beside the classic
  one, through the game's own switch. Blender is needed only to change the hero, never to build.
- **The same size for the game.** Height, reach, the name plate and the click area are the classic figure's. The poses are
  made again from the same inputs (`hero/pose.ts`), at 24 drawings a second instead of 12.
- **Worn items are the same meshes**, fitted to the new body by a table (`hero/gear.ts` `FIT`), with the +5 and +7 glow.
  They were made for a rounder body: mail leaves the shoulders bare, a casque shows hair at its cheeks, a circlet stands
  off the head.
- **The strokes** (`hero/surface.ts`) follow the form (along the hair, round the sleeve) and are laid softly over a filled
  ground. **Why the classic figure is striped:** in `vendor/gfx/glsl/pencil.js` `pencilLay` the hard lay (`soft` at most
  0.5) tests only the nearest stroke. Towards the end of each step of detail every second stroke is gone and the others
  are twice as wide, but a pixel in a cell of the missing ones never tests its widened neighbours: half the surface stays
  bare paper, in wide stripes. It comes back at each doubling of the distance (about 7 to 8 m and 13 to 17 m in a window
  800 high; the default camera is 15.5 m away). Testing the two neighbours too, or the soft lay, would mend it.
  Not done: the classic look was to stay as it is. Since the next day only that look has it ("The new strokes are on every
  figure").
- **Setting "Hero style": New (default) or Classic**, kept with the other settings on the device; `?hero=old` and
  `?hero=new` set it for one page (support; kept only once a setting is changed there). It is shown only where the figures are meshes: iPhones and
  iPads stay on the raymarched figure ("iPhones and iPads draw the figures raymarched for now") and have no setting.
- **One style's files at the start.** The title fetches `hero.bin` or the humanoid's four files, never both. With the new
  style the humanoid's come with the first zone, because townsfolk wear them. The new hero is held back for at most 2 s
  (10 s on the title) when none has been drawn yet; then, or when its file fails, the classic one is drawn.
- **`hero.bin` is deflated by the bake**, as `props.bin` is: Cloudflare Pages compresses no `.bin` (nor `.glb`).
- **Known differences.** New heroes are slimmer and a little quieter at play distance. Beside them the townsfolk keep
  heavier outlines (and had the stripes, until the next day), and the two drawing styles show in a town. The strokes are laid again at each 45° of a
  turn. The Tamer's own lash is a stiff curve (players nearly always hold a worn one). The heroes' small pictures in the
  HUD (`portrait.ts`) are drawn in 2D as before.
- **For iOS:** it would need the figures as meshes to be right there first. The hero is the same kind of pass (skinned in
  the vertex shader, uniform arrays, the outline hull), so what broke on iOS 17.7 may break it too.

## Every worn piece glows on the 3D hero, not only the weapon (2026-12-04)

- Players upgraded a chest or boots to +7 and the hero looked the same. The bag icon already glowed for any item; the
  figure now does too: each drawn piece (weapon, offhand, helm, chest, gloves, legs, boots) glows faintly from +5 and
  strongly from +7, with the weapon's look (client.md §10.3).
- The levels travel as `GearUpgrades`, a `u32` after an avatar's gear words in `EntityInfo` (4 bits a piece, capped at
  15): `value` has only 8 free bits and each piece word is full. The gear digest hashes it, so a new level sends the
  record again. Four bytes per avatar on interest entry, nothing per frame. `value` keeps the weapon's level for the
  readers that used it. Amulets, rings and the mount are not drawn, so they have no glow on the figure.
- `ZONE_WIRE_FINGERPRINT` …002b: server and web ship together.

## An event's gate asks the player to stand still, and stands clear of NPCs (2026-12-04)

- A player walked up to the market NPCs of Hearthmere (Rowan, Tamsin, Vesper, Odette) and was sent into a dungeon.
  The gate of `spill_square_i` (`spill_square_cellar`, centre (-22, 22), r 10) covered all four of them: in the five
  minutes before each start, anyone there with a Square Ticket went into the event at once, with no word first.
  `the_rub_out`'s gate held Ottilie Gesso, and Grisaille stood in reach of `unfinished_gallery_i`'s.
- The gates move to open ground clear of NPCs: `spill_square_cellar` to (-30, 2) and `slate_yard_cellar` to (36, 12),
  both r 5; `long_gallery_door` keeps its centre and shrinks to r 5. `no_npc_stands_in_reach_of_an_event_gate` keeps
  every gate at least r + `VENDOR_RANGE` + 1 m from every NPC.
- An event's gate now takes an avatar only after it stands still in it for `GATE_STILL_S` (3 s), as a dungeon door
  does (§7.1): the gate is judged once a second, so 3 s gives a told second and two to step away. A modal "Enter the
  event?" would need a new command and a dialog; standing still reuses `DoorWait` (flags 2 and 3) and its toast.
  A lost link holds the wait until the avatar moves. `ZONE_WIRE_FINGERPRINT` …002a: server and web ship together.

## Every upgraded item's icon glows; the bag sits beside the doll on a wide screen (2026-12-04)

- **The icon glow covers every slot.** Players upgraded a necklace or armour to +7 and saw nothing. The bag icon of
  any item now glows from +5 (faint) and +7 (strong), as a weapon's did (client.md §10.3). The hero in 3D still shows
  only the main-hand weapon's glow: armour and jewels would need their levels on the wire, which is not worth it yet.
- **Doll and bag side by side from 760 px wide (desktop).** Stacked, the doll took the panel's top and the bag was cut
  off below it, so comparing an item meant scrolling. An upright phone keeps them stacked (the bag's cells would be
  too small to tap in half its width); touch held sideways already sat them side by side.

## The Scrapers, a hostile faction of bots (2026-12-04)

The design is [mmo.md §11.9](specs/mmo.md). For somebody who plays alone: a person-like foe who comes to you.

- **Avatars played by the wanderers service, not monsters.** They have the classes, gear and looks of players at no new
  drawing or AI. The price is that PvP code had to learn one more kind of pair: all of it asks `scrapers::may_hurt`.
- **Shown as a faction, never as players.** A violet name and a label. A bot that hunts and passes for a person would
  make people angry at each other.
- **The weaker hunts the stronger.** A player who is hunted should usually win. A calm one of any level is left alone
  by area skills and by the keys that pick a target, so nobody starts a fight by mistake.
- **A pace limit on life lost**, not only a scale and a cap on a blow. Classes' blows differ tenfold at levels 8 to 19 and
  some hit in many small ones: with the cap alone a Strider downed a player in 1.1 s. The two sides have numbers of
  their own (`pace_player`, `pace_scraper`): an equal kills a Scraper in 9 to 13 s, a player 3 levels above in 7 to 9 s,
  and no player falls under 10 s (class means and soonest, the `scrapers` test of `rb_sim_world`). Known limit: a strong
  build hits the pace limit with old gear too, so better gear speeds up only the slower builds.
- **The kill pays through the monster path**, with a content row `scraper` that never spawns: xp, loot and quest counts
  need no second way.
- **One faction, one flag** (`characters.scraper`). A faction table waits for a second faction.
- **One cast per process.** The director runs per cast, each with its own switch, so the Scrapers can move to a container of
  their own. Sharing one cast between processes needs leases on its slots and is not built. At most 12 of them play, the
  account slots from 500 to `WANDERER_SLOTS`.
- **Zones whose band lies inside 1 to 22** (Hearthmere to Withy Fens), Scrapers from level 4. First it was 10 to 22 and
  from 8, and no new player ever met one; a player is hunted from level 5 on. Hearthmere's `safe` is a rule
  among players: the Scrapers ignore the zone row there, and keep to the town's ring and to areas with a policy of their own. A Scraper outside its level window is retired, not
  stretched as a wanderer's is.

## The guard is a second model, not a pose (issue 429, 2026-12-04)

[performance](performance.md#shorter-cold-loading-on-windows-issue-429-2026-12-04).

- **Baked, with the tool the creatures already have.** The guard changes the figure's shape (a shield up and larger, a
  plate in front), and a model baked with it looks as the raymarched figure does, for 32 to 80 KB.
- **No warming of the raymarched figure in the background.** On D3D11 its first draw compiles on the thread that paints
  the page, whenever it happens, so there is no background for it.
- **One program for models of one source, on D3D11 only,** where each program's first draw is a compile. Phones and the
  Macs keep a program a model.
- **A burrow is not baked:** the figures that burrow are not drawn as meshes.

## Windows makes no raymarched program where meshes replace it (issue 429, 2026-12-04)

A cold first visit still held a loading screen of about 55 s, much of it first draws of raymarched figure programs
that the figure meshes replace ([performance](performance.md#shorter-cold-loading-on-windows-issue-429-2026-12-04)).

- **Only on ANGLE D3D11 with the figures as meshes.** Phones, the Macs and `?meshfigs=0` are as they were.
- **A figure waits for its meshes, left out, rather than be raymarched meanwhile.** The title's hero is behind the
  loading screen then. The wait ends in the raymarched figure only if the meshes fail or their files take over 30 s.
- **Raymarched programs stay for figures without meshes**, and for states no model holds, made when first needed.

## Class branches, the Strider as the player sees it (2026-12-04)

Part of issue 403: the effects, icons and sounds of the Needle, the Wind-Bow and the Bramble, and legs that follow the way
a hero runs ([skill-effects.md §4.13](content/skill-effects.md)).

- **The legs' way is packed into the humanoid's spare word** (bits 256 to 8192, 64 directions), not a new instance
  attribute: the raymarched figure, the mesh figure and worn gear read it from the one `basePose`, and no program or
  buffer changes. Aside it is a gallop: a plain sideways swing of the forward gait crossed the feet or split them.
- **No event or wire change.** What a cord's crossing, a trap laid again or a dose's end does not tell is read from the
  picture ([§4.13](content/skill-effects.md) lists the guesses). An event for each would be exact and cost bytes.
- **Every live trap is drawn from the casts,** not as held marks of the recipe: a cast with held marks took the place of
  the last one's, so only one cast's traps showed of four.
- **A Strider's tally is drawn as doses** by the Bramble's part; the Warden's drawing and the Red-Pen's leave it alone.

## The loading screen waits for the GPU, not for the page (issue 429, 2026-12-04)

On Windows a cold first visit froze for about 20 s just after the loading screen: warm-up draws the screen had counted
as done, still to be compiled ([performance](performance.md#the-frozen-frame-after-the-loading-screen-issue-429-2026-12-04)).

- **Warm-ups under the screen go behind a GPU fence**, and the screen leaves only after the last. It is about 20 s
  longer on a cold visit and the game is playable no later. A longer loading screen is better than a frozen game.
- **Only the loading screen.** Zone entries were already fenced; the title's warm-ups after the screen keep their own
  pacing.
- **Fewer compiles were not part of this**: they need the humanoid left out of the first frame, or new bakes for the
  states meshes do not hold (performance, "What is left").

## Class branches, the final balance (2026-12-04)

Part of issue 403. The numbers, tables and what stays outside them are in [balance.md](content/balance.md).

- **Two small sim changes, because no number could do it** (content format 47). Against monsters the band held within
  0.09, but between players some branches killed in 1.0 s, one lost every fight and two Wind-Bows never finished. Every
  number that reached a player's damage reached a monster's too (`pvp.json` scales only ticks, payouts and companions),
  and a coefficient cut of the size needed would have taken whole branches out of the band.
- **A branch has two shares against players:** `pvp.dealt` and `pvp.taken` of `branches.json`. `dealt` is taken before
  the cap on one blow, `taken` after it (so it still counts against a branch hit by capped blows) and is at most 1, so
  that the cap stays a promise. A hero without a main branch has neither.
- **A player's missile reaches a player 2 paces wider** (`pvp.json` `reach`). A cast at a player is a point: the client
  sends where the target stands, the server aims once, and nobody can lead, so two people circling miss each other as
  the bots did. A wider arrow for the Wind-Bow alone was tried as a content number: it moved its pack against monsters
  out of the band at every width that finished the fight. The near miss lands where the missile passes nearest, so it
  takes nothing from a companion or a monster in front. **The arrow is drawn as before:** it can be seen to pass beside
  a player who is hurt by it. Leading the target in the sim and the client's drawing would look better and is not built.
- **Chain Lightning still meets monsters only.** It is the Storm-Nib's weakness between players; making it jump to
  players is a behaviour, not a number. The branch's shares make up for part of it.
- **Beginners:** no class's starting two skills got slower than on `main`. Some skills a branch lends before level 15
  are slower than their old selves, the Strider's Shadow Fang by half; they were rebuilt with the branches and are left.

## Class branches, the Tamer's effects (2026-12-04)

Part of issue 403 ([skill-effects.md §4.12](content/skill-effects.md#412-the-tamers-branches)).

- **One new zone event, 53 `PackSign`** ([mmo.md](specs/mmo.md) §15.17), not client guesses. Who is Pointed, a Tandem
  blow, a turned foe, a beast that falls in its Tamer's place and the pack's stance must be read in a fight, and nothing
  on the wire said them: Pointed and Mirage are past the 16 status bits an entity carries, a companion's blow looks like
  its owner's, and a Damage event has no flag left. It changes no rule; the wire fingerprint is bumped.
- **A file a branch** for the layer, shapes, recipes, icons and sounds; the Tamer's branch recipes moved out of
  `skill-vfx.ts`, where the trunk's stay.
- **The Pointed mark, the Tandem blow and an enemy's ring are one layer for all three**, in the branch's colour: they mean
  the same whoever draws them.
- **Back to Back's half rings stand on the far side of each end.** Facing each other they lay under the great beast's body.

## Class branches, the Emberwright as the player sees it (2026-12-04)

Part of issue 403: the effects, icons and sounds of the Kiln, Frost-Ink and the Storm-Nib
([skill-effects.md §4.11](content/skill-effects.md)).

- **The resource switches go to their owner** (6 bytes in `PURSUIT`, [mmo.md §15.14](specs/mmo.md)) instead of a client copy of
  the rules: a count kept from casts alone drifts on a beat across a Frost Rule, on an interrupted cast and on a reconnect.
- **The branch's burn, floor and vent numbers reach the web** through the content generator (`BRANCHES[].resource`), so the plate
  never repeats them by hand.
- **What no event tells is read from the picture, and may miss:** a foe crossing a Frost Rule (it deals no damage), the Chill or
  Freeze Hammer-Tap eats, and a charge cut short (the caster's pose). Another player's Overheat and Temper are not shown.
- **One glyph file** (`ember-glyphs.ts`), on two effect pages ([skill-effects.md §6.5](content/skill-effects.md)): 24 shapes
  are more than a page holds. A branch stays whole on one: the Kiln and the Storm-Nib on `emberwright`, Frost-Ink on
  `emberwright-2`.

## Class branches, the Tamer (2026-12-04)

Part of issue 403: the Pack, the Great Beast and the Lead-Lash in the game
([class-branches.md](content/class-branches.md#the-tamer-as-built), numbers in [balance.md](content/balance.md)).

- **A companion past the places waits on the bench** and is not deleted: the refund takes Full Page back, and the third
  animal of an old Tamer would have gone with it. Choosing the Great Beast still lets the others go (P8's rule).
- **`callIn` is a threshold.** With 1, every Lash closed a fanned-out pack again at once and it never built Rapport. The
  Pack's is 40.
- **The branches carry their companions' strength as branch effects**, not as key passives, so that a branch is what it says
  from level 15: the great beast and the Lead-Lash's one companion are far too weak at the old numbers.
- **The Lead-Lash has Tandem from level 15** (60 % of a weapon blow); Bonded Hand adds 50 %. The design puts its boss damage
  on Tandem, which only the key at 40 gave.
- **Bound is the Pack's blow on several foes** (3.0 weapon damage, 3.5 paces, 6 s). Whipcrack went to the Lead-Lash.
- **A companion's blow on a player is capped at 40 %** for a class with branches, as a skill's with `players` is: a great beast
  took 53 % in one blow in `class_pvp`. The Glossator's soldiers and the story companions hit as before.
- **A ram may have `players`** and is aimed along a direction, so that it charges at a player too.
- **Small mechanics the drafts needed:** `beside_beast` (Side by Side, the Great Beast's speed), `tetherGen` (Firm Grip),
  `heldMore` (Long Lash), `petMost` (one companion), a haste where a leap lands (Reel In).

## The effect pass in pages (2026-12-04)

The one effect program took 9 s to link on Windows (D3D11, 76 shapes), longer with each class
([performance](performance.md#the-effect-pass-in-pages-2026-12-04); [skill-effects.md §6.5](content/skill-effects.md)).

- **Several programs linked side by side, not one**: the compile grows much faster than the shapes in a switch, so five
  of 21 to 39 shapes are all linked in 2 s. A switch written as `if`s links no faster.
- **All are asked for together.** Linking a class's page only when first seen would add a state to get wrong and save
  nothing a player would see.
- **Every program holds the shapes any fight draws** (`core`), so the quads can stay in their order: a draw ends only
  where two other pages meet. Groups without it took three times the draws at the 95th percentile. It costs compiling
  those 19 shapes in each program.
- **A page not linked yet leaves its quads out**, as the whole pass did before; no other shape stands in. A ring where a
  fan is coming would mark the wrong ground, and every page links sooner than the one program did.
- **Phones keep one program.** They compile it fast, and more programs are more for the GPU memory issue 398 was about.
  This narrows "One effect program still" below.
- **D3D11 draws each page once as it links**, outside the list the loading screen warms, which takes a frame of about
  0.6 s for each entry.
- **`pnpm check` holds a page to 20 shapes**, so that four branches written at once cannot grow one program unnoticed.

## Class branches, the Glossator as the player sees it (2026-12-04)

Part of issue 403: the effects, icons and sounds of Sketch-Guard, Red-Pen and Blank Page; what is drawn is in
[skill-effects.md §4.10](content/skill-effects.md).

- **The three corrections are three fixed slots**, held ones solid and missing ones dashed, told apart by silhouette
  (two lines, a solid drop, a hollow ring). They are apart from Debt by shape: round slots against strokes in fives.
- **A kind with no tally points is a correction.** The Bramble's doses use the same kind bits beside their points, and its
  trip cord the same `tallyKind` on a placed mark; both stay with their class.
- **What no message tells is guessed or left out** (skill-effects.md §4.10): Stand By You's ally, the weakest soldier,
  another hero's Words and formations. No wire, contract or sim change was made.
- **The held ink is part of the bar's length:** the fill is a share of the maximum plus what the soldiers took, and that
  end is hatched (`hud.resHeld`).
- **A mending Word's ring stays at the radius that mends.** A reading thickens it; only drying ink makes it grow.
- **The branch flows share `scripts/e2e/lib/class-fx.mjs`**; `warden-fx` was moved onto it.

## Class branches, the Strider as content (2026-12-04)

Part of issue 403: the second class with branches in the game ([class-branches.md](content/class-branches.md#the-strider-as-built)
has what differs from its design).

- **A missile of a running cast is aimed again when it leaves** (`run_cast::aim_again`): from where the caster is now to the
  point the cast aimed at. The aim of a cast is taken at its start, so an archer who circles its foe shot past it every time.
  Only casts that run (`cast_run`, `basic_run`) and had a foe or point aimed at; a moving target is not led.
- **A cast may leave Openings** (`openLeave`, Thread Through): otherwise the cast that opens a foe takes that Opening itself.
- **A branch's basic may run and give nothing** (the rule `basic_run`). A skill's `cast_run` is a field of its row, and Quick
  Shot is every Strider's.
- **Cords are laid things to `reserve_trap`**, and what springs by a blast or a drag gives Breath back as what a foe sprang,
  unless the blast has `springHeld`.
- **Openings may stay longer for one avatar** (`openLonger`) and hit harder (`openMore`).
- **Folded Arrow has a cooldown of 1.8 s**, against a loop of Breath on kill.
- **A missile's first step looks back to its archer's spot.** It leaves 0.6 paces ahead, so a foe standing on the archer, or
  a hair behind the way it faced, was passed over. Foes it already reached are reached in the same order as before.
- **A focused swing on a player is one blow.** The cap of 40 % of a life is shared by the cuts `openFocus` puts on one player:
  counted cut by cut, one Shadow Fang took 120 %.
- **The balance plans cast no ultimate.** Nightfall alone empties the pack, which says nothing about the branch.

## Class branches, the Glossator (2026-12-04)

Part of issue 403: Sketch-Guard, Red-Pen and Blank Page ([class-branches.md](content/class-branches.md), "The Glossator as
built").

- **Corrections are kind bits of the owned tally**, not statuses: they are the writer's own, take no status slot of the foe and
  go by the same 6 entries as Debt. So The Red Pen strikes at most 6 foes.
- **The finisher's multipliers sit on the trunk's Strikethrough**: only Red-Pen skills write corrections, so another branch
  plays it as before, and a borrower of Circle It gets the ×1 to ×2.6 of what they wrote.
- **A beam with `players` reaches players.** Without it the Red-Pen's finisher would do nothing in a fight between players.
- **The Word cycle has an ink of its own.** A basic attack primes the next Word, so a cycle kept in that field began again at
  Night with every flick.
- **Guests are not soldiers to the inkwell.** The First Draft's army reserves no ink and stays temporary under Pentimento, and
  so does Drawn Over's swordsman.
- **Numbers moved far from the design's first guesses** to put the three branches in the `class_dps` band
  ([balance.md](content/balance.md)): Blot, the Red-Pen's cuts and splashes, the Words and the soldiers' weapon share (also
  the Rough Sketch aspect's soldiers).

## Class branches, the Emberwright (2026-12-04)

Part of issue 403: the Emberwright's three branches as content
([class-branches.md](content/class-branches.md#the-emberwright-as-built) has what differs from the design).

- **Ruled Bolt "counts as standing still beside a nib" is one parameter** (`stillRod`, with `stillFor`), read where the
  standing is read, in place of a changed fork.
- **A fire dash across an own Frost Rule is one change of element** for Permafrost and stops one short of the Freeze: the
  third change must be a cast, or the Freeze would have nothing to land on.
- **Spark's Heat is a trunk number.** A basic that is both in the trunk and a branch's first has one set of parameters.
- **Hammer-Tap sweeps wide.** As a narrow blow on 5 the branch could not reach the pack band without a coefficient that
  broke the fight with one foe.
- **Flame Wreath hits far less** (1.1 to 0.4): with a rotation that casts it beside the pack it ended packs at once. The
  other numbers moved are in [balance.md](content/balance.md).
- **The class plans of the balance tests max the trunk skills off their bar,** or the tree's gates would drop skills of the
  plan when the branch is joined; both tests now fail if the bar lost one.
- **The Warden's end-to-end flow is shared** (`scripts/e2e/lib/class-branches.mjs`); each class's flow is its rows.

## Tether lines in the client (2026-12-04)

Part of issue 403, the client half of P7 ([client.md §10.5](specs/client.md)). No shipped skill raises a line yet.

- **The lines are quads of the effect pass**, as drop beams are. The fire lines and cords of placed marks are decals on the
  ground of the same pass; a tether runs at chest height, so its pieces are axis quads. No program and no draw call of its own.
- **The client guesses that a line snapped**: event 51 gives no reason for a cut. One cut before its time with both ends alive
  flicks, so a line given up (a recast, an empty bar) flicks too. One that ran out, or whose end died, just goes.
- **Two more shapes in the effect shader cost some link time on Windows.** Linked alone on an AMD 780M under Direct3D 11, five
  fresh browsers each: median 4.5 s without them and 5.4 s with them, the ranges overlapping (3.7 to 7.2 s, 4.9 to 9.1 s). It
  is part of the cold start there; measured before the Warden's and the openings' shapes joined, and not on Metal or a phone.
- **The sag shows the distance, not the dragged length**, which the wire does not carry: slack under 0.66 of the breaking length,
  taut past it. On a shared line that is about where it stops splitting (4 of 6 m).

## Class branches, companion orders on screen (2026-12-04)

Part of issue 403 ([mmo.md §15.17](specs/mmo.md)).

- **The ram's lane is drawn from the cast event**, not from a new event: the beast, the target and the hit delay are on the
  client already, and the lane's length and width are the skill's. A fork that changed them would not show.
- **Three spare bits tell the owner what its build does** (one life, great beast, nothing may be drawn). The client could
  guess them from equal life fractions and timers, and would guess wrong.
- **The time left closed in is the resource over the drain.** It counts no regeneration, so it errs on the short side.
- **The great beast is drawn at its base `greatSize`**, from the content, as the flag says only that it is one.

## Openings on the screen (2026-12-04)

Part of issue 403, the client half of openings ([mmo.md §15.16](specs/mmo.md)).

- **A returning missile needed one event.** Avatar missiles are drawn from the cast alone, and a client cannot work out
  when one turns, where it is then or where the caster stood: forks and a caster's own standing decide that. The server
  says it once a turn, 22 bytes.
- **The way back is a plain arrow.** The Bristlehog's quill, flown backwards, read at a glance as pointing the wrong way.
- **The mark stands on the foe, not on the ground,** where the target ring, the rank rings and the telegraphs already lie.
- **The signs hang beside the plate on a desktop and sit on the bar on a touch page:** upright there is no room beside
  it, and under it is the quest tracker.
- **Where a waiting missile lies is not drawn.** The server tells only the turn.

## Class branches, the Warden's mechanics as drawn (2026-12-04)

Part of issue 403: [skill-effects.md §4.9](content/skill-effects.md) has what is drawn.

- **One effect program still.** Seven shapes join its switch, as every effect does: a program of its own for each would cost older iPhones the GPU
  memory issue 398 was about.
- **A tally stands beside the head, not over it.** Damage numbers rise over it, and a player has a name plate there.
- **The writer of Debt on you is marked in the world, the count is also in the HUD.** The mark says whom to run from; the list works when the writer is
  off the screen. On a phone the list has no strokes: with them a name did not fit beside the target's plate.
- **Whose line it is, is the client's guess.** The wire names the owner, not whether they can hurt the hero. Duel, PK state, the colour of the name and
  who struck the hero lately decide it. Wrong at worst for the first blow.
- **What a blow or a payout was worth is read from the events and the owner message**, so the wire has nothing new.
- **A standing hero turns as the server turned it** (`predict.rs`). A cast turns the hero to its target on the server; the client kept its own
  yaw until the hero walked, so the barrier of Keep the Door stood behind it. While it rolls the client's yaw stays.

## Class branches, companion orders (2026-12-04)

Part of issue 403, mechanic P8 for the Tamer ([mmo.md §15.17](specs/mmo.md)). Nothing shipped uses it.

- **"Closed in, build none" covers everything a cast or a hit generates**, the Lash's own included. Else a Lash every 0.5 s fills
  more than the drain takes and the pack never has to go out. Regeneration, triggers and tonics still work.
- **The one life bar is the sum of the companions' lives.** A sweep is as bad as before and a single blow three times less so,
  which is the design's weakness read plainly.
- **Nothing shortens the wait** of a fallen pack or of the beast that took a blow, not Redraw nor Crowded Margin's revive: else the
  key passive would cost nothing.
- **Only a blow is taken by the beast.** A burn or a bleed that kills still kills.
- **"Only Tandem blows give Rapport" is the rule itself** (`on_tandem`), not parameters set to 0 on every generating skill.
- **A branch may carry effects.** "The Mastiff is the only companion" holds from level 15, and no skill or passive of the branch
  is sure to be learned then.
- **The Wide Net is cast around the foe a companion takes**, not around the companion, which may still be on its way.
- **The great beast is as wide as its row says** and counts as one companion: filling the slots is that nothing else fits.
- **Left out:** a Lash that is shorter and faster beside the beast; Tandem against players (there is
  none, so a Great Beast fighting players gets no Rapport).

## Tethers (2026-12-04)

Part of issue 403, mechanic P7 ([mmo.md §15.14](specs/mmo.md)). No shipped skill uses it.

- **A turned foe also walks to its neighbour and drops its swing.** `mirage` alone redirects only an attack the monster starts at
  its own target: in a 3 s turn, on a 2.4 s cooldown or out of reach of the holder, it often struck nobody. The Cyborg's
  Hallucination is unchanged. Specials are not redirected.
- **A dragged line is as long as the foe was away when hooked** (3 m at least), so a hook yanks nothing: walking away drags.
- **A Stonehide foe counts as a boss does:** it is not moved and deals `tetherLess` less.
- **Resource for lashing the held foe is a resource rule** (`on_tether_hit`), not a parameter of the line, so a borrowed skill gives
  a second branch none of it.
- **A shared blow is split once**, after the struck end's defences; the other end takes its part as it is.
- **No client work and no perf compare:** the netcode change is the scope of one new event that no content raises yet.

## Class branches, footwork and openings (2026-12-04)

Part of issue 403, the server half of mechanic P5 without casting on the run ([mmo.md §15.16](specs/mmo.md)). Nothing shipped
uses it. Where the design left room:

- **Behind is the rear 120°.** A monster turns to whom it fights, so alone it is seen after a dash through it and in a party.
- **Players are open only after an evade or a blow that missed a slip,** never from behind or while held: turning on someone
  is free in PvP. And only to skills with `players`, so the 40 % cap holds what an opening adds.
- **An opening is taken by a cast, not by a blow.** Both cuts of Twin Cut crit on it. The next cast on that foe waits 1.5 s.
- **"All its cuts go to one foe" is the swing's `targets`.** A row that spreads three cuts over three foes puts three on the
  open one.
- **A loaded shot is no status.** A status runs out and the shot must wait; it is a flag with a bit on the wire.
- **`openOnly` rules the blows of casts,** not companions or a trigger's explosion.
- **"Comes back after 1.5 s"** is counted from the shot leaving, and it flies to where the caster is at that moment, in a
  straight line.

## Class branches, rods, cords and waiting doses (2026-12-04)

Part of issue 403: the rest of P4 and P6 and the upgrade forks a parameter covers ([mmo.md §15.15](specs/mmo.md)). Nothing shipped
uses them.

- **A rod is a placed mark, and its charges are the skill's.** No second pool and no wire field; the 4 slots an avatar has are enough
  for 2 rods or 2 crossed lines.
- **A crossbar is two marks tied into one rule**, not a new shape: the client draws it from the two events it already knows.
- **A dose is worth what the writer's latest dosing cast says**, one number an avatar, not one a point: a record a point would be an
  array for each of 768 entries for a difference of a rank at most. The weapon's middle is used, so a dose does not roll.
- **Doses land on a step in, never on standing.** Else a zone dropped on a dosed foe would be a second cash with no setup.
- **A snap line stuns a player** where it freezes a monster: players are never frozen (riders allow no freeze), and without a stun the
  upgrade would do nothing in a duel.
- **"If no nib is in reach it jumps only 2 times"** is read as: the bolt jumps `bareJumps` times until it has gone through a rod. A
  chain that may come back through a rod takes a fresh foe first.
- **A trap laid again arms 0.5 s at least**, so that one foe that stands still does not take all six at once.
- **Left for later**, with the mechanic they need: Ruled Bolt "counts as standing still beside a nib" and the loss of that bonus (P5's
  *still* condition, not built); a Venom Wire giving its Breath back at the first crossing only, and Venom Burst's springs returning
  only the held Breath (P9's reserve).

## Casting while running (2026-12-04)

Part of issue 403, mechanic P5 ([mmo.md §9.3 and §15.14](specs/mmo.md)). Nothing shipped uses it.

- **The server tells the window, not only that a cast slows.** With the `SLOWED` flag alone the client replays the slow up to its own tick
  and is wrong at both ends of every cast. The share and the last tick, sent once, make the end exact.
- **The start is not predicted.** The client would need the cooldown, the cost and the attack speed of the cast, and an action
  stamped with its tick as the evade is, which delays every shot by the input lead. At 85 % a start learned late costs 0.2 units at a
  round trip of 150 ms. A correction of that size shows in one step; closed a tenth a tick, it does not.
- **`cast_run` is a field, not a parameter.** The buff needs it on a status, which has no parameters, and a skill has it the same way. The
  price: a fork or key cannot change it with a `param` effect, only by giving a status that has one.
- **Other casts stay as they are**, at 20 % and with their corrections. They could be told the same way; that is a change to
  how every class feels and a task of its own.
- **The pursuit walk ignores it**, as it ignores the slow of a cast.

## Class branches, the Warden as content (2026-12-04)

Part of issue 403: the first class with branches in the game ([class-branches.md](content/class-branches.md#the-warden-as-built) has
what differs from its design).

- **A blow on a player is capped at 40 % of full life, for skills with `players`.** A skill's damage to a player is the one to a
  monster, and Earthsplitter or a full Debt killed a caster of the same level at once. A scale would have made the small blows of
  the same Warden useless; a cap only takes the peak. It counts for the Warden's skills alone: the other classes get it with their own
  opt-in. Until then their biggest blows still kill a Warden in one, as before.
- **A collected Debt is capped by itself**, not together with the blow that collected it, so that writing is worth something in a duel.
- **The three branches are held to the band each, not to the old Warden.** [balance.md](content/balance.md) has both. The Ledger is the
  single-target branch and the weakest in packs, Wall and Cinder the other way round.
- **`dmgVsBleeding` on the Warden's mastery boards became `dmgVsInjured`.** No Warden skill makes foes bleed any more.
- **The key passive Hearth's Wrath is gone**, with no row left under its id. It belonged to no branch, and a save that had it gets its point
  back with all others.
- **The branch count on the choice card left one rank out.** The main branch's basic has a rank that cost nothing, and the card said one
  point more would come back than did.
- **Debug builds go through the rules of play** (`BUILDS` in the sim's `systems/debug.rs`). A preset that wrote ranks straight into
  the sheet would lose them at the next zone load, and nobody would see why.

## Class branches, the Warden's mechanics (2026-12-04)

Part of issue 403: the tally, the placed marks, the soak memory and the brace ([mmo.md §15.14](specs/mmo.md)). Nothing shipped uses them.

- **The tally is no status.** Entries are per writer and a foe has eight status slots for everybody, so ten Ledgers on a boss would have
  pushed out its stuns. It also moves, grows and is cashed, which no status does.
- **A full tally refuses the seventh foe** instead of dropping another: in a pack the sweep would push debts round and none would grow.
- **A payout is not a blow.** It ignores armor and cannot crit, on monsters as on players, so collecting late is worth what was written and
  no more. It does read the collector's damage stats; otherwise it would fall behind with every item.
- **Only stepping in counts.** With a burst a second for standing in a line, the best play would be to stand on it, not to pull foes
  across.
- **At most 24 Resolve in *any* second**: a ring per tick, because windows that start on the first crossing paid twice at their edge.
- **Marks are told by an event, again every 2 s**, not as entities: an entity record has one point, and a second one would have widened
  every monster's and player's. The price is 11 B/s a mark for each client near.
- **The tally shares the `PURSUIT` section.** The mask of `OwnerState` is full, and a wider one costs a byte in every message; this way only the
  messages with a pursuit pay one.
- **What others wrote on a player is sent to that player too**: the design wants the victim to see the count and run.
- **A heavy blow is a telegraphed one**, from a flag the specials set. Damage alone would depend on armor, so `heavyAt` is only the way for blows of
  players, who have no telegraph.
- **A second tap ends the brace only after its free time**, so that tapping in a hurry does not throw away the window it is for.
- **Walking while bracing is not slowed**, so the client predicts it as it is. A row's status may slow it.
- **Changed from the fork list:** Undertow pulls everybody in the whirl with the old `pull` (metres a second), not only debtors. Wide Threshold is
  the old `sheltered` (30 % less from all sides). Scorching Border's slow is also on the beam's own ticks. Torn Margin is a circle over the cone.
  Chalk Counter is more damage per tenth of life soaked, in the unit of `spendBarrier`, not the points themselves.

## Class branches, the layer (2026-12-03)

Part of issue 403: the choice of a main and a second branch, with no class using it yet
([class-branches.md](content/class-branches.md), which also has the rules as built).

- **Data, not code:** a class has branches when `content/branches.json` has its rows. A class without them has no node with a
  branch, so every check passes through and it plays as before. A test uses the Warden with
  made-up branches.
- **One open question per node.** `Branches::node_open` answers it for learning, the bar, loadouts and what comes back after
  a choice. The client's `branch-rules.ts` is a copy to explain and preview; the server decides.
- **A `first` field, not "the first core skill".** A branch may have no skill in the core group, or its order may change.
- **The free basic is a point, not a free rank.** The main branch pays one more skill point and its basic always has rank 1.
  So the count of spent points stays the sum of the ranks.
- **Returned points can shut trunk nodes.** A group opens by the points above it. When the choice takes points away, trunk
  nodes in a group that is no longer open come back too; otherwise a tree no player could build would stay, and block refunds.
- **The choice needs no NPC, a change does.** A first choice or an empty second place is free anywhere out of combat. Replacing
  a branch is a respec: at the Sage, free below level 20.
- **In the journey JSON**, so there is no migration, and a save without it has none chosen.
- **The tree version is per class.** It was one number for all, so each class's release would have refunded everybody. All
  start at 6, the old number.
- **Not built:** the new skills and their mechanics, and the class-coded resource effects of `resource-fx.ts` per branch.

## Player riders: a skill may put capped statuses on players (2026-12-03)

Part of issue 403, for the class branches. The rules are [mmo.md §15.13](specs/mmo.md). Nothing shipped uses them yet.

- **One field, off by default:** `players` on a skill. Without it a hit on a player is damage only, and a dash, trap or mark does not see
  players.
- **The caps are code, the scales data.** 30 % slow, 0.6 s hold and 8 s immunity are constants of `riders.rs`, so no row can pass them.
  The shares of damage over time and payouts and the healing switch are `content/pvp.json` (0.5, 0.5, off). **The two shares are first
  guesses**; the PvP table of the balance step sets them.
- **A shut gate ends a status; it does not pause it.** Pausing would let a bleed go on after a visit to town or a death. A direct hit has
  no such memory either. So a source that dies or logs out does not kill afterwards.
- **The immunity is a timer, not a status**, so it costs none of the eight slots.
- **Own entries per source** for marks and damage over time. Merged, a weak burn would have taken the credit for a monster's strong one,
  and PK points with it.
- **A debuff with stats of its own is refused on players**: its numbers would go round the caps. A freeze too; a frost branch uses `stun`.
- **Traps ask for players only when they opted in.** An armed one walks the avatars each tick, distance first, as a missile does. No
  shipped trap does.
- **Fixed on the way:** the PvP step cleared the tick's kills after the blows had landed, so the room never saw one and no `pk_kills` row was
  written. The list is now cleared as the tick starts. PK points, flags and penalties were right before.

## Common stand-ins for the monsters that are only meshes (2026-12-03)

Part of issue 400. With the figures as meshes off (iPhones and iPads, `?meshfigs=0`) the ten `def.meshOnly` monsters were still meshes. Now a
raymarched **stand-in** draws them there, and their models and clips are not fetched.

- **Four bodies** (`pencil/stand-ins.js`): two legs, four legs, winged, a lump. An archetype names its body and its numbers in
  `def.standIn`; its pencils, size, rank rim, flash and hover are its own. They play the clips' poses: a blow lands at the middle.
- **One program for all of them.** The numbers are a uniform set for each archetype's batch, so one more monster adds no program (it
  was one each). The sprite cache takes the stand-in's own, smaller sphere.
- **With the meshes on** the stand-in is what is seen before a model is ready, or after it failed, in place of the smudge.
- **Not copies:** a wing, a mane or a robe tells the kind; the Ink-Drake has four legs. Frame cost was not measured. Better shapes are in the issue.

## Flat varyings take the first vertex (2026-12-03)

For the figures that lost their bodies, turned black and lagged on an iPhone 13 (iOS 17.7, next entry). **That this is their cause is likely,
not proven:** WebKit 17.4, the current WebKit and Chrome on a Mac draw the same figures whole, before and after this change, and no iPhone
has run it yet. The numbers are in [performance.md](performance.md#flat-varyings-on-metal-2026-12-03).

- **What happens on Metal.** In WebGL a `flat` varying takes the value of a triangle's last vertex, in Metal of its first. So ANGLE rewrites
  the indices of every draw whose program has one, in a compute pass before the draw, into a scratch buffer as large as the largest such
  request so far. The figure meshes are by far the largest requests, and the only ones that start inside their index buffer (a level of detail).
- **Why it fits.** Without the meshes' body draws a Mac shows what the iPhone showed: a black Sprout, and a hero of gear pieces only.
  `?meshfigs=0` is good on the phone. Gear and props go through the same rewrite with small requests from the start of their buffers, and
  are drawn right. WebKit has had faults in this rewrite before (bugs 230107, 246335, 286297, 286648).
- **The change.** `createContext` (`vendor/gfx/gl.js`) asks for the first vertex with `WEBGL_provoking_vertex`, and ANGLE then rewrites nothing.
  An indexed mesh turns its triangles as it uploads them (`flatIndices`), so a `flat` varying keeps the vertex it had. The strips need nothing:
  their `flat` values are the same at every vertex of an instance. Without the extension all is as before.
- **It covers the ten monsters drawn only as meshes**, the gear and the props, on every device.
- **iPhones stay on raymarched figures** (`MESH_FIGURES_IOS`) until one shows the meshes whole, and without lag, with `?meshfigs=1`.

## iPhones and iPads draw the figures raymarched for now (2026-12-03)

**Temporary**, until the meshes are drawn right there. On an iPhone 13 (iOS 17.7) the figures as meshes lost the hero's body, drew a
Sprout almost black, and lagged. With `?meshfigs=0` its owner found the same build good and without lag. The likely cause is in the entry above.

- **`MESH_FIGURES_IOS`** (`apps/web/src/features/mmo/mesh-figures.ts`) is false: the default on iOS and iPadOS, whatever the browser. Android
  and desktops stay on meshes.
- **A device's choice still wins:** `?meshfigs=1` or `0`, kept for the next visits. An iPhone that was once opened with `?meshfigs=1` stays on
  meshes until it is opened with `?meshfigs=0`.
- **The ten monsters drawn only as meshes** (`def.meshOnly`) are drawn by their stand-ins there (entry at the top).

## Phones make only the figures they show (2026-12-03)

After the meshes went live, iPhones (an iPhone 13 on iOS 17.7) lost the WebGL context a few seconds after the load or in the first zone,
then Safari gave up on the page. The likely cause is memory: WebKit ends a GPU process that takes more than its share. Nothing was measured
on a real iPhone; what was is in [performance.md](performance.md#phone-memory-2026-12-03).

- **`PencilView`'s `sparing`**, on for touch devices and iPadOS: a raymarched figure's program is made only for what the zone shows
  (`wantFigures`), one at a time, and not where its meshes are drawn. Before, all of them were made behind the title, also those that the
  meshes replace. Off there: desktops, and ANGLE D3D11, which has its own list and wait. The first-load screen does not wait for them.
- **A figure in view waits 2 s at most** for its meshes; then its raymarched program is made and drawn until they can go on out of view.
- **The sprite cache's atlas is 2048 wide** there while the entity target is small (it is at Graphics Low): half the memory of the atlas
  and its depth. A cell's size is the same; a crowd that does not fit is drawn live, as before.
- **A linked program's shaders are detached** (every device), so the driver may drop them.
- **No reload after a lost context:** a page that runs out of memory would loop. The notice with its button stays.
- **Not done:** programs are still kept for the page's life, so a phone that visits many zones collects their figures' programs.

## Five beasts: Sketch-Wyvern, Charcoal Manticore, Ink-Drake, Crosshatch Fiend, Tatter-Cloak (issue 338, 2026-12-03)

Made as the four before them: meshes only, the kinds of special that were there, a share of packs that were there
([where they stand](content/bosses.md#the-five-beasts-2026-12-03), [how they are drawn](content/skill-effects.md), [their cost](performance.md)).

- **A `cloud` can hit as it lands** (`burst`, a share of a blow), the one addition to the sim. It serves the Drake's spit and the Cloak's seal:
  a marked circle that hurts, then a hazard in the same circle. `burst` is one more name in the open list of a special's parameters, so the
  tables' shape, the wire and the render contract stay. The content hash changes: the server and the web go out together.
- **The Drake's drop is drawn, not simulated.** It leaves the mouth 0.3 s before the sim hits. Nothing can stop it on its way.
- **The Cloak's two attacks share one timer** (`near_special`): the seal from afar, the dart from near. It keeps its distance, and its blow in
  reach plays the dart's clip.
- **The puddle and the stain are drawn by the client's moves**, from the telegraph. Who did not see that sees the hazard as any other.
- **The Fiend and the Cloak are always elites**, with the rank a pack's entry can ask for, one in five. Their rows are an ordinary
  monster's, which the rank makes stronger.
- **A figure's sprite cell fits its pose** (`baked/clip-boxes.ts`), no longer one sphere round every clip. The arms over the head in a
  slam, or a body lying dead, do not make the standing figure's cell larger. Ten Blot-Ogres cost
  0.2 to 0.35 ms more than ten mantlets now, not 1 ms. Ten Fiends cost 0.3 to 0.45 ms more: accepted, for an elite. Larger cells would
  have made the atlas larger for 0.2 ms.
- **Left out:** anything that needs a system of its own (materials, an opening jaw for the Manticore, the quill leaving the Cloak's hand).

## The Ink-Horned Warden: a new figure and new words for the Overdrawn Colossus (issue 338, 2026-12-03)

The owner found the Colossus too much like a robot. It is now a horned, winged beast with a new name. In the game it is the same
monster: id, quests, places, numbers, skills and drops. The content hash and the wire stay, so a **web-only deploy** is enough.

- **Drawn only as meshes** (`def.meshOnly`, `pencil/baked/horned-warden.ts`), also with `?meshfigs=0` (until the stand-ins, above). Nobody sees the raymarched Colossus
  again, so its SDF and rig are gone, and `baked/mesh-def.ts` with them: no archetype has two figures now. While the files come, a smudge
  stands in. If they fail, it stays.
- **Ids stay** (`overdrawn_colossus`, `colossus_hand`, archetype `colossus`): saves, quests and the hash name them. Files and code are
  `horned-warden`, not `warden`, which is a class.
- **Its pencils are in the renderer**, not in its row in `content/monsters`, whose colours are part of the content hash. `creatureFromRow` takes
  an archetype's own `pencils` over the row's. Its marks and warnings are in its sanguine.
- **What the client knows:** the horn burns from 55 % health, read from the health it has. The wild idle plays in the enrage, whose
  50 s the client counts from 25 % as its red ring does. Both are bits of `extra` that only the client sets.
- **The call at 55 % is 1.4 s long**, its clip's length, and only drawn: a move or a step of the sim ends it.

## Four monsters that are only meshes: Plumb-Knight, Charcoal Hound, Lock-Box, Blot-Ogre (issue 338, 2026-12-03)

The owner wants more kinds of monsters, soon. So they use the kinds of special, the spots and the figure path that were there
([where they stand](content/bosses.md), [how they are drawn](content/skill-effects.md), [their cost](performance.md#four-monsters-that-are-only-meshes-2026-12-03)).

- **No raymarched figure** (`def.meshOnly`): `?meshfigs=0` drew them as meshes too (changed: stand-ins, above). Until their files have come a smudge stands in, and they
  take its place in view, where a raymarched figure would first have to be out of view.
- **A `slam` can open ahead only** (`arc`) **and stun** (`stun`), instead of a new kind. Its mark is a new value of the Telegraph event's
  shape with the angle in `flags`, which was a lane's width: no new message and no new field. `CONTENT_FORMAT_VERSION` is 39, so the server and
  the web go out together.
- **The Lock-Box passes for a chest on the client alone.** It is a monster on the wire, so a changed client can see through it. That is
  accepted for an ordinary monster. `still` keeps it at its spot in the sim.
- **The Blot-Ogre's level 1 is 1,382 triangles**, over the 800 of an ordinary monster, as the task allows for it.
- **Ten Blot-Ogres near the camera cost about 1 ms a frame more than ten mantlets** (M4). It was accepted: a pack has one or two. The
  entry above mends most of it.
- **No spot has more monsters.** They took a share of the packs of 13 spots no quest, bounty or event names, and nobody lost all of theirs.
- **Left out:** the materials they would drop, the hound's smudges on the ground, the knight's lasting scratches and the ogre's
  knockback. Each needs a system of its own.

## The figures as meshes are on for everybody (issue 338, 2026-12-03)

`MESH_FIGURES` is true. The owner's rule was: better than the raymarched figures is enough. On the M4 the whole frame is
1 to 15 % lighter with 10 and 40 figures and level with one; on the Radeon 780M, measured before the lighter bakes, 10
figures were 1 to 12 % lighter and 40 were within -8 and +4 % ([performance](performance.md)). No phone was measured.

- **Going back:** `?meshfigs=0` on one device (kept for the next visits), `MESH_FIGURES` for all. The raymarched figures
  stay in the build: they also draw what `RAYMARCHED_ONLY` names, a figure whose files have not come, and one whose file or
  program failed.

## Lighter bakes for the creatures over their triangle budget (issue 338, 2026-12-03)

The owner wants the meshes live soon, with no deep check: better than today is enough. So today's shapes are baked
again with fewer triangles, and no replacement models were looked for. `MESH_FIGURES` stays off and the drawing is
unchanged. Numbers: [performance](performance.md#lighter-creature-bakes-and-the-m4-2026-12-03).

- **Budget** (`budgetOf` in `apps/web/tools/bake-creatures.mjs`): a boss 6,000 triangles at level 0 and 2,000 at level 1;
  an ordinary monster, a pet and a companion 3,000 and 800. 30 figures were over and are baked again. The drops, the arrow
  and the figures already under keep their files, byte for byte.
- **How:** the same grid and surface, then the smallest simplifier error, one for the whole figure, that brings a level
  under its budget (a search, at most 120 mm). Level 1 goes on from level 0. One error for all parts spends the triangles
  where the shape needs them, and no part gets its own number by hand.
- **Colour borders hold:** a vertex carries its pencil into the simplifier (`materialWeight`), so an eye or a spine does
  not smear. It is why a few bosses that were under the level 1 budget have some more triangles there than before.
- **Left out:** `colossus`, whose meshes are a model of their own (next entry), and the hero.
- **No shape needed more than its budget** at play distance. The weakest, if a model is replaced later: `draftbow` and
  `draftsword` (the bow and the stick on the back are thin or gone; mostly so before), `bristlehog` (ragged spines and
  ear at level 1) and `last_frame` (its picture is shaded wrong as a mesh, also before).
- **A lighter bake does not take a rig off `RAYMARCHED_ONLY`** (`pencil/baked/creatures.ts`). Those are raymarched for how
  they move, not for what they weigh.

## The Overdrawn Colossus as a model of its own, with its moves (issue 338, 2026-12-03)

Its figure and its files were replaced by the Ink-Horned Warden (entry above). The path of the clips is as here.

The colossus baked from its raymarched figure is 29,020 triangles at level 0 and 4,620 at level 1, against a boss' budget of 6,000 and
2,000. Its meshes are now a model made from a CC0 one (the Golem Knight, `THIRD_PARTY_NOTICES.md`): 3,374 and 1,082 triangles, its own proportions, inked edges and clips
([performance](performance.md#the-overdrawn-colossus-as-meshes-2026-12-03)).

- **Two figures, one archetype.** `MESH_FIGURES` stays off, so `colossus` keeps its raymarched figure. `baked/mesh-def.ts`
  attaches a second definition (surface GLSL, bounds, model) that the mesh path takes when the switch is on. An archetype that is
  drawn only as meshes (`def.meshOnly`) has no such fallback.
- **Motion is clips, not the SDF's pose.** `pnpm bake:monsters` (Blender, by hand, not in `pnpm check`) writes the `.glb` and
  `.clips.bin`. The rig's GLSL picks a clip from the wire's action, and from the poses `colossus-moves.ts` sets for the moves the wire only
  names as a special. The game's size, reach, timings and damage are the old ones.
- **Every player sees the new marks**, with the switch on or off ([skill effects §4.7](content/skill-effects.md)). The raymarched figure has no
  poses for the moves and stands through them.
- **No level 2.** Level 1 is 1,082 triangles and the hulls always use it, so its parts are closed.
- **Left out:** a mark for the enrage that the wire confirms (the client counts its 50 s from 25 % health), a flinch when it is hit (the
  clip is in the file, nothing asks for it), sounds of its own.

## The figures' data are uniforms, the hulls coarse (issue 338, 2026-12-03)

On a Radeon 780M (ANGLE D3D11) the figures as meshes cost up to 92 % more a frame than raymarched. They now cost no more, but
for 2 to 4 % with 40 figures at Low on a phone's size, which lighter models remove. The switch `MESH_FIGURES` stays off.
Numbers and pictures: [performance](performance.md#radeon-780m-after-the-fix-no-uploads-coarse-hulls-2026-12-03).

- **No upload in a frame.** The creatures' instance buffer and the humanoid's two textures are gone. A draw takes up to 8
  figures (`FIG_BATCH`), their 32 floats each as uniforms (`uFig`, 64 vectors) and which of them it draws as 4 bits an instance in one
  integer (`uWho`), so nothing is sorted or copied twice. Both stages read `uFig`: a vertex passes on
  one number for its figure in place of seven flat vectors. More than 8 figures of a model in one round are several draws; the sprite cache
  refreshes two or three cells a frame. This was the largest part of the gain, with the same picture.
- **The hulls always at level 1**, whatever the body's level: a line needs only the outline. Close up at High the contour
  is a little angular; the owner accepts a look that differs from raymarched if it stays clean.
- **No depth prepass.** The body writes its depth with its colour. The meshes are closed and cull their back faces, so little is
  shaded twice, and a live boss is 29,020 triangles. An older form with the multisampled outline was slower without it on an M4 (P2, below);
  with the hulls the M4 saw no difference. If a close figure turns out dear there, the prepass is the thing to try again.
- **No level between.** Every model over its budget (a boss 6,000 triangles at level 0 and 2,000 at level 1, others about 3,000 and 800)
  is being replaced. `creature-bench --phase=cost --budget` draws those at level 1 as a stand-in.
- **Not needed, not tried:** a ring of buffers, a pose computed once a part in place of once a vertex, levels by triangle size.

## The figures' lines are hulls in their own draw (issue 338, 2026-12-03)

The owner's rule for #338: meshes are worth it only if they cost no more than raymarched. The figures as meshes
(below) cost 26 to 79 % more in the entity pass with 10 and 40 figures, and the cause was the outline
(`baked/outline.ts`): six passes a round (a 4x multisampled draw, two resolves, seeds, rows and ink), each costing
about the same on a tiled GPU whatever its area. The four mesh-only monsters have no other path, so that cost would
reach every player once they ship. Numbers: [performance](performance.md#figures-as-meshes-lines-as-hulls-issue-338-2026-12-03).

**Chosen: no screen-space pass.** `baked/direct.ts` draws each figure straight into its sprite cache cell or onto the
entity target, in the render pass already open there, three times with the same mesh and pose:

1. **The body** (depth first then, no longer: above), its colour and aux, half a pixel fatter than the SDF's hit.
2. **The contour**: the mesh's back faces pushed out along the smooth normals the bake keeps (`aOut`) by the line width,
   or by the second stroke's reach (1.85 widths) where the stroke noise lets that stroke show, per vertex. A fragment
   knows how far it is from the hull's own outline from how fast the hull turns from the eye there, so it gives
   entities.js's `minD` and the same pressure and faint second stroke as the raymarched line, from the same noise.
   One flat depth behind the figure: hidden by its own body, drawn once where its layers overlap.
3. **The inner lines**: the same at 0.6 widths at its own depth plus `INNER_STEP` (1.5 widths), drawn only over what is
   already drawn, so a limb in front of the body puts its line on the body beside it.

The atlas has a 16-bit depth buffer. Each cell is cleared (colour and depth, scissored) as it is drawn, and its depth is
discarded after. `baked/outline.ts` is deleted, with its programs and warm-up. The switch (`MESH_FIGURES`) stays off.

**Directions not taken** (not prototyped: the first one met the goal by the whole frame, and these keep a pass or
more). One pass with a fixed number of taps round each pixel (direction 2) still needs the figure's
own resolved target, so two of the six passes remain; the world's ink pass drawing the figures' lines (direction 3)
needs their depth and ids in the scene's targets, which the sprite cache's cells are not. Fewer rounds (direction 4)
matter only while rounds are dear: with no pass of its own a round is just its draws. Low and High use the same form.

**What is left.** On the M4 the whole frame is no heavier with meshes in any case, Low or High, desktop or phone size.
The entity pass's fence time at phone size and Graphics Low is still 10 to 28 % more with 10 and 40 figures. With no
hulls at all it is still 5 to 20 % more, so the rest is the mesh draws themselves (three programs a pass, a draw for each
level of detail and part set), not the lines. A real phone GPU must say which of the two numbers is the nearer one before
the switch goes on.

**The look**, against raymarched, at play distance on a phone and a desktop and over 8 frames of a run: the same weight,
pressure and inner lines, no gaps at corners, no shimmer. Close up:

- **The colossus (boss):** its contour is thinner and patchier at the block edges, with some pale fringes, and it has
  no soft halo (the outline's meshes had none either).
- **The hero:** fewer faint second strokes.
- **Flat faces** keep the mesh's facets at their edges, where the SDF is round.

**The bench drew no heroes.** `creature-bench.ts`'s cost crowd made its heroes with `grow` 0, which the entity pass
skips, so #383's crowd was creatures only. They are drawn now; the numbers before and after are not comparable cell for
cell.

## The raymarched world is gone (issue 338, 2026-12-03)

The owner, after the mesh world on a phone: make the new one the default and "remove the old one". The ground, the sky, the
sea, the props and the sun's shadow are meshes now, and nothing else. Numbers:
[performance](performance.md#the-raymarched-world-removed-2026-12-03).

**What went**

- The world program and its pass (`passes/world.js`: one stage, and two on ANGLE D3D11), the march's GLSL, the passes that mixed
  the two (the terrain alone with marched props, the props alone on a marched ground), and what only they used: the trace target, the
  prop cells' second texture, the steps per quality, `worldSplit`.
- The switch: `MESH_WORLD`, `?meshworld`, `MeshWorldSwitch` with its fallback and its `late` way in at a zone change, `__debug.meshWorld`
  and `meshTerrain`, `?meshProps`, `E2E_MESHWORLD`, the benches' old side. `app/legacy-mesh-switch.ts` clears the kept key
  (`mmo.mesh_world`) off devices.
- **Kept:** the figures, which are still raymarched (entities, shadows, sprite cache, hero stage, title). The props' distance fields, for
  `pnpm bake:props` alone: they are a file of their own now (`vendor/world/prop-shapes.js`), and the shipped code holds only the props' paint.
  The shader the bake compiles is the same text as before, byte for byte.
- **The world's code is in the boot's own files**, not in two chunks fetched behind them: every page needs it, and a chunk that does not come is
  one failure more. The loading screen counts its bytes.

**What happens when the world cannot be drawn.** Before, every failure ended in the raymarched world. Now each has an end of
its own ([client.md](specs/client.md) §12.3; `pnpm e2e draw-failures` forces them in Chrome and WebKit):

- **`props.bin` does not come, or comes broken:** five tries with growing waits (1, 2, 4, 8 s), then a message with Try again. The limit
  of a try is 15 s *without a byte*, not a time for the file: a slow phone link takes a minute for it and is right to. The message comes after about 16 s without
  a connection.
- **A deploy took the file away:** the page reloads when the web says it serves another build, once for each build, with the mark that
  the version watch already keeps (`mmo.versionReload`). With no newer build, or after that reload, it is the message. The file's name is its
  content's hash, so a deploy that does not bake the props again leaves it where it was.
- **No `DecompressionStream`:** `fflate` (MIT), 2 kB gzip, a chunk that only such a browser loads. It is asked by making a raw
  stream, as Chrome 80 to 102 has the class without `deflate-raw`.
- **A program or a target of the normal form fails:** Graphics Low with the low pencil (`LOW_PENCIL`) for the visit. It is the only other form
  there is, half the bytes a pixel and other shader text, so a driver that stumbles over the one may take the other. The stored setting is
  not touched: the next visit tries again, after a driver update it may work. Settings says what is drawn. This needs a link *status* of false on a
  living context, or a framebuffer the GPU calls incomplete (or out of memory): a link that takes long is waited for, and a context
  lost in between is the lost context's notice.
- **The low form fails too:** a message that says what may help, with Try again. Not tried: the normal form when Low was the setting and
  failed. It is the heavier of the two; if the count below shows devices there, it is one condition in `worldReady`.
- **Before the first frame there is now one form only:** a page at Low makes the low form's targets from the start, and never the larger ones first.

**Counted:** `low-fallback`, the sixteenth and last of the `hitchCauses` the API takes: a page that went on at Low after a failure. **Not counted:** a page that could not
draw at all. A report is made of frames of play and goes out after 3 minutes of them; that page has none, and a report without
frames is a change to the API.

**To go back** there is no switch any more: revert the commit.

## The mesh world is on for everybody (issue 338, 2026-12-03)

*Superseded the same day: the raymarched world and the switch are gone (the section above).*

The owner tried it on a phone on the live site and turned it on: `MESH_WORLD` in
`apps/web/src/features/mmo/mesh-world.ts` is true. The two sections on the mesh world below were written while it was off;
how it works and what it costs is as they say.

- **A device can still go back:** `?meshworld=0` is kept on it (`mmo.mesh_world`), and a choice made earlier stays.
- **The raymarched world stays in the build.** It draws when `props.bin` or a mesh program fails, or the file is over 8 s late.
- **The price:** one more file at the first visit (393 kB), about 7 to 10 MB more on the GPU, and at High a dungeon or
  standing in the birches is up to 6 % slower. Low, the default on phones, is faster everywhere that was measured (an M4 and a Radeon
  780M; no phone was timed).
- **To turn it off for everybody:** the one line, and a web deploy. The figures are still raymarched.

## The minimap keeps north up by default (2026-12-03)

The owner: the zone map and the minimap showed the world turned different ways. The zone map (M) is north-up; the
vendored minimap turned with the camera, so with the default camera (Tự do, rotation unlocked) its top was wherever
the view looked. Only 'Khóa xoay' made them agree, and that also stops a drag from turning the view.

- **A switch in the camera settings, 'Bản đồ nhỏ: bắc ở trên' (`CameraView.mapNorth`), on by default**, per device
  and per input like the rest of the view. On, the minimap is north-up and only the hero's arrow turns; off, it turns
  with the camera as before. A device that stored a view before reads it as on: the mismatch was the complaint.
- **The vendored `passes/minimap.js` gains one uniform (`uMapNorth`)** and a line that swaps the camera's axes for
  fixed ones, marked `brushwild-online`; the cache redraws when it changes. Drawing the camera's cone on the zone
  map instead was the other way, left for later.

## Long runs on a phone: late wakeups, uneven frames, two ground chunks at once (2026-12-03)

The owner, on a phone, after "A run stopped when the clock corrected itself": a long run hitches less but still does. That
work never ran a late client thread, a frame rate under 60, a mobile link, WebKit, or a gate. Those are the runs here
([performance.md](performance.md#a-long-run-on-a-phone-2026-12-03)).

**What was wrong, biggest first**

- **The sim's timer woke late, and the picture believed it.** A busy phone wakes a `setTimeout` 20 to 150 ms late.
  A late wakeup runs several due ticks, and the tick loop gave the newest of them the first one's time, so the frame clock
  was that many ticks off; the page also had no more than 10 ms of picture after the newest tick. The hero stood, leapt and
  went back a step, while the frames went on at 60.
- **The frame cap turned a missed refresh into a 50 ms frame.** The pacer counted the browser's callbacks: a drawn frame that
  overran one refresh got no callback for it, and the cap still waited for the next. At a cap of 30 that is the 50 ms frame
  about every other second which the iPhone reports show.
- **The camera's follow depended on the frame time.** It eased by a share of the way per frame, so with uneven frames the
  hero shook on the screen even where its own steps were even.
- **A gate dropped the stick.** The touch stick lived in the zone's HUD, which a zone change makes again: a finger that had
  not moved gave no direction any more.
- **Two ground chunks could be made in one frame** when the hero crossed a chunk's edge: about 13 ms at a sixth of this
  Mac's speed.
- **The picture leapt in a zone's first seconds** (1.12 units in one run), when the input clock was set forward by some ticks
  at once.

**What it does now**

- **The frame clock is set by the newest tick's own due time** (`tick-loop.ts`).
- **The picture goes on past the newest tick**, along its last step, for at most 1.5 ticks (`selectPair`, `alpha` over 1).
  A clock that jumps is drawn back into step at 15 % (ahead) or 25 % (behind, more when it is far behind) of time instead of
  at once (`SimClock.drawTick`), and leaps only to the oldest frame left. The player sees a hero that runs on; a late tick that turned is corrected over a few frames.
- **The pacer asks only how long ago the last frame was drawn**, in whole refreshes (`frame-pacer.ts`). The length of a
  refresh is measured over late callbacks too: in WebKit they carry their own time, not the refresh's, and the browser
  halves their rate now and then. A first version took one callback 2 ms after a late one for a fast display.
- **The camera follows as a first-order hold**: the distance it lags is the same at every frame time (`camera.js`).
- **The stick belongs to the page** and goes on through a zone change (`touch-mode.ts`).
- **The next row of ground is made ahead**, one chunk every third frame once its edge is near, and never two in a frame of
  play (`world-textures.js`).
- **The performance report names hitches** (`hitchCauses`, client.md §12.4): 15 counts, filled without allocating in a
  frame, under the same switch in Settings. The API and its table are as they were.

**Judged, not done: a cap that falls by itself.** Modelled on the two Android devices in the reports, a cap of 30 shortened
the long frames by little (237 → 215 and 191 → 143 frames over 50 ms a minute, p95 84 ms in both) and cost frame rate
(24.2 → 22.3 and 31.2 → 23.9 fps): those devices are late because single frames take 80 ms, which no cap shortens. A stored
60 also cannot be told from a 60 the player chose.

**Not changed:** the wire, the rules, the content and the server. **Only the web ships.**

**Known and left**

- **The last message before a gate can be lost.** The game server closes the socket right after `ZoneTransfer`, while inputs
  are still on their way, so its system resets the connection and would not send that message again if the link dropped it.
  The client then reconnects into the zone it came from, at the gate, and the gate takes it only after a step out of it.
  Seen once, through a fault of the test link that has been fixed; not shown on a real one. The cure is on the server: wait
  for the client's close before dropping the socket.
- **Shallow water slows the hero to 0.62 at once** (`WET_SLOW`), several times along some ways. It is a rule, and it may feel
  like a hitch.
- **A pointer the browser takes** (`pointercancel`) stops the hero, for nothing more comes from that finger. It is counted
  (`stick-taken`).

## The figures as meshes are one production switch, off by default (issue 338, 2026-12-03)

The baked figures (the humanoid, the creatures, pets, drops and missiles) as a graphics path the game can ship, made as the
world's was (below) and apart from it: either, both or neither may be on. Numbers:
[performance](performance.md#figures-as-meshes-cost-issue-338-2026-12-03).

- **One switch.** `MESH_FIGURES` in `apps/web/src/features/mmo/mesh-figures.ts` (false) is the default; `?meshfigs=1` or
  `0` sets it for a device and is kept there (`mmo.mesh_figures`). The renderer's side is `pencil/mesh-figures.ts`
  (`PencilViewOptions.meshFigures`); `__debug.meshFiguresInfo()` shows each archetype's state.
- **Files load in the background, a figure is raymarched until its own are ready.** A zone asks for its own figures
  first (`PencilView.wantMeshFigures` with `zoneFigures`, the list the D3D11 warm-up already used: the figures every zone
  shows and the zone's own monsters), then any other seen in play, two archetypes at a time. The loading screen waits up to 3 s (`FIGURE_WAIT_MS`) for them.
- **No pop, no first draw in play.** An archetype goes over to meshes at a frame's start only when none of its figures
  was drawn in the last 30 frames, so its first figure is drawn that way from its first frame, or at a zone's loading
  screen (the hero, always in view). Its programs join the renderer's warm-up list (`warmExtra`), which the loading
  screens draw, so both paths are warmed; on ANGLE D3D11, where a first draw is dear, a late archetype waits for a
  loading screen.
- **A missing file or a failed program leaves that archetype raymarched** for the page (`failed`), the others go on.
- **The download** is only with the switch on, and only an archetype's own files: 2736 kB brotli for every figure
  (4491 kB raw, 55 files), 802 to 1111 kB for a zone, the hero alone 417 kB of it. A zone's are fetched behind its
  loading screen. The production build now ships the 55 files (`vite.config.ts` dropped every `.glb` while the meshes
  were debug only; it now drops only a model no chunk names, the unused sword).

**Figures drawn only as meshes.** An archetype may have no SDF (`def.meshOnly`): four monsters come next, made as
meshes with baked clips. It loaded whatever the switch said (changed: the stand-ins, above). Until its model and program
are ready the entity pass marches a plain stand-in (`standInOf` in entities.js): a smudge of the figure's size,
breathing a little, under its shadow. Its motion is a clip file, `<model>.clips.bin` (BWC1, the monster research's
format: `baked/clips.ts`), read by the creature pass as a texture: two half-float texels a part and key (rotation,
place), the parts named in the header in the texture's order. The idle is offset by the figure's seed, so a pack does
not breathe as one. The level of detail goes by its own radius (`lodR`) when a lunge makes the true sphere (`boundR`,
which culls and clips) much larger. No monster is added: `apps/web/src/dev/mesh-only.ts` (`dev_blot`, debug only) is
the test, its states `loading`, `linking`, `late`, `on`, and its stand-in, idle, walk, attack, hurt and death drawn.

**Bristlehog re-baked for #375.** Each quill is a part of its own (34 parts: the body, the head, the ball, six crests
and the quills), so the raised quills, the roll and the burst move as raymarched. A part that shows nothing at rest (a quill
of a side row, inside the body until raised) is baked as an empty part, so the part ids stay the rig's. Checking every pose against the raymarched hog found its two side rows of
quills missing from the SDF: `hogQuills` turned a side row the wrong way, into the body. They are drawn now, on both
paths, **so the live raymarched hog changes**: a row of quills on each flank. Raised, the raymarched quills' tips are cut
at the march's cell; the mesh quills are whole. The other baked archetypes' SDFs are unchanged since their bakes.

**Cost (replaced: the outline below is gone, see "The figures' lines are hulls in their own draw" above): on the M4 the meshes were heavier with a crowd, so the switch stays off.** The owner's rule is that meshes are
only worth it when they are not heavier. With 1 figure the two paths cost the same. With 10 and 40 figures the entity
pass costs 0.4 to 1.4 ms more with meshes (+26 to +79 %), at High and Low, at a desktop size and at a phone's,
running and standing. The JS of a frame is the same within 0.1 ms. The cold start of every figure is about 1 s
sooner with meshes.

The extra cost is the outline (baked/outline.ts), not the meshes. Each frame that refreshes a cell or draws a live
figure runs six passes: the 4x multisampled draw, two resolves, seeds, rows and ink. On ANGLE Metal each pass costs
about the same whatever area it covers. That is about 0.4 ms a frame when only one or two cells change, against the
few small marches it replaces. The live figures (near, large) add the rest.

- **Taken out:** the three clears of the multisampled target are one `gl.clear`, about 0.3 ms less at 40.
- **Tried and dropped:** discarding the targets after use (`invalidateFramebuffer`) was 1.3 to 1.5 ms slower. Clearing
  the whole target was slower than the scissored clear. Two samples a pixel gave no steady gain and coarser edges. A
  smaller scratch target took more rounds and was slower.
- **Left:** an outline with fewer passes is the change that would make the meshes pay on this GPU. The Radeon 780M is
  measured later. A figure drawn only as meshes pays this cost whatever the switch says, because it has no other path.

## Graphics Low on the mesh world: the low pencil, and no vertex uploads (issue 338, 2026-12-03)

With the mesh world on, Graphics Low was slower than the raymarched Low standing still, and at a phone's size in every one
of 14 places, standing and running. It is now faster in all of them. Numbers:
[performance](performance.md#graphics-low-on-the-mesh-world-issue-338-2026-12-03). The switch stays off.

- **Measured first.** The mesh path's fixed cost was neither triangles nor shading: filling a vertex buffer in the frame
  that draws from it costs about 0.35 ms on ANGLE D3D11, whatever is in it, and a dungeon with one prop in view paid it in
  full. Of the shading, the strokes of the final pass were the largest part (0.6 to 0.8 ms of 1.0 to 1.3).
- **No vertex uploads, at every quality.** Every loaded prop is a row of a texture (`uProps`), filled when its chunk comes; a
  frame sends only the numbers of the instances to draw, as uniforms, and the ground's patches are uniforms too.
  Instanced vertex attributes are gone from both passes. High and Medium gain from it as well, with the same picture.
- **The low pencil** (`pencil/low-pencil.js`, the define `LOW_PENCIL`) is a second form of the five programs that shade the
  world: the ground, the sky, the props and the two final passes. It is compiled only for the Graphics setting Low, instead of
  the others, so the cold start gets shorter. What it changes:
  - *Noise from a texture.* `vnoise` and `vnoise3` read a 256 x 256 grid of random values (128 kB, made at load from the
    shader's own hash), and the texture's filter does the mix: one fetch for four hashes. The strokes, their
    pressure, the paper's tooth and grain are the same code as before on that noise, at the same place on the paper, so
    they cannot swim or tile in another way than today's. No mipmaps: the strokes already choose their size by distance (`pencilLod`).
  - *The two shade lays in one* (`pencilShade`): they shared all but their last lines.
  - *Smaller targets*: 24 bytes a pixel for the world's four outputs and 4 for the ink's, where it was 48 and 8. The strokes'
    place (`sheet`) stays in 32 bits: with halves, dotted bands ran across sand and sea. They are told not to be read back before a whole frame, for a tile-based GPU.
  - *Less for each pixel*: 6 taps of the shadow map of 12, 3 halvings of the ground's last step of 5, the figures' two shadow loops in one,
    and the props in one pass without the depth pass before it.
- **Only for the setting Low, not for Auto** at its low quality (`Renderer.wantsLow`). Auto may reach that in play, and the change builds programs
  and moves the patches on the foliage. Changing the setting keeps the form that was drawing until all of the other's programs are
  linked.
- **A rebuild of the shadow map draws only what its quarter holds**, patches and props, not everything four times.
- **Tried and dropped**, as they did not pay: coarser prop levels, even 9 times the error (0 to 5 %); one shade lay (2 %, and the shade looked
  flat); a discard of the depth on this GPU (none; the base has it for tiled ones); filling the instance buffer ahead of the passes or with a new store (none).
- **A low program that fails ends in the raymarched world** (until that went: now in a message, "The raymarched world is gone"), the two final passes included: their low forms are optional programs, and `MeshWorldSwitch` looks at them too. The noise texture is
  made when the low form is first asked for, never with the switch off.
- **Precision:** only the noise texture is `mediump`. A PC does not show what 16 bits do to the rest, and positions, time and noise coordinates need 32.

## Baked figure meshes: far lines, the drawn bow, grazing steps (issue 338, 2026-12-03)

The mesh figures' visible differences left by the outline from the silhouette (below), behind the same debug flag; the
raymarched path stays the default. Numbers:
[performance.md](performance.md#baked-figure-meshes-far-lines-the-drawn-bow-grazing-steps-issue-338-2026-12-03).

- **No half pixel on the distance.** The vertex shader already pushes the mesh out by half a px (entities.js takes a
  ray within half a px of the surface as a hit), and the outline added another half px to every distance to the
  silhouette. At 24 m and beyond, where the line is a few px wide, that pushed the line's dark middle out: the figure
  read a pixel smaller and the line lighter (turn-k6-a2-d24 ΔE 12.0). Without it, 3.6 to 3.9; at 8 m the compare sees
  no change.
- **The bow bends as it is drawn.** humanoid.js's bow is an arc of radius 0.55 m at rest and 0.47 at full draw, cut
  0.3 m behind the hand. The mesh kept the rest shape; now each vertex keeps its share of the arc's angle up to that
  cut and its offset from the arc, so the tips come in and the limbs curl. **The arrow** between the hands while
  drawing is the string's mesh again (a rig `alias`: a part drawn from another's baked mesh, placed its own way), laid
  from the pulling hand to 18 cm past the bow hand and fattened to the SDF's 11 mm; at rest it collapses to a point.
  The string's level 1 is a sliver of 4 vertices, so a figure under 300 px across (all play from about 10 m) drew the
  string and the arrow as a dark hairline; the string now keeps its level 0 (22 vertices) at level 1 (a rig's
  `keepLevel0`), and at 24 m the arrow is a light shaft with its line, as raymarched. The bake is unchanged. The compare's `attack` is a melee swing (action 1), which never draws the bow, so a `draw`
  pose (action 5, the shot, near full pull) is added for kit 3.
- **No inner line where the eye grazes the surface behind.** The 2 px mark on the blotmastiff was an inner line at
  the step from its ear to its neck. entities.js draws an inner line only where its ray, once past the near edge, is
  more than half a line width from the surface behind (`d > minD + 0.5 w`); a ray that grazes the neck is not, and
  draws nothing. A step now seeds an inner line only when, after the ray has gone the step's own depth past the edge,
  the gap across the ray (the rest of the step times the cosine of the surface behind, from its slope two px on) is at
  least half a line width in the SDF's units. It also removes a line under kit 0's chin that raymarched never had.
- **The bristlehog's tint is not a tint.** Its body region's ΔE (5.75) stays. With the ink off, or the shading off on
  both paths, it does not move, and over the pixels that are body red in both pictures the mean colours are the same
  ((214, 72, 54) raymarched, (213, 72, 54) meshes). The compare's regions are bins of the raymarched picture's colour,
  so the about 330 of its 4460 body pixels where the mesh has a spike, a line or the background instead count as
  tint: the bake's spikes are jagged and a little off. A re-bake would fix it. #375 (now in this base with main)
  changes the bristlehog's parts and motion, so it is left for the re-bake that goes with that.
- **Left:** walking at 15.5 m kits 0, 1 and 6 are ΔE 6.1 to 6.8 (the scarf's and sleeves' sway are the rig's
  approximations). At 24 and 42 m (figures 30 to 70 px high) most cases miss the IoU bar of 0.97 (0.93 to 0.97): the
  mask takes the shadow too, and on a figure that small a fraction of a pixel along the edge is a few per cent of its
  area; side by side they look alike. The bars were not changed.

## The mesh world is one production switch, off by default (issue 338, P4, 2026-12-03)

*The switch, the fallback to the raymarched world and the `late` way in are gone since ("The raymarched world is gone"); how the meshes are
made and drawn is as it says here.*

The mesh terrain (P4a) and the baked props (P4b) as a graphics path the game can ship: the owner turns it on after seeing
the pictures and the numbers ([performance](performance.md#the-mesh-world-as-a-production-path-issue-338-2026-12-03)).

- **One switch for both.** `MESH_WORLD` in `apps/web/src/features/mmo/mesh-world.ts` (false then, true now) is the default;
  `?meshworld=1` or `0` sets it for a device and is kept there (`mmo.mesh_world`), so it can be tried on the live site.
  The renderer's side is `pencil/mesh-world.ts` (`PencilViewOptions.meshWorld`). The terrain alone and the props alone stay
  debug flags (`__debug.meshTerrain`, `?meshProps`): both are slower than either whole path.
- **The loading screen hides the cost.** With the switch on, the raymarched world's program is not made. The first frame
  waits for the mesh programs and the props' file, and draws with them, so their first draws are where the raymarched
  world's were. When the file or a program fails, or the file takes longer than 8 s, the raymarched program is compiled after all and
  the world draws as today. Meshes that come after the first frame (`late`) draw their programs once off screen, and take over, at the next
  zone's loading screen, never in play.
- **One file of every prop, `props.bin`** (393 kB, `pnpm bake:props --ship=1`, committed in `assets/models`), instead
  of a `.glb` a kind. A zone's own kinds would save little (a forest is most of it) and cost a request a kind. It is deflated with its bytes grouped by meaning, as small as
  meshopt's codec makes it, and the browser inflates it: no decoder and no three.js to ship. The bake still writes `.glb`
  files for a look in other tools. Both passes' code is a chunk of its own, loaded only with the switch on.
- **The bake gives a triangle one material** (`tools/bake/prop-mesh.mjs`). Before, a vertex had the SDF's, and a wall
  next to a roof was painted as roof in half its triangles. Now the vertices are put on the edges (least squares over the tangent planes around them), each
  triangle takes the material at its middle, borders are doubled vertices that the simplifier keeps, and a corner takes the
  normal of its own face. The simplifier also weighs the ambient term, or a chimney's dark foot spread over the whole roof.
  Shingles, bark and windows were always painted per pixel (`mat_*`); they looked flat only where the material was wrong.
- **What moved, moves in the vertex shader:** the sails, the flames, the reeds, the orb and the shard (`propMove`), by
  the SDFs' own formulas. No kind was too dear. Their shadows stand at rest.
- **A mesh is as thick as the march drew it.** The march stops at 0.0016 t + 3 mm from the surface, which is most of a
  far reed, so the vertex shader pushes each vertex out by that.
- **Figures' shadows are spheres in the ground's shader again**, the world pass' own loop. P4a's second shadow layer had stair edges
  and cost a map, a pass and a program. The sun's layer is read with a grain fixed in the world, half a texel wide, so an edge is as rough as a pencil's.
- **Held frames work on the mesh path.** They did not with mesh props, so standing still would have cost three times as
  much as today. Depth is cleared to 0, which nothing passes, and to 1 in the dirty tiles; the ground's shader skips the other tiles. The patches and the
  props are culled to the part of the view that is drawn.
- **A flush between the ground and the props, on D3D11 only.** With the ground culled to a dozen patches, the 780M's
  driver took 10 ms more for the props drawn right behind it (15.4 against 5.7 ms a frame in town). The cause is inside
  the driver and not known; a flush keeps the draws apart. Elsewhere it would split a render pass, so it is not done.

**On main with the switch off** ([performance](performance.md#the-mesh-world-on-main-switch-off-a-mac-and-webkit-issue-338-2026-12-03)):

- **The marched figure is main's again.** P1's fade of the skirt's wave near its axis is now the bake's alone (`BAKE_FIELD` in `humanoid.js`, set by
  `dev/bake-humanoid.ts` and `dev/bake-models.ts`): the re-baked body has the same geometry, and players' shader did not need to change.
- **The world target's depth is discarded after the props** (`invalidateFramebuffer`): a tiled GPU (phones, the Macs) wrote it to memory for nothing, 0.8 ms
  a frame on an M4. Without it standing still was dearer than the raymarched world there.
- **To leave it on a device** the address needs `?meshworld=0`: the choice is kept. An app opened from the home screen has its own storage, so a choice made in a Safari tab may not reach it.

## A run stopped when the clock corrected itself (2026-12-03)

The owner, on a phone: after about 30 s of running straight the hero stops for a moment, like a jerk, and runs on. They
thought of the zone's rendering. Measured first (`pnpm e2e straight-run`,
[performance.md](performance.md#a-long-straight-run-2026-12-03)): **the frames never stopped, the hero did**. No frame over
19 ms in any scene, and 0.8 s in which the drawn hero went back and forth over one step.

**What was wrong**

- **The client paused its own input clock.** The room tells each client how early its inputs come. Past 4 ticks of error
  `LeadController` set the clock at once: too late, it ran ticks ahead; too early, it **held** up to 16 ticks, and the hero
  is predicted by those ticks. Two things led there:
  - **The server was late once.** A shard more than 3 ticks behind skips the rest (server.md D5), so every client of the
    room is early by that much from then on. About 11 s later (a spike is given 8 s, after the room's window of 32 inputs)
    each client held its hero for as long as the server had been late, up to 0.8 s. One late moment of 250 ms or more
    was enough, in any zone, on any device.
  - **The link was quiet for a moment in the first seconds of a zone** (or after the client's thread had slept 0.2 s). The
    room reports the worst of the last 32 inputs, so the late ones read as a late clock. The client ran ahead by the whole
    gap, was then too early by it, and held it back 2 s later.
- **The page drew the held tick over and over**: each wake-up without a tick moved the frame clock's epoch, so the last
  50 ms of the run were played again, up to 16 times. That is the jerk.

**What it does now**

- **A large error counts only when the client's own clock sees it too** (`ZoneClient::clock_lead_us`: the next input's lead
  from the pings), and then the smaller of the two.
- **A clock that is too early runs 5 % slower**, at once, instead of holding ticks: a second takes 20 s, and nobody sees a
  run 5 % slower. While the hero stands it is held as before, and the hold ends with the first step. Ticks are held in a run
  only past 40 (2 s), what the room (`EARLY_MAX` 60) and the prediction can take.
- **`PREDICT_RING` 64** (was 32): 3.2 s of replay, so a server or a link 1 to 2 s late does not throw the prediction away.
- **`MAX_DUE` 16** (was 4): a client thread that slept up to 0.8 s runs its ticks instead of dropping them and snapping.
- **A wake-up that ran no tick leaves the epoch** (`tick-loop.ts`).

**The price:** for up to 20 s after a late server a player who never stands has their inputs wait longer in the room, so the
server's copy of the hero, the one monsters see, is that much behind. It was so for about 11 s before.

**Not changed:** the wire, the rules, the content format and the server. The server walks the avatar from the same inputs,
one a tick. **Only the web ships.** A server that is late is still a fault: monsters and other players stop with it.

## Bristlehog: quill roll and quill burst; a monster may have a second special (2026-12-03)

The owner: the Bristlehog's skill does not fit it. Its one move was the plain `charge`: the hog trotted down a lane at
13 m/s, its quills did nothing, and the telegraph's `shock` opened as a flat ellipse about 5 m in front of the body
before the animal had moved.

- **Quill roll**: the same `charge` row (damage, speed, distance and pause unchanged), drawn as a spiked ball that rolls
  with its own speed, with a scratched track, paper dust and shed quills, and ends on its back for the `winded` pause.
- **Quill burst**: a `slam` of 2.4 m when the target is within 2.2 m. It is in a new optional field, `near_special`, of
  any monster row: a second special for a target the first is too far for. One timer serves both, so a monster does not
  act more often. A new special kind would have repeated the slam. `linnet_duelist` (a story duel) keeps the roll alone.
- **The zone is what is drawn, for every monster.** A charge's hit reached behind its start and past the drawn end of its
  lane; the lane is now that much longer and the hit is the same rectangle. A slam hit round the body even when a blow had
  pushed it out of the drawn circle; it now hits the circle.
- **The client names the poses.** The wire already tells when a special begins, how long it winds up and when a charge ends
  winded; `pencil-moves.ts` reads the rest from the figure. No wire, rules or render contract change.
- **Only the `bristlehog` figure has the new drawing.** Scrawlhorn, Paperwasp, the Old Hog and the Study of the Road keep
  the generic shock on their lane, which has the same fault: a later task.
- **Danger** (level 40 test fight, avatar standing at 1.2 m for 600 s): 27.1 → 28.0 damage a second for a normal hog,
  124.2 → 122.2 for an elite. Beyond 3.5 m nothing changed.
- `CONTENT_FORMAT_VERSION` 38 (`MonsterDef.near_special`).

## A zone save never writes the house; the lease reads it from its owner (2026-12-03)

A house joined in the game did not last. `POST /mmo/houses/sort` writes `character_houses` (`rb_mod_social`) and its
copy `characters.faction` while the character is in a zone; the session kept the house it had loaded (none), and its
next save wrote that back over the copy. Sorting again then refused (the row exists), and quests, PK and wars read no
house.

- **The save's `UPDATE` leaves `characters.faction` alone.** Writers are the create (none) and the social module
  (`sort_house`, `change_house`), plus the repair below. Epoch and seq fencing are unchanged.
- **The lease takes the house from `character_houses`** and rewrites a copy that differs. Migration
  `20261203120000_social_house_repair.sql` fills in erased copies once; a server from before this change that saves
  after it is covered by the lease.
- **Reputation goes only to the house the session loaded**, so a late save from before `change_house` does not give
  the new house the old one's reputation.
- **A running zone is not told.** Quests, PK, wars and the cloak follow at the next zone change or sign-in (the house
  panel says so). A new room message and a sim path for a mid-session house change were not worth building. The node's
  house chat follows the newer record too.

## Critique Notice: a house is required, and the reply is fought at the Standing Stones (2026-12-02)

A player delivered the letter and did not know what came next: the journal said only "Carry on", the `reply` kills had
no area (against pk-and-war.md rule 2) and a player with no house could take a quest whose kills need two houses.

- `critique_notice` now requires `house_is` sepia or graphite (before: not chalk). The requirement is read only when
  the quest is accepted, so a quest already held stays.
- `reply` is in `standing_stones` (a war area). A holder part-way keeps the count; further kills count only there.
- The journal phrases `carry`, `kill_player`, `contribute` and `reputation` objectives, and shows no count for a house
  war's 65535.

## Repeatable quests pay less xp: the board pays a share of the level, repeatables fall by level band (2026-12-02)

The owner: quests level players too fast, and there should be more grinding. The warden's board was the main leak: its
formulas grew with the level and the count, so a cull was worth about 45 % of a level at every level, with no limit a
day. The other repeatables paid the same share at 95 as at 20. Rules: mmo.md §12.6b, grind.md §1.

- **The board pays `xp_pct`** of the level at which the bounty is taken: cull and gather 0.08, elder 0.12, scout 0.06,
  delve 0.15. Gold is as before. Design text said 3 bounties a day; five pay xp, later ones pay gold only.
- **One multiplier table, not a row per band.** `repeat_xp.bands` in `progression.json` covers bounties, quests with a
  `repeat` and event tiers: 1.0 / 0.7 / 0.45 / 0.3 / 0.15 for 1–19 / 20–44 / 45–69 / 70–84 / 85–99. A full day sums to
  about 1.35 / 0.86 / 0.57 / 0.29 levels from 20 up (it was about 2.4 at every level) against targets of 1.2 / 0.8 / 0.5 /
  0.25; without the party sitting it is within 6 % of them, so the values were not tuned further.
- **The limit is a daily character counter** (`board_xp_today`), which the quest log already saves and resets at 00:00
  UTC: no migration and no wire change. The journal's bounty rows already carry the xp, so the server sends what will be
  paid (0 after the limit) and the board says why.
- **Old saves.** A bounty pays the smaller of its stored xp and the rule's share at the hand-in. One taken at 19 and
  handed in at 20 therefore pays the 20–44 share.
- **Flat event xp became a share.** Spillover paid 80/200 and the Inkwell 150/300, up to 46 % and 69 % of level 5. They now
  pay 0.02/0.05 and 0.04/0.08 of a level: less than before up to about level 25, and 1 to 3 % of a level more above it. The
  Gutter's 2000 and the notice's 300 stay flat (they are small at their levels) and take the multiplier.
- **Nobody is stuck.** With the story, its side quests and the kills they ask for, the main story's gates leave 9.0 (level
  4), 2.7 (5), 1.7 (6), 5.6 (7), 9.4 (9) and 0.8 (10) minutes of hunting by the model of `pace.rs`. The story alone leaves 10.3
  at level 4 and 12.0 at level 9.
- `CONTENT_FORMAT_VERSION` 37 (`BountyDef.xp` is `xp_pct`, `Progression.repeat_xp`).

## Auto-walk skips gates on cut-off land; The Hips' walk cairn moved ashore (2026-12-02)

The owner: the main quest `m6_09_not_him` marks a spot across the sea from Hearthmere, and auto-walk never got there.
The hero walked to the gate nearest in a straight line, Hearthmere's west gate at (-510, 256), which stands on an
islet of about 25 000 m² cut off by water; the walk stopped at the shore. A probe of the 49 overworld zones found
gate pairs that cannot reach each other in 26 of them (islets, and zones split in two such as Kilnside, Umber
Orchards and The Hips).

- **The terrain is not changed.** A causeway to each islet would have to be cut in the Rust world generation and in
  the vendored `pencil/vendor/world/world.js` the client draws water from, and the vendored files stay close to the
  reference. Removing the gates off the main land was also refused: in a split zone that cuts off a half whose areas
  are reached through those gates.
- **Auto-walk asks which gates the hero can reach.** `zone_gates(fx, fz)` floods the collision grid once from the hero
  and adds a reach flag to each gate (`ZONE_GATE_FLOATS` 6 to 7).
- **The route is over pieces of land, not zones.** Knowing only this zone's reach is not enough: the gate one zone nearer
  may lead to the wrong side of the next zone's water. Every walk from a zone's waystone to every fixed area of another
  zone (4 848) was simulated: 54 % arrived with the nearest-gate choice, 83 % with unreached gates skipped, all of them with
  a route over lands. The client has no terrain of the other zones, so which land a gate stands on and leads to is a small
  generated table (`apps/web/src/features/mmo/zone-land.ts`, 3 characters a gate) that `world_walk` keeps in step.
- **The flood fills row by row:** a stack of one cell per stretch of a row, not per cell, so the wasm memory of a phone
  does not grow by megabytes for it.
- **A world-walk test.** `crates/sim/world/tests/world_walk.rs` labels each zone's land pieces and walks from
  Hearthmere's town through gates as a player would. It found `hips_walk_cairn` (an explore quest) on The Hips'
  east half, whose gates lead only off the world: the cairn moved to (2908, 2972) on the reachable half.
  `quest_areas` missed it because it accepts ground reached from any gate.

## A phone is played as it is held: upright by default, rotated mode and the rotate hint removed (2026-12-02)

The owner: most players hold the phone upright, and a full-screen "turn your phone" card with two choices (Xoay ngang,
Chơi dọc) before the title was one more tap in front of every first visit, plus the largest block of code and CSS in the
phone layer (the game drawn turned inside an upright page, its hand-over, reload on a turn, its own keyboard and
standalone-gap rules). **Supersedes** "Rotated mode is the game in a turned frame of itself" (2026-11-30), "Rotated mode
reloads on a real turn" (2026-12-01), "The rotate screen dressed as the title screen" and "The rotate screen's Xoay ngang
/ Chơi dọc show at once" (2026-11-30), and the rotate hint decisions of 2026-11-30 (rotation lock card, in-app card).
Spec: client.md §9.5 (Orientation, Upright).

- **A touch phone plays as it is held.** Upright it opens straight into the upright layout (no hint, choice or tap);
  sideways, the landscape HUD. Nothing asks the system for an orientation: the manifest's `"orientation": "landscape"` is
  gone and there never was a `screen.orientation.lock`.
- **`body.upright` stays, always on in touch mode** (`touch-mode.ts` sets it with `body.touch`), rather than rewriting
  ~190 `body.touch.upright` selectors to `body.touch`. Every upright rule already sits in a
  `@media (orientation: portrait)` block, so the class decides nothing by itself; dropping it would change the
  specificity and the order of those rules against the landscape ones for no gain.
- **Turning is a viewport change.** CSS media queries swap the HUD, the canvas `ResizeObserver` and `resize` re-size the
  view (the camera and view distance follow the aspect alone), open sheets and chat stay, and a finger held on the stick
  is released by the `(orientation: portrait)` change (the hero stops). The iPhone app's bottom gap is re-measured on
  `resize` / `orientationchange` as before.
- **The old key is cleared, never read.** `app/legacy-rotated.ts` runs first in `main.ts`: it removes `mmo.rotated` and
  the `mmo-rotated*` window name. An old host page still open in a tab (its frame named `mmo-rotated`) replaces the top
  page with the plain game once. There is no service worker and the assets are hashed, so no cached page can trap a
  player. The privacy page no longer lists the key (it is removed, never written), the site's touch line is reworded.
- **Open in a browser / copy link are deleted with the rotate card.** The install guide already carries the in-app
  browser note first ("Mở bằng Safari / Chrome", offered on the title and from Settings), so a second small line would
  only repeat it.
- **Kept:** #365's phone typing (the keyboard-aware chat); only the rotated-mode keyboard special case went.

## Phone: Attack always attacks, Talk / Use is a button of its own (2026-12-02)

The owner, playing on a phone: near a person the Attack button turned into Talk, so fighting beside an NPC and doing
quests was very hard. The prompt shows within about 4 u of any NPC and in range of a quest object, whatever the target
or the fight, and `attack()` talked first whenever it showed. Client only (no wire, no `content/`).

- **Attack never changes.** Sword icon, label and action are fixed; the swap code and `.talk` / `.i-talk` styles are
  gone. It does nothing while a dialogue is open.
- **Talk / Use is a second, smaller button** (`touch-use`, 44 px at least) above skill 4 in the empty column under the
  minimap (above skill 3 beside next target when upright). A reserved place: no control moves for it and none sits there
  when it is hidden. Dimmed while the hero fights (`hud.fight`, from damage events and a live monster target), still live.
- **The pick** (`npc-pick.ts`, pure, no allocation, shared with E): a person with a quest for this player before one
  with none, unless the hero is right beside the one with none and the quest person is clearly farther. Hysteresis keeps
  the named one while the hero stands on a boundary. Companions stay out.
- **Acts on the press.** Attack, next target and evade act on the finger's press and Talk / Use on its lift (a dialogue
  that opens under a finger still down would take that lift), through `world/quick-tap.ts`, so a tap beside a finger on the
  stick is not lost; a click with no press before it (keyboard, screen reader) acts as before. 44 px is the floor at every
  phone size, and the button shifts clear of the evade button on the shortest screens.
- **The full HUD on the shortest screen.** With the compact HUD off at 667x290 the minimap and its place name reach down
  to the button's column: there the button sits 1 u lower (clear of skill 3 by 3 px) and the place name is hidden, not
  removed, while the button shows. Found by `pnpm e2e touch-use` ("The full HUD" step, every size).
- **Phone sign-in card, upright (2026-12-02).** Upright was hidden behind the rotate hint until now. The title (51 px at
  390 wide, three lines) is 32 to 46 px (two lines), and the links under the form (Forgot password?, Back to sign in)
  are 40 px tall like the other title-card links; the create card fits 390x844 again.
- **Not built:** a bigger prompt plate rework (see the PR's list).

## A dungeon door takes an avatar only after it stands still in it (2026-12-02)

The owner: walking to an NPC threw the hero into a dungeon. Spec: [mmo.md](specs/mmo.md) §7.1.

- **The cause.** Dungeon doors are built on road crossings (`build_site_at`), and stepping into the door's 4-unit
  circle transferred at once. The roads lead to the NPCs, so the hand-walked road and auto-walk's route both crossed
  doors: in `(0, 0)` the door at `(0, -254)` lies on the road from the south gate to Hearthmere. Since every door
  dungeon now has monsters, a stray entry is a fight the player did not ask for.
- **The fix: 2 s standing still.** The door starts a wait when the avatar is in it with no move input and has not
  moved more than `RECALL_SLACK`; the wait goes in after `DOOR_STILL_S` and any move cancels it. Movement is read from
  the position as well as the input, so any walk that moves the avatar cancels it. Level
  and chapter refusals run at the notice (0.4 s), not on a walk-through, so passing a locked door shows nothing.
- **What else holds the wait.** Fighting on the spot in a door is not asking to go in, so the 2 s start once the hero is
  out of combat (the paid jump's rule). The channel of a paid jump started in a door ends in the jump, not in the
  dungeon. A hero whose link is lost stands still because nobody moves it: the door leaves it alone until it steps out
  and in again. So a door is no longer a way out of a fight.
- **Not chosen:** moving the doors off the roads (changes the world's look and every site layout), an
  `Interact` to enter (a new client action and hint), or routing auto-walk around doors (hand walking still trips).
- `DoorWait` is event kind 49 with `Owner` scope; `ZONE_WIRE_FINGERPRINT` is bumped to …001e. Server and web deploy
  together.

## Player mails name the game; the code screens say to check Spam (2026-12-02)

The sign-in code came from a mail domain shared by several products, with a subject that did not name the game, and
Gmail put it in Spam.

- **Every player mail** (`otp-code`, `data-export-ready`, `email-changed-notice`, and the phone-code and
  phone-change SMS) starts its subject and body with "The Unfinished Hand" and ends with it. The sign-in mail has the
  code large in the HTML, its lifetime, "ignore it if you did not ask", no link, no image, no tracking; the code is
  never in the subject. The templates have no generator: they are edited by hand (`manifest.json` is unchanged, the
  keys are the same). `MAIL_FROM` examples read `"The Unfinished Hand <no-reply@example.com>"`.
- **Message-ID** uses the sender's domain (`SmtpMailer::build`); lettre would use the machine hostname, a container id.
  `Date` is set by lettre. A unit test covers both and the quoted display name in `From`.
- **Web:** the code screens (email code, reset-password code, account email change) carry `mmo.otp.spamHint` (sender
  name, look in Spam, "Not spam"). There is no "send again" control, so none was added; the line sits under the button.
- The mail domain, DKIM/SPF/DMARC and the real `MAIL_FROM` are deploy settings, not in this repository.

## e2e runs: where the time went and what was changed (2026-12-02)

The owner: `pnpm e2e <flow>` keeps getting slower and workers wait for it. The runner now prints and writes where a run's
time goes ([debug-kit.md](debug-kit.md) "Run timing"); the numbers are in [performance.md](performance.md) "e2e run time".
No assertion was dropped or weakened. The causes, by size:

- **Flows that could not pass in time.** `pk-duel`'s fight between two geared heroes had a 150 s limit and a duel between
  heroes with 2 000 life takes longer than that (it failed on the first and the second run). It is now Aria (geared) against
  Dex, a level 10 hero with no gear, the lowest level the zone takes; the fight ends in seconds, with the same checks. The
  steps after it had never been reached in a run since: their spawn geometry (a monster spawns on the nearest free spot,
  which two heroes beside it push a unit or two; a sproutling then wanders) and a teleport that was not waited for made
  them flaky: the monster is now a training dummy, spawned again until it is the nearer one, and the teleports are waited for. The "nobody was hurt" check read the hit points only while the duel was on: a duel that ends
  inside one poll was a false failure, and the last look is now counted.
- **A fixed wait on a refused op.** `lib/story.mjs` sent fractional positions; the game server refuses them (`expected i32`)
  and the flow waited out its timeouts (`story-ch1` took 180 s on one quest, and failed on the second run after 240 s).
  `Debug.op` rounds `x` and `z` for every flow.
- **`/debug/otp` hashed up to a million candidates in a debug build**: 0.8 to 3 s on every sign-in of every flow. The search
  is split over the cores and the hash crates are optimised in the dev profile (`[profile.dev.package.sha2]` and others,
  as `rsa` already was); it takes 10 to 100 ms. Kit code only: `rb_app`'s `debug-tools` feature.
- **A 61 s wait for a cooldown** (`auth`, the same address asked for a code twice): the kit lifts it with
  `POST /debug/otp/cooldown`. The resend cooldown itself is the API's and is unchanged.
- **Fixed sleeps in the shared helpers** (`lib/story.mjs`: after a key, a click, a teleport, a choice) wait for the page's
  answer instead; `settled()` stands for the sleeps after a resize in `mobile`. Sleeps that are the measurement, and ones
  that prove something does **not** happen (the install guide that must not open again), stay. A sleep that stood for a
  banner going away is not a layout settling: the pet strip's stay (a first attempt failed there).
- **Start-up** runs the containers, the Rust build, vite and the browser side by side and starts the API and the game
  server together (they need Redis, not each other); Postgres is waited for over TCP, which dropped a 1.5 s sleep.
- **Generated files.** A run never rebuilt the wasm or the content tables, so it could test the browser's old sim against
  a new server. It checks them first (by modification time, and by content for a file only touched) and runs
  `pnpm generate` when stale. A few milliseconds when nothing changed; it rebuilds when in doubt.
- **Several flows on one stack** is opt-in (`SHARE_OK` in `scripts/e2e/run.mjs`): flows that make their own accounts and
  heroes and leave nothing a later flow reads. A hero whose page closed lingers in its room for a while, and `warp` moves
  the room clock, so a flow that counts what is around or reads the clock does not share.
- **`mobile` in parts** (`--part visitors,phone,pc,pets`), the full run still the default.
- **Not done, listed in the PR:** `story-ch1` still plays 22 quests (about 100 kills of 2.4 s each: a kill takes that long
  whatever the gear or the cast rate); `zone-change`, `soak`, `power`, `perf-bench` and the others that measure keep their
  waits; `intro-video` records.

## Sound lost after coming back to the iPhone home-screen app (2026-12-02)

The owner, with #355 live: one launch has sound and music, a later return to the app has none. No iPhone was at hand
again: the cause is from WebKit's bug list and source, the repair is tested on a fake `AudioContext`
(`pnpm --filter web test:audio`). Web only (`shared/audio/engine.ts`, and a `reboot` in the vendored synth).

- **Likely cause: the context comes back `running` and dead, and every path of ours returned early on `running`.**
  WebKit [263627](https://bugs.webkit.org/show_bug.cgi?id=263627) and
  [276016](https://bugs.webkit.org/show_bug.cgi?id=276016): after the app was in the background the state is `running`
  and `currentTime` stands still; suspend and resume, or a new context, bring it back.
  [291892](https://bugs.webkit.org/show_bug.cgi?id=291892) is the same symptom in a home-screen app, now and then.
  [281566](https://bugs.webkit.org/show_bug.cgi?id=281566): a `resume()` that never settles after a return.
- **Our own suspend rarely ran there.** iOS makes the context `interrupted`, or freezes the page, before the 0.4 s timer,
  and the timer only suspended a `running` one. It now suspends an `interrupted` one too.
- **The clock is the proof, not the state.** The schedule timer that already ran checks it; no new timer, nothing per
  frame, nothing while hidden or muted. The steps are in [audio.md](audio.md#architecture).
- **The last wanted state wins.** A `suspend` under way no longer hides the need to `resume`, and one that settles after
  the return (or a `resume` after the hide) is undone.
- **A new context only inside a gesture, at most 3 per return.** The music's and the sounds' next times belong to the old
  clock and start over: kept, the new context would have been without music until it was as old as the old one.
- **Music alone missing** has no cause of its own in the code: the schedule jumps to now when it is more than 1 s behind.
- **Rotated mode needs nothing:** a frame shares the page's visibility, gets the touches itself, and WebKit's
  `audioSession.type` is the page's. From reading, not from a phone.
- **Not covered:** a context whose clock moves and that stays silent after one suspend and resume. The page cannot hear
  that. [291892](https://bugs.webkit.org/show_bug.cgi?id=291892) has iOS 26.0 and 26.1 reports where home-screen apps
  get no sound at all after the first launch, whatever the page does, and one that says iOS 26.2 fixes it.

## Phone chat: Enter sends, and the sheet sits on the keyboard (2026-12-02)

The owner (iPhone, home-screen app): "improve the UI when messaging; the Enter key should send the message at once;
study mobile messaging UI/UX, because the keyboard shows up and covers things". Web only; spec:
[client.md](specs/client.md) §9.5 ("Chat and the keyboard", "Rotated mode"). It supersedes the rotated-mode copy of the
field that PR #356 added (its commit is kept and built on). No phone was at hand: see "Not tried" below.

**Why Enter did not just send.** The Send button was `disabled` while the draft signal was empty, and a form whose
default button is disabled does not submit at all, so the Return key (implicit submission) did nothing whenever the
signal was a beat behind the field. It was: the signal is written from `input`, and a phone's keyboard fills the field
at the Return itself (an autocorrect, a QuickType suggestion, the last Telex syllable still marked), and Android's
keyboard reports Enter as keyCode 229 while it composes. Nothing read the field's real value, and nothing handled
composition. The send now goes through `chat-send.ts` (pure, unit tested):

- Enter is handled in `keydown`, explicitly; the field's own `value` is read at the press (and a touch send waits one
  task, so a commit that comes right after the key lands first); the Send button is never `disabled` (it is pale, and
  does nothing on an empty field).
- **A desktop IME's Enter that only confirms a composition does not send** (`isComposing`, keyCode 229, or between
  `compositionstart` and `compositionend`: Safari reports that Enter after `compositionend` with `isComposing` false
  and keyCode 229). **A phone's Return key always sends**: it is labelled Send (`enterkeyhint="send"`), the value
  already holds the syllable still marked, and Android sends keyCode 229 for any key while composing.
- **Never twice:** a keydown, a `beforeinput` line break and a `submit` can be one press; one guard (a send on its way,
  250 ms since the last) lets only the first through. A late `compositionend` or `input` repeating the line just sent
  is dropped, so the line does not come back in the field.
- After a send: the field clears, keeps the focus (the keyboard stays), the log follows the newest line. Enter on an
  empty field, the keyboard ✕ and a tap outside the sheet close the keyboard.

**The keyboard.** On iOS (and Chrome for Android since 108) the keyboard does not resize the page: the layout viewport
keeps its size, the visual viewport shrinks and may pan. `interactive-widget` is not an answer (Safari ignores it, and a
home-screen app too). So `chat-keyboard.ts` reads `visualViewport` (feature detected, `resize` and `scroll` events, no
per-frame work) while the chat field has the focus, and sets `--vv-top`, `--vv-h`, `--kb-b` and `body.kb-up` /
`body.kb-compact`. Rules adopted from Messages, WhatsApp, Messenger and Zalo, and from landscape mobile games' chats:

1. The composer is the last thing above the keyboard, always visible, one row (channel, field, pin, Send); the log is
   above it and shrinks, newest line at the bottom, never the reverse.
2. A messenger's keyboard stays up after a send; leaving it is deliberate (Return on an empty field, a tap outside, a
   close button).
3. In landscape there is room for the composer and two or three lines only (a phone's landscape keyboard leaves
   120 to 180 px): the title and the tabs fold; the log keeps what height is left. An upright-size screen keeps the
   whole sheet over the keyboard.
4. The game is not paused or hidden more than it must be; the page never scrolls: the sheet follows the visual viewport,
   and when the keyboard closes the page's scroll is put back to 0.
5. Targets are 44 px, the field is 16 px (iOS zooms the page for a field under 16 px).

**Rotated mode.** The keyboard belongs to the phone, which is upright; only the frame is turned with CSS, so the keyboard
opens across the sideways game, and a frame's `visualViewport` knows nothing of it. So the host (the one page that knows)
shows an upright composer right above the keyboard, over what #356 had: the channel, the text being typed with a caret,
Send and hide-keyboard buttons, and the chat's last two lines. The field in the frame keeps the focus (a cross-frame
`focus()` inside a tap is not reliable on iOS), so suggestions, Vietnamese input and Return work as anywhere; the Send
button submits the frame's own form, the same path as Return. **Not chosen:** an in-game keyboard (no Vietnamese input, no
suggestions); a second input in the host (focus, and the text copied back).

**Not tried on a real phone:** everything above was checked in headless Chrome with a faked, shrunken visual viewport and
a drawn keyboard slab, and with unit tests of the decisions. iOS Safari's own order of events at a Return with marked
text, the pan it adds, and the late `offsetTop` after the keyboard closes (an iOS 26 report) need a real phone.

## The own hero does not stutter: rolls and running (2026-12-02)

The owner: the roll on Space often rubber-bands, worse the more it is pressed; running fast stutters too; the client
must feel good before it is strict. Measured first, with a real room and client over a simulated link
(`game/room/tests/own_hero.rs`) and in the browser (`pnpm e2e own-hero`);
[performance.md](performance.md#the-own-hero-rolls-and-running-2026-12-02) has the numbers. It changes the wire
(`ZONE_WIRE_FINGERPRINT` …001d, `ZONE_RULES_VERSION` 3): **the server and the web ship together.**

**What was wrong**

- **Every press was predicted as a roll.** The predictor knew neither the 4 s cooldown nor a stun, so each press in the
  cooldown drew 4.2 units the server never did. At 4 units the correction also jumped instead of gliding.
- **The presses used up the action budget.** An evade was sent on each press (3 a second, burst 5), so a masher's good
  one was often refused too, and 30 refusals in a minute flag a character (`action_spam`).
- **The two sides rolled on different ticks.** The server ran an evade when it arrived, the client on its next input
  tick. With jitter that is 1 to 4 ticks apart, and the replay then rolled a second time from the middle of the first.
- **The room threw a late input away** and went on with the last one that was on time. Inputs that sit 1 ms past the
  deadline are all late, so the hero ran the old way until one was on time: a turn could take a second. The lead
  controller aimed 2 ms before the deadline, less than the jitter of a browser's timers, and takes seconds to recover
  (3 % at most). This is the run stutter. **The server has no speed check that corrects a runner**: it walks the avatar
  from its inputs, one a tick, so there was nothing to loosen there.

- **The drawn hero stopped for a frame and then took a double step**, with no correction at all: the page drew exactly
  one tick behind the tick that is due, and the worker's timer publishes it a few ms later. Where a frame fell in between
  there was no newer frame to walk toward: 6.8 % of the frames of a run on a 120 ms link.

**What it does now**

- **One rule, both sides** (`skills::evade_ready`, `evade_start`, `evade_cooldown`). The client rolls, and sends the
  evade, only when the server would take it: the cooldown from `OwnerState`, no dash under way, not stopped.
- **The evade carries its input tick**, and the room runs it on that tick (a late one at once; a cast sent after it
  waits with it). A roll still on its way when a delta comes is replayed from the next tick, not taken back; the
  server's `Evade` event says when it started.
- **Buffer, `EVADE_BUFFER` 0.25 s**, on the client and in the room's latch: a press shortly before the cooldown ends, or
  during a dash, rolls on the first tick it may. Longer would roll after the player has changed their mind.
- **Grace, `EVADE_GRACE` 0.15 s** (3 ticks, the half round trip of a 300 ms link): the server takes an evade that early
  and adds what was left to the next cooldown, so ten cooldowns stay ten cooldowns.
- **A late input counts as the newest one.** The hero turns a tick late. It is still one step a tick at the server's
  own speed: a speed hack gains nothing (the room test of it is unchanged).
- **`LEAD_MIN_US` 10 ms** (was 2): a fifth of a tick covers a browser timer and a slow frame. Only the server's copy of
  the hero is that much later; the player's own is predicted.

- **Frames are drawn 10 ms later and on the display's own clock** (`PUBLISH_MARGIN_MS` in `sim-clock.ts`, the rAF
  timestamp in `engine.ts`). 0, 6 and 12 ms were measured: 6.1, 1.5 and 0.1 % uneven frames. 10 ms more on the 50 ms
  a tick already takes is not felt; the steps are.

**Reconcile thresholds** (`zone/predict.rs`)

| Constant | Was | Now | Why |
| --- | --- | --- | --- |
| `SNAP_EPSILON` | 0.05 | 0.15, or half a tick's walk if more (0.19 on the best mount) | a turn one tick late is under it at any speed; smaller errors close by a tenth a reconcile (`DRIFT`) with no correction |
| `DASH_EPSILON` | as above | 1.2 while a roll runs | one tick of a roll (1.1): a roll that starts a tick apart ends in the same place |
| `SNAP_FAR` | 4 | 6 | more than a roll (4.2) and the walk of a slow round trip, so a refused roll glides back; a teleport is farther |
| `SMOOTH_RATE` | 12/s | 8/s | a corrected step is spread over about 250 ms |

A client whose tick runs behind the server's (a very short link) now goes on with its last input to the server's tick
and compares there; it used to take the server's record and drop the drawn offset.

**Not done:** a skill's own dash, knockback and the slow walk of a cast are still not predicted; they cost smoothed
corrections, as before.

## Baked figure meshes: the outline from the silhouette, in the sprite cache's cells (issue 338, 2026-12-03)

P2's outline (hulls pushed out by each surface's curvature, four draws) left ragged dark chunks round a hat's rim,
breaks on hair and boots and doubled lines by an arm, which a player would see. It is replaced by an outline worked out
in screen space from each figure's silhouette (`baked/outline.ts`), shared by the humanoid pass and every creature pass.
The raymarched path stays the default; the mesh path is still the debug flag. Numbers:
[performance.md](performance.md#baked-figure-meshes-the-outline-from-the-silhouette-issue-338-2026-12-03).

- **A picture of the figure has `minD`.** entities.js draws its contour, its second stroke and its inner lines from
  how close a ray passed the figure. A pixel's distance to the silhouette, in px, times the size of a px at the figure
  is that distance in figure units, so the outline draws each figure once (colour, the depth from its centre, its marks
  and its figure-space x and y, 4 samples a pixel) into a rectangle of a scratch target, finds each edge pixel's point
  on the silhouette (direction from the coverage's gradient, offset from the coverage) and each step in depth (the
  inner lines), takes the nearest of them per pixel in two separable passes (rows, then columns), and puts that
  distance through entities.js's own formulas: the width `w`, the pencil's pressure from `pe`, the soft outer edge, the
  faint second stroke. A distance to the silhouette is smooth by construction; the hulls, the curvature measured at
  load and the entity target's stencil are gone (`gl.js`, `renderer.js` and `entities.js` are back to the reference but
  for one marked hook).
- **In the sprite cache's cells.** A meshed figure goes into the sprite cache as a raymarched one does: when the cache
  refreshes its cell, the mesh is drawn and inked into the cell; otherwise the cell is composited as it is. A crowd
  costs what it costs raymarched, a figure is alone in its cell (no outline over another figure drawn as an inner
  line), and the outline is worked out once per refresh. A figure the cache draws live (near, large, or past its slots)
  is drawn the same way into the scratch target and inked onto the entity target in the entity pass. The cache does not
  bind its atlas to clear a meshed cell: the ink writes every pixel of the cell's box, and on a tiled GPU a bind costs a
  load and a store of the whole 64 MB atlas.
- **The scratch target** starts at 1024 x 512 and grows (to 4096 a side) only when a figure does not fit in it; figures
  are packed on shelves in rounds, the live ones in the last round, which stays for the entity pass.
- **The lash bends as the SDF's.** Kit 6's weapon is the lash: humanoid.js draws a handle and two capsules through a
  sagging middle to the tip, which straighten on an attack's crack. P2 turned the whole mesh with the handle, so it drew
  broken into an angle in an attack where the raymarched one is straight. Each vertex now keeps its place along the
  nearest of the three segments at rest and turns with that segment; the middle is between the grip's 0.2 and the tip,
  as humanoid.js has it.
- **No line round a speck.** A pixel of one part poking through another at a bent joint (kit 6's boot in a walk, for
  a frame) drew a ring of inner line, a blink the SDF's smooth union never shows. A pixel in front of all four of its
  neighbours seeds no inner line.
- **Left:** at 24 m (figures 60 to 70 px high) the mesh's silhouette is about a pixel inside the raymarched one on a
  hat's rim and its line is lighter at the outer edge (kit 0 a0 ΔE 9.3, kit 6 a2 12.0, IoU 0.96 to 0.97, where P2's
  hulls, pushed out, passed), so the far turntable does not pass; at 8 and 14 m it does. A 2 px mark where a part pokes
  through the blotmastiff's body stays (2 px is not a speck to the rule above). The outline's three passes and the resolve are four render passes, about 0.3 ms of the entity pass at 40
  humanoids on an M4 whatever their size; the whole frame is still less than raymarched. Invalidating the scratch
  targets (`invalidateFramebuffer`) made it worse on ANGLE Metal and was dropped.

## Baked figure meshes, P2: every humanoid look drawn as meshes (issue 338, 2026-12-02)

Phase P2 of issue 338, the drawing half: every humanoid look of P2's bake drawn from its part meshes behind P1's debug
flag (`__debug.meshFigures(['humanoid'])`, the compare harness' `figures` path, `shader-bench --meshfigs=1`). The
raymarched path stays the default. Numbers:
[performance.md](performance.md#baked-figure-meshes-p2-issue-338-2026-12-02).

- **A rig per archetype, one pass.** `MeshFigurePass` (`baked/figure-pass.ts`) is the same for every archetype and
  takes a `FigureRig`: its part names, a vertex GLSL `placePart` (where a part goes in the pose drawn), a fragment GLSL
  (`entPose`, `entSurf`) and `partsOf` (which parts a look wears, or null for the raymarched path). The humanoid's is
  `baked/humanoid-rig.ts`, its looks P2's `humanoid-looks.ts`, its files P2's four `humanoid-*.glb`. P3 adds its rigs
  beside it. The pass bins the instances by the run of parts they wear: the parts every figure wears are one run, a
  look's own parts runs of the figures that wear them.
- **Covered:** kits 0 to 6 (the townsfolk's dress, kits 1 and 4, too), the three faces, hair styles 0 to 7, cloaks
  1 to 4 (with a robe's longer cut), the helm (it chooses the parts: no hood, cap or knot), the gear flags (shield,
  second blade, the `geared` flag that hides the kit's own weapon), the rank's ink and rim, hover, and the worn gear of
  a player with an outfit, drawn by the gear pass on the meshed figure as on a raymarched one.
- **Not covered** (drawn, but not as the SDF moves it; every look is drawn as meshes, so no humanoid falls back):
  the bow's bend while drawing (8 cm of 55 at full draw) and the arrow line between the hands, the lash's crack and
  its droop turning with the handle. Where a mesh figure's outline falls over another mesh figure it draws in the inner
  lines' style (the stencil says "figure" there), not as an outline.
- **The outline from each surface's curvature, four draws.** entities.js draws its contour, its second stroke and its
  inner lines from how close a ray passes the figure (`minD`) and the contour width `w`. P1 pushed hulls out by fixed
  fractions of `w`, which gave a hard, even line (six draws). Now each vertex carries its surface's radius of curvature
  `rho`, the axis it bends least about and how round it is (least over largest curvature), measured on the mesh at
  load, so the fragment of a hull pushed out of the surface works out `minD` itself: the distance of its ray from a
  short capsule round the centre of curvature (a ball where the surface is round, drawn out along the axis where it is
  a limb, a blade or a cord), less `rho`. entities.js's own formulas then give the soft outer edge, the pencil's
  pressure and the uneven second stroke. Draws: depth (marks the stencil the entity target now has), colour, the
  inner hull (over the figure: stencil 1), the outline hull (beside it: stencil 0, with the second stroke).
- **How `rho` is measured.** Edge-wise estimates read radii a quarter too small (the head 0.23 for 0.33), because
  the bake's outline direction is noisy at this scale. A quadric fitted to the vertex's neighbours two edges away (with
  linear terms that take up the normal's error) reads the head within 2 %. A flat or hollow side is no large ball: its
  `rho` is capped at half the part's depth under the vertex (a ray along the fitted normal through a grid of the
  part's triangles), which removed a dark band that a flat torso side put well clear of the figure. A thin cone (the
  blade, `rho` 0.02 under a hull 0.055 high, seen obliquely) passes a grazing ray nearest well along it, which the
  point centre missed (no outline on the blade): hence the axis. The axis is turned to agree with the part's long
  direction, as the rasterizer blends it across a triangle. All of it runs once at load.
- **The inner lines' gap.** The inner hull keeps the depth of the surface it was pushed out of and lies behind it by
  `sqrt(rho w) + 0.5 w`: how far a ray that passed the surface at its line goes before it is 0.5 `w` further from it,
  where entities.js counts a line. A surface less than that behind another draws none.
- **The re-bake.** `pnpm bake:humanoid` after the hem fix, with P1's rule for parts a plain `min` joins: the legs
  (`legL`, `legR` and the tall kits' pair) are baked whole, their own taper from knee to foot (`PartDef.whole`), not
  cut where the boot or the skirt covers them at rest, so a stride does not open a gap at the boot's shaft. The entity
  target has a stencil now (`gl.js` depth `'stencil'`, cleared in `entities.js`; vendored edits marked).
- **Materials in the simplifier.** P2's bake simplified each part on its shape alone and probed the material at the
  vertices left. A long thin part kept no vertex between its ends, so one end's material ran its length (kit 2's
  staff white from the orb down to the hand). The simplifier now gets each vertex's material as one weight per
  material of the part (`SETTINGS.matWeight` 0.01: moving a material across the surface costs as much as 1 cm of shape
  error), so a border keeps its place and only simplifies along itself. Locking the corners of every triangle across
  two materials did the same but doubled the blades and the quill and stopped level 1 simplifying them (k0Blade 3166
  to 6823 triangles, level 1 983 to 5077); the weights keep the totals (59560 to 59623 at level 0). k3Hood's level 1
  maximum error is 60 mm (a sliver; its p99 is under 10 mm, as every part's).
- **Level 1 when small on screen.** At level 0 a crowd cost more than the raymarched figures (M4, entity pass GPU ms,
  raymarched to meshes: 10 figures 1.79 to 2.83, 40 figures 2.05 to 5.96; whole frame at 40, 9.22 to 10.35). The
  raymarched figures are marched into the sprite cache within a budget of the target's pixels a frame and composited, so
  their cost barely grows with the crowd; the meshes draw every figure four times every frame. Measured first: drawn
  scissored to one pixel the four draws cost nearly as much (4.95 of 5.96 ms), and the per-vertex pose and the constant
  arrays nothing, so the cost is geometry (12k to 14k triangles a figure through the tiler, four times). So the pass
  now draws a figure less than `level1Across` (300 px) across on the target at the bake's level 1 (a fifth of the
  triangles, p99 error about 8 mm of a 2.4 bound: within a pixel there), chosen per figure on the CPU from the same
  measure as the sprite cache and the shader's `vLod`. Both levels are one buffer; a part at level 1 is its own bin.
  With it the whole frame is at or under the raymarched one at 1, 10 and 40 figures (40: 8.95 to 9.82 ms against 9.28
  to 10.18 over three runs); the entity pass still costs 0.3 to 0.7 ms more at 40 (2.05 to 2.90 against 1.72 to 2.35),
  as the meshes shade every figure every frame where the raymarched ones are cached sprites. Accepted (the whole frame
  is the bar). Tried and worse, not kept: no depth prepass (the colour draw writing depth: 3.38 ms against 2.28, the
  overdraw shaded), and the inner lines inked once by the stencil instead of depth writes (2.64 against 2.19).
- **Level 1 takes level 0's curvature, and a hysteresis.** Fitted on level 1's own coarse rings the radii came out
  larger and the outline drew heavier round the head at 24 m (turn-k0-a0-d24 ΔE 7.14, level 0 3.72). Each level 1
  vertex now takes its nearest level 0 vertex's curvature at load (ΔE 6.41; setup time unchanged within noise); no ink
  width or threshold changed. The switch is edge pixels: level 0 against level 1 of one figure, pixels off by more than 32 of 255 are
  2 % of its picture's dark pixels at 24 m and 4 % at 14 m, mostly along the outline, once a crossing. A figure at level 1 goes back
  to level 0 only past 1.1 `level1Across` (its level kept on the `PencilEntity`), so a camera shake at the limit does
  not flicker. `MeshFigures.add` takes the entity for it.
- **The compare, misses kept.** On 147 cases (every kit's turntable, look axis and pose) 62 pass every default bar,
  none over chamfer or depth; no threshold was changed. Level 0's misses are the outline: its second stroke draws
  darker and more broken than the raymarched faint grey, so ΔE (mean colour difference in the coverage) reads 4.1 to
  5.6 on kit 0's 8 m turntable, where P1's one figure read 0.95 to 1.31. Level 1 misses IoU at 24 m on the coarser
  silhouette. Both stay open. The harness had no case for kits 1 and 4: it has a short turntable of each now
  (`OTHER_KITS` in `cases.ts`; the runner sets `eExtra` to the kit asked, with the warden's pencils).
- **Known differences from the raymarched look** (seen in the compare pictures): dark and light specks along a hood's
  rim and the shoulders, where a hull's triangle crosses from a round surface to a flat one; an inner line round the
  hat's white disc and under the hood's brim, where the raymarched look draws a soft shade; the old look clips a long
  weapon at the figure's bound sphere and the meshes do not; a thin light line along one edge of the staff. At level 1
  (24 m in the compare) the silhouette is the coarser mesh's, and the outline still a little heavier than level 0's.
- **`humanoid-sword.glb`** (P1's one figure) is no longer loaded; it stays, as P0b's and P1's tools still write it.

## Baked creatures, pets, drops and arrows drawn as meshes, P3 part 2 (issue 338, 2026-12-02)

The drawing half of P3: the 51 models of the bake (decisions: "Baked creatures, pets and missiles") drawn as instanced
part meshes in place of the raymarched figure, behind the debug flag `__debug.meshFigures(['creatures'])` (or any
archetype by name), with P1's six-draw pattern. The raymarched path stays the default, and every figure the meshes do
not cover stays raymarched. Numbers: [performance.md](performance.md#baked-creatures-drawn-as-meshes-p3-part-2-issue-338-2026-12-02).

- **One pass a model, one program an archetype.** `baked/creature-pass.ts` (`CreatureFigurePass`) is `figure-pass.ts`
  made rig-driven: the vertex shader runs the archetype's own `entPose()` on the instance floats and the figures' time
  on twos, then the rig's `partFrame(part, o, b)` (the GLSL the bake placed the parts with), and puts a vertex at
  `o + b * local`; normals and the outline direction take the cofactor of `b` (a frame may scale or stretch). The
  fragment shader runs `entPose()` and the archetype's own `entSurf` at the posed figure-space point with the
  vertex's material (flat: the provoking vertex), so eyes, spots, hatching and a wing's flap follow the pose and a
  look change reaches both paths, then entities.js's lighting and pencil lays. `baked/figure-set.ts` holds the
  humanoid's pass and the creature passes in PencilView's one `meshFigures` slot (`PencilView.useMeshFigures` takes
  one program or a list to warm).
- **The archetype's GLSL is cut to what each stage reaches** (`baked/glsl-prune.ts`). A figure's `def.glsl` is one text
  with its pose, SDF and surface, and a vertex shader has no `gl_FragCoord` or derivatives for the surface code
  to use, so the vertex shader gets `entPose` and `partFrame` and what they call, the fragment shader `entPose` and
  `entSurf` and what they call, and the SDF is in neither. The prune is a word match over top-level functions, run
  once when a pass is made.
- **Rank is drawn** (P1 left it out): the rim and the ink of an elite or a boss (entities.js's, same constants) and a
  boss's lines 1.35 times as wide. The rank rings (`rank-rings.ts`) are decals of the effect pass, independent of how
  the figure is drawn: they stay as they are and show under a meshed figure as under a marched one.
- **The contour lies 1 / k further out for an SDF that returns k times its distance.** Most creatures return
  `d * 0.85` or `0.9` (the figures' step safety), and the raymarched contour and its half-pixel hit are measured in
  that scaled distance, so the line is 1 / k wider than the plain `w`. `sdfScale` reads k from the figure's source and
  the hulls and the half-pixel are divided by it.
- **Lines on a part that stands out of its own body (the review's ear and arc).** The extra ring on a bristlehog's
  near ear and the arc on a mastiff's shoulder were not the seams of separate parts but the hulls: the raymarched
  contour and its inner lines are read from the 3D distance to the *union*, so a ray that grazes an ear and meets the
  head behind it sees a head that is near and draws nothing, while a hull compares depths along the ray, and the head
  behind a grazing ray is far in depth. Measured on the real GPU by leaving each of the draws out one at a time. Fixed in
  three steps: the outline hulls take a depth set-back of 3 `w` (`OUTER_GAP`; the entity target's depth holds the
  figures only, so it costs nothing against the background), the inner lines' set-back goes from 1.5 to 3 `w`, and a
  part the SDF blends into its neighbour (`body`, `head`, `shell`, `item` and the wisp's `puff`s: an ear into a head,
  spikes into a back) draws no inner lines (`BLENDED_PARTS`, a vertex outside the clip volume in that draw). A limb over
  a body keeps its inner line. Not seams: a wisp's tail (puffs blended with a 0.12 smooth minimum, separate meshes
  here) shows its crease but no ring.
- **One material a triangle (the arrow's grey shaft, a pole streaked blue).** The material is read flat; a triangle the
  simplifier left across two materials took its provoking vertex's whole, and a long one (the arrow's from head to
  nock) coloured a shaft. `uniformMaterials` gives each triangle the material most of its corners have and copies
  the others; the arrow is baked with a fifth of the simplifier's error (2 280 triangles, not 196: its materials
  change along it).
- **What is covered.** A baked model draws when it has linked, and the monster's `eExtra` is 0 in its two state bits
  (guard up and burrowed are not baked); a drop's kind picks its model. `'creatures'` is every model but the ones in
  `RAYMARCHED_ONLY` (`baked/creatures.ts`, with the reason for each): the cragling (its facets depend on the entity
  seed, baked with seed 0), fifteen figures whose bake leaves large parts of their motion unrigged (the posed
  error in performance.md), and the last frame (a thin frame and panel: a large flat face takes the normals of its edge
  vertices, and the boss rim paints it whole). They stay raymarched, and can still be asked for by name. The humanoid,
  worn gear, story figures, `gear_item` and flat marks are not creatures: raymarched or the gear pass, as before.
- **Level 1 by size.** The pass holds both levels of the model in one mesh and sorts each frame's figures into two
  runs: a figure whose bound is under 300 px across on the target draws the bake's level 1 (6 mm, about a sixth of
  the triangles), else level 0; a slot at level 1 goes back only past 330 px (a camera shake at the limit does not
  flicker). It is the rule P2's humanoid pass found for the crowd (a crowd's cost is its triangles, drawn six times);
  the same 300 px. `meshFigures(names, { lod: 0 | 1 })` (the loader and the bench) forces one level.
- **Compare: the bars were not tuned.** Nothing here moves a threshold. The creatures miss them, mostly on IoU and SSIM,
  and mostly by the line (below); the numbers and the cases that miss are in performance.md.
- **Known difference: the line.** The raymarched contour is a soft band that fades from full ink at 0.5 `w` to none at
  `w` and shows whole on small and thin figures (a wing, an arrow: `w` has a floor of 3 cm, 7 px at 8 m); the hull is a
  crisp line of the same area. P1's worker is correcting the humanoid's outline model in `figure-pass.ts`; this pass'
  hulls are copies of the same constants and take the same correction when it lands.

## Baked figure meshes, P1: one figure drawn as meshes (issue 338, 2026-12-02)

Phase P1 of issue 338: the humanoid in the warden's kit (kit 0, face 0, hair 0, no cloak, no worn gear, rank 0) drawn
from its baked part meshes in place of the raymarched figure. Debug only: `__debug.meshFigures(['humanoid'])`, the
compare harness (`--path=figures`) and `shader-bench --meshfigs=1` turn it on; the raymarched path stays the default and every figure the
meshes do not cover stays raymarched. Numbers: [performance.md](performance.md#baked-figure-meshes-p1-issue-338-2026-12-02).

- **Pass and file.** `packages/renderer-three/src/pencil/baked/figure-pass.ts` (`MeshFigurePass`, the gear pass's
  template: one instanced draw of every part, the instance floats of the raymarched figure) draws into the entity
  target after the raymarched figures and the sprite cache. `apps/web/src/features/debug/mesh-figures.ts` loads it,
  dynamically, from `apps/web/src/assets/models/humanoid-sword.glb` (the P0b proposal's ship location, imported with
  `?url`; copied there from the bake by hand, shape `5fe1def4fa2c`). No production module imports either.
- **Placement is SKELETON's code.** The vertex shader runs `basePose()` on the instance floats and the figures' time
  on twos, as the raymarched figure and the worn gear do, and puts each part in its joint frame (`parts.ts`). No
  skinning and no blend piece: the parts are closed (the bake caps each inside its neighbour), so a limb turned about
  its shoulder or knee (the centres of the sleeve's and the leg's round ends) stays closed through the depth test. The
  one blend is the torso's: chest and hip vertices shear between the hip's and the chest's moves, as the SDF's taper
  from hip to chest does. A limb stretches along its length as the SDF's taper does; a hand turns with its arm (a
  sphere, so its look does not change); the boot's shaft follows the shin while its toe stays level. The motion the
  bake did not see (ponytail, scarf tail, skirt wave) is added where the SDF adds it.
- **The legs are baked whole.** P0b cut every part where another one covers it at rest (the owner split), which left
  the leg only the short ring between the skirt and the boot's cuff. The leg's axis ends 6 cm above the foot and the
  boot's shaft starts at the foot, so a stride lifts the leg out of the shaft, and a cut leg left a gap there (the
  boot looked tall, the shin missing). entMap joins the legs to the boots and the skirt by a plain `min`, so the bake
  now gives each leg its own whole taper (`wholeOf` in `apps/web/src/dev/bake-models.ts`: field, bounds, material and
  normal), and the depth test draws the union in any pose. Parts joined by `smin` (torso, skirt, sleeves) stay cut.
- **Shading is the SDF figure's.** The fragment shader runs `entPose()` and the humanoid's own `entSurf` (split out
  of `humanoid.js` as `HUMANOID_POSE` and `HUMANOID_SURF`, so both paths compile the same text) and then entities.js's
  lighting and pencil lays line for line, writing the same colour and aux (distance, ghost, line) and the same depth
  (distance over far).
- **Lines.** The outline is the back faces of a hull pushed out by 0.75 of the raymarched contour width `w` (the gear
  pass's method), with the SDF's pressure noise. The inner lines (an arm over the chest, the blade over the skirt) are
  the front faces of a hull pushed out by 0.42 `w` and set back 1.5 `w` from the depth of the surface it was pushed out
  of, so they show only over a surface well behind. Its own depth would not do: where a part is seen at a grazing
  angle (the blade pointing at the camera) the pushed-out point lies far nearer along the ray than the surface, and
  the first try inked the whole blade. The faint second stroke beside the contour (entities.js `again`, from 1.2 `w`
  to 1.85 `w` where a noise lets it through) is the back of a hull pushed out by 1.75 `w`, held off the outline by
  one pushed out by 1.275 `w` that writes depth only: six draws in all.
- **Half a pixel fatter, as the SDF.** The raymarched figure takes a ray within half a pixel of its surface as a hit
  (`d < 0.5 pix t`), so its body is half a pixel fatter than its SDF and its contour starts there. The mesh body is
  pushed out by the same half pixel. Near the camera it is a millimetre; at 24 m, where the contour is 1.6 px wide,
  it is a third of the line, and without it the mesh's far outline was twice as thick (IoU 0.957 to 0.969, ΔE 11 to
  4.6 on the far turntable).
- **Level of detail as the sprite cache's.** A figure under about 60 px across gets one shade lay of the two
  (`sprite-cache.ts` measure, entities.js `vLod`); the vertex shader works out the same size from the humanoid's
  bound. A meshed figure is never put in the sprite cache: it is cheap to draw every frame.
- **The hip's 15 mm (P0b) is fixed in the SDF.** The skirt's hem wave now fades out within 2 to 10 cm of the skirt's
  axis (`humanoid.js`), where `atan` has no direction and the field was not a distance. Hip level 0 went from 14.9 to
  4.2 mm at worst (p99 3.0 mm). The raymarched look changes only under the skirt, near its axis (since the mesh world went to main the
  fade is the bake's alone, `BAKE_FIELD`). P2's
  `humanoid-*.glb` were baked before this (their shape hash covers `entMap`'s source): its drawing half re-bakes them.
- **Compare: thresholds kept.** On the full kit-0 subset 33 of 40 pass every default bar. SSIM and ink chamfer pass
  in all 40. IoU misses only at 24 m (a0, a6, a7: 0.9665 to 0.9676), where a one-pixel edge shift on a figure about
  100 px tall costs about 0.03 while chamfer is 0.013 px and SSIM 0.99. The rest are ΔE, which is not one of the
  task's bars. The bars were not tuned; the misses are explained in performance.md.
- **Known differences.** The raymarched figure is cut at its bound sphere (humanoid `boundR` 1.08): mid-swing the
  sword's last 10 to 15 cm lie outside it and are not drawn; the mesh draws the whole blade. The attack poses still
  pass the compare (IoU 0.9713 to 0.9720); the bound stays as it is (a wider one marches more pixels for every
  humanoid). Not built: the rank rim (rank 0 only); level 1 (no level of detail yet: P0b's
  level 1 of the hip is now 46 mm off, a simplifier artefact to look at before using it); worn gear on a meshed
  figure (a player with an outfit stays raymarched). A seam vertex is found as one whose normal equals its outline
  normal (the bake gives a cap its mesh normal); a few surface vertices match too and get the seam's 4 mm depth
  bias, which does not show.

## Mesh terrain with mesh props: one shadow map for both (issue 338, P4a with P4b, 2026-12-02)

With both debug flags on (`__debug.meshTerrain(true)` and `?meshProps` / `PencilView.setMeshProps(true)`), the mesh
terrain and the baked props now share one depth buffer and one shadow map, and no program marches a prop SDF. Numbers:
[performance.md](performance.md#mesh-terrain-with-mesh-props-p4a-with-p4b-issue-338-2026-12-02).

- **The props cast as meshes into the static shadow layer.** `ShadowMaps.propCasters` (set by the terrain pass each
  frame from `frame.meshProps`) replaces the layer's fullscreen march down to the first prop SDF
  (`mesh:shadow:props`, 52.9 KB) with `MeshPropsPass.drawCasters`: every loaded prop within the layer's square plus its
  reach, one level of detail (`CASTER_LEVEL = 1`), drawn instanced with a depth-only program
  (`mesh:shadow:propmesh`, 0.3 KB). The instances are gathered on the first strip of a rebuild, into the pass'
  growth-only arrays. Turning the props flag on or off rebuilds the whole layer.
- **The props read the map.** The props pass gets a variant (`props:<quality>:map`, `SHADOW_MAP 1`) whose fragment
  shader takes the terrain's `mapShadow` (the same 13 taps, a normal offset of 0.08) instead of the terrain's
  `groundShadow` only, so a prop is shaded by the other props, by itself and by the figures' dynamic layer. Until that
  variant links the plain one draws.
- **One depth buffer.** With mesh props the terrain pass draws the ground into the world target's depth buffer, then
  a fullscreen sky and sea pass (`mesh:sky`, 16.5 KB, the world pass' sky and water code behind the ground's depth)
  instead of the prop march (`mesh:props:*`, 64 KB), and the props draw on top with the depth test. Depth is distance
  over `frame.far` on both sides; the sea writes its own depth, so a prop stands in the water.
- **No prop SDF in a world program.** While the terrain pass links, the renderer falls back to the plain world
  pass (prop SDFs, held frames as before) rather than to `world:<quality>:mesh` (74 KB, the prop SDFs kept for
  `shadowMarch`), so with both flags on that program is never built. That is how the prop SDFs leave the shadow march
  here: the march itself is gone. P4b's mesh world program stays for the props flag alone.
- **Result on the M4:** a whole frame in town is 18 to 20 % shorter than with both flags off standing (6.9 against
  8.5 ms) and 9 to 10 % shorter walking fast (the static layer's rebuilds).
  A miss remains: the first frame with a cold Metal cache still freezes about 0.4 s longer than the raymarched one
  (the first draws of the ground, sky, props and their shadow programs); a ship version draws them once behind the
  loading screen.

## Mesh terrain and a sun shadow map, behind a debug flag (issue 338, P4a, 2026-12-02)

Phase P4a of issue 338: the ground drawn as chunked meshes, and the sun's shadow read from a shadow map instead of
marched towards the sun, both behind `__debug.meshTerrain(true)` (`PencilView.meshTerrain`, independent of the figure
work). The raymarched world pass stays the default and is unchanged. Numbers:
[performance.md](performance.md#mesh-terrain-p4a-issue-338-2026-12-02).

- **Where:** `packages/renderer-three/src/pencil/terrain-mesh/` (`pass.ts` the pass, `lod.ts` the patches,
  `shadow-map.ts` the two shadow layers, `shaders.ts`). The vendored renderer gets one hook, `worldAlt` (renderer.js,
  a `brushwild-online:` comment): when it is set and its programs are linked it draws the world target instead of
  `WorldPass`; until then the world pass draws, so turning the flag on never shows a blank frame. The vendored
  `terrain` chunk is split in three (`terrain-tex`, `terrain-cells`, `terrain`), so the mesh shaders take the height
  field and the prop cells without the march loops; `terrain` includes both and world.js sees the same source.
- **The ground is CDLOD** (Strugar 2009): a quadtree over the view circle, one 16 × 16 instanced grid patch per node,
  three levels (1, 2 and 4 m spacing; ranges 48, 96 and 192 m), vertices morphing onto the coarser grid over the last
  quarter of their level's range, skirts against cracks. Patches are sorted front to back; back faces are culled (the
  fragment writes its depth, so there is no early depth test and a hill's far side was shaded for nothing). The same
  height texture feeds the dungeon floor, so a dungeon needs nothing of its own. The "two ground chunks a frame" budget
  is the chunk loader's and is unchanged: the patches read the height texture, they hold no copy of it.
- **The pixel is the raymarched one, not the mesh's.** A grid of 1 m cannot hold the pavers' joints or a wall's face,
  and the paper grain (oSheet) and the pen width depend on the distance along the ray. So each vertex is lifted to the
  highest height around it, and the fragment walks on from the raster hit to the contour the world pass' march stops at
  (`above < 0.0016 t + 0.003`, a few steps, five bisections, a secant step) and shades that point with the world pass'
  own `groundSurf`. A first version refined onto the true surface instead (Newton steps): the joints and the grain moved
  by a pixel everywhere, and the dungeon's walls broke into bands where Newton did not converge.
- **Props stay SDFs until P4b.** A second, fullscreen pass marches only the props, from the camera to the ground's
  depth, and draws the sky and the sea where no ground was drawn (their code is the world pass').
- **One shadow map around the player, in two layers seen along the sun.** A static layer (the terrain's level-0
  patches and the props, a march down along the sun to the first prop), 2048² at High over the view circle and 16 m,
  rebuilt into a second texture a quarter per frame once the player moved 8 m, the sun turned or chunks came, then
  swapped; and a dynamic layer, 1024² over the figures' shadow spheres near the player, drawn each frame they are there
  (`casterDraws` lets P1's meshes draw themselves into it instead). The pencil look keeps the world pass' penumbra:
  `mapShadow` takes 13 taps in two rings and returns `min(k · ring / depth gap)` like `shadowMarch`'s `k · h / t`.
- **Not done: it is not faster on the M4 yet.** With props still marched per pixel, the mesh path is about 6 % slower a
  whole frame in town than the raymarched pass; without the props pass it is 28 % faster, so the gain comes with P4b
  (with P4b's mesh props as well: 18 to 20 % faster, the section above).
  Turning the flag on also freezes once for about 0.6 s on the M4 (the first draws of five new programs). Tried and
  dropped: skipping the dynamic layer's taps away from the casters (no gain, 0.5 % of pixels changed).
- **The compare harness** gets a dungeon view (a crypt floor) and named mesh paths: `--path=terrain` compares the views
  with the flag on.

## Props baked to instanced meshes, behind a debug flag (issue 338, P4b, 2026-12-02)

Phase P4b of issue 338: the 34 prop SDFs baked offline and drawn as instanced meshes. The SDF props stay the default;
the flag is `?meshProps` (needs `VITE_DEBUG_TOOLS=1`) or `PencilView.setMeshProps`. Numbers, compare results and the
list of what is missing: [performance.md](performance.md#props-baked-to-instanced-meshes-p4b-issue-338-2026-12-02).

- **Bake: P0b's pipeline, a new driver.** `pnpm bake:props` (`apps/web/tools/bake-props.mjs`, page `bake-props.html`,
  `src/dev/bake-props.ts`, shared `bake-gl.ts` and `tools/bake/mesh-util.mjs`) evaluates each prop's own `propSdf` in a
  GPU voxel grid, Surface Nets, three levels of detail by meshopt, a probe for normals, the SDF's material and the
  "open" term (the world pass' ao for a prop), quantized and meshopt-compressed into one `.glb` a kind, written to
  `.local/bake/props/` (gitignored; `.local/bake/models/` for the figures). The rest pose has `uTime` stripped.
- **Triangle budget:** every level's simplifier error is a share of the prop's size, times `SETTINGS.lodScale[kind]`
  (the willow takes 2.4: its ripples cost 2 to 3 times any other kind's triangles for no visible gain). The bake drops
  shells smaller than 2.5 voxels (`dropIslands`) and reports the crease share; the owner's "tiny contour lines" were
  neither (performance.md).
- **Per-instance variation is an attribute, not a mesh, wherever the SDF only varies by parameters.** Scale and turn are
  instance attributes, so are tint and the sway phase. Seed and palette change the shape on some kinds (tree,
  bush, rock, willow, cairn ...), so those kinds carry 2 or 3 variants and an instance picks the nearest by seed or
  palette (`pickVariant`). One variant for the kinds that only scale.
- **Drawing: its own pass in its own module** (`pencil/mesh-props/pass.ts`), so it composes with P4a. A depth pre-pass,
  then colour with LEQUAL, into the world pass' MRTs (so the ink post pass and the paper pass work unchanged). The
  material code is the world's own: `mesh-props/shade.ts` takes the `props` chunk's `mat_*` functions and cuts the
  `sdf_*` ones. The hook in the vendored files is small: a `PROP_MESH` define in `passes/world.js` and `terrain.js`
  (the march does the ground only and writes `gl_FragDepth`, and its step formula was fixed so the ground is found), a
  `frame.meshProps` call after the world pass in `renderer.js`, and a depth buffer on the world target. Everything else
  is outside `vendor/`.
- **LOD** is picked per instance by projected pixel error; culling is per chunk, then per cell, in growth-only instance
  arrays (no allocation in the frame).
- **Missing on purpose** (each listed in performance.md): no inked hull, no prop shadows (P4a's shadow map), flat
  per-vertex material, the animated kinds at rest, and the world shader still holding the SDFs for its shadow march, so
  its link time did not fall. With the mesh terrain on as well, the props cast and receive the shadow map and no
  world program holds the SDFs ("Mesh terrain with mesh props", above).
- **Debug only:** the flag, the `/bake/` dev route (`src/dev/serve-bake.ts`, `apply: 'serve'`) and the compare cases are
  not in a production build. Shipping would mean committing the `.glb` files like P0b proposes and loading by kind.
- **The owner's rule:** every gitignored output goes under `.local/`, so `.bake/` is gone from `.gitignore`.

## Baked humanoid looks: every kit, hair style and cloak as parts (issue 338, P2 part 1, 2026-12-02)

Phase P2 of issue 338, the bake half: every humanoid look baked into part meshes, as the issue's "Look variants" says
(separate part meshes plus per-instance material values, never a mesh per combination). Nothing draws them yet: P1's
one-figure path has not merged, so the drawing half of P2 waits for it. Numbers:
[performance.md](performance.md#baked-humanoid-looks-p2-part-1-issue-338-2026-12-02).

- **58 parts in four files**, `apps/web/src/assets/models/humanoid-{body,hair,kits,cloaks}.glb` (meshopt, quantized, P0b's
  format, 768 KB; a zone loads `body` first and the others for the looks it has). `pnpm bake:humanoid`
  (`apps/web/tools/bake-humanoid.mjs`, the GPU half `apps/web/src/dev/bake-humanoid.ts`, the part table
  `apps/web/src/dev/bake/humanoid-parts.ts`). The files are shipped like P0b proposed: committed, hash-named by Vite's
  `?url` import when the drawing path imports them. They were written by `--ship=1`.
- **A part is cut out of the game's own `entMap`, three ways.** The page rewrites `entMap`'s source so each material
  term also asks for a bit of a mask (it throws if the source no longer has the 13 terms it expects); a part is a
  configuration (kit, `eSpare`, material mask), optionally a second configuration cut away (`max(a, -b)`: the
  Glossator's quill out of the wood it shares with the strap and satchel), and a condition for where it is (a strap from
  chest to hip is two halves that overlap, each on its own joint; the hood is the blend with the mantle above a plane).
  Hair, cloaks and props are each the **part's own solid**, which overlaps the body: the union of meshes draws what the
  SDF's `min` draws. Only the body is partitioned (a point belongs to its nearest term, a cap inside the figure), and it
  is partitioned **without** the variants, so a part does not depend on what the others wear.
- **The body has three configurations** (kit 0, a short skirt and short boots; kit 2, a robe; kit 3, tall boots). Head,
  chest, arms and hands are one part each; a robe has its own hip; the tall boots their own legs and feet. The short legs
  and feet serve the robe too: what shows of them under a robe also shows without it (the look check confirms it).
- **Hair is 11 meshes**: styles 1, 2, 4 to 7, style 0 in three forms (the tuft, the Warden's ponytail, no tuft under the
  Glossator's cap) and style 3 with and without its knot (put away under a helm). **Cloaks are 7**: cuts 1 to 4, and the
  long cuts again for a robe (the back is longer). Faces, the pencil colours (`eColA/B/C` by material id), the belt, hem
  and hair streaks are the shading's, from the material id and the position: no mesh. A helm is no mesh either: it
  chooses which parts are drawn (no hood, cap or knot), and the gear pass already draws helms as meshes.
- **The look table is `packages/renderer-three/src/pencil/baked/humanoid-looks.ts`** (`humanoidLookParts`): the one place
  that knows which parts a look wears. It allocates once per look and is cached. `bake:humanoid` fails on a part name the
  files lack and checks the table: for 68 looks it compares the parts it names with the SDF figure of that look, both
  ways (coverage of the figure's surface by triangles, and the meshes' own points outside the figure). Worst gap 7.5 mm
  at level 0, p99 at most 2.6 mm.
- **Shown by the check and kept as it is:** the hips are 12 mm outside the figure at worst, as P0b found (the skirt's
  hem wave on its axis); the string of the bow is baked straight with `_CORD` 1 (the cord marker of the gear layout; the
  reader now reads it), to be stretched to the drawing hand by the vertex shader as the gear pass does.
- **Rest pose only.** Shapes that follow the pose in the SDF are baked at rest and the drawing path has to follow them:
  the cloak (its centre line between the shoulders and the hem, `cloakHem`), the scarf's tail, style 2's ponytail, the
  hem wave, the bow's string, the Tamer's lash. A cloak is a sheet sheared by height, so the vertex shader can place it
  exactly from the same `cloakHem`; the others are small. The compare harness decides which need more.
- **Left and right are baked apart** (P0b did too): mirroring one side would save about a quarter of `body`.
  Not done, because the right parts differ slightly where the cap meets a neighbour.
- **Not done: dropping triangles hidden inside other parts.** Hair is a closed dome over the head, and every body part
  has a cap; about a third of the triangles of those parts are never seen. Dropping them leaves the inverted hull open
  inside the figure, which needs the drawing path to test it, so it waits for P1.

## Baked creatures, pets and missiles: a rig table per archetype (issue 338, P3 part 1, 2026-12-02)

Phase P3 of issue 338, the bake half: the critters, the arrow, the tamer's pets and the monster and boss figures are
baked into rigid part meshes (`pnpm bake:creatures`). Nothing draws them yet (P1's pattern, and P1 is not on the base).
Numbers: [performance.md](performance.md#baked-creatures-pets-and-missiles-p3-part-1-issue-338-2026-12-02).

- **A rig says where each part is, in the archetype's own GLSL.** `packages/renderer-three/src/pencil/baked/rig.ts`
  (types, the helpers `swing` and `limbFrame`) and `baked/rigs/{critters,pets,missiles,variety}.ts`. A rig names the
  parts of one archetype and writes `partFrame(part, o, b)` (an affine frame: the point is at `o + b * local`) with the
  archetype's pose globals (`sHop`, `bBob`, `cStomp`, ...), plus `ownerOf(p, mat, d)`, which part owns a point of the
  figure at rest. The bake page appends both to the archetype's GLSL (not a copy of it); the drawing phase will append
  `partFrame` to a vertex shader the same way, so a pose is the SDF's pose by construction, as the gear pass does
  from `SKELETON`. Where a part moves the way the SDF moves it, the frame is exact: a hop or bob is a translation, a
  squash a scale of the basis (a scaled ellipsoid is an ellipsoid), a turned wing a rotation (`p.xy = rot2(a) * p.xy`
  becomes the transpose), a leg or arm from a hip to a foot a `swing` that turns and stretches it.
- **No skinning.** The humanoid's smooth joints were left to P1 / P2. Here a smooth minimum between two parts that move
  against each other (the wisp's tail puffs and core, a mastiff's legs and body, a boar's head and neck) is cut at the
  nearest-term boundary, so the meshes meet in a crease and a cap hidden inside the neighbour at rest. A cap can
  show when the parts move far (a head dipping 0.17 m, a snapping claw): the bake measures it (`poke`).
- **Honest about what is not rigid.** Each rig lists what stays at its rest shape (`still`), and the bake checks every
  rig against the SDF under seven poses (idle, two walk phases, attack, cast, hurt, lunge): the level 0 vertices are
  placed by the part frames and the SDF probed there (`out`: how far a vertex floats off the posed surface; vertices
  inside the posed figure are hidden by what covers them). The thirty-one variety figures share one rig (body by
  `xf`, legs from `legs2` / `legs4`, wings for wickmoth and midge, the arms and hands of nine bosses, two bosses'
  heads, the lantern mother's lights); the clock-driven flames, drips and the figures that write their legs out by hand
  stay in the body, and the table says by how much that costs.
- **Variants are per-instance values.** The three pencils (`eColA..C`) pick colour by the vertex's material id,
  `scale` is the instance's, rank rides in the flags. The ink, hatching and eyes are `entSurf`'s: run unchanged in the
  fragment shader on the posed figure-space position, they follow the pose too (proposed, not built). Three
  things are *shape* and not instance values: the **drop's kind** (`eExtra` 0 to 8: coin, sack, flask, gem, blade,
  mace, armor, ring, shield) is nine small models (`drop-<kind>.glb`); the **cragling's facets** depend on the seed
  (`eLook.x`), baked with seed 0; a monster's **guard plate and burrow mound** (`eExtra` bits) are not baked.
- **Stay as they are (not baked), and why.**
  - *Rank rings* (`rank-rings.ts`): flat ground decals of the effect pass, a ring of inked strokes, no program of their
    own, at most 32 a frame: nothing to gain from a mesh.
  - *Drop beams* (`drop-beams.ts`) and the *skill missiles and bolts* of the effect pass (`pencil-fx.ts`,
    `skill-vfx.ts`): glow and screen-space marks in the particle shader.
  - *The arrow* is the only archetype of `missiles.js`, and it is baked (2 280 triangles after the review's fix).
  - *Worn gear* (`gear/`): already meshes. *Story marks and objects*, props: P4.
- **Files.** Shipped: `apps/web/src/assets/models/<name>.glb`, one per archetype (the format of P0b: quantized,
  `EXT_meshopt_compression`; node extras hold the part, level, rest frame and the rig's `moves` and `still`). Run
  outputs (plain .glb for tools without meshopt, `bake.json`, `bake.md`) go to `.local/bake-creatures`. The driver,
  `apps/web/tools/bake-creatures.mjs`, and its page `apps/web/src/dev/bake-creatures.ts` are `bake-models` made to take
  any rig; they were written as files of their own while P4b generalises `bake-models`, and can be folded into it then.
  Their one change to a shared file: `surface-nets.mjs` takes an optional `farSteps` (the skip of cells far outside
  assumes a field that does not overestimate the distance; lumps, cones and ellipsoids do, so those parts run
  without it).
- **A surface error in the field's own slope.** The humanoid's error was `|d|` at the mesh (its slope is about 1).
  Some creature terms are scaled (`d * 0.85`, a cap `* 0.68`), so here the error is `|d|` over the field's slope (the
  gradient's length, from the same four taps as the normal, at least 0.25): the distance to the surface to first order.

## Baked figure meshes: the P0b prototype and its file format (issue 338, 2026-12-02)

Phase P0b of issue 338: can the figure SDFs be baked offline into small rigid part meshes? A prototype only: nothing
draws them yet (P1 places the parts from `SKELETON`). Numbers: [performance.md](performance.md#baked-figure-meshes-p0b-issue-338-2026-12-02).

- **The bake runs the game's own SDF on the GPU.** `pnpm bake:models` (`apps/web/tools/bake-models.mjs`) drives a dev
  page (`apps/web/src/dev/bake-models.ts`, not in the build) in headless Chrome: the page compiles `entMap` from
  `vendor/gfx/archetypes/humanoid.js` (not a copy), evaluates it on a voxel grid per part in the part's joint-local
  space, and probes it for normals, materials and the error check. Node runs Surface Nets (`tools/bake/surface-nets.mjs`,
  written fresh) and meshoptimizer's simplifier (error-driven, absolute error 1.5 mm for level 0, 6 mm for level 1).
- **One rigid part per SKELETON joint**: head, chest, hip, arms, hands, legs, feet, blade. A part owns the figure's
  points whose nearest SDF term is its own; inside another part's region its field is a small positive sentinel, so
  each part is a closed mesh with a cap where it meets its neighbour (hidden inside the figure at rest).
- **Vertex layout is the gear pass's** (`gear/mesh.ts` `VERTEX_FLOATS`): position, normal (the SDF's gradient; on caps
  the mesh normal), `_OUTLINE` (the area-weighted mesh normal, continuous so the hull does not crack), `_MATERIAL`,
  `_LIMB`. `packages/renderer-three/src/pencil/baked/model.ts` reads both file forms into it.
- **Format: `.glb`, quantized and `EXT_meshopt_compression`.** Measured against a raw custom binary of the same arrays
  (zero decode). First visit, over Chrome's network emulation, the glb is 30 to 45 % faster per model (233 against 419
  ms at 5 Mbit/s, 93 against 136 ms at 20 Mbit/s, 25 against 33 ms at 100 Mbit/s, both brotli) and 2.4 times smaller
  (87 KB against 204 KB brotli; 164 KB against 436 KB without transport compression, so it does not depend on the host
  compressing `model/gltf-binary`). Raw wins only when the bytes are already local: about 1.2 ms of meshopt decode per
  model on an M4 (a phone maybe 4 times that), plus 10 to 15 ms once for the decoder's WebAssembly. The first visit
  gap is far past the 20 % / 5 ms rule, so .glb; Blender and other tools also open it.
- **Proposed for P1, not built:** keep the decode off the zone load by caching the decoded arrays in the raw layout
  (Cache API or IndexedDB, keyed by the file's hash) after the first decode, and decode in the worker.
- **Proposed ship location and cache-busting, not built:** the baked `.glb` files committed under
  `apps/web/src/assets/models/<archetype>-<look>.glb` and imported with `?url`, so Vite puts a content hash in the name
  and `/assets/*` already has `immutable` caching (`public/_headers`). The bake needs a GPU and Chrome, so it does not
  run in CI; each file's root node carries `shapeHash` (SDF source, part table, look and bake settings), and a cheap
  `pnpm check` step would fail when the hash no longer matches the current SDF, so a stale model cannot ship.
- **Known error: the hip.** Its level 0 is 15 mm off at worst (p99 10 mm, every other part 2.5 to 3.8 mm). The skirt's
  hem wave uses `atan(sp.x, sp.z)`, which has no direction on the skirt's axis, so near the underside centre the SDF
  is not a distance there and the check reads the field, not the mesh. A fix belongs in the SDF (or a mask) if P1 sees it.
  P1 fixed it in the SDF (4.2 mm, see the P1 entry above).

## Sound in the iPhone home-screen app (2026-12-02)

The owner: the game had sound in a Safari tab and none when opened from the Home Screen icon. No iPhone was at hand, so
the cause is from reading the code and WebKit's rules, not observed. Web only (`shared/audio/engine.ts`; the vendored
synth is unchanged).

- **Likely cause: the audio session.** WebKit's default session type (`auto`) lets the ring/silent switch and the
  app's state silence Web Audio, and a standalone web app has no tab that "plays" to promote it. `navigator.audioSession.type`
  is now `playback` where it exists. The earlier code already retried `resume()` on every gesture, so a refused
  first resume alone does not explain it; it was still made on `pointerdown`, which iOS does not count as an activation.
- **Gestures are `pointerup`, `touchend`, `click`, `keydown`.** `pointerdown` made the context outside an activation.
- **`interrupted` and `suspended`** (call, Siri, app switcher, lock) are retried on `statechange`, `visibilitychange`,
  `pageshow`, `focus` and on the next gesture, while the page is visible and not muted.
- **One silent sample** starts inside the gesture while the context is not running.
- **`playback` means the silent switch no longer mutes the game**; the in-game mute and volume do. `ambient` would obey
  the switch but is the very setting that left a standalone app silent. [audio.md](audio.md#architecture) has the rest.
- **Not done:** a silent `<audio>` element (it can show lock-screen controls on iOS).

## A class without a first-line lesson goes from Pell's page to the board (2026-12-01)

The owner: a Cyborg was stuck after `m1_03_pells_page`, and the Journal's story tab showed "Corvin walks with you —
Not yet" as the next step. Only the Warden, Emberwright and Strider have an `m1_04_first_line_<class>` lesson (Hale,
Coale, Farrow); the Cyborg, Tamer and Glossator came later (#49, #55) without one, and `m1_05_the_board` (and Bram's
offer line) asked for one of the three to be done.

- **`m1_05_the_board` also opens on `m1_03_pells_page` done for any other class.** The quest's `requires` and Bram's
  `show_if` both gain that branch. Those classes skip the lesson and its reward until each gets a teacher of its own.
- **The Journal lists a chapter's main quests before its side ones.** The list was sorted by key alone, so
  `corvin_walks_with_you` came first and, with nothing open, was shown as the next story step.

## The desktop chat log scrolls, and a shared location's chip opens the map in one click (2026-12-01)

The owner: on a desktop the chat box could not scroll, and the chip's three buttons broke the chat line's layout. Web
only; spec: client.md §9.5 (Chat channels, Shared location).

- **The desktop log is the sheet's log.** The vendored `#log` showed the last 8 lines and let every event through to
  the game (`pointer-events: none`, ui.css). It now holds the whole history of the tab (50 lines, `LINES_SHEET`, as the
  phone's sheet did) in a box as tall as eight single lines (294 px at text scale 1), newest at the bottom, and scrolls
  with the wheel; the sheet's `atEnd` rule serves both (follow new lines at the end, stay put when scrolled up). The
  overrides live in mmo.css, not in the vendored file.
- **The log's box alone takes the pointer.** Over it the wheel scrolls the log and never zooms the camera: the camera's
  wheel listener is on the canvas, which a wheel event over the log does not reach (it is not an ancestor), so nothing
  in the listener changed. A short log's box is only its lines, and above it a click reaches what it reached before.
  A click on a speaker's name (whisper) and the community link (#334) now work on the desktop too, as in the sheet.
- **`p.old` never hides a line.** Nothing in this game sets the vendored `old` class (the reference faded its old
  lines); mmo.css keeps that rule from hiding a line in a log that scrolls.
- **The chip has no menu.** One click shows the place on the map: in this zone the map opens on the walk pin (the old
  Show on map); in another zone the map still draws only this one, so `onShareMap` starts the `guide` walk (gate by
  gate) and opens the map on the route. `social.share.menu`, `.go` and `.guide` are gone; `social.share.map` is the
  chip's title, and its `aria-label` is that plus the place ("Xem trên bản đồ: ..."), so a reader still hears it. This
  replaces the menu of "Share location in chat" below.

## The perf report's answer carries `Cross-Origin-Resource-Policy: cross-origin` (2026-12-01)

The game page is cross-origin isolated (`Cross-Origin-Embedder-Policy: require-corp`), and the API is another origin.
`sendBeacon` is a no-cors request, so the browser blocked the 204 of `POST /perf/reports` and logged `ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep`
once per session after 3 minutes of play (the report itself was stored). It was found when `pnpm e2e auto-walk` (its
"No page errors" step) ran past 3 minutes. The handler now sends the header on its success answer; nothing else changed.

## A cold zone change: instance rosters, compiles ahead, and an "entering" overlay (2026-12-01)

A first change into a zone froze the page on Windows ([performance.md](performance.md) "Zone changes"). The trace
showed no asset to fetch or decode and little script: the time was figure programs on ANGLE D3D11, first their link,
then a first draw that holds the GPU process, and in a dungeon every figure in the game.

- **A dungeon, rift or lair warms its roster, not everything.** The content generator writes `DELVE_MONSTERS` and
  `LAIR_MONSTERS` (the roster or boss plus every spawn group their specials and boss phases call, followed in turn). A
  dungeon instance has no content zone, so quest areas place nothing in it. The price: a monster from elsewhere that
  turns up there (a quest action around the player, a nemesis) now compiles on first sight, as in the overworld, where
  it was warmed before.
- **The neighbours' programs compile during play, but are not drawn.** The link is the half that can be done ahead
  without a hitch (ANGLE's own threads; no frame over 34 ms in six 30 s stays with it on). The first draw stays in the
  zone's warm-up: it holds the page for most of a second, which in play would be the hitch issue 168 removed. Only the
  four zones beside the current one, 12 at most each time, and only on D3D11.
- **No ground or content preload.** A zone change fetches nothing but its ticket, and the ground costs about 100 ms of
  script spread over frames, so there was no hitch to move.
- **The overlay is up before the draw that freezes.** A spinner cannot move while the GPU process is held, so the
  overlay is a still sheet that says where the player is going, painted first (three frames), with no fade-in that
  could freeze half done. Quick changes (nothing to build, under 400 ms) show none and keep the fade through paper.
- **The warm-up waits on a fence.** Without it the zone started while the GPU still ran the draws, and the overlay
  came off before anything new could be painted.
- **Not split further.** The one first draw left is a single call in the GPU process. Off D3D11 the warm-up stays one
  loop: its cost is in the GPU process too, so cutting the loop by script time never cut it (tried on ANGLE's OpenGL
  back end).
- **The hero list's entry is not touched**: its loading screen is issue 309; `LoadingOverlay` is ready for it.

## The Kitefield transfer stall was the debug kit; the client stops waiting after 15 s (2026-12-01)

`pnpm e2e smooth-play` lost some zone changes (into Kitefield, once into Hearthmere) to a 120 s timeout on macOS and
Windows. Reproduced with the new `transfer-loop` flow: the hero had died in the fight just before (god mode lives in
the room's sim and does not follow it into the next zone), the debug `zone` op reached the room in the 3.2 s it lay
dead, `debug::apply` refused it ("dead or leaving") and nothing logged the refusal; the page kept running in Kitefield.
The same op sent once the hero stood again landed at once. No player path was involved: gates, doors and waystone
jumps never ran.

- The debug kit's `zone`, `dungeon` and `exitZone` ops now revive a dead hero where it fell and go
  (`debug.rs` `ready_to_leave`); a transfer already under way still refuses a second one (it lands).
- `smooth-play` sends `god` again after each zone change.
- The page no longer waits without end for a transfer's ticket: after `TRAVEL_MS` (15 s) it shows
  `zone.travel.slow` and goes the reconnect way ([mmo.md §7](specs/mmo.md)). That case was not the stall seen here; it
  closes the same silence for a slow or stuck API.

## Remote entities: render delay from snapshot arrivals, bounded extrapolation (2026-12-01)

Monsters and other players stuttered when a snapshot came late. The replica was drawn a fixed 2 ticks behind the ping
clock's estimate of the server tick, so any snapshot later than that froze the entity until the next one, and then it
jumped. [mmo.md §9.3](specs/mmo.md) now describes the new design. In short:

- **The render tick follows the snapshots' arrival** (`zone/interp.rs`, `RenderClock`), not the ping clock. Its delay
  grows with the measured arrival jitter (RFC 3550 EWMA, 1.25 to 4 ticks). It changes by running the clock up to 10 %
  faster or slower, never by a jump backwards. Pings and `ClockSync` still drive the input lead; only the drawing
  of remote entities moved.
- **Extrapolation is bounded** to 200 ms along the replicated velocity, then the entity holds. It is never applied to
  the dead, the rooted, a dash, a leap, a teleport or a new entity. When the missing frames come, the step is blended
  away over about 120 ms instead of snapped.
- The ring of frames grew from 4 to 16, so the burst after a 400 ms hold and a 4-tick delay fit.
- **No server, wire or content change**: `ZONE_WIRE_FINGERPRINT` and the render contract are unchanged. `ZoneStats`
  (read by JS by field name, not in the contract) gains four trailing fields for the debug overlay.
- The trade-off: a jittery link is drawn later (up to 200 ms behind an on-time arrival instead of about 100 to
  150 ms). A clean one is drawn earlier. The numbers are in docs/performance.md, "Remote entities under jitter".
- The own avatar's reconcile was already smoothed (a decaying offset, a snap only past 4 units) and is unchanged.

## Chapter 2 gets its capstone: `m4_11_odette_on_the_step` sets `chapter_2` (2026-12-01)

No quest set `chapter_2`, the done flag of `low_tide`. Everything gated on it never opened: the dungeons of the chapter
3 zones (`dungeon_chapter` needs the previous chapter's flag), re-inking to +7 (§13.6) and `ChapterGe(overdrawn)`.

- **One quest, not Act II.** `m4_11_odette_on_the_step` keeps the id and giver of the designed chapter flag quest
  (`docs/story/quests/main-act-2.md` m4.11), but m4.01 to m4.10 are not built, so it carries the act's fight itself, like
  `m6_09_not_him`: Odette briefs, the party reaches the Tidestones Walk Cairn and kills the Pourer (boss rank, three
  shellsnaps, `pourer_at_low_tide`, party-visible), then talks to Odette, which sets `chapter_2`.
- **Gate:** `first_term_done` and level 24 (the chapter is 10–25); level 25, 0.4 of a level and 300 gold. Party of 1–5
  with shared credit.
- **Not changed:** `m6_09_not_him` still needs only `first_term_done`, so a character past level 40 is not sent back.
  The designed dialogue, the `odette_confessed` flag, the Hob's Halt waystone and the act cue wait for Act II.
- **Recipes back on `low_tide`:** the nine rare recipes of ilvl 26 to 48 that #228 put on `first_term` need `low_tide`
  again (`make_fir_bough`, `make_needle_mail`, `make_loaded_brush`, `make_hog_recurve`, `make_amber_crescent`,
  `make_resin_band`, `make_nib_sword`, `make_engravers_burin`, `make_kiln_gauntlets`). A character who could craft
  them with only `first_term_done` sees them locked until `chapter_2`; items already crafted are kept.

## The 3D steed and mount figures are reverted for now, pending the owner's check (2026-12-01)

The 3D paper steed (issue 270) and the 3D part of mounts wave 3a (issue 301: the stag and quillwing figures and the
client's mount drawing) are taken out of the wave by the owner's decision, to be checked later. Riders are drawn as
before: no figure under them, only the mount mark left of the name. The mount works in play as before.

- **Removed:** `mount-archetypes.js`, the `mount` `PencilKind`, `PencilFx.scraps`, the `paper_steed` warm-up,
  `?bestiary&mount` and the steed slots in `mmo-zone.ts`.
- **Kept:** all of wave 3a's server, content and wire parts (below). The mount is still the 8th `GearLook` piece; the
  client decodes it with the rest and draws nothing for it. `ITEM_BASE_ART.trim` is still generated and unused. No
  wire fingerprint or content format change.

## Soot from level 5: salvage and two early monsters give it (2026-12-01)

The +1 to +4 re-ink needs `soot`, but only level 38 to 45 monsters (slaghorn, bobbin sexton) and the Gall event boss
dropped it, so a character below 38 could not upgrade at all while +5 (`oak_gall`, from level 4) was within reach.

- **Salvage:** a common or magic item now gives one `soot` beside its scrap (`salvage_yield`, still at most two
  materials). Rare and better are unchanged.
- **Drops:** wisps (level 8 and up, 30 %) and inkblots (level 5 and up, 20 %) drop one `soot`.
- **Not changed:** the upgrade costs and gold, and the Cinderfell sources, which stay the bulk supply.

## Tonics rebalanced toward Diablo IV: a bottle saves one mistake, it cannot replace dodging (2026-12-01)

Tonics healed 45 % at once plus 10 % over 3 s, +25 % per tier (tier 4: ×2.0, ~110 % life in one bottle), every
1.2 s, and `potionCharges` had no cap. A player could chain-chug through any boss pattern. Diablo IV gives about 4 to
5 charges and heals about 35 % at once. The new numbers ([mmo.md §13.5](specs/mmo.md)):

| | was | now |
| --- | --- | --- |
| charges | 4 + `potionCharges` | 4 + `potionCharges`, **at most 6** (`POTION_MAX_CHARGES`) |
| instant heal | 45 % max life | **35 %** (× (1 + `potionHeal`)) |
| `mending` over 3 s | 10 % | **15 %** (total 50 % at tier 0) |
| per tier | +25 % (tier 4 ×2.0) | **+10 %** (tier 4 ×1.4, 70 % in all) |
| cooldown | 1.2 s | **2.0 s** |
| resource tonic (F) | 45 % × tier | **50 %** × (1 + `potionHeal`) × tier, the healing tonic's whole worth (it has no mend) |

- The mend now scales with `potionHeal` too (it did not), so the affix "Tonics heal x more" means the whole bottle.
- `Derived::potion_heal` (the 0.45 fraction) became `potion_power` (the `1 + potionHeal` multiplier); the fractions
  are named constants beside `TONIC_COOLDOWN` in `skills.rs`, the charge numbers in `stats.rs`. One source each.
- Unchanged: drops, the waystone half refill, alchemist refill and brew prices. A save with more than 6 tonics keeps
  them until it drinks below the cap (pickups and refills stop at 6).
- No client constant: the client shows the tonic cooldown from the server's `tonic_ready_tick`, and no player text
  states these numbers. Server and web need not deploy together (no wire, contract or content change); the wasm
  sim used for prediction carries the same numbers, so ship both for an exact match.

## Site smiths work, the forge greys out refused ops, a full craft ledger refuses (2026-12-01)

The rest of the crafting audit (after the trade and recipe gate fixes below).

- **Smiths of generated towns.** The sim (`need_npc_role`, `vendor_at`) already took a site NPC by its role, but the
  netcode refused every `Vendor` and `Craft` action whose NPC had no content row, and the client read the site NPC's
  wire `def` 0 as the first content NPC (Grisaille), so a click opened her dialogue and her quest marks. The netcode
  now refuses only a free slot and leaves the role to the sim; the client reads the site role from the info's `rank`
  (0xFF for a content NPC), keeps the def at -1 and opens the counter on a click.
- **Buttons the server would refuse.** Add socket at the cap (the cap now lives on `BaseSlot::sockets` in the
  content crate so the content compiler can write `ITEM_BASE_SOCKETS`), remove gem without the gold, and re-inking to
  +7 before the chapter that opens it (from `CHAPTER_DONE_QUEST`; nothing sets `chapter_2` yet, so +7 shows as
  locked, which is what the server does). Salvage asks once.
- **Ledger overflow.** A craft op past 32 buffered rows was done but its row was dropped. Like the market's pending
  list, the op is now refused with `Busy` until a save drains the buffer; the busy line no longer names the clerk.

## Trade compares the whole offered item; the smith shows locked recipes (2026-12-01)

Two faults from the crafting audit.

- **Trade swap.** The commit checked only each offered item's bag slot and uid. A player could offer a +7 item with
  gems, let the partner look and confirm, then re-ink it down, unsocket or salvage-and-replace nothing but the stats,
  and the partner got the weaker item with the same uid. The offer now keeps a copy of each item as it was offered
  (`Offer::items`, `Copy`, no heap), and the commit cancels with `Changed` when any field differs. Only `fresh` (the
  "new" mark, cleared by looking at the bag) may differ. Cancelling, not unlocking, matches the rest of the commit
  checks; the partner sees the cancel and can offer again.
- **Recipe gates in the UI.** 49 of 54 recipes wait on a chapter and 9 on a house and reputation, but `RECIPE_COST`
  had no chapter and the list never checked either, so every craft button looked open and the server refused with
  "locked". The client cannot read story flags, so the content compiler now writes `CHAPTER_DONE_QUEST` (the quest
  whose stage sets each chapter's `done_flag`; all of them set it on the last stage) and `RECIPE_COST[].chapter`,
  and the list locks a recipe whose quest is not in the journal's done set. The house and reputation come from the
  house endpoint, read quietly each time a smith opens; until it answers, house recipes are not locked here (the
  server still checks). `chapter_2` and `dog_ears_done` are set by no quest yet, so their recipes show as locked,
  which is what the server does.

## Drop lifetimes by rarity, a cap per owner, and the killer's claim on a red name's gear (2026-12-01)

Every item lay on the ground 10 minutes and everything else 2, whatever it was, and a red name's dropped gear was
public the moment it fell. Now (`loot.rs`):

- **Life by what it holds** (`life_of`): gold, materials and tonics 2 min; an item by rarity, common 2, magic 5,
  rare 10, legendary and unique 20 min; a mount 20 min whatever its rarity. A kept drop (a satchel) still never goes.
  Common gear goes faster than before (it was 10 min): it is the bulk of the pool and worth little.
- **A warning** (`Drop::expiring`): in its last minute a drop carries `zflags::EXPIRING`, which reuses GUARD's bit
  (only monsters set GUARD; the kind tells them apart, as for `MOUNTED`). Its label blinks while it shows (labels hide after 8 s, issue 303), and the owner's rare or
  better item starting to fade raises one toast and keeps its label shown while it has a minute left, whatever the label setting. Zone wire fingerprint `…001c`; no layout change.
- **At most 80 unkept drops per owner** (`OWNER_DROPS`): the next one evicts the owner's least worth drop (gold,
  materials and tonics first, then items by their life), the oldest of equal worth; a new drop worth less than all
  of them is refused. One player farming fast can no longer fill the shared 1024 pool for the whole instance.
- **The killer's claim** (`scatter_pk`, §15.5): a red name's dropped gear is the player killer's for 30 s
  (`PK_PRIORITY`), then public; a guard's kill, or the killer leaving, makes it public at once. It lasts at least
  10 min (`PK_LIFE`). The claim is outside the killer's cap: it is never refused and never evicted, so the cap cannot
  destroy an item taken off the victim. M9 said "public": a passer-by could take what someone else had just fought for.

Not done (later): a lost-and-found mail for a rare item that vanished, and client loot options. Sim, wire flag and
client only; no content or save change.

## Mounts wave 3a: each rider's own mount on the wire, and a mount per boss (2026-12-01)

Wave 3 of the mount plan ([mmo.md §13.3](specs/mmo.md)), first part.

- **The mount is the 8th `GearLook` piece**, not a new field. `GEAR_LOOK_SLOTS` gains `EquipSlot::Mount`, so the
  mount rides in the same `EntityInfo` words (the wasm view already had room for 8 pieces), `gear_digest` covers it
  and a changed mount re-sends the info as a changed weapon does. `ZONE_WIRE_FINGERPRINT` is bumped (…001b). The
  renderer dresses 7 pieces and, since the 3D figures were reverted (above), nothing draws the 8th.
- **Boss mounts are looks, not power.** Twelve `special` bases, one per world and lair boss, with a `trim` pencil
  (new, mounts only). The roll is per earning avatar at `own_chance` 1.5 %, on its own stream, beside the ordinary
  mount drop and without pity.
- **Not in this part.** Achievement rewards are skipped: the game has no achievement system to hang them on. The
  stable (mounts kept per account, out of the bag) and dye from materials are wave 3b, a separate PR.

## Mounts wave 1: a quest steed, two mounts per smith, world boss pity (2026-12-01)

The mount slot shipped (issue 211) with one source a new player could find: a Paper Steed at one smith for 2000 gold.
Elites drop a mount at 0.4 %, so the slot looked empty. Choices:

- **A quest gives the first steed.** `paper_steed` (side, level 10, Tamsin) asks for materials Hearthmere's
  Bristlehogs drop and rewards a bound Paper Steed. A quest's mount is bound like the smith's (`act::put_item`), so
  it is not a gold source. The shelf stays for a lost or second one.
- **`vendors.mount` became `vendors.mounts`** (content format 35): a list after the rolled stock. Hearthmere and Hob's
  Halt sell the Paper Steed and the Ink Stag (8000 gold, level 20), a gold sink. The shop already has 16 wire slots
  and 8 rolled ones at most, so the wire does not change. Mount slots never sell out, so `sold` bits stay for the rolled
  stock.
- **World boss pity on a quest counter.** `item_rules.mount.boss_pity` names a character counter that never resets;
  each kill without a mount adds `step` (2 %) to the next chance, and a mount sets it back to 0. A counter already
  saves with the quest log, so no new save field or migration is needed. Elites have no pity: they die often.
- **Left out:** a server-wide line for a legendary mount (there is no broadcast for drops yet) and the 3D mount (wave 2).

## Lanes as wide as their hit, and a more accurate page of Words (2026-12-01)

Issue 288, in part. Spec: [skill-effects.md](content/skill-effects.md) §3.7 and §4.5. No layout change:
`ZONE_WIRE_FINGERPRINT` is bumped because two event `flags` bytes that were 0 now mean something. Server and web
deploy together.

- **A Telegraph lane's half-width is in its `flags`,** in decimetres rounded up, not in `value` bits 8–15 as the
  design suggested: `flags` was free, and `value` stays the plain shape the sound reads.
- **A volley is still one lane,** as wide as its fan at the far end. The event has no direction or shot count, so
  one lane per shot would need a wider wire record. The lane over-warns near the monster and between the shots.
  The lane's 9 m length is unchanged, although the shots fly farther.
- **A Word going off says so** on its Blast (`flags` bit 0). The client no longer guesses from the ink alone.
- **A cast cut short** is read from the player's own Evade event or death, the only two ends of a wind-up in the
  sim. The client keeps a copy of the page from before its last ink cast (`word-page.ts`). What is left: the page is
  still rebuilt from events, so a stepped Word can differ if the writer stood off from where the cast saw them.
- **Left open on 288:** the Tandem flash (all 8 SkillCast flag bits are taken, so it needs a wire change), and
  other heroes' pages.

## A blow a barrier takes says "Absorbed", and Corvin's blows are his own on screen (2026-12-01)

Issue 294. Spec: skill-effects.md §4.2, mmo.md §13.10. Server and web deploy together for both fixes to show; either
one alone behaves as before.

- **The elite 0 was a barrier, not lost damage.** A Warded elite spawns with a barrier of 30 % of its life, and a
  Damage event's `value` is the life taken, so every hit the barrier took whole said 0. The rules did not change.
  Damage and PetHurt events now carry what the barrier soaked in `b` (unused before: the 22-byte record is the
  same), and the client shows "Absorbed n" ("Chặn n") in the grey of a block for a `value` of 0. This covers the
  barriers of monsters, heroes and companions.
- **No number ever says 0.** With nothing taken and nothing absorbed (a hero held at 1 life by a cannot-fall
  window) no number is drawn.
- **Corvin's blows were drawn as the hero's.** The sim credits them to the avatar (threat, kills, quests), so on
  the wire they were the hero's: same number, same class burst, and they spent the hero's on-hit skill stamps.
  `event_flags::BY_COMPANION` marks them. It reuses the bit of `FROM_AVATAR`, which no hit on a monster carries,
  as all eight bits were taken. Tamer pets stay as they were: they are the Tamer's own damage.
- **His look:** a burst and a drawn cut on the target and numbers in the gold of his trim, smaller and a little
  lower than the hero's. At most one number and cut each 0.5 s, so a sweep or a piercing shot shows its first
  target; every target keeps its burst. A stranger's companion draws the burst alone. The sounds did not change.

## Share location in chat (2026-12-01)

Issue 305: a player shares where they stand in any chat channel, and a reader walks there, is shown the way or sees it
on the map. Spec: mmo.md §11.1 (Shared location), client.md §9.5 (Shared location). Server and web deploy together
(`ChatSend` gained a field; `WIRE_FINGERPRINT` bumped).

- **The token rides in the text.** The client sends `ChatSend.loc` (x, z); the node writes
  `\u{2}loc:<zx>:<zz>:<x>:<z>:<instance>\u{3}` before the words. It is structured (each reader words it in their own
  language) and only the node can write it (control characters are stripped from what a client sends), so `Chat`,
  `LocalChat`, the bus DTO, the history and `chat.log` carry it without a new field, and a kept line keeps its chip.
- **The zone is the server's, the point is the client's, clamped.** The node takes the zone cell from the sender's own
  session key and clamps the point into it: a share cannot name a zone the hero is not in. The point is not checked
  against the room's avatar (the hub has no positions); the issue accepted a clamped token.
- **Instances share the door.** From a dungeon, raid, rift, lair or event the token names the town's cell with
  `instance` 1, and the point is where the hero last stood in that cell (the door it came in by, kept by the client),
  else the cell's middle. Go there walks to it. The jail and the arena share nothing.
- **The map shares the hero, not a picked spot.** The map's pin is the walk pin, not a place to share; its Share
  button arms the chat (the line can carry words, as the issue asks) instead of sending at once.
- **Show on map is for this zone only.** The map draws only the zone the hero is in; for a shared spot elsewhere the
  menu offered Go there and Show the way. (The menu is gone: see "The desktop chat log scrolls..." above.)
- **Rate:** one share per 10 s per character on the node (dropped past it), mirrored by a client toast.

## Drop labels show after a drop, then hide; Alt, hover or the settings bring them back (2026-12-01)

Issue 303 (docs/specs/client.md §10.4). Web only, a web-only deploy.

- **8 seconds.** `SHOW_FOR` is one constant in `drop-visibility.ts`, the middle of the issue's 5 to 10 s; the fade is
  0.3 s of CSS opacity, so a frame writes a style only when a label's showing changes. The time starts again when a
  drop joins a group (its label's time is the latest first-seen time of the group's drops), so a pack that is still
  landing stays labelled.
- **Great drops follow the same time.** The issue allowed legendary, unique and set drops to stay labelled longer or
  always. Kept one rule for every drop: their beam and minimap mark already hold the eye (client.md §10.3), and a
  label that never leaves is the "always on" screen the issue wants to clean. A setting that would differ per rarity
  was not asked for.
- **Touch: a row of the touch menu, not a button on the HUD.** Touch has no hover and no Alt key. A HUD button would
  be a new round control in both the sideways and the upright layout, which the `mobile` flow measures for overlap at
  five sizes; a tap-and-hold on the ground is already the player menu's gesture and the stick's. The menu's
  **Drop labels** row is a switch: on, every label in view shows until it is turned off. For this page only, never
  stored.
- **Alt, a fixed key.** The game has no key bindings; the key is listed with the others (`keys.showLabels`). The key
  is prevented on keydown and keyup, or Windows would focus its menu bar on release.
- **The setting is per device**, in `mmo.loot.v1` with the filter: Auto (default), Always on, Only when held.

## A monster's ground cloud is damage over time to the class resource (2026-12-01)

A cloud's ticks are quiet hits without the damage-over-time event flag, so each one took 10 Breath from a Strider
standing in it (and gave a Warden Resolve): the bar seemed to drain by itself. `hurt_loss` and `on_hurt` now skip
them (`combat::tick_avatar`), as they skip a status's damage over time. The ticks still count as hurt (`unhurt`
starts again), and their damage and event flags did not change, so a Barrier still reflects them. A floor burst, which
reuses the cloud hazard but hits once, stays a direct hit. Server only.

## Auto-target lets go of a far monster (2026-12-01)

The owner, on a phone: auto-target picked or kept a far monster, often off the screen, and walking up to another one
changed nothing. The picker kept any live monster in view as the target, at any distance. It now holds it only within
a leash, and gives it up for a monster within the skill's reach when it is out of that reach itself; touch picks
within 9 u and only on the screen. Tapped and picked targets follow one rule (no "chosen by hand" flag): within the
reach neither is taken away. A ranged hero therefore keeps a target within its (capped) reach even with a nearer
monster. Web only: the server's `assist_target` runs only for a cast with no target and keeps nothing, and every new
pick sends the server a `target`. Spec: client.md §9.5 (Keeping a target).

## Rotated mode reloads on a real turn instead of laying its frame flat (2026-12-01)

On a real phone with the rotation lock off, a player who chose Xoay ngang and then turned the phone got the stage laid
flat by CSS around the same live frame: the buttons were drawn away from where touches landed, and taps did nothing.
The touch code reads rects live, so the likely cause is WebKit's hit-testing of a frame whose transform, size and safe
area change under it (not reproduced in desktop Chrome). Spec: client.md §9.5 (Rotated mode).

- **The frame is only for an upright page.** The top page reloads when the host turns landscape (it boots the plain
  game) and when a plain touch page with the choice turns upright (it boots the host). The flat-landscape CSS is gone.
- **What it costs.** Each turn loads the page again and the player goes through the title cards again.
- **Guards.** The turn has to hold 300 ms, and the width has to differ from the one the page started with: an Android
  keyboard that resizes the page can make an upright one read as landscape, but changes only the height.
- **Refused storage.** The `window.name` fallback is now kept by the host, or the first turn would forget the choice.

## The class number pass: a target band over 32 gear rolls (#266, 2026-12-01)

The last step of [classes.md](content/classes.md) §11 (row 17). Numbers only: no rule, skill, rank or node changed, so
`tree_version` stays 6 and the content format stays 34. Tables: [balance.md](content/balance.md).

- **Target band:** every creatable class within 0.80x to 1.25x of the creatable median for single-target DPS, pack DPS
  and the time to the first boss kill, at 30, 60 and 99, as the **mean over 32 gear rolls**, and no first boss kill
  under 0.7 s. One roll (the old table) moves a class by tens of percent, so tuning to it would fit one set of rares.
  The band is an ignored test in `class_dps.rs`; the default gate's loose bounds are unchanged.
- **Values** (old -> new):

  | Skill         | Param                     | Old          | New          | Differs from classes.md                          |
  | ------------- | ------------------------- | ------------ | ------------ | ------------------------------------------------ |
  | Strike        | coef                      | 0.95         | 1.25         |                                                  |
  | Cleave        | coef                      | 1.6          | 1.5          |                                                  |
  | Last Stand    | duration; Lasting fork    | 10 s; +5 s   | 6 s; +3 s    | §3 says 10 s and +5 s                            |
  | Ember Bolt    | coef; explode; explodeCoef | 2.3; 1.6; 0.5 | 1.8; 2; 0.75 |                                                 |
  | Ice Lance     | coef; Rime (per strike)   | 2.15; 0.55   | 1.55; 0.4    |                                                  |
  | Chain Lightning | coef                    | 1.75         | 1.45         |                                                  |
  | Inkfall       | coef                      | 3            | 2.8          |                                                  |
  | Quick Shot    | coef                      | 0.95         | 1.15         |                                                  |
  | Arrow Fan     | coef                      | 0.62         | 0.68         |                                                  |
  | Piercing Shot | coef; arrow radius        | 1.8; 0.5     | 2.0; 0.7     |                                                  |
  | Rain of Arrows | coef; radius             | 0.32; 3.4    | 0.36; 4      |                                                  |
  | Lash          | coef                      | 0.7          | 1.0          |                                                  |
  | Sic           | potency (attack speed)    | 0.2          | 0.35         | §7 says +20 %                                    |
  | Whipcrack     | coef; petStrike           | 0.9; 1.0     | 1.3; 0.4     |                                                  |
  | Pounce        | petStrike                 | 1.5          | 0.6          | §7 says 1.5×                                     |

- **Pounce and Whipcrack.** At 99 one Pounce took 61 % of the first boss's health and the next volley the rest (0.5 s
  on the table's roll, 0.15 s on the worst of 32). Cutting Pounce alone was not enough: at 0.9 / 0.6 the committed roll
  took 1.6 s, but other rolls still died in under 0.5 s, because two critical leaps, the companions' own attacks and the
  Whipcrack strike land within a few ticks. At 0.6 / 0.4 the fastest of 32 rolls is 0.75 s. Cost and cooldown are
  unchanged; Pile On (+25 % a companion) scales the smaller leap. A companion's blow in Pounce is now less than one of
  its own attacks, so the skill's worth is the extra instant blows, the Mastiff's knock-down and the switch of target.
- **Lash stops at 1.0.** It is the starter Tamer's own attack, so it also decides the starter duel
  (`a_starter_tamer_does_not_out_duel_a_starter_warden`, at most 6 of 12). At 1.2 the Tamer won 12 of 12; at 1.0 it
  wins 4 ([variety.md](content/variety.md); 3 before this pass). The rest of the Tamer's sustained damage is in
  Whipcrack and Sic, which a starter does not have.
- **Ice Lance's Rime fork sets its own coefficient**, so it moved with the base (four strikes of 0.4 against one lance
  of 1.55; before, four of 0.55 against 2.15). Every other fork and enhance that touches a changed number adds or
  multiplies. The enhances that add a flat amount (Sic +0.1, Whipcrack +0.25) now add a smaller share.
- **Last Stand in PvP** (the note from #260). In a duel the floor changes nothing: a duel ends on the blow that would
  take the last life. In open PvP and arenas the 1-life floor does hold, and 10 s (15 s with Lasting) against a 45 s
  enhanced cooldown was a third of the time that the Warden could not be killed. Only numbers could change in this pass,
  so it is 6 s (9 s with Lasting: a fifth of the time at 45 s). The heal (half of what the floor held) and the cooldown
  are unchanged. A PvE-only floor would be a new rule and is not built.
- **Notes from the other kit PRs, checked and left:** the Glossator's pack drop (#264) is inside the band, so none of its
  numbers moved. The Strider's level-60 pack (#262) is in the band after the Strider buffs. Warden Whirl (#260) is a
  pack tool in the one-off runs and was not an outlier. The Cyborg (#265, mastery skills at 80 Compute) keeps its
  numbers: its coefficients follow #201, it is above the creatable median on purpose and inside the gate's 4x bound.
- **Limits:** the band holds for the test's fixed rotations, without forks, passives, key passives or aspects. The
  Strider's best single-target list is 31 to 44 % above its table row (balance.md "Rotations the table does not play").
  No PvP numbers were measured beyond the starter duel.

## Glossator and Cyborg recipes: the client keeps its own page of Words (2026-12-01)

Issue 209, PR E ([skill-effects.md](content/skill-effects.md) §3.7, §3.8, §5). Client only.

- **Words are rebuilt from events, for the player's own hero only.** No snapshot or event names a glyph.
  `resource-fx.ts` follows the player's casts and Blasts by the rules of `systems/glyphs.rs` and holds one quad per
  Word, outside the six held marks. It could be wrong after a cast cut short or a nearby blast of the same ink (fixed
  by issue 288, above). Another hero shows only the last Word they wrote, in Night.
- **Blasts and chains carry no skill,** so `falls` matches the caster, the element and a time window. Chains use PR B's
  mark of the last cast; The Red Pen's is held for its 8 s, because its basics would otherwise replace it.
- **Hawk's Eye's marks and a lowered Steady line are drawn** (left out in PR D): crits are on Damage events, and the
  client knows its own key passive and worn aspects. **The Tandem flash is not:** it would need a ninth event flag.
- **The design's cells that disagreed with the content were changed,** three of them forks on the wrong letter.

## Impact feedback: telegraphs are drawn, hit-stop is visual only (2026-12-01)

Issue 209, PR B ([skill-effects.md §4](content/skill-effects.md)). No sim, wire or render contract change.

- **Telegraphs are now drawn** on the ground (until now they only made a sound). Every Telegraph event is drawn,
  plain monster swings too: the countdown is true for them as well. Elites use mustard hatching, everyone else red.
  If swings prove to be noise, the filter belongs in `zone-impact.ts`.
- **Hit-stop is visual only.** It holds effects, figure animation and damage numbers. It never touches the sim clock,
  prediction, input or the camera. The telegraph countdown is an effect, so a pause (at most 120 ms) delays its
  resolve shock by as much; the server's hit does not move.
- **"Screen shake and hit pause"** (`impactMotion`) turns both off. It starts off on a device that asks for reduced
  motion and has no saved choice.
- **A lane's direction is not on the wire.** The design read the event's `other` as an angle; it is the target's slot.
  The client turns the lane with the monster's drawn yaw. Its width is a fixed 1 m to each side; matching each
  special's hit width is left for later. The doc comments on the Telegraph event in the sim and netcode still say
  "angle"; this change leaves Rust alone.
## Strider and Tamer recipes: strokes round companions and sprung traps (2026-12-01)

Issue 209, PR D ([skill-effects.md](content/skill-effects.md) §3.5, §3.6, §5). Client only.

- **The strokes round each companion ride on SkillCast, not PetOrder.** PetOrder reaches only its owner, the HUD's pet
  buttons send it too, and rally skills never do. The client draws round the companions it sees, whose owner their
  EntityInfo names (`pet-sightings.ts`), at most three. A companion whose info has not come yet gets none.
- **A sprung trap is matched by place.** A Blast event names no skill: one within 0.5 m of where the caster's trap cast
  laid a trap draws the spring and ends that trap's loop. Brood Burst is found the same way, from the PetFell before it.
- **What the client is not told is left out:** Tandem strikes (a plain Damage event), Hawk's Eye's marking crits, a
  Steady threshold lowered by a node (the resource effect uses 80 %), and Longdraw's full hit delay (630 ms is the most
  a SkillCast carries; its shot is drawn 200 ms later).
- **The design's cells that disagreed with the sim were changed,** and §3.5 and §3.6 list each one.

## Warden and Emberwright recipes: held marks, pulses and distance (2026-12-01)

Issue 209, PR C ([skill-effects.md](content/skill-effects.md) §3, §5, §6.3). Client only.

- **A held mark ends at the next cast that holds marks, not at any next cast.** Every basic attack is a cast, so the
  design's rule as written removed a banner or a channel's ring almost at once. It also ends after a fixed time from the
  content's base duration. The client is not told when a buff ends early (Rage spent on Whirl's Long Spin, a Barrier
  broken under Frost Ward's ring), so such a mark can outlast its skill.
- **Pulses have their own window.** The on-hit window closes at the next cast, and the hero keeps casting while a zone
  runs. A Damage event names no skill, so any hit by that hero in the time is marked. At most 4 foes a pulse.
- **The tables follow the content where they disagreed:** Cleave's forks were swapped, delayed blasts (Inkfall,
  Earthsplitter, Avalanche) now draw when the sim lands them, lengths follow the content, and cut skills (`gash`,
  `glaciate`, `blizzard`) have no row. Cells over the stroke budget lost a stroke or two.
- **Iron Hide draws no ring of its own:** the Barrier ring of the resource effect is the same ring, from the real
  Barrier. Other heroes' Barriers are not in the snapshot, so they show the hex only. "Full" Barrier is 25 % of max life.
- **Camera shake values are in the recipes only.** Triggering them belongs to impact feedback (PR B).

## Windows D3D11: the one loop for large figures only, a sprite cache of 1024, and a Graphics Auto that settles then holds (#170, #133, 2026-12-01)

Issue 170 (takes over 133). Measured on the geekom (Radeon 780M, ANGLE D3D11) with `pnpm perf:bench`, its new GPU ms
per pass (`PERF_PASSES=1`) and `pnpm e2e render-perf`; numbers in [performance.md](performance.md) "Windows (geekom):
boss, crowd and Graphics Auto".

- **The entity pass is the cost in fights, not the world pass or fx.** At High in the boss fight the world pass is
  9–10 ms and steady, fx 0.1–0.3 ms; the entity pass grows with the figures drawn. So fx were not the lever (the cap
  below is a guard), and Auto lowering the world scale could not help a frame the figures fill.
- **`ENT_ONE_LOOP` only for a large figure** (`passes/entities.js` `ONE_LOOP_GLSL`, 6000 characters of GLSL: the humanoid
  and the story's two). It was for FXC's compile time, which only those three needed (9 s each before, 1.6–2.7 s with
  it); every creature is under 5 KB and compiles in about a second either way, while the one loop made them 25–40 %
  dearer on the GPU. Measured: the entity pass in the boss fights −25 to −35 %. The cost is a creature's cold warm-up,
  0.1–0.5 s more each (the longest 1.1 s, no context loss); a cold first visit warms the start zone's few. Option 3 of
  #133 (lower High on D3D11) was not needed: High holds 60 in the boss fight at the geekom's pixel ratio 1.
- **The sprite cache holds 1024 figures** (was 512): past it every figure is marched live each frame, and a crowd of
  500–700 figures took the entity pass from about 5 to 18–22 ms. The arrays are made once.
- **Graphics Auto settles, then holds** (`renderer.js` `adapt`, `settle`; client.md "Graphics Auto"). After it is
  chosen and at each zone load it moves the world pass's internal scale for up to 8 s to keep the GPU near 65 % of a
  60 Hz frame (50 % on battery), with hysteresis (down over 120 %, up under 80 % twice in a row, never back to a scale
  it stepped down from), and a step down that takes under 1.5 % off the frame is undone (the figures fill it). Then it
  holds through play; what play asks is done at a menu, the map, Settings or the window put aside. The canvas' pixel
  ratio changes only at those points (a canvas resize may hitch on D3D11). Frames dropped for about 3 s (GPU over 105 % of
  a frame) still step the world scale down by 0.1, until a step takes under 1.5 % off: a crowd that grows after the
  settle would otherwise hold Auto under 60 (first set at 130 %: 55 fps against base's 60 in the creature crowd; at 105 % 56.3, still 3.5 fps under base, because
  a held step judged not to pay under a still-growing crowd sets the floor; performance.md).
- **Start and top by GPU** (the renderer string): 0.8 to 1.2 on a desktop GPU (was 1.5), 0.7 to 1.0 on an integrated
  one (Intel, an AMD APU, Apple, a phone's), 0.8 at most on battery (`navigator.getBattery`, Chrome and Edge).
- **Without a GPU timer** (ANGLE Metal: the Mac) Auto used to climb by the frame time until frames came late, the GPU
  flat out. Now, while it settles, it times one whole frame in 20 between two one-pixel reads (the pass timer's fence,
  right on Metal), and holds after. It costs a stalled frame every third of a second during the 8 s after a zone load.
  Tested on the geekom with the timer turned off (`__debug.gpuTimer(false)`, `PERF_NO_GPU_TIMER=1`); **not measured
  on a Mac**.
- **Thin particles are capped at 240** a frame (`pencil-fx.ts` `THIN_MAX`), by seed, before the Graphics density.
- **The perf bench's boss fight piled up foes.** Its top-up counted the inkblots by archetype, which is `puffcap`, so it
  spawned 4 more every 2 s: 250 to 670 figures by each run's end, in every run since the bench was made. It now
  counts by the monster's key. The runs before this are a creature-crowd stress, not the boss fight they name.
  Each scene also starts with the hero's drops cleared (`clearDrops`, a debug-kit op), and the bench records Auto's
  scale steps and resizes inside each window and, with `PERF_PASSES=1`, the GPU ms per pass.

## Cyborg kit: Compute, the free mastery skill and the forks (2026-12-01)

Issue 265 ([classes.md §6](content/classes.md)). `TREE_VERSION` is 6, so every older character that spent a point gets
its points back once, free, the other classes too (the rule is one number for all trees). Only the debug kit can make a
Cyborg today. A maxed tree takes the first fork of each skill, so the sim's default Cyborg now holds the A column (Rollback
among them). `CONTENT_FORMAT_VERSION`, the zone wire and the render contract do not change: `mirage`, `rollback` and the
statuses `overclocked`, `liquidcooled` and `miraged` are data. **Deploy server and web at the same commit.** No
coefficient of an existing skill changed (that is #201); the Cyborg stays overpowered on purpose.

- **The four mastery skills now cost 80 Compute** (Drone Swarm, Overclock, Singularity, Regularize). They cost nothing
  before, so "at full Compute the next mastery skill costs nothing" could never matter. 80 is one second of regen, a
  first value. A free cast leaves the pool full, so a second mastery skill cast right then is free too. The rule is
  part of the class's `throttle` rule: no other class has it. The `class_dps` table does not move.
- **Overclock has its own status, `overclocked`** (crit chance). It used `hawkeye`, which the Strider kit turned into
  crit damage plus a Mark on crit, so Overclock no longer did what its text says.
- **Packet Filter** uses the barrier's `reflect` (half of what it soaks, back to the striker). It covers every monster
  blow the wall soaks, projectiles among them, rather than turning projectiles around. A player's hit never comes back.
- **Burn-In** leaves the ring where the wall was raised for 4 s (`zoneDur`, `zoneCoef` 0.2 twice a second, Burn). It
  does not follow the Cyborg.
- **Mirage** moves only a monster's basic attack: it strikes the nearest other monster in its reach, or nothing when
  none is there. Skills and telegraphs still go where they were aimed. The blow counts as the Cyborg's. Players are
  never turned.
- **Rollback** dashes in a straight line to where the Cyborg stood 3 s before (a per-avatar ring of 64 ticks, sized
  with the world; walls stop it like any dash). Less than 0.5 m from there, or with no record that old (just arrived,
  just revived), it dashes ahead as aimed. Skill dashes are not predicted by the client, so the wire is the same.
- **Liquid Cooling** is a status for Overclock's 10 s. **Gradient Clip** refunds 30 Compute on a kill by Backprop's
  hit or burst.

## Tamer kit: Rapport, the Pointed foe and commands (2026-12-01)

Issue 263 ([classes.md §7 and §11](content/classes.md)). Whipcrack, Pounce and Bound are new. `TREE_VERSION` is 5, one
past the Strider's, so every older character that spent a point gets its points back once, free.
`CONTENT_FORMAT_VERSION` stays 34: the new params, stats and statuses (`pointed`, `blinded`, `boldstrokes`) are data,
and Overflowing uses the base's `escort`. The zone wire and the render contract do not change. **Deploy server and web
at the same commit.**

Numbers the design leaves out are first values; only the `class_dps` table and the sim tests measured them.

**Rapport and Call and Answer.**

- **A new Tamer starts at 50 Rapport** from its starter save (`start_resource`), not from a content field, so the
  format does not move. A level-up or a revive fills the pool as before.
- **One Pointed foe an owner:** the first foe a Lash strikes. A new one takes the status off the old one, unless
  another Tamer has put its own on it since. Companions and sketch soldiers leave their target for it while they may
  fight (attack or guard order, inside that order's reach), hit it 20% harder and earn 1 more Rapport, inside the same
  0.2 s gate. Cleave and pierce shares come off the hit before the 20%. The story companion takes no part.

**Commands.**

- **Sic** loses its Vulnerable and the old mend fork. Frenzy adds 20% attack speed for each companion out when cast.
  Its attack speed and Hamstring's slow are kept apart from the damage boost, so Bold Strokes does not stretch them.
- **Pounce** reuses the attack order (`order` 2). It is refused with no foe in range or nothing to leap (sketch
  soldiers count). A foe that falls during the cast takes nothing, and the Rapport stays spent. The Mastiff's 1 s Stun
  (`pounceStun`) is the design's knockdown. Leap With Them is a 0.35 s leap, untouchable, that lands no blow.
- **Bold Strokes** spends all the Rapport for 1% more companion damage a point (Heavy Line: 4 s longer). Shared
  Strokes gives the Tamer half of it as a status.
- **Bound** uses the `lunge` animation (there is no leap one in content). Companions land beside the caster and keep
  their threat, unlike Heel's recall.

**Companions and key passives.**

- **Sketches cost no Rapport.** Their old cost enhancements are now 15% more for that kind (`petMore`; the moth's
  mends too). A kind's forks are params on its `summon` skill, read for every companion of the kind.
- **Night Moth** blinds only monsters' basic blows (on a hero or a companion); skills and telegraphs still land.
- **Heavy Ink** Taunts again with every bite.
- **Crowded Margin** revives and heals 50% without a fork. Overflowing draws a **guest** Quill Finch: a soldier slot,
  outside the roster's cap, shaped by the Finch's forks and the pack's boosts, gone when the time is up. The content
  validator now lets a `rally` skill name such an `escort`.
- **Pack Leader** (`commandThrift`) takes 25% off every Rapport cost, Whipcrack's too, for each roster companion out,
  90% at most. The server prices the cast; the bar still dims a slot by the full cost.
- **Great Beast** (`soloPoint`): a lone companion's hits Point their foe for 3 s.
- **Bonded Hand** is Tandem only: your hit and a companion's on one foe within 0.6 s add a blow of 50% weapon damage.
  It fires no trigger and has no other cooldown; each pair of hits is spent once.
- **Tamer aspects** stay the four of #203 (`kennelbite`, `fletchwing`, `broodburst`, `mothlight`); the design's names
  for them (Mauling, Barbed, Brood, Dust Wings) are not new items.
- **Companion slots** stay 2, and 3 with Full Page or Pack Leader.

## Strider kit: Breath, Steady and the Mark (2026-12-01)

Issue 262 ([classes.md §5 and §11](content/classes.md)). Flurry (`flurry`) merges into Shadow Fang's first fork, the
Ambusher key passive into Night Walker, Longdraw is new. `TREE_VERSION` is 4, one past the Glossator's, so every older
character that spent a point gets its points back once, free. `CONTENT_FORMAT_VERSION` stays 34: the new params and
stats are data, and the kit uses the base's `root`, a status's `effects` and the held-status `killRefill`. The zone
wire and the render contract do not change. The status `poised` (only the old Tumble fork used it) is gone.
**Deploy server and web at the same commit.**

Numbers the design leaves out are first values; only the `class_dps` table and the sim tests measured them.

**The Mark** (`systems/quarry.rs`).

- **One quarry.** A new Hunter's Mark lifts every mark the caster laid, Pack Hunt's group included. Snare Trap and
  Hawk's Eye **add** marks and lift none: with one mark only, Noose Line's three catches and "every crit Marks" would
  each keep just the last.
- **The jump** needs Hunter's Mark learned (it holds `markJump`); then any mark the Strider laid jumps when its holder
  dies, whoever killed it, to the nearest foe within 10 paces that has none of the Strider's marks. It keeps its
  strength and the time it had left. As before, a Marked foe takes more from every hero.
- **Tumble's move** (#267's leftover). The faced foe is the cast's target within 14 paces, else the nearest within 60°
  of the roll. The mark with the most time left moves there; the others stay. With no mark out, none is made.

**Skills.**

- **Snare Trap** (#267's leftover) catches one foe, the nearest of those that spring it, and no longer hits its whole
  circle, so a trap no longer hits players. It Roots for 2 s (the base's `rooted`) in place of a 2.5 s Stun: the
  snared foe can still strike what it reaches. Its Mark is 30% for 8 s, whatever Hunter's Mark's forks say. Noose
  Line lays 3 snares 2.4 paces apart across the aim. The cooldown fork is gone.
- **Caltrops** now drop at the caster's feet, and Scatter throws them to the aim, 8 paces at most (the range was 7). The
  design's fork is "thrown 8 m away", which only changes the play if the base is not thrown. Their Vulnerable lasts
  0.8 s and each tick renews it.
- **Longdraw** has no hold input: "hold" is a long wind-up (1.1 s before attack speed, the arrow leaves at 80%). First
  values: coefficient 2.4, cooldown 8 s (6 enhanced), 20 Breath at least, about 19 paces. "Crits if Steady" is a sure
  crit, read when the cast starts. Pinning Roots for 2 s.
- **Doubleback and Doubling Back** loose the free Quick Shot as the roll ends, with Quick Shot's own build (Split
  looses two) and what Steady gives. It costs and gives no Breath, fires no cast triggers and leaves the piercing next
  shot for the next real one. The fork reaches 12 paces; the aspect shoots up to 16 foes within 6.
- **Reel In** drags only a foe that can be moved and that no wall hides, and lands the blow where the caster stands,
  with no untouchable moment since nobody flies. A boss, a guard or an empty hook is a leap as before.
- **Venom Burst** pays out only the Poison, and only of a foe somebody Marked. Spatter's three flasks land together,
  so each pays out the Poison the one before it laid. The base pool no longer slows; that is Lingering's.
- **Burst Pod** now needs a Poisoned foe, so it bursts wider and harder (1.8 paces, 60%; it was 1.2 and 30% on every
  hit).
- **Fire Arrows** converts and keeps its Burn. A `zone` now takes the cast's element, not the skill's.
- **Shadow Fang's Flurry** is 6 hits at half the coefficient with the 40% Bleed. The Breath-on-kill fork is gone. Fang
  of Night's text now says Stunned or Frozen: the sim never counted Slowed.
- **Long Night** adds 2 s to each of the four: Stun, Vulnerable, the untouchable moment and haste.
- **Hawk's Eye** loses its +35% crit chance. It holds Steady for its own length. Its crit Mark (30%, 8 s) is the
  status's `effects`, so only a hit that runs triggers lays it (not an `explode` burst, and no hit on a player).
  Second Breath gives 25 per kill.

**Key passives and aspects.**

- **Precision** loses the 20% against Vulnerable and the 5% crit. Its 40% multiplies the crit damage of every cast made
  while Steady, for as long as what the cast leaves behind lasts. Hits on players do not get it.
- **Fletcher's Patience** lowers the Steady line by 20 points, capped there so two copies do not stack. With Precision
  the lower line wins (60). The three new aspects roll no range.
- **Venomous** loses its poison on every hit and its Breath on kill (the redesign lists neither). A spread copies
  length, strength and every stack to 3 foes within 5 paces. A foe that already has the status keeps the stronger of
  the two, never the sum, so a pack passing Poison round does not grow it (Bloodrage's Bleed already worked this way).
- **Night Walker** takes Ambusher's 3 stacks on Tumble and Smoke Pouch.
- **Quarry's End** pays back what a Longdraw consumed when that Longdraw's own arrow kills a foe the caster Marked,
  once per cast.
- **The client's effect and icon** for a fork are the skill's own (a fork's own drawing is #209).
- **A base test was stale:** `rpg.rs` still counted 98 Glossator tree nodes after #264; it counts 86.

## Skill effects: casts carry their fork and hit delay; later phases wait in a ring (2026-12-01)

Issue 209 PR A ([skill-effects.md](content/skill-effects.md)).

- **No wire change.** `SkillCast` uses its free flag byte: the fork in bits 0 and 1, the hit delay in steps of 10 ms
  (at most 630 ms) above them. The event layout, the protocol version and the wire fingerprint stay. An older client
  ignores the byte; a newer one beside an older server reads no fork and no delay.
- **The schedule is its own file.** The pending-stamp ring and the on-hit windows are `pencil/skill-schedule.ts`,
  owned by `PencilFx`, not part of `pencil-fx.ts`. A new ground empties it.
- **On-hit windows open 100 ms early**, because the cast and its damage come in separate messages. A caster's next
  cast closes the earlier window.
- **Held stamps and the distance and crowd rules are in PR C**, with the first recipes that need them. The design's
  build plan named neither in a PR.
- **`dashring` and `dots` stay two shapes** although the cold compile of the effect shader grew 24 % on Metal, past
  the design's 15 %: folding them cannot save that much ([performance](performance.md#skill-effect-shapes-issue-209-pr-a-2026-12-01)).
  The Windows compile is still to be measured.

## Glossator kit: written Words (2026-12-01)

Issue 264 ([classes.md §8 and §11](content/classes.md)). `CONTENT_FORMAT_VERSION` 34, one past the base: the content
gained the `inscribe` behaviour, the `cast` trigger action, `near` on `sketch` and a status's `effects`. The zone wire
and the render contract (4) are the base's. `TREE_VERSION` 3: five skills are cut here (§8 lists six; #267 already
took Skip to the Margin out for Transpose), so every character that spent anything gets the free respec. Deploy server and web at the same commit.

**Words.**

- A written Word is the cast that wrote it, waiting. It goes off with the writer's numbers as they were when written;
  Read Aloud adds its own: the spent ink, its rank (`coefRead`, since it has no `coef` that a rank could raise), Run-on
  and Scholiast. Read Aloud is refused with nothing written, and costs and cools down nothing then. Its cooldown of 3 s
  and the damage numbers are first values.
- Footnote's Word of Binding shares the three-Word limit with Write a Word: past it, the writer's oldest goes. Ibid.
  writes two on a ring of 1.6.
- Only Living Word and Footnote go off underfoot. Dog-Ear's Word of Night is written halfway along the dash and waits
  to be read. Turn the Page's `generate` is gone: its `fill` already wrote that ink.
- **A finisher's Blot** is decided by the ink held when it is cast, as is Overwrite's second Strikethrough. The Blot
  lands 0.25 s after what it was written under. The First Draft spends no ink and leaves none.

**Other rules.**

- **The Red Pen** is a buff whose status carries a `cast` trigger: every basic casts Redline free, with no cost,
  cooldown or cast triggers, aimed where the basic was. A status that casts for free cannot be cast for free.
- **Pentimento** draws its soldier the tick after the kill, since a soldier's own blow can be the kill and nothing is
  drawn while the companions move. It counts as an aspect's soldier, so it shares that cap of two with Rough Sketch,
  and gives way to a drafted one when the pool is full.
- **Smudged** raises the burst of the three draft skills, so it adds to Rough Edges. Soldiers that Pentimento or Rough
  Sketch draw do not burst.
- **Where §8 names no enhancement** (new and reshaped skills): Write a Word's Words deal 20% more, Footnote's cooldown is
  2 s shorter, Read Aloud's ink counts 25% more per point, Palimpsest's cooldown is 12 s shorter, The Red Pen's 14 s.
- The validator takes a `cast` action only on `on: cast`, and a `sketch` with `near` only on `on: kill`.

**Not built.** Words are not sent to the client, like traps: a player sees the cast and the Word going off, but no
letters on the ground (§11 row 19, issue 209) and no count on the hero plate (row 18, issue 208).

**`class_dps`** writes three Words before it reads them. The Glossator now sits near the median at 30 / 60 / 99
([balance.md](content/balance.md)); its old pack lead came from Whiteout, which §8 cuts.

## Emberwright kit (2026-12-01)

Issue 261 ([classes.md §4 and §11](content/classes.md)). The Heat rules were on the base (#205, #204); this is the
skill rows, forks, the new Vent, key passives and aspects. Rime Lance (`glaciate`) and Blizzard are cut, so
`TREE_VERSION` is 2: every older character that spent a point gets its skill points back once, free.
**Deploy server and web at the same commit.**

**Shapes.** `CONTENT_FORMAT_VERSION` 33, one past the wave's 32: the `Effect::Element` variant (§2.2, Frost Vent) and
`When::ResourceFull`. The zone wire and the render contract do not change. The status `overflow` (only the old
Overflow key used it) is gone.

- **While Overheated is `when: resource_full`.** An overflow holds the fill at its max and a vent ends it, so
  Conflagration's fire bonus and Updraft are plain stat effects under that condition, with no new status.
- **Updraft** hastes whenever the hero is Overheated, however it got there, once the fork is learned: +30% move speed,
  +15% attack speed.
- **Conflagration**'s 25% is on top of Overheat's 30% (1.3 × 1.25), not in place of it. Its 6 s is `overflowSeconds` 2
  over the class's 4; Firestorm's own Overheat keeps the storm's length.
- **Living Storm** keeps the class's 0.15% a point and adds 0.2%. The 20% storm damage and 8% crit are gone. Its vent
  is a real vent, so a storm crit during Overheat ends it: that is the build's "never Overheat", not a guarantee.
- **Overflow (key):** "at 100" is a full bar, so Deep Well moves it. It vents 50 and the nova does 2× weapon in 4 m.
  Firestorm no longer makes this build Overheat, and Kiln-Heart does nothing on it.
- **Permafrost** counts what one cast vented or consumed. Rime's beam vents over its ticks, 30 at most, so it never
  reaches 40.
- **Flame Wreath lost its Barrier.** The row lists knockback, Heat and no self-burn; Frost Ward is the class's Barrier
  (#201).
- **Rime** (Ice Lance A) is the 9 m beam: four strikes of 0.55, each venting a quarter of the 30 and 1.5% harder for
  each point vented so far, so with a full 30 the strikes get 11.25%, 22.5%, 33.75% and 45% where the lance adds 45% at once. As every beam
  does, it hits monsters only, never players. The client draws one frost streak for both forks.
- **Kindle and Shatter** read the foe before the blow, so a cinder's own Burn does not set off its burst. Like Ember
  Bolt's, the burst does not hit the struck foe again.
- **Vent** is a 1.5 nova on an 8 s cooldown with no minimum Heat; the enhancement takes 2 s off (a wider radius would
  do nothing for Chimney). Frost Vent's Freeze lasts 2 s. Chimney is a line 6 m long and 1.2 m to each side, at the
  nova's coefficient, marked by blasts along it. Vent spends the Heat before it lands, so one cast during Overheat
  ends it and does not get its fire bonus.
- **Call the Storm** spreads its bolts over the nearest 16 foes within 8 m, in turn. A bolt follows its foe until it
  lands, so it cannot be walked out of; with no foe it falls at random as before. Monsters only are aimed at (a player
  near a bolt is still hit). Since every bolt now lands, the coefficient went from 1.8 to 0.8
  ([balance.md](content/balance.md)). The +1 per 20 Heat reads the Heat held at the cast and spends none. Static
  Charge's 4 Heat a bolt is a vent: it ends an Overheat.
- **Glaze** returns 60% of what the Barrier soaks from a monster's direct blow as frost, with 0.3 Chill. **Cold Snap**
  gets no Barrier from vented Heat. **Glacial Shell** is 8% of life for each foe left Frozen, 5 at most, for 6 s.
  **Eye of the Storm** is 40% more within 2.5 m of the storm's centre.
- **Aspects.** Kiln-Heart (2×) and Quenching (3 lances, from 30 Heat) roll no range. Quenching's lances each keep the
  full damage. Glacier's Heart keeps its id, so worn ones now keep Frost Ward's Barrier: it is set to an hour, and
  a Barrier raised over it by anything else lasts as long. Death or a new zone ends it.
- **The client's effect and icon** for a fork are the skill's own (a fork's own drawing is #209). Element conversion
  shows in the damage numbers, not in the cast effect.

## Warden kit and the one-time free respec (2026-12-01)

Issue 260 ([classes.md §3 and §11](content/classes.md)). `CONTENT_FORMAT_VERSION` 32, the zone wire (…0019) and the
render contract (4) stay at the base's numbers: no table, field, event or message layout changed. The new
`TriggerAction::Spread` is a variant appended to a closed enum, the new stats and params are data. Deploy server and
web at the same commit.

**Free respec** (§11 row 6).

- **In the journey JSON.** The character state is columns, not one JSON blob, so `tree_version` (and
  `tree_refunded`, the reason line) live in `journey`, serde-defaulted: no SQL migration.
- **One number, in code.** `TREE_VERSION` is a constant in `rb_game_ticket::mmo`, which the API (new characters) and
  the game node (loads) both read. It covers every class: raising it refunds each older character that spent
  anything, also in a class whose kit did not change (the Cyborg's maxed tree too). The wave's kits ship in one
  deploy, so a number per class would buy nothing. Later kit PRs only raise it.
- **Only when there is something to give back.** A saved tree of just the starting skills at rank 1 gets no refund
  and no line. The saved keys are read, so ranks in a cut skill (Gash) count. Attributes and mastery are untouched,
  and no gold moves.
- **The line stays until a skill is learned**, in the skill panel, with a toast once a session. It travels in a spare
  bit of `OwnerGear`'s meditation byte.

**Warden.** Numbers the design leaves out are first values; only the `class_dps` table measured them.

- **Whirl** deals 0.6 a turn every 0.4 s and drains 7 (at least 7 to cast). **No basic attack while it spins:**
  basics give more Resolve than the spin drains, so an auto-attack would keep Long Spin up forever. Other skills can
  be cast; casting Whirl again replaces the spin. What it drains counts as spent for Hold the Line. A Barrier does not
  stack, so each turn raises it to what the channel has taken in all, as one cast of that size would. Long Spin is
  data (`duration` 30, longer than any Resolve lasts).
- **Hearth's Wrath** names its skills instead of the `core` tag: `consume` on Whirl would empty it before the first
  turn. A pool skill with `consume` now counts its `cost` in `perUnit` ("for each point spent"). Whirl under Wrath
  spins until empty and grows 1% for each point drained.
- **`consumeDot`** (Red Harvest) lands what is left of Bleed and of Poison before the blow, whoever laid them, so
  Reaping's own new Bleed stays. The caster gets the kill, and its kill triggers fire.
- **Bloodrage** spreads on any kill credited to the Warden, its own Bleed's ticks included: a copy at full length to
  the 3 foes nearest within 5 paces. The `bloodrage` status stays in the data but nothing grants it.
- **Unbroken** is two stats under `when: barrier`: `holdDecay` and `tauntedLess`. "Taunted foes" is a monster under
  any Taunt, and only its hits on the Warden are cut. The old 15% less damage at high Resolve is gone.
- **Last Stand** loses its +50% damage and −30% damage taken. "What it held" is the damage past 1 life, after the
  Barrier; half comes back as a heal (healing bonuses apply). A duel still ends at 1 life. In open PvP and the arena
  the floor holds, which is not balance-tested.
- **Earthsplitter** breaks the Barrier when it is cast, not when it lands, and the bonus is not stepped (35% broken is
  +175%). Hearthstone keeps the Barrier and still gives the bonus.
- **Leap's `pull`** is a reach: foes within 5 paces are dragged to 1 pace from the landing (bosses and what cannot be
  knocked back stay). Its old knockback is gone. A zone's own `pull` is now the only one that drags each tick, so the
  Earthwake aspect's fire does not.
- **Rebuke** counts every foe within 8 paces that the Warden holds Taunted (by any skill), at most five.
- **Flare** replaced its 3 s cooldown with a condition: the foe was Burning before the stroke. The burst includes it.
- **Hearth Ward** needs the brand to be burning: 6% Barrier for 4 s.
- **Rallying Cry** gives the new `warcry` status in place of Rallied (which Ironbound and Gall's Nib still give).
  Hearth Song heals 10%, War Drum gives 20% attack speed (`wardrum`).
- **Full Circle** no longer costs 10% damage: the design lists only the arc.
- **Aspects** Rebounding (3 paces) and Hearthstone (10 s) roll no range. Unending Whirl keeps its id, so worn ones
  now halve the drain.
- **`class_dps`** starts a channel only with Resolve for its whole length and does not restart a running one.
  Without that the priority list recast Whirl every swing (557 DPS at 30).

## Phone HUD: pets side by side, bare chat preview, equal target buttons (2026-12-01)

Issue #258. CSS only; the desktop HUD is unchanged.

- **Target frame.** The "⋯" sat in the name's row and a long name pushed it under the ✕. Both are now the same
  square (44 px, 36 px on the narrow upright plate), side by side outside the text's space.
- **Pet strip.** Four orders no longer fit beside a life bar in the compact frame. They have a full row of their own,
  and companions share the row above as columns, so three are as tall as one. With several out, the bond level is
  hidden on the phone (a fallen one's countdown replaces its name). At 300 px tall or less the buttons are 24 px,
  under the 36 px used in sheets: at 286 px about 46 px are left between the party pill and the stick.
- **Chat preview.** No plate, replacing the "persistent plate" choice below: the lines stay as long as before, as
  text with a paper halo. Its width now ends before the tonics, which it overlapped beside a party or pet frame at
  667 × 375 and 568 × 320.
- **Talk prompt.** The one-line vendored button let a long name run out of it on those two sizes; it now wraps, in
  15 px print up to 700 px wide, keeping its 44 px height so nothing above it moves.

## Sketch soldiers are a second block of the companion pool (2026-12-01)

Issue 189 ([classes.md §2.2 and §8](content/classes.md)). The Glossator's drafts reuse the Tamer's companion runtime.

- **One pool, two blocks.** `pets.rs` keeps one list: 3 roster slots per avatar, then 11 sketch slots per avatar. So
  targeting, threat, PvP, hazards, the wire and the view treat a soldier as a companion with no new path. A soldier
  has no roster entry, bond, resummon timer, town trip or save: `PetSave` walks the roster only, so a zone change,
  a leave or the owner's fall removes it. The Tamer's own bonuses that need a roster (lone companion, Sic and Redraw
  boosts, perks, bonds) do not reach it; `petDamage`, `petLife` and `petHaste` do.
- **11 slots** = the caps (3 swordsmen, 2 archers) plus The First Draft's 6 outside them. A second ultimate while the
  first still stands redraws the one nearest its fade. The aspect's weak soldiers take free slots only, and give way
  to a skill's: with all 11 full it draws none.
- **Wire and render size.** The companion id block is 14 per avatar (ids 2240..4032, still within 12 bits; a
  compile-time assert holds it): `ZONE_INSTANCE_CAP` 4032 and `CONTENT_FORMAT_VERSION` 32.
  `ZONE_WIRE_FINGERPRINT` (…0019) and `RENDER_CONTRACT_VERSION` (4) are not bumped again: the wave ships in one
  deploy. Deploy is server + web.
- **Wet Ink, with #205's spend parameters.** Draft: Swordsman and Draft: Archer have `consume` 30 and `minUnit` 30:
  each spends 30 ink and cannot be cast under 30, with no new code. The First Draft costs no ink (the design names
  none) and has a 60 s cooldown, like the other fill-class heavy skills. Soldier hits go through the companion hit
  path, so they run `on_pet_hit` for a class that has it (a Tamer with Rough Sketch).
- **`weapon_share` 0.4.** The minion weapon share (#202) was tuned for at most 3 companions; a Glossator can field
  11, so each soldier takes 0.4 of it. These numbers are not measured against the class DPS bands.
- **Rough Sketch** (any class): a kill by the owner's own hit has a 25 % chance (1 s inner cooldown) to call a draft
  swordsman at 30–50 % strength for 8 s, up to 2 (classes.md says 40 %: that is the middle roll). Soldiers' kills do
  not fire it, so it cannot feed itself.
- **Forks**: all six of the table are built, as summon parameters. Not built, since they are not part of #189:
  Draftsmanship, the Smudged aspect and Pentimento.
- **Transpose (#204) takes soldiers.** `swap_partner` walks the caster's sketch slots when `with` is 1 or more, so
  Transpose (`with` 2) swaps with a soldier or a monster, the one nearest the pointed spot, and Reorder makes a
  swapped soldier Taunt. Scamper (`with` 0) keeps to the roster. The story companion is never a partner.
- **With the story companion (#190).** The pool is 3 roster and 11 sketch slots per avatar, then one story companion
  body per avatar. A fifteenth wire id per avatar would pass the 12-bit field (4160), so a story companion takes its
  avatar's first roster id (`pool_wire`). That id is free: the Tamer alone keeps a roster and gets no story
  companion, and a test holds it. The two slots share one generation count, so a reused avatar slot never repeats
  one. A second roster-keeper class that also gets a story companion would need another id. A summon or a recall walks
  the roster and sketch slots only, so it neither removes nor counts the story companion.

## Class rules, second half: swap and the Heat and Breath skill rules where classes.md leaves it open (2026-12-01)

Issue 204. Content format and the zone wire stay at the base's numbers (the wave ships in one deploy; no new event,
field or table shape beyond closed enum variants and one optional `CastBonus` field).

- **`swap` and walls.** "Never through walls" is an exact walk over the 1-unit collision cells of the straight line
  (`CollisionGrid::is_line_walkable`; a line through a cell corner needs both cells beside it), not the sampled sight
  line over heights. Trees and rocks are walls to the grid, so they block a swap too. Each end is pushed off a wall
  its new body would overlap.
- **Partner.** Of the allowed partners in `range` with a clear line, the one nearest the aimed point; a `swap` takes
  the pointed spot before the locked target. Players are never partners. A monster that cannot be knocked back (boss,
  guard, Stonehide, in a special) or is under the ground stays. With no partner nothing is cast, paid or cooled down.
  A swapped monster is angered. The story companion (#190) is never a partner: like summon, recall and revive, `swap`
  reads only the caster's three pet slots.
- **`with` 0 and 1 (companion, soldier)** read the same pool on #204's base. With the sketch soldiers (#189), `with` 0
  keeps to companions and 1 or more takes the soldier slots too.
- **"Foes near it are knocked"** (Scamper): near where the companion arrives, the spot the Tamer left. The knock does
  no damage and draws no threat (`coef` 0), so the companion can hold what Bait Taunts.
- **Twice Shy** needed charges, which did not exist. A skill with `charges` adds one cooldown to the timer per cast
  and may be cast while no more than `charges − 1` are owed. The client is told only the time to the next charge, so
  the wire is unchanged; the HUD shows no charge count.
- **Reorder** ("soldiers swap too, Taunt") is read as the design's synergy line does ("put the soldier where you stood,
  they Taunt"): the creature swapped with Taunts. The Glossator's creatures are
  the sketch soldiers (#189).
- **Transpose replaces Skip to the Margin** (`margin_leap` is cut, in its place in `skills.json`). Saved ranks of it
  are dropped on load and the points come back by themselves; a bar slot with it comes back empty. `tree_version` is
  still not built, so a later node whose cluster gate counted those points keeps its rank.
- **Gale Step is now fire** (it was storm): it leaves a fire line and vents Heat, and as storm it would have read Heat
  as crit. The line is laid whether or not there was Heat to vent. **Wildfire**'s second length lies behind the start,
  so the dash does not carry farther.
- **Cauterize** keeps the id `mend`. It heals nothing at 0 Heat. Frost Ward gives no Barrier at 0 Heat; Thick Rime
  still adds its flat 15 %.
- **Deep Freeze** adds 1 s per 25 Heat (continuously) to the 3.5 s it had; the design names no new base.
- **Overheated** is read when the cast starts: the Inkfall that reaches 100 falls once. A `vent` still ends an
  overflow early, Firestorm's included.
- **Steady** is read before the cast pays, and its crit is fixed to that cast, so an arrow fired Steady keeps it
  though the shot spent the Breath. "The next core projectile pierces" needs no counter: a core shot costs more than
  the 20 Breath above the line. It pierces one more foe. Tumble's "next shot" (any projectile) is the status `nocked`,
  held for Tumble's 2 s.
- **Forks:** Scamper's `invuln+` / `distance+` are now Bait and Twice Shy. Gale Step and Cauterize got their class
  forks (Wildfire / Tailwind, Searing / Banked). Other skills keep their forks.
- **Numbers** the design leaves out (ranges, radii, knock, Searing's hit, the fire line's size and damage, Tailwind's
  30 %) are first values, not balance-tested. The `class_dps` bands pass.
- **Left out:** the Vent, Longdraw and Footnote `inscribe` rules (new skills or `inscribe`); Call the Storm's strikes
  on foes and per Heat, Firestorm's Eye of the Storm, and the other Emberwright forks; the Heat key passives and
  aspects; Tumble moving the Mark to "the foe you face" (unclear which way a roll faces, and the single quarry is not
  built); Snare Trap marking the foe it catches (no potency or time given); Hawk's Eye "always Steady" (needs status
  triggers); Precision's and Fletcher's Patience's lower Steady line.

## Story companion: Corvin for every class but the Tamer, on the pet runtime in its own pool block (2026-12-01)

Issue 190 ([mmo.md §13.10](specs/mmo.md)).

- **The Tamer gets no story companion** (the alternative was that it takes a pet slot). A Tamer already has company
  and a pet gear target (#203); taking a slot would trade a build choice (and `petSlots` points) for a weaker body
  that pet stats do not scale. The Tamer is not offered the quest, and the sim also refuses it the companion
  whatever its flags say. The rule is the class, not "has a `summon` skill": sketch soldiers (#189) would otherwise
  take Corvin from the class that gets them.
- **Reuse by pool block, not by copy.** The body is a `Pet` with `kind` `0x100 + role`, so the AI, monster
  targeting, threat, specials, damage and entity replication work unchanged. It sits after all pet slots
  (`Pets::companion_slot`), so pet caps, rosters, orders and bonds never see it. The price was 128 more wire ids
  (since #189 it shares ids instead, see above):
  `ZONE_INSTANCE_CAP` 2 752, `RENDER_CONTRACT_VERSION` 4. Also `ZONE_WIRE_FINGERPRINT` …0019 and content format 31.
- **No player fights.** He steps back in duels and arenas and never targets or is hit by a player, so PvP balance
  does not change. He does count in solo rifts and dungeons, ladder runs included, as a Tamer's pets do.
- **Gear is a flat bonus** by rarity, upgrade and item level, not the item's affixes: affixes are rolled for a hero
  and most would mean nothing on him.
- **Gear items are `items` rows (`place` 4)**, not JSON inside `characters.companion`, so uid ownership, dupe
  refusal and export or purge cover them with no new rule.
- **Deploy order:** run the migration first, then the API, worker and game nodes together with the web client. An old
  worker or API cannot read a save with `place: companion`.

## Skill UI: tree, bar and phone, with no wire or sim change (2026-12-01)

Issue #208. Everything is worked out in the web client from what the server already sends.

- **Tree.** The additions live in the node card and in one fold above the tree, not in a new header tab: the upright
  header stays two rows. The content compiler now writes each enhancement's and upgrade's effects
  (`story.SKILLS[].enhance` / `.upgrades`); `skill-change.ts` applies them in the build's order (set, add, multiply),
  then the rank. The other upgrade of the same skill is left out of the comparison, since only one can be held.
- **Build tags** are a hand-written table (`skill-builds.ts`) of the archetypes in `docs/content/classes.md`, with only
  the skills and key passives content has today. A new skill of an archetype is added there.
- **Previews** are one small SVG per behaviour, not a renderer and not a picture per skill.
- **Cooldown sweep.** The owner message names only the ready tick, so a cooldown's length is what is left when the tick
  is first seen to move later; for one already running it is at least the content's number. This replaces six
  hard-coded lengths.
- **Cost** is the cast's `cost`, or the least a fill's spender needs (`minUnit`, #205), the two things the server
  checks. It counts the learned enhancement and upgrade, not gear that changes a cost: near the limit the slot's "not
  enough" can differ from the server, which decides.
- **Quick swap** is the long press on a slot, using `SetBar`, which already swaps two slots.
- **Proc highlight** is a hook (`ZoneHandle.procSlot`, the slot's `proc` look). The server sends no event when an
  upgrade's trigger fires, and none was added here.

## Class resources: pool or fill, closed rules with data parameters (#205, 2026-12-01)

[classes.md §2.1](content/classes.md#21-resources-205) is built: `ResourceDef` has a `kind` (`pool` | `fill`) and a
list of `rules` (`CONTENT_FORMAT_VERSION` 31). The old `regen`, `on_hurt` and `decay` fields became the `regen`,
`on_hurt` and `decay` rules; the Warden's numbers and timing are unchanged.

- **Two decay clocks.** The Warden's decay counts the old `calm` (seconds since a hit, capped at 2 by a cast), so its
  Resolve still falls 4 s after a cast out of combat. Heat and Wet Ink "dry after N s without a cast", which `calm`
  cannot say, so `decay` takes `idle: cast`, and the avatar keeps `cast_t` (and `hurt_t` for `unhurt`, which a cast
  must not reset). Both are sim-only: not on the wire, not in saves.
- **Overflow holds the fill at the top** until it empties (no gain, no decay). The client reads "overflowing" as
  "fill at its max" and needs no new owner field; the status itself (`overheat`) is a normal buff with a `dmgFire`
  more mod. A `vent` or `consume` during it ends it early, so Vent can close an Overheat window as the design reads.
- **`consume` is spending, `vent` is not**: only `cost` and `consume` feed `on_spend`. A negative `cost` (an upgrade
  that lowers one below zero) now pays nothing instead of giving resource back.
- **Fill classes lost their `cost`, so their heavy skills got cooldowns** to stay inside the DPS gate (old cost / 10 s,
  then measured): Ember Bolt 3 s, Inkfall 5 s, Chain Lightning 3 s, Blizzard and Storm Ring 4 s, Blot 2.4 s, Redline
  2.6 s, Whiteout 3.2 s. Ice Lance and Glaciate need 10 Heat (`minUnit`), Strikethrough 20 ink: without it a free
  spender out-damaged everything. The coefficient pass of #201 can replace these.
- **Rapport keeps its start-full pool** (the design says it starts at 50; a start fraction is not worth a field yet)
  and the sketches keep their cost: their upgrades lower `cost`, which #206 reworks. Sic now costs 20.
- **`on_pet_hit` is a public hook** (`resource::pet_hit`): companion hits call it, and the sketch soldiers of #189
  should call it too.
- The Emberwright passive Conduit (resource regen) would do nothing on a fill: it now raises `resourceGen` (more Heat
  per fire cast). Its bar colour is the Heat orange.

## Ink flood: a sim schedule of its own table, announced by every room, ink on the character (2026-12-01)

Issue 196, mmo.md §14.11.

- **Its own table, the events' scheduler.** `ink_flood.json` uses the world events' `Schedule` and `minute_due`, run
  from the same once-a-second step. It is not an `events.json` row: an event needs a quest, an area per zone, a quest
  slot for every hero in it, scores and tiers, and a flood has none of these. Content format 30. `ZONE_WIRE_FINGERPRINT` …0018.
- **Every room announces it; nothing goes over `mmo:world`.** The schedule is a pure function of the clock and the
  content, so each zone room raises the warning to its own players. The audience is the one of `mmo:world`. A publish
  would need one publisher among the nodes and channels (a lock, or a job in the API) and could arrive twice or not at
  all. Cost: a player who joins within the 10 minutes is not told, and the line is not kept in the chat history.
- **A band is a chapter's level range** (10-25, 25-45, 45-70, 70-99), 8 to 16 zones each, rotated in order. Hearthmere
  never floods (safe). The four are 45 minutes apart, so at most one flood runs in the world at a time.
- **Density stays inside today's caps.** The ambient cap, pack sizes, spot packs and elite chance rise; the monster
  pool (768) and the spots' `channel_cap` (320) do not, so no new load check (the issue asked for one only above
  them). With many parties spread over a zone, `channel_cap` can already bind without a flood, and then the flood adds
  fewer monsters, not more load.
- **Ink is credited, not dropped.** A drop on the ground would need a new drop kind on the wire, the magnet and drop
  labels, and could be lost. Every hero with the kill's credit gets the full amount, so grouping costs nothing.
- **Each chest once per hero.** Without that a hero would farm beside one chest; with it a flood is at most 6 items
  (360 ink) and the hero crosses the zone for them. Mounts are not rolled: they are bought.
- **Ink is saved** in `journey` (the flood's start minute names it), so a relog or a zone change in a flood costs
  nothing, and it is worthless as soon as the flood ends.
- **The numbers** (1 / 6 / 30 ink, 60 a chest, the density) are first values; no play session has measured them.

## A co-op pack passes to a party member who stays (2026-12-01)

- **Bug:** a `party` quest spawn (Blot Nest's 20 inkblots and their elite) is made once per party, by the first
  member to enter the stage in the zone, and the others share it. It was owned by that member alone, so when they
  left the zone (town, another map, a disconnect) `quests::forget` despawned it for everyone: the members still in
  the Spill Basin stood at 0/20 with nothing to fight until they left and came back.
- **Fix:** `act::hand_over` gives the leaver's `party` spawns to a member of the same party still in the zone before
  `despawn_owned`; with nobody left they still go. Not a respawn rule, so no pack can be farmed twice.

## Every door dungeon fills: trash packs and a boss at the door zone's band (2026-12-01)

A crypt or cave entered through an ordinary door was empty: the spawner skips dungeons and `bosses::populate` only
filled keyed dungeons and lairs (P24 left "unkeyed dungeons as before"), so §14.2's "each ends in a boss" and
`ClearDungeon` could not happen there.

- **Which dungeons fill.** A new `ZoneConfig::delve`, set by the node for every `dg:` key, joins the keyed and lair
  cases in `populate`. Rifts (`rift::populate`), the jail, arenas and event instances never fill. This also stops a
  keystone or weekly rift, which runs key affixes, from getting a second fill and a boss on top of its own halls.
- **Level.** `ZoneConfig::delve_band` is the `band` of the content zone at the key's `(zx, zz)`, looked up by the
  node, so nothing new crosses the wire, the ticket or the save. Trash rolls inside the band, an elite leader and
  the boss stand at its top (as a den elite), and the tier's `level_floor` still applies; keyed dungeons, which
  spawned at level 1 under the floor, now take the band too. A zone without a band falls back to the players'
  highest level.
- **Story bosses.** No quest in `content/quests` spawns into a door dungeon today (door dungeons have no content
  zone, so zone quests do not run there). For later ones the rule is: the boss room stays empty when a live
  boss-rank monster is already in when the fill runs; the halls fill as usual.
- Not a wire or contract change; the server deploys alone.

## Monster rank in the world: its own pencil and a ground ring, no new program (2026-12-01)

Issue 246: bosses, elites and commons were drawn in one ink, and `rank` changed only the minimap blip
([client.md §10.3](specs/client.md)).

- **Colours:** a boss is madder crimson, an elite gold ochre. The PK name colours (orange, red, dark red), the party's
  blue and the vermilion hover and target mark keep their meaning, so a boss is not "red ink". PK colours are only on
  player plates and rank colours only on monsters. Players, NPCs and pets get nothing (`kind === 'monster'`); the sketch
  soldiers (#189, not built) get nothing unless they are sent as ranked monsters.
- **No new program, attribute or wire field:** the rank is added to the flags float of the figure's instance (4 per
  rank), and the entity shader branches on it; the rings are two more cases of the effect shader. So the figure warm-up
  (#168) covers it, a rank change re-marches the sprite cache's cell as a hover does, and a frame allocates nothing.
- **Hover does not replace a rank's ink** (half mix): in a fight the boss is usually the target.
- **The coloured name and health bar are the target frame's.** The online game has no overhead plate on monsters, and
  this adds none.
- **Not measured:** no perf bench or phone run. The added work is a rim mix on a ranked figure's hit pixels and at most
  32 ground quads. Before and after shots are taken on the base branch.

## Class rules, first half: what the parameters do where classes.md leaves it open (2026-12-01)

Issue 204. Eight rules are parameters of the existing behaviours (`content/skills.json`); content format 29 adds
`Cc::Taunt`.

- **Taunt** is the monster status `taunted`; its source is the taunter and the latest one wins. A taunted monster
  attacks that avatar (or the companion that taunted it) over its threat table, while they can be fought inside its
  leash. It also adds 1 threat. It works on bosses at full length.
- **Reflect** returns a share of what the barrier **soaks**, for direct monster hits only: not damage over time,
  not players, not guards. The last barrier cast that sets a `pct` decides whether the barrier reflects.
- **Rewind** restores the life really lost (not what a barrier soaked), from a 64-tick ring per avatar sized with
  the world. It takes the healing cut of the world tier but no other healing bonus, and empties the ring.
- **dropThreat** forgets the caster after the smoke's own hits, so kill credit stays but threat does not. A monster
  with nobody else on its threat table goes home once its stun ends, and heals there. This is intended: Smoke Pouch
  is an exit.
- **Shield Wall** gives 15 % barrier plus 5 % per foe it holds Taunted (at most 5). Hold Fast's "behind" is the half
  plane behind the way the caster faces.
- **Carry** moves what the dash struck along with it. Bosses, guards, Stonehide and a monster in a special stay,
  as with knockback.
- **Forks:** the shared `invuln+` / `distance+` forks are replaced on Charge, Iron Hide, Shield Wall, Stet and Heel,
  and on Smoke Pouch's second fork (Vanish). Turn the Page keeps its current two forks: its class forks (Dog-Ear,
  Page Turner) need `inscribe` and charges, which come in a later PR. Choking Smoke was already the class fork.
  Numbers are first values, not balance-tested.

## The skill tree says what the next point adds (2026-12-01)

The node detail showed a skill's base numbers and a passive's line only, so a player could not tell what a second or
third point buys.

- **A "with rank N" block** under the line of every node with more than one rank: each number now and after the point
  (`now → next`), or the numbers at the highest rank. A skill lists its rank-scaled params (`coef`, `zoneCoef`,
  `explodeCoef`: +10% of the base per rank above 1, `PASSIVE_RANK_STEP`); a passive lists its stat effects times the
  rank, from the new generated `story.PASSIVE_EFFECTS` (stat effects only, the kinds the build scales).
- **The skill's line reads at its rank**: `{coef}` in the description is the value at the current rank, not rank 1.
- **Tree ranks only.** Gear that adds ranks (`Effect::Ranks`) and param effects change the live numbers on the server
  but not this block; the block says so for skills. The client repeats the server's rule in `skill-rules.ts`
  (`RANK_STEP`, `rankScaled`, `paramsAtRank`), each naming its Rust source.

## The cellar steps: blots at 5–8, the barrow at 7–10, and a kill area as wide as the spot (2026-12-01)

Two content faults at Bậc Xuống Hầm (`cellar_steps`, Hearthmere), both found by building the zone in a test:

- **Level.** The training spot was 7–10 (planned as "opens at m1.10", which was never built: spots are shared, so they
  cannot open per player). It is always on and stands on Hask, so the two level-5 quests that send a player there
  (`m1_10_the_cellar`, `m2_01_blots` for the word scraps) met 5 packs, 21 blots at 7–10, aggro 8 m, around the giver.
  The spot is now 5–8. Its old band went to `commons_barrow` (Craglings, 6–8 → 7–10), which no quest uses and no NPC
  stands in, so every level of the zone band still has a day spot (`check-content` asks for it).
- **Kill area.** `m1_10`'s "kill 5 inkblots" counts a blot only if it dies inside the area, and the area was a 6 m circle
  inside a 16 m spot. Blots that chased the player and died a few metres out did not count. The area is now 16 m, like
  `commons_hedges` for `m1_04`. The reach objective of the chain quest and Hask's place keep the same centre.

## Teleport from anywhere: a gold fare and a channel, free from a waystone as before (2026-12-01)

Issue #239. Maps are long to cross on foot, and a jump only worked while standing at a waystone. The behaviour is in
mmo.md §7.2 and the fare in §13.8.

- **The knobs are in `content/progression.json`** (`waystone.fare_per_zone` 5, `cast_s` 3), beside `respec` and
  `meditation`, not in `economy.json`. `CONTENT_FORMAT_VERSION` 28.
- **Zone distance is the longer axis, at least 1.** It matches how level rings count. A jump to the hero's own zone
  from away from its stone would otherwise cost nothing, so it counts as one zone. From the stone itself it stays a
  no-op.
- **At a stone nothing changed:** free, at once and with no combat check, as before. Away from one, the jump is refused
  in combat, and the channel breaks on movement, any combat or death, so it is no way out of a fight.
- **Paid on completion.** The gold leaves only when the channel ends, after the refusals are checked again, so a broken
  channel needs no refund.
- **A blow dealt to a player now marks combat.** Only the avatar hurt was marked, so a PK attacker could have started a
  channel mid-fight. The same mark drives the other out-of-combat rules (§13.3).
- **The refusal "no waystone in reach" is gone;** its code (3) is now `INSTANCE`. `ZONE_WIRE_FINGERPRINT` …0017.
  `ZONE_RULES_VERSION` is unchanged.
- **The map lists waystones instead of pinning them.** The zone map draws only the zone the hero is in, and attunement
  is per zone, so the buttons are a list in the map's side panel, one row per attuned zone (phone and desktop alike).
  The price is on the button and one press confirms it: the 3 s channel can still be broken by moving.
- **The client repeats the fare formula** and the "at a waystone" test (2.7 units, inside the server's 3.2) only to
  label the buttons (`features/mmo/waystones.ts`; change it with `zones.rs`). The server judges every jump.
- **Arrival is unchanged (P12):** just outside the stone's reach, so jumping onward for free takes a step up to it.

## Drop labels: same-kind drops share a counted label, nothing in the magnet is labelled, a full belt does not pull tonics (2026-12-01)

Issue 238: six "Thuốc" labels stacked over the hero. Two causes, three changes ([client.md §10.4](specs/client.md)).

- **Grouping is client-only and by payload kind** (`drop-groups.ts`): gold, materials (per material) and tonics within
  3 m of an earlier drop of the same kind share the first drop's label (gold: the sum; a material: its count; tonics:
  `name ×n`). Gear keeps a label each, since each is a different thing to pick. No wire or content change.
- **No label inside the server's magnet** (`LOOT_MAGNET` = `MAGNET` = 4 m, mirrored by hand): the drop is on its way
  in, so its label only ever named something already taken.
- **A tonic the belt cannot hold is not drawn in** (`loot.rs` `belt_full`, checked before `tx`/`tz` are set, owned
  and public drops): the owner's screenshot showed tonics gliding after a hero whose belt was full. It stays where it
  fell and comes in once a charge is used. Deploy is server + web.
- **"Tonic ×6"** is "Thuốc ×6" (the glossary's tonic).

## The Commonplace Book reaches the client: codex in `OwnerGear`, imprint and aspect crafts in the smith's tab (2026-12-01)

The server has kept the aspect codex since P19 and taken `CraftOp::Imprint` and a recipe's aspect, but the client
never saw the codex, so neither could be used from the UI (every craft sent `NONE16`).

- **The codex rides the progress block of `OwnerGear`** (8 `u64`, 64 bytes, sent on change only like the rest of the
  block), not a message of its own: it changes on salvage, which already sends the bag. `ZONE_WIRE_FINGERPRINT`
  …0016 (…0010 in the fork; main had reached …0015); `ZONE_PROTO_VERSION` stays 4, as for the loadouts and meditation (…000e).
- **Fitting is computed at content build time.** `content_gen` cannot depend on the world crate, so it repeats
  `slot_in_groups` (`group_has` in `ts.rs`) to write `ASPECT_FIT` (base slots and classes per aspect); the client
  only filters. The server still checks everything.
- **No new screen.** The smith's craft tab lists the book, imprint buttons under a picked rare or legendary, and one
  craft button per fitting aspect for a `uses_aspect` recipe; a recipe with none fitting says so. The imprint buttons
  show their price: like the forge's other prices it comes from `forge-costs.ts`, which copies the formulas of
  `crafting.rs` (change both together).
- **Vietnamese.** Aspect is "dấu ấn", imprint "Khắc", the Commonplace Book "Sổ Chép Tay" (added to the glossary).

## Studio stock and holding perks: reputation pins stock rows, Sepia repairs cheaper, Graphite's ghost-shop (2026-12-01)

The saga's Studios (`docs/story/saga.md`, "When it holds a territory" and "Studio reputation") against the vendors.

- **Reputation tiers pin smith and alchemist stock, there are no Studio quartermasters yet.** mmo.md §11.4 says tiers
  "unlock house vendor stock"; the saga names a vendor per Studio (Bede, Lettice, Kit Chalker), but none is placed and
  a common room is not built. Until they are, every town's stock carries it: `vendors.json` `studio_stock` pins one row
  per tier reached, from the end (300 rep: the last row is rare; 600: the last is legendary, the one before rare). The
  tiers match the house recipes' (100 opens the first). The cosmetics and aspects the spec also names wait for
  cosmetics and the codex on the client.
- **Holding perks follow the saga's table, not the earlier review.** Cheaper repair is Sepia's and the First-Draft
  ghost-shop is Graphite's (the forge review had them crossed). Chalk's (spawns redrawn weekly) is not a shop perk and
  is not built. Both act only in the territory the house holds, for its members, like the holding status:
  `houses.json` `holding_repair_off` (Sepia 30 %) and `holding_ghost_stock` (Graphite: the first stock row is a
  legendary). The shown repair price is the discounted one.
- **Content format 27** (`vendors.studio_stock`, `houses.holding_repair_off`, `houses.holding_ghost_stock`). 26 is
  the Tamer items' (#230).

## A ready quest is bit 14 of the saved stage, not bit 15 (2026-12-01)

- **Bug:** `rb_game_host::zone::quests` marked a quest waiting at its turn-in NPC with bit 15 of
  `QuestDto.stage` (`0x8000`). `character_quests.stage` is a `smallint`, and `validate_save` rejects a save whose
  stage is above `i16::MAX`, so from the moment a quest became ready **every** save of that character was
  `Rejected` (flagged `range`), the zone-change handoff with it. The next zone loaded the last accepted save:
  the quest went back to how it was before (and gold, XP and items earned since went with it).
- **Fix:** `READY_BIT` is `0x4000`. Stages are `u8`, so bit 14 never collides with one, and a compile-time assert
  keeps it inside `i16`. No stored row holds bit 15 (those saves never landed), so no migration.

## Cloned defensives and ultimates get their own profiles; the Cyborg's coefficients were not scaled anywhere (#201, 2026-12-01)

- **The Cyborg's coefficients are used as written.** The sim multiplies `coef` by the weapon roll of every class
  alike (`weapon_roll` × `coef`); nothing divides the Cyborg's. Its coefficients were 2 to 25 times the other
  classes' (`scalinglaw` 80 against `avalanche` 2.6) **and** its arm cannon hit 6 to 10 times harder than the
  other weapons (120–160 against a greatsword's 18–26, the same growth per item level), so a Cyborg did tens of
  times the damage of any other class. Not intended: no entry or spec claims it, and the balance gate hid it
  because its gear rule left the `special` cannon out, so the Cyborg fought unarmed (2–4 damage) in the table.
- **Fix in numbers:** the cannon becomes the heaviest two-handed weapon (30–40) and every Cyborg coefficient is
  set against the other classes' (`scalinglaw` 4.8, `attentionbeam` 0.1, `pulselaser` 0.18). Its cooldowns,
  barrier, heal, mark and buff potencies move to the other classes' range too (`firewall` a 35% barrier on 16 s,
  not a whole-health barrier on 6 s). The gate now gives the Cyborg its cannon; the measured multipliers are in
  [balance.md](content/balance.md) (1.8× to 2.5× the median single target, 36× to 74× before).
- **Cyborg coefficients are written like every other class's**: a new Cyborg skill takes its coefficient from the
  peer skill of another class, with no cannon factor. Its resource (400 Compute, 80 a second) still lets it cast
  core skills about twice a second, which is why its core coefficients sit under the peers'.
- **The clones of #201 are split by class** (`content/skills.json` only, behaviours untouched): the Warden's
  barrier is bigger and shorter, the Glossator's smaller and more frequent; `mend` heals more, slower and for
  mana, `correction` is a quick small patch; `frostward` freezes and shields, `flamewreath` burns and throws back;
  `snaretrap` is wide control, `footnote` a small long-lived trap that leaves foes Vulnerable; `deepfreeze` is the
  freeze, `blankpage` the damage; `firestorm` is wide and long, `redpen` tight and intense; `stormcall` many light
  fast bolts, `palimpsest` fewer heavy late ones, `avalanche` the tightest and heaviest.

## Five quests gated to the level of the zone they send you to (2026-11-30)

A quest-against-content audit found quests whose places sit in a zone the quest level cannot enter (`zones.json`
`min_level`), and one kill quest with no steady source of its monsters.

- **`blot_nest`** (co-op, Spill Basin in Larkmeadow, min 10) was level 6 with no gate. Only the `spillover` event
  (14 blots, one elite, every 3 h) put Inkbound blots there; nothing ambient does. It is now level 10 with `level_ge`
  10, and its stage spawns `blot_nest_pack` (20 blots and one elite, visible to the party) on entry, so it can be done
  between events. Event blots still count.
- **`the_gutter`** (raid, Hoarwood dungeon, min 25) was level 20: now level 25 with `level_ge` 25 beside its flag.
- **`critique_notice`** (PvP, delivers to the Standing Stones in Hoarwood, min 25) opened at 10: now level 25, `level_ge` 25.
- **`torn_folio`** (treasure, dig site in Larkmeadow, min 10) was level 7 with no gate: now level 10, `level_ge` 10.
- **`long_walk`** (cairns in four rings of zones that let you in at 10, 25, 45 and 70) had its level gates on the
  wrong side: a stage's `requires` holds that stage open, so ring 2 showed its cairns at level 10 in zones that refuse
  entry, and the gates on rings 2 and 3 never held anything. Ring 4 needed level 92 and the flag `dog_ears_open`,
  which nothing sets, so the quest could never end. The rings now have no gates; between them sit three stages,
  `to_ring_2/3/4`, each a `reach_level` objective (25, 45, 70) with a hint. They are appended after `ring_4` so saved
  stage indices still point at the same rings, and a player already past the level passes through at once. The flag
  stays in `flags.json` (unused) so saved flag indices do not move. `reach_level` objectives now show "Reach level N"
  in the quest log (the generator writes the level as the objective's target).
- **Not changed:** quests whose level sits under a zone's band but at or above its `min_level` (`cellar_raid`, the two
  above in Hoarwood, band 30 to 32): they can be done, only hard.

## Tamer items: a `perk` per companion kind, minion crit capped at 75% (2026-11-30)

Issue 203 (docs/content/variety.md "Tamer items").

- **A perk names the aspect a kind reads.** `PetDef.perk` (`cleave`, `pierce`, `burst`, `shield`) ties each companion
  kind to one stat (`petCleave` …), and `pets::perk` returns the owner's total only for that kind. The alternative,
  one stat per kind and behaviour hard-coded by id, would put content ids in code. The validator refuses a perk that
  does not fit the attack (cleave on a ranged kind). This is a table-shape change: `CONTENT_FORMAT_VERSION` 26.
- **No second damage path.** Cleave, pierce and burst hits go through `minions::base` and `minions::hit_monster`
  like the main hit; `petCrit` is added inside `minions::attacker`. The minion crit chance is capped at 75%
  (`minions::CRIT_CAP`) so stacked owner crit and `petCrit` cannot make every minion hit a crit.
- **The burst hits monsters only.** A falling beetle in PvP does not burst on players; PvP companion damage keeps its
  own scaled path (`PVP_SCALE`) and a death burst there would need its own tuning.
- **Two uniques, no Glossator unique, no Tamer set.** The issue asks for 2 Tamer uniques. Sets wait for the class kit
  redesign (#201, #204–#209), which may rename the skills a set would name.

## Nine rare recipes wait on `first_term` again until Act II is built (#228, 2026-11-30)

**Done (2026-12-01):** `m4_11_odette_on_the_step` sets `chapter_2`, and the nine recipes are back on `low_tide` (see
that quest's entry above). Act II itself is still not built. What follows is the state before.

- **Nothing sets `chapter_2`**, the done flag of `low_tide`. The quest that ends the chapter (`m4.11.odette_on_the_step`,
  [story](story/quests/main-act-2.md#m411-odette-on-the-step)) is not built, nor is the rest of Act II. The forge
  re-gate below (#188) moved nine rare recipes of ilvl 26 to 48 onto `low_tide`, so nobody could craft them.
- **They are gated on `first_term` again**, so they open at level 10, earlier than the "chapter before the ilvl band"
  rule wants. No stand-in quest was added: story content is the owner's call. When content sets `chapter_2`, move them
  back to `low_tide`.
- **Not changed:** re-inking to +7 and the doors of dungeons in chapter 3 zones also wait on `chapter_2`.

## A dungeon's way out on the map and the minimap, from the client's own generator (2026-11-30)

A dungeon is left by stepping within 2.6 m of the entrance room's centre (`zones.rs` `trigger_at`), but nothing
showed where that room was. The client already rebuilds the dungeon from the welcome's seed and theme
(`ZoneGround`), so the wasm `ZoneChunks` now answers `zone_exit_x`/`zone_exit_z` (`DungeonGen::entrance`, `NaN` on
the overworld) and no wire field is added. The zone map (M) lists a "Way out" pin first, with the dungeon door icon;
the minimap draws it as a teal blip (kind 2, no shader change). The point is set once per zone, so no frame allocates.

## Mounts: an 11th equipment slot, a speed bonus out of combat, `MOUNTED` shares bit 12 with `GUARD` (2026-11-30)

Issue 211 (docs/specs/mmo.md §13.3). A worn mount multiplies the move speed by `1 + bonus` (by rarity, `item_rules.json`
`mount`) while its rider is out of combat and outside instances.

- **One rule for "out of combat".** Riding uses the loadout switch's 5 s window (`progression::in_combat`), plus a
  second stamp, `Progress.acted`, for a cast or an attack started. A cast that misses everything still dismounts.
  `mark_combat`, `mark_acted` and death clear `riding` on the spot. The movement system works the state out again
  each tick before it sets `mv.speed`. Nothing is allocated: two `Vec`s per avatar slot, sized in the constructor.
- **The owner speed needs no new field.** `OwnerState.move_speed` was already `mv.speed`, so the client's prediction
  walks at the mounted speed with no correction (`zone_codec.rs` test).
- **`MOUNTED` reuses bit 12.** The 16 `ZEntity.flags` bits are all taken. Bit 12 is `GUARD`, which only a monster
  sets, so on an avatar it means `MOUNTED`. The client reads it by kind. The render layout does not change, so
  `RENDER_CONTRACT_VERSION` and `ZONE_PROTO_VERSION` stay as they are. `ZONE_WIRE_FINGERPRINT` goes …0013→…0014: the
  new flag meaning and the gear stream's 11th worn slot (its buy-back block starts one slot later, at 44) are a wire
  layout change, so a stale client is refused. The server and the web client must deploy at the same commit.
- **The vendor mount is a fixed shelf slot.** It sits after the smith's rolled stock (`shop_size`), in the zones
  `vendors.json` `mount.zones` names. It never sells out and is bound when bought.
- **Mount drops use their own random stream** (`MOUNT_STREAM`, seeded from the kill), so adding them does not shift
  any existing loot roll.
- **Old saves** keep ten-slot loadouts. They load with the mount slot empty, because missing gear uids are 0.
- **Content format 25:** `ItemKind`/`BaseSlot` `mount`, the forms `steed`, `stag` and `quillbird`, `item_rules.mount`,
  `vendors.mount` and `ladders[].item`.
- **Gap:** the ladder's unique mount (`quillwing`) is only data. Season-end mail sends titles only, and handing out
  an item there is follow-up work.

## Nemeses are shared elites known only to their owner; stored in the journey JSON (2026-11-30)

Issue 197 (mmo.md §14.10). An elite that kills a player in the open world becomes that character's nemesis. Choices:

- **A shared elite, not a personal monster.** The issue asks that others see a normal elite, so the nemesis is an
  ordinary elite in the world (`personal_to` NONE): anyone may fight it. What makes it a nemesis lives outside the
  monster: `NemesisState` maps (avatar, entry) to a `MonsterRef`, and only the owner's `OwnerState` names its wire id.
  The client therefore needs no new entity field, and the other players' frames do not change.
- **The owner's credit decides.** Slain with the owner's kill credit (`combat::earns_kill`), it pays and is gone; slain
  by others, it drops what an elite drops and comes back after `respawn_s`, so a friend cannot take the reward away.
- **It hunts by moving its home.** Each tick it is idle or going home, its home is set to its owner and it chases.
  The leash still works (measured from the new home), and no AI state was added.
- **Stored in `journey`.** The records ride in `JourneyDto.nemeses` (JSON), like the bounty and boss claims, so the
  save needs no migration and an old save reads as no nemeses. A record whose monster or zone left the content is
  kept in the save as it was, but not loaded.
- **The owner state grows by 21 bytes** (`ENDGAME`, three entries of 7); `OWNER_STATE_MAX` goes from 576 to 600.
- **A new single `nemesis.json`** (`CONTENT_FORMAT_VERSION` 24) with a character counter and a title, so the numbers
  and the reward are content.

## Dungeon zones draw their own ground (2026-11-30)

The renderer drew the overworld (`GAME.SEED`) in every zone, while the server and the client prediction walk a dungeon
zone (dungeons, lairs, rifts, the jail, arenas) on `DungeonGen`. Inside a dungeon the player saw open grass and was
stopped by walls that were not drawn.

- **The wasm generator, not a JS port.** `ZoneChunks::new_dungeon` already wrote render chunks (height, colour,
  material, prop textures) from the same `DungeonGen` the collision comes from, so the picture cannot drift from the
  walls. `pencil/dungeon-ground.ts` shapes it as the vendored `World`'s generator (no sites, no finds), and
  `PencilView.setGround` swaps the `World` and calls `Renderer.setWorld`, which empties the world textures.
- **The seed and theme come from the welcome**, through two new `ZoneStats` fields (`terrain`: 0 overworld,
  `1 + DungeonTheme`; `terrain_seed`). No wire change: the welcome already carried both for the prediction.
- **The main thread loads the sim wasm on the first dungeon** (`apps/web/src/features/mmo/zone-ground.ts`) when the
  sim runs in the worker: about 250 KB, cached, once per page. Chunks are made on load, not per frame.
- The zone map (M) paints the dungeon from the same `World` (crypt or cave colour, no sites).

## Weekly rift: seeded from the week, one board per week, solo only (2026-11-30)

Issue 198 (mmo.md §14.8a).

- **Seed from the week, not a content row per week.** `rift::weekly` hashes the world seed and the week into the
  layout seed, theme and affixes. Nothing has to be written each week, and a rebuilt room or another node gets the
  same rift. Only the level, affix count, chest, top N and title are content (`rifts.json` `weekly`).
- **A board per week in `ladder_entries`** (`board = 10000 + week`) instead of a new table or a week column. It keeps
  the primary key `(realm, board, character_id)` and the "best row per character" upsert, and a week's board stays
  readable after it closes. A smallint board holds weeks to 22767, the year 2406.
- **Solo only on the board.** The issue asks for one ladder per class plus overall. A party run has several classes,
  so it ranks nowhere; the class filter of the read gives the per-class view. Score is the fixed level, so the order
  is by time.
- **The chest pays on any clear**, in time or not ("a small chest for finishing"), once a week through a weekly
  character counter. The title is mailed by a scheduled job after a 40-minute grace past Monday 00:00 UTC (a rift opened just before runs up to 30 minutes); results
  that arrive later are kept in `rift_runs` but rank no more. The job pays a realm's week once and then skips it, so a
  winner who deletes their character later does not move the next one up into a title.
- **The weekly chest rolls a torn page** (added at the merge with torn pages, #195), once a week with the chest, as
  every other rift chest does.
- **Not a quest or journey "rift clear"**: a weekly clear raises no `RiftCleared` event, so it does not count for
  objectives that ask for a rift clear.
- **The HUD flag rides on `rift_state`** (bit 0x40) rather than a new owner field, so the byte layout stays as it is.
  `ZONE_WIRE_FINGERPRINT` still moves (…0012): an older client or node would misread the new bit, the rift quest
  event's weekly bits and `OpenRift` 2.

## Torn pages: lore notebooks saved in the journey, not a new column (2026-11-30)

Issue 195. Three notebooks of five torn pages (`content/notebooks.json`): Bram's daybook (Hearthmere), the margins of
an Atelier copybook (the academy) and an almanac of the Low Tide shore (chapter 2). A full notebook grants a title.

- **Save**: the found pages are `journey.pages`, a list of `<notebook>.<page>` keys inside the `journey` JSON, like the
  companions (`journey.pets`), not a migration and column as PR #182 did for the loose gems. The set is small (at most
  32 × 8 bits), keyed by content keys, and a key this build does not know is kept (M5).
- **Not an item**: a page goes straight into the quest log (`QuestLog::pages`) of the avatar that earned it; nothing
  is dropped on the ground, so it takes no bag slot and adds no drop rendering or sound (#192 owns those).
- **Roll**: a hash of the zone seed, the tick, the character and the source, not `rng_loot`, so adding notebooks moves
  no other drop. Chances are 2 % per notebook on an elite or boss kill and 15 % on a dungeon or rift clear.
- **Wire**: `Journal` ends with the page bits (`pages_len u8 · u64 words`); the wasm journal view grew by 8 words.
  `ZONE_WIRE_FINGERPRINT` is bumped, and `CONTENT_FORMAT_VERSION` is 22 (the `notebooks` table). Server and web
  deploy together.

## Auto pick-up radius 2.6 m → 4 m (2026-11-30)

Issue 218 (follow-up to 193). Gold, materials and tonics fly to their owner, or to the nearest live avatar for a public
pile, within `MAGNET` = 4.0 m (was 2.6 m), after the same 0.45 s spill. Farming needs less walking, most of all on a
phone. Server-only: no wire message, no toggle, no `content/` change; the client already draws drops flying to their
target. Public piles still go to the nearest avatar in range, so two players near one pile compete more often. Items
still need `PickUp` within `ITEM_RANGE` (2.0 m). The earlier rejection of "a wider server radius" (above) was about a new
wire message; a radius change alone needs none.

## Shaders: no vector-and-number min/max/clamp, gl_VertexID read as int (2026-11-30)

On an older iOS Safari every figure failed to link ("entity:humanoid ... Internal error compiling shader with Metal
backend ... call to 'min' is ambiguous") and loading stopped at 80 %. ANGLE's Metal translator gives `gl_VertexID` as
the `uint` of `[[vertex_id]]`, so the entity vertex shader's `min(gl_VertexID, 3)` (added with the octagon billboard,
#63) became `metal::min(uint, int)` (WebKit bug 244152; newer WebKit casts it, which is why most iPhones were fine).
Every `gl_VertexID` is now `int(gl_VertexID)`, and the GLSL (`genType`, `float`) overloads of min/max (`max(q, 0.0)`
with a vector `q`, in `sdBox`, `sdCylinder`, two variety archetypes and the world shader's paper sheet) are written
with a vector second argument, which Metal has: the same values. `scripts/check-shaders.mjs` (a `pnpm check` step)
keeps both out. The vendored `common.js`, `entities.js`, `fx.js` and `world.js` differ from procedural-rpg by these
casts.

## Loot filter: drop labels with a rarity floor; no auto pick-up setting (2026-11-30)

Issue 193 (docs/specs/client.md §10.4).

- **The labels are new.** The zone drew no names over drops (only unused CSS from the world demo), so the filter comes
  with them. They are DOM nodes like the avatar plates: no shader, no per-frame allocation. The filter and the class
  mark are per device (`mmo.loot.v1`) and the server never hears of them.
- **No "auto pick up gold and materials" toggle**, though the issue asked for an optional one, off by default. The sim
  already does it for everyone: after 0.45 s, gold, materials and tonics fly to their owner within 4 m (issue 218) with no
  request (`zone/systems/loot.rs`, `MAGNET`); only gear needs `PickUp`, which does nothing for the rest. A client
  toggle would change nothing and could not turn this off. Rejected: walking the hero to farther drops (moves the hero
  on its own) and a wider server radius (a new wire message for little gain). Settings show a line that says what
  happens.
- **Class mark** follows `usable_by`, so armour and jewellery are marked for every class. `content_gen` repeats the
  rule (it does not depend on the sim) and writes it per item base; no table shape changed.

## Treasure creature: a Blot Thief that flees and spills loot (2026-11-30)

Issue 191. A pack that is neither elite-led nor a champion pack brings a Blot Thief along at the top 0.5 % of the
pack's one roll (`spot_rules.treasure_chance`, `treasure`), so the common path takes no extra draw and `pace.rs` keeps
its numbers.

- **`flee` is a special kind, but a whole behaviour.** It sits in the closed `SpecialKind` set so content names it;
  `ai` runs its own loop for it (never the chase, attack or special states) and `specials` never begins it. It stays
  in `Chase` while it runs so its pack and the ambient despawn see it as engaged. It runs from the nearest player
  within `r`, weaving, and bends back toward its spot past 60 % of the leash. It never emits a `Special` event; the
  allocation test's "every monster used its special" check skips it.
- **The 12 s starts when it takes fright** (a player in notice range or a hit), not at spawn: an unseen thief would
  otherwise vanish before anyone met it. It vanishes with `free_monster`, so the client sees it disappear.
- **Loot is personal and lives in content** (`MonsterDef.spill`). A hit drips one drop for the hitter only, gold or
  a material, capped per thief. The kill gives each player who earns it the normal roll, chest rolls and first-grade
  gems. Gems have no ground drop, so they go straight into the gem pouch, as the rift rewards do.
- **Deferred:** the sound cue and the map ping wait for #192, which reworks `zone-audio.ts` and the minimap marks.
  There is no vanish event, portal visual or toast for the gems yet.

## Ghost Road: moved ashore, gated at level 10, box areas sent to the client as their inscribed circle (2026-11-30)

The `ghost_road` area was a 160 × 40 box in Larkmeadow that lay 94% in the sea, so auto-walk found no path and
"Examine the stone" did nothing inside most of the marked circle. It is now a circle (325, −995) r 18 on land that
can be walked to from a gate. `ghost_roads` (level 4) and the Pell daily `reink_lanes` (level 2) send a player to
Larkmeadow (min level 10), so both are level 10 and ask `level_ge: 10`. The client only knows circles: a box was sent
with half its longest side, which marks ground the server rejects; it is now half its shortest side (the inscribed
circle). Pell's daily pool and the "Anything fading?" line ask level 10 too, so a lower hero is never offered a
quest that Accept refuses. The discover objective has its own line ("Find a Shrine") instead of "Carry on".
`rb_sim_world/tests/quest_areas.rs` checks that every fixed overworld area is at least half walkable from a gate.
Two more areas failed it and moved too: `faded_cells` (Pell's `reink_near`, 37% walkable, now (136, −756) r 36 and
level 10 like `reink_lanes`) and the Hush Poser's `hush_poser_arena` (0% walkable, now (146, −1650) r 26).

## Great drops get a beam, an upgraded weapon a glow; its level rides in `EntityInfo.value` (2026-11-30)

Issue 192 (docs/specs/client.md §10.3). A rare, legendary, unique or set item on the ground stands under a pencil beam
tinted by its rarity, with a minimap mark and a drop sound per rarity; a worn weapon glows from +5 (faint) and +7
(strong), on every hero and on its bag icon.

- **No new program.** The beam is a case of the effect shader (`pillar`, one upright quad per drop put after the
  particles each frame, so it ends with its drop and nothing is pooled or released) and the glow a branch of the gear
  shader (a widened outline hull drawn as hatched strokes, a band up the blade). Both programs were already compiled
  and warmed (issue 168), so neither costs a first draw in play. Graphics Low draws a smaller, flat beam and a still
  glow.
- **The weapon's upgrade level on the wire.** The appearance word of a piece has no free bit (row 9, unique 1, tier 3,
  rarity 3), so the main-hand's upgrade level goes into bits 16..24 of an avatar's `EntityInfo.value`, above the
  `u16` party id; the gear digest covers it, so a new level is sent again. `ZONE_WIRE_FINGERPRINT` moves on (`…0010`).
- **Unique beams are gold**, as the issue asks, though a unique's accent pencil elsewhere (icons, worn trim) is wine;
  a set piece keeps its green.

## Tamer: companions hit with the owner's build, two slots from the start, Full Page in the core (2026-11-30)

Issues 199, 200 and 202. The class gate (#206, `docs/content/balance.md`) put a geared Tamer at 0.33–0.41× the
Warden's single-target DPS: a companion's hit used only its own number (no damage %, crit, element, vs-elite or
Marked), its growth per level was slow, and one slot of three came free.

- **Minions use the owner's totals** (`zone::systems::minions`, the shared path the sketch soldiers of #189 will use):
  the owner's damage buckets, crit chance and crit damage, level, and Marked (`is_player` is true for a player's
  minion). On-hit rules and triggers still fire only on the owner's own hits. On a player the same hit is scaled by
  `pets::PVP_SCALE`, now **0.17** (was 0.4 on the bare number): the duel test keeps the tamer at 3 wins of 12.
- **A share of the owner's weapon**: each minion hit adds `WEAPON_SHARE` × a roll of the owner's weapon × `main_mult`.
  The issue started it at 0.35; the gate needs **2.5** (0.35 left the tamer at 0.6× / 0.4× the Warden at 30 / 60).
  It is large because a companion hits about once every 1.5–2 s, against 2–3 swings a second for a melee class, and
  it is where gear reaches the companions.
- **Growth per level** (`content/pets.json`, values only): Blot Mastiff 2.0 damage and 30 life per level (was 1.3 and
  22), the others by the same factors. Companions take 75% of the owner's elemental resistances
  (`pets::RESIST_SHARE`).
- **Two slots for every tamer**, at most three. `full_page` moves from the mastery cluster to the core cluster (one
  point). With a base of two, any one of Full Page, Pack Leader and Crowded Page fills the roster, so the other two add
  no slot: Pack Leader keeps its 10% more companion speed, Crowded Page its place on the swarm board. Left as it is
  for now; a later pass can give them something else.
- **The gate's Tamer** sketches its three companions before the clock starts (the Rapport refilled), as a tamer comes
  to a fight, and a summon only fills a free slot. Before, the sketching (66 Rapport from an empty bar) was inside the
  timed run and the pack run never had more than two companions out.
- Measured: single 1829 / 4846 / 13409 against the Warden's 1619 / 6086 / 14023 at 30 / 60 / 99, pack 2670 / 6117 /
  10969 against 2937 / 10195 / 15051 (`docs/content/balance.md`). This changes `content/` and the server together:
  they deploy together.

## Class kits redesign: design only, Heat for the Emberwright, Breath kept for the Strider (2026-11-30)

[classes.md](content/classes.md) is the class kit design for #207, for the owner's review before any code. Choices
that differ from the issues: the Emberwright's Focus becomes **Heat** (a fill that overheats), since a pool named
Focus already reads like mana; the Strider keeps **Breath** (#205 said Focus) with new unhurt and hurt-loss rules;
frost leaves the Glossator (it belongs to the Emberwright) and its clones of #201 are cut; the Cyborg only gets a
resource rule and forks, its numbers stay with #201. Shape changes are grouped in one content-format bump, and a
`tree_version` with a one-time free respec covers cut and moved skills.

## Windows: each zone's figures warmed before it runs, the start zone's under the loading screen (2026-11-30)

Issue 168. The owner reported stutters "every so often" while playing on Windows. On ANGLE D3D11 a program's first draw
into the figure target (two outputs) builds its pixel shader again on the GPU process' main thread, which also paints
the page: 0.5–3 s per program on a cold shader cache. After #167 the figures were warmed only while the player was
idle on the title, so a quick player met them in the zone (a new monster, the companion, worn gear). This replaces
#167's "cards first" and its input-quiet rule (below).

- **Only what a zone shows, before it runs (D3D11).** A first version warmed every figure program (about 45) under the
  loading screen: no first draw in play, but a cold first visit waited 42–45 s, mostly for programs no first zone
  needs to link in ANGLE's background threads. Now the renderer compiles and warms only a wanted list
  (`PencilView.wantFigures`, `zone-figures.ts`): heroes and townsfolk, the story's props, the six ambient monsters of
  every overworld zone, loot and arrows, the zone's spot monsters nearest its centre first and its events' world
  bosses (`ZONE_MONSTERS`, written by `content_gen`), and a Tamer's companions. The loading screen waits for the start
  zone's set (no character is known before the sign-in); each zone's entry warms its own set first (`launchTicket`,
  behind the hero list or the paper the last zone faded to; a transfer starts the compiles as the zone fades out).
  The first time on a browser the loading screen says why it waits (`boot.hint.windows`; `mmo.gfxWarmed` after).
  The bar's step is the links 10 %, the first frame 15 %, the warm-ups 75 %. One warm-up a frame while each stalls the
  page (over 60 ms), up to 8 a frame while frames stay quick (a return visit). Elsewhere nothing changes.
- **What is left in play.** A dungeon, rift or lair has no spot data and warms every figure at its entry. A figure no
  list names (an event's own spawns, another player's companion) compiles when it first shows and costs one first
  draw in play; the hitch log names it.
- **`body.world-wait` and `input-quiet.ts` are gone.** Nothing heavy is left for the title to do while the player
  types, so the cards are never drawn before the world.
- **A hitch log in the debug kit** (`features/debug/hitch-log.ts`, `?hitches`): frames over 50 ms with what came with
  them (a program's first draw, Auto's scale or world shader change, the canvas or targets made again, a long animation
  frame and its script, a heap drop, a zone change). It is how the remaining hitches are named; it is never in a
  production build.

## Forge recipes follow the chapters: re-gated rares, house tiers, First Draft (2026-11-30)

The recipe list against the chapter bands in `content/chapters.json` (mmo.md §13.6, §13.9).

- **A recipe needs the chapter before its ilvl band**, the dungeon rule. Nine rare `make_*` recipes of ilvl 26 to 48
  (chapter 2 and 3 gear) needed only `first_term`, so they opened at level 10. They now need `low_tide`.
- **House recipes have three steps: 100, 300 and 600 reputation.** The code has no reputation tiers (only
  `REP_PER_LEVEL` = 100), so these steps are a choice. Each house gets a legendary at 300 (ilvl 46 to 55, after
  `overdrawn`) and one at 600 (ilvl 72 to 82, after `margin`), with an aspect slot.
- **The endgame has recipes.** Four "First Draft" legendaries (ilvl 95 to 99, after `dog_ears`) cost a Fixative each.
  Before, nothing past ilvl 48 could be crafted.
- **The house recipes did not move.** The sorting sets `first_term_done` at level 10, and the house recipes already
  need it, so they already open after the sorting.

## Forge: +7 waits for chapter 3, wards spent only by a saved failure, sockets on fresh items (2026-11-30)

The forge against `docs/story/saga.md` and mmo.md §13.4, §13.6, §13.9.

- **Re-inking to +7 waits for chapter 3.** §13.9 and the saga (Act III: "Re-inking to +7 and world tier II open") gate
  it, the code did not: a level-5 hero could take an item to +10. The gate opens with chapter 2's flag, the same rule
  as a dungeon's (the flag of the chapter before). Items already at +7 or more keep their level; only the next step waits.
- **A ward (Fixative) is spent only by a failure it saved.** The spec says the ward "prevents the drop"; spending it on
  a success made the cautious player pay for nothing. It still has to be in the bag to be chosen.
- **Fresh items roll sockets.** §13.4 says sockets are "rolled at drop"; every item rolled 0, so the jeweller's Burin
  Point was the only way. `item_rules.json` rarities carry a `sockets` range (`CONTENT_FORMAT_VERSION` 20). The count
  is drawn from the item's uid, not the loot stream, so no other roll moved.
- **Salvage returns inlays** to the gem pouch instead of destroying them.
- **Imprinted and crafted aspects roll their value** like a dropped one's; they were fixed at the minimum (`roll` 0).
- **Reroll keeps the item's class**: the new affix is drawn for the class the item was rolled for, not the customer's.
- **Recipe gates read the quest log**, so a chapter finished in this session unlocks its recipes without a rejoin.
- **A generated town's smith works the forge** (salvage, craft, imprint, reroll, upgrade); before, only content smiths did.

## Frame spikes: whole-tick pacing, plates written when they move, a Windows hint (2026-11-30)

Issue 169: find and fix the in-game frame spikes that remain on Windows once the shaders are cached. On the Mac
(`pnpm perf:bench` with a main-thread profile and a Chrome trace of each scene, performance.md "Frame spikes") Low
has no frame over 50 ms, no long task and under 40 ms of GC in 30 s, and the main thread is at most 6 % busy in the
boss fight; Auto's long tasks are its scale steps (#170). What the traces did show, and the changes:

- **The frame cap counts display ticks when it can** (`FramePacer`, client.md §8.6 step 0). A 60 cap on a display a
  hair off 60 Hz (a panel at 60.05 or 61 Hz) followed a 60 Hz clock, drifted against the refresh and
  skipped one more tick now and then: a 33 ms frame among 16.7 ms ones, 3 to 59 a minute in a simulation of the
  pacer. A cap within 0.1 of a whole number of ticks now draws every that many ticks, counted (none). Caps that are
  not whole ticks (60 on 144 or 75 Hz) keep the clock: there an even cadence cannot be had.
- **Plates, damage numbers, speech bubbles and quest plates write their transform only when it moved** (by 0.1 px,
  the precision they were written at; `features/world/place.ts`), and a damage number its opacity only when it
  changed. Every shown plate built a string and wrote its style each frame; a plate that stands still now builds no
  string, and in one 20 s trace of the boss fight style recalculation fell from 484 to 344 ms. Kept as transform strings (the accepted HUD string writes).
- **Settings › Graphics tells Windows players** (only them: `osOf` of the user agent) to turn on the browser's
  graphics acceleration, give the browser the high-performance GPU in Windows' graphics settings, and keep Low on a
  weak machine (`mmo.settings.qualityWindows`, en and vi). A browser on the integrated GPU or on software rendering is
  a common cause of a slow game on a Windows laptop, and only the player can change it.
- **Not changed:** GC (under 0.2 % of the main thread), audio (synthesised, nothing decoded in play), the chat and
  HUD re-renders (the profile puts each under 0.1 %), the figure warm-up and loader (#168) and Auto's scale (#170).
- **Tools kept:** `PERF_PROFILE=1` (a V8 CPU profile per scene, `scripts/e2e/lib/profile.mjs`), `PERF_TRACE=1` (a
  Chrome trace per scene: style, layout, paint, GC, tasks over 50 ms, with `PERF_TRACE_EXTRA` for more categories)
  and `E2E_MINIFY=0` (an unminified bundle for the names), so a Windows run can say where its spikes come from.

## Perf bench: fixed scenes, headed, and the GPU's watts (2026-11-30)

Issue 173: a client change (renderer, frame loop, HUD, netcode) had no number to compare before and after on a real
GPU. `pnpm perf:bench` (flows/perf-bench.mjs) and `pnpm perf:compare` (scripts/perf/compare.mjs) are that number.

- **Headed, on the machine's GPU, never in GitHub Actions.** A headless or CI browser draws on a software or virtual
  GPU and says nothing about players. Each worker runs it on its own machine (Mac, geekom) and compares two runs from
  that machine only (docs/worker-rules.md).
- **The production bundle** (`web: 'build'`) with the debug kit, not the vite dev server: dev serves modules one by one
  and adds work a player never pays.
- **A frame is a draw to the screen**, counted by a page hook (`scripts/e2e/lib/frames.mjs`), not a
  `requestAnimationFrame` tick: the game's pacer skips ticks below its cap.
- **Watts and Chrome CPU beside fps.** At the 60 Hz cap a Mac M4 holds 60 fps at Low and at Auto, so frame times hide
  most changes; the GPU's watts (IOReport) and Chrome's CPU move first and are compared with their own thresholds. On
  Windows the GPU's busy % comes from `typeperf` (no watts).
- **Thresholds from two runs of main in a row** on the same machine; `--loose k` widens them on a noisy machine.

## Anonymous performance reports, on by default (2026-11-30)

Issue 172: the frame budget is tuned on a few machines; players' machines were unknown. The client now sends a
performance report (client.md §12.4) to `POST /v1/perf/reports` (server.md §5.12, `rb_mod_perf`).

- **On by default, off in Settings, per device.** The report holds no account, hero, e-mail, IP or user agent, only a
  random id per page load, so no consent dialog: the first-visit notice still only informs. The off switch is kept in
  `mmo.perfReports.v1` (privacy.md). Adding anything that identifies a person would need a real consent choice first.
- **One row per session.** The client's report is cumulative (after 3 minutes, then on hide and on leave), so the
  server upserts by session id instead of adding rows that would count the same frames twice.
- **The beacon's body is `text/plain`.** The endpoint reads the raw body (JSON either way) instead of the `Json`
  extractor, which answers 415 to a beacon.
- **Rate limits fail open** (a Redis error stores the report): a lost limit costs a few rows, a refused report costs
  nothing to a player either way.
- **Hitch causes** are an optional field; the client fills it once the hitch log of #168 lands.

## Graphics default Low (2026-11-30)

The owner's choice: Windows players stutter and Macs run hot at Auto, while phones (Low-like already) play smoothly.
Graphics is now **Low by default on every device**: desktop, Mac, Windows and phones.

- `DEFAULT_SETTINGS.graphics` is `'low'`, and so is `PencilView`'s own default; the `?world` demo and the
  `?bestiary` sheet follow the stored setting too (the game's title and hero preview share the game's view).
- **One-time migration.** Settings are stored whole, so most players have `graphics: 'auto'` saved only because it was
  the default. Every save now writes `graphicsDefault: 2`; a stored setting without it loads 'auto' as 'low'. A
  player who picks Auto or High afterwards keeps it. Settings from before Graphics (`quality`) load as 'low'. The
  touch settings are untouched and stay per device.
- The cost: Low draws softer (render scale 0.6, pixel ratio 1). Auto and High stay one tap away, and the Settings
  hint says so. Measured effect: docs/performance.md "Heat" (the "Graphics Low" rows).

## Windows: the sign-in card before the world (2026-11-30)

Superseded in part by "Windows: each zone's figures warmed before it runs" above (the cards-first path
and `input-quiet.ts` were removed; the rest stands).

Windows players said signing up "is stuck" and the game lags; Mac players did not. On ANGLE D3D11 a program's first
draw into a target with more than one output builds its pixel shader again, on the GPU process' main thread, which
also paints the page. The title's figure warm-up (#119, one draw every 400 ms) kept that thread busy for 35–40 s right
when a new player types in the sign-in card: keys showed 1–5 s late (docs/performance.md, "Windows (geekom): sign-in
before the world").

- **Cards first on D3D11.** Where `PencilView.heavyFirstDraws` (ANGLE D3D11), the first-load screen (#165) no longer
  waits for the world's frames: `gfx` counts as done at once and `done` comes with the session and the fonts, so the
  sign-in card is usable in about 1 s on a local bundle (was 6–12 s). Until the world's second frame the canvas is
  hidden (`body.world-wait`) and the page's paper is the backdrop. Elsewhere the first frame is quick and the screen
  waits for it as before, so the title never shows without its world there.
- **Heavy GPU work waits for a quiet moment** (`input-quiet.ts`, D3D11 only): the title's first frame and each
  figure warm-up start after 2 s with no key, click or text input, or 15 s while a text field has the focus (a 5 s rule
  let the first frame, 3–14 s on this machine, start in a pause; the next keys then waited up to 14.6 s). Each warm-up
  also waits twice the stall the one before caused, so the page paints between them. The cost: a player who types
  without a 15 s pause gets the first frame on the realm card, 2 s after it shows (its clicks paint late then, as the
  loading screen made them wait before), and fewer figures warmed before the zone, where an unwarmed figure stalls its
  first sight 0.5–3 s as before #119's warm-up.
- **No auto tier or DPR cap for Windows.** In the game Graphics Auto already holds 60 fps on the 780M; the lag was the
  title's warm-up, not the frame.
- **The page's game text loads beside the boot chunk** (`start.ts`, `content-load.ts`), one round trip less where the
  latency, not the bandwidth, is the limit.
- **The game server's side runtime gets 8 MiB stacks** (`bins/game` main.rs): on a Windows debug build (the e2e stack)
  a `game-side` worker overflowed tokio's 2 MiB default as the zone was made, so `pnpm e2e render-perf` could not run.

## A first-load screen in the page itself, with a measured % (2026-11-30)

The owner saw a beige blank page for seconds on a first visit (the paper background with nothing on it until the boot
chunk had arrived and the old graphics loading card rendered), and wanted a real loading screen with a smooth % on every
platform: phones (iOS Safari, Android Chrome, in-app browsers), macOS and Windows. Spec: client.md §12.3.

- **Painted by the page, not the app.** The screen's markup, CSS and a small script are written into
  `play/index.html` by a Vite plugin (`app/boot-loader/vite-plugin.ts`), so it is on the first paint, before any
  bundle. Its lines come from the web locales at build time (the page has no `t()` yet). The entry's own 0.8 kB
  stylesheet goes in the page too: as a file it held the first paint a round trip (over half a second on slow 4G).
- **Bytes from the build.** The build knows each boot file and its size, so the script counts the files that arrived
  (resource timing, which also reports cached files) against that list. Raw bytes, not transfer sizes: they are the same
  for a cached and a fresh file and they keep the shares of the files right. `code` and `world` split 70 % of the bar
  by their bytes, `gfx` has 25 % and `account` 5 %. One split cannot fit every platform (over slow 4G a phone spends
  about 94 % of the wait downloading, a Windows PC about 95 % on the programs and the first frame), so it leans to the
  slow step of each: a step that ends early makes the bar run ahead to the next, which looks fine, while a share too
  small leaves the bar crawling for seconds.
- **Eased, never stuck.** Between reports the bar eases to at most 85 % of what is left of its step, so it moves, does
  not run ahead of the work, never goes back, and never sits at 99 %: 100 % comes only with `done`, and then fast.
- **The old graphics loading card is gone.** `GraphicsLoading` (mmo-boot.tsx, issue 119) covered only the program
  compile; the new screen covers that as the `gfx` phase, so there is one loader. Its `mmo.gfx.loading*` keys went.
- **Done waits for the session and the fonts.** Without that, the sign-in card or the hero list would pop in after the
  screen left. The fonts wait is capped at 3 s; the session check is the server's first answer.
- **Not counted: the wasm.** The sim's wasm and the zone textures load at zone entry, after the title, so this screen
  never waits for them. Counting them would have made the title wait for files it does not need.
- **Rotated mode hands over.** The host page boots no game, so its screen would never finish; the frame's script removes
  the host's at once and goes on from its %, so there is never a second screen and the bar does not restart.
- **Return visits skip it.** A boot done within 400 ms removes the screen before its card has faded in (the card starts
  fading in at 200 ms), so a warm page shows no loader.
- **Failures on the same card.** While the screen is up, `showFatal` goes to it (the reason told from the message:
  network, WebGL2, GPU, isolation, or the bare error) with Tải lại; after it, the old overlays as before. Isolation is a
  reason only when the error names it: the MMO runs without SharedArrayBuffer (tier B).

## The phone's chat preview replaces the fading chat feed (2026-11-30)

The owner played with the chat feed of PR #155 and still did not know what people were saying: its lines faded after
8 to 12 s and nothing showed between them. Asked for: an always-visible preview of the 'Tất cả' chat on a phone, with
"Trò chuyện" or a tap on the box opening the full sheet. Spec: client.md §9.5 (Chat preview).

- **A persistent plate, not floating text.** The last 3 player lines stay on a small translucent paper plate until
  newer ones push them out; there is no life or fade, so the time-derived fade of the feed (and its `animationend`
  render) is gone. The plate makes the box readable as a "chat box" and tappable as one; the lines keep their channel
  inks and a paper halo, because the plate lets a dark night through.
- **One row a line.** Three fixed rows, ellipsised, keep the plate's height known (about 62 px), which is what lets it
  fit above the chat button under the top banners at 290 px tall and lets the upright banner column start under it.
- **The button stays.** "Trò chuyện" is the button the player already knows and it is the sheet's ✕ when open;
  merging it into the plate would have moved the interact prompt, which sits over the button. The whole plate opens
  the sheet as well, always on 'Tất cả' (a tap on a whisper or party line opening that tab was left out: a tap that
  lands on a different tab by the line under the finger is hard to predict on three 18 px rows).
- **"+N", not a dot.** The plate already shows the newest lines, so a plain unread dot says nothing; "+N" counts the
  lines since the sheet last closed that it cannot show, i.e. how much the player would miss without opening it.
- **The fold is per device**, in `localStorage` like the 'Tất cả' send picker: it is about the screen, not the player.
- **The plate sits over the quest arrow.** The arrow circles the hero and crossed the plate's corner in the e2e run,
  taking the fold's tap; the plate is the steady target, the arrow moves away as the hero turns.

## The rotate screen dressed as the title screen (2026-11-30)

The owner found the upright phone's "turn your phone" screen flat: a beige page and an alarm-red box, the first thing a
player from Facebook or Threads sees. Spec: client.md §9.5 (Portrait).

- **No new picture.** The backdrop is the site's `scene-hearthmere-sm.webp` (52 KB, the home page's first hero scene,
  cached already for a visitor who came from the site), faded into the paper by gradients. It is a CSS background of
  the hint, so a desktop or a phone held sideways never fetches it, and it cannot move the layout. The mark is the
  app icon (`/icons/icon.svg`, the favicon); the name is `app.title` drawn as the title card draws it. No text changed.
- **The in-app card is a note, not a warning.** Its rim is dashed faint pen and its title blue ink with an "i": the
  page cannot turn there, which is no error of the player's. The rotation-lock note keeps its red ring after 4 s,
  since there the player can fix it.
- **The choices carry the weight.** Xoay ngang and Chơi dọc are the largest buttons (60 px, 52 px on short screens),
  each with a pen phone held that way; Mở bằng trình duyệt and Sao chép link are smaller, faint-rimmed and shadowless.

## The map pin's choice on phones: inside the map in every orientation, a finger's tap slop, asked again (2026-11-30)

On an iPhone held upright (#156) a tap on the map drew the pin but no choice came up, so there was no Tự đi tới đó or
Chỉ đường thôi. The touch layout's corner rules for the choice sat inside the landscape media query; upright the
choice kept its touch class but got the desktop transform with no position, which moved it above the map's top edge
where the map's `overflow: hidden` cut it off. Spec: client.md §9.6.

- **The corner rules hold in touch mode everywhere**, out of any media query, and upright overrides them with a bar
  along the edge away from the pin (the zoom buttons are in the top-right corner upright, the bottom-right sideways).
  Rotated mode's frame is a landscape viewport and gets the corner, as before.
- **A finger's slop is 12 px, a mouse's stays 5 px**, chosen at pointer down from `pointerType`. A real tap moves a few
  pixels; at 5 px some taps were taken as a pan and dropped nothing.
- **The ✕ closes, a click on the pin asks again.** A click on the pin used to remove it; with a choice that holds
  "remove" and a ✕ that keeps the pin, the pin itself is the way back to the choice (the map closed and opened, or
  the ✕), and the side list's pin row is the same for a pin hard to hit with a finger.

## The phone's chat feed, and an 'All' chat tab by default (2026-11-30)

The owner asked for the newest chat lines printed straight on a phone's game screen, as MOBA phone games do, and for a
first chat tab that merges every channel. Spec: client.md §9.5 (Chat feed, Chat channels), mmo.md P30 as built.

- **The feed is time-derived, not a timer.** `ChatFeed` picks the lines of the log whose age is under their life
  (8 s, whispers and party 12 s) and gives each a CSS animation with a negative delay of its age when it mounts; it
  renders on a chat line, on the sheet opening or closing and at an `animationend`, never on a frame. The delay is set
  once: CSS adds a changed delay to the animation's start, so writing the age again on each render ran the fade ahead
  and left a faded line in place. A kept line from the history (a server time) fades as much as it has aged.
- **Player lines only.** System lines are toasts already or answers to a line typed in the sheet; offline replies
  answer a whisper typed there; login lines ("X vừa vào game") would crowd a busy World. Those stay in the sheet.
- **The folded chat is only its button.** The last line beside the button (PR 139) is gone: the feed shows it, and a
  row as wide as the bottom strip took taps meant for the ground.
- **Channel colours on a paper halo.** The feed uses the log's own channel inks with a halo of the paper the log is
  printed on, rather than light text with a dark outline: one colour per channel everywhere, and the log's contrast
  (each at least 4.5:1, table in client.md) on any terrain.
- **Where All sends.** A picker beside the field (Gần, Tổ đội, Bang, Thế giới), not a whisper: a whisper needs a
  target, which `/w` and the speaker's name give. It is kept per device, not per character or account, as the touch
  settings are. All never has an unread dot: it shows everything, and while it is open no other tab gets one.
- **Upright, the feed hangs from the top.** In the upright HUD (#156) the controls fill the bottom and the target and
  banners stack up from them, so a feed above the chat button lay under the target frame in every fight. It hangs
  from the top of the banner column instead (under the tracker and party pill), on the right while the party or pet
  frame is open down the left.
- **No muted channels.** The task asked to respect muted channels; the game has no channel mute, only muted players
  ('Chặn chat'), which the feed follows by reading the same log.

## The rotate screen's Xoay ngang / Chơi dọc show at once (2026-11-30)

The rotation-lock card brought up its way out (Xoay ngang, Chơi dọc, Sao chép link) only four seconds after the hint
showed, a delay from when Chơi luôn was a last resort. Both ways to play are supported now (rotated mode and the upright
HUD, the entries below), so the owner asked for them at once. Spec: client.md §9.5 (Portrait).

- **No delay on any touch rotate screen.** The `rotate-escape-show` animation is gone; the in-app card never had one.
  The card's red rim and the icon's nod still come at four seconds: they point at the lock, they hide nothing.
- **Same layout.** The buttons kept their place while hidden, so the hint still fits 390x844 and 320x568 unscrolled.

## Phones held upright get their own HUD (2026-11-30)

Chơi luôn (now Chơi dọc) on the rotate screen let the game run upright, but in the vendored portrait layout: the view
in the top third with an empty paper strip under it, the hero plate as a wide block in the middle, the quest box over
the HP bars, the first-steps card under the skill buttons, the stick half hidden with Trò chuyện on it, and the menu
as a row in the middle of the screen. Spec: client.md §9.5 (Upright).

- **A class and a media query, no listener.** `body.upright` is set once by Chơi dọc (`upright-mode.ts`); every rule
  is `@media (orientation: portrait) { body.touch.upright … }`. Turning the phone sideways brings back the landscape
  HUD untouched, so the landscape layout cannot move with this change. Rotated mode (#153, the game turned inside
  an upright page) is a landscape viewport inside its frame and never matches.
- **The vendored portrait layout is not used, and not edited.** Its split view (the canvas `--view-h` tall with the
  HUD laid under it) does not suit a game whose HUD floats over the view everywhere else. `features/world/styles`
  stays as vendored; the upright rules in `mmo.css` override it (`--view-h` back to the page height, the divider line
  gone, every plate placed again).
- **The compact strip always, upright.** The landscape compact strip's rules are repeated under `.upright` rather than
  shared, so neither layout changes when the other does. 'Giao diện gọn' still decides the menu (bag and ☰, or every
  button in a row).
- **Banners from the bottom up.** Held sideways the banner slot is a stack at the top; upright the top is the strip,
  the minimap, the tracker and the party, so the banners stack up from just above the controls instead, where the
  thumb and the eye already are, and are cut at the party pill rather than laid over it.
- **Sheets attach to the bottom.** Upright a full-screen sheet looked like a page change; a bottom sheet with a strip
  of the view above reads as over the game. The dialogue is only as tall as its content and the chat starts at 30 %
  of the height, so the scene or the HUD's top stays in view.
- **The rotate screen keeps its two choices** (#153, #154): Xoay ngang is rotated mode, Chơi dọc is this layout. Chơi
  dọc is still not stored, so the next visit asks again.

## Rotated mode is the game in a turned frame of itself, not a turned page with remapped input (2026-11-30)

Facebook's browser on an iPhone never turns, so the rotate screen's way out has to be able to draw the game sideways
inside an upright page. Spec: client.md §9.5 (Rotated mode).

- **A same-origin frame, turned by CSS.** The upright page becomes a host that boots no game and holds an
  `<iframe>` of `/play/` on a stage turned 90°. The alternative, turning `#game` and `#hud` in place, would leave the
  page's viewport upright: every media query, `vw` / `vh`, the canvas size, the compact-HUD rules and the sheet
  layouts would read portrait, and every pointer, touch, drag, pinch and minimap point would need remapping by hand
  in the engine and the HUD. In the frame the game sees an ordinary landscape viewport, and the browser hit-tests
  touches through the transform, so none of that code changes and no per-frame work is added.
- **What it costs.** The page loads twice (the host's script is small and boots nothing). The frame has no safe-area
  insets of its own, so the host's stage keeps clear of them. It is same-origin, so storage, the sign-in and
  cross-origin isolation carry over. Fullscreen is not offered in the frame (the Fullscreen API needs
  `allow="fullscreen"`, and a turned page cannot go fullscreen usefully). Real iOS WKWebView behaviour with the
  keyboard over a turned frame is not checked on a device.
- **Two choices, not one.** Both cards offer **Xoay ngang** (rotated mode) and **Chơi dọc** (upright) side by side.
  The owner, playing upright inside Threads, wanted that kept too, and a proper portrait layout is a separate change.
  Chơi dọc only puts the hint away for the page's life: it is not stored, so the next visit asks again and the two
  stored states never conflict.
- **Which way.** Clockwise, read with the phone's top to the left (the usual way to hold a landscape game).
- **Kept per device.** `mmo.rotated` in localStorage (try/catch; `window.name` carries it across the reload when
  storage is refused). Turning the page reloads it (the entry at the top). Since the choice outlives the
  page, it has two ways off (added after #153, which had none and so kept a player who once chose Xoay ngang in the
  turned frame for good): **Tắt** on the host's hint and 'Chế độ xoay ngang' in the touch settings. Both clear the
  key and reload the top page (`window.top`: the switch runs inside the frame), so no state has to be torn down in
  place.

## The phone party frame fits its box (2026-11-30)

On a real phone (landscape, compact HUD) the unfolded party frame of PR #148 overflowed: the touch rule for every
`.btn` (44 px tall, 16 px side padding) made the header's ⋯ and ▴ wider than the 184 px frame, so ▴ and the alone
row's Mời were cut off at the right, the hint wrapped to two lines and the frame's `overflow-y: auto` showed a
horizontal scroll bar. Spec: client.md §9.5 (Party frame) and §11.1.

- **One header line, one small button.** The ▴ is gone: on touch the header itself folds and unfolds the frame, and
  the Party & Guild panel it used to open is the first row of the ⋯ sheet (with Mời and Rời đội). The count reads
  "Tổ đội 1/5" (a touch key, `social.party.headShort`); the desktop keeps "Tổ đội (1/5)".
- **One line per member.** Name and "Cấp n" (or the zone or "Ngoại tuyến") on one line, a 5 px HP bar under it; the
  class moved to the Details card on touch. Alone: "Chỉ có bạn" (`social.party.aloneShort`) and a 30 px Mời.
- **Below 36 px on purpose.** The ⋯ and Mời are 30 px (28 px below 330 px tall), under the 36 px the sheets keep: they
  are HUD buttons in a 184 px column, like the menu row's 36 px icons, and a 44 px one does not fit there.
- **No visible scroll bar** (`scrollbar-width: none`); many members still scroll, and the frame still ends above the
  stick's base. All of it is under `body.touch`: the desktop frame is unchanged.
- **The light strip under the game** in the owner's screenshot is not the party frame: it is the page background
  (`--page`) under a layout viewport that ends about 20 px (the landscape home-indicator inset) above the screen's
  edge (the HUD's bottom controls stand above it too). It is the iPhone home-screen app's gap that #139 fills
  (`app/standalone-gap.ts`, measured only there); no change here. If it still shows on a build with #139 in the
  home-screen app, the measurement missed, and that can only be checked on the phone (headless Chromium has no
  WebKit standalone mode).

## Every app's browser, named or not, can leave the rotate hint (2026-11-30)

The rotate hint stayed forever in Threads and Instagram too, not only Facebook. Spec: client.md §9.5 (Portrait).

- **More tokens, one per app.** `shared/in-app-browser.ts` now also names Threads (its codename `Barcelona`, first
  so Instagram's tokens never claim it), Pinterest, Snapchat, LinkedIn, Reddit, Discord, Telegram, Gmail (and
  Google's `GoogleWv/` web view), the Google app (`GSA/`), KakaoTalk and NAVER. The tokens come from published user
  agents, not from devices we held: a wrong one only falls back to the next rule.
- **An unnamed iOS web view is in-app.** An iPhone / iPad WebKit agent without `Safari/` is an app's WKWebView,
  unless it is Chrome, Firefox, Edge or Opera for iOS (they drop `Safari/` too) or the game opened from the Home
  Screen (`navigator.standalone`, whose agent also lacks it). It gets the generic title. Android's `; wv)` rule stays.
- **A safety net that needs no detection.** On any touch page the rotation-lock card brings up Sao chép link and
  Chơi luôn four seconds after the hint shows, on the card's existing CSS animation clock (no timer in script; a turn
  to landscape and back restarts it; shown at once since the newest entry). A real browser with its rotation lock on gets them too, which is fine: playing
  upright is the player's call. A detected in-app browser keeps its own card.

## Inside an in-app browser the rotate hint says to open Safari or Chrome, and lets the player play anyway (2026-11-30)

A player opened the game from a Facebook post on an iPhone. Facebook's browser (a WKWebView) never turns sideways,
so the rotate hint, with its rotation-lock card, stayed forever. Spec: client.md §9.5 (Portrait).

- **One module for the user-agent check.** `shared/in-app-browser.ts` names the app (Messenger and Instagram before
  Facebook, whose tokens they also carry), with a comment per token; the install guide and the rotate hint both read
  it. It is the only user-agent check besides the iPhone one, and a miss shows the old card (since the entry above,
  with its own way out after four seconds).
- **A warning card, not the lock card.** In-app, the rotate hint shows the open-in-browser card in place of the
  rotation-lock card; a real browser keeps the lock card. Its "open" link is best effort (Facebook may ignore
  `x-safari-https` on iOS), so the copy button and the address on show are always there.
- **Chơi luôn, upright for now.** The owner asked for a way to play that works inside the app. This first step lifts
  the hint for the page's life (not saved) and leaves the game upright; superseded by rotated mode (the entry above).
- **The site pages are unchanged.** They are built ahead of time with no script for this; the game's own page is
  where the player lands from a shared link.

## One Details card for a person, with Follow inside (2026-11-30)

Friends, the party frame, the party tab and the online list each had their own short set of buttons, and only the
player menu (a hero in sight) and the online list could follow. Spec: client.md §11.2, with §11.1, §9.5 and §9.6.

- **One card, opened from every list.** "Chi tiết" on a row opens `PersonCard`, which shows the person (level, class,
  zone, online, party and friend status) and the actions that apply. The rows keep their quick buttons (at most the
  ones they had) and gain Details; the rarer ones (remove a friend, add a friend from the online list, duel, block)
  moved into the card. This keeps the online row on one line and the friend row at three buttons on a phone.
- **Follow reuses the two existing ways.** In sight the card calls the player menu's Follow; otherwise the online
  list's Go to, which takes the gates and follows once there. "Đi tới" is a plain walk to their place that stops. The
  "Đang theo sau X — Dừng" indicator is the walk badge every follow already has; the card adds "Dừng theo sau".
- **The party frame's second tap opens the card.** It used to open Whisper, Go to / follow and Kick under the rows
  (a sheet on touch). Those are on the card now; the frame's "⋯" keeps the player's own Invite and Leave. With a mouse a
  small "Chi tiết" sits beside each member row, because a second click on a target is not something one finds.
- **Live, not per frame.** The card reads the online list once as it opens and merges it with the party and friend
  lists on each draw (the online row first). It never draws per frame; the avatar look-up is one scan of the slots per
  draw.

## The party frame is always on the HUD, a party of one too (2026-11-30)

The owner asked for the party to be on screen and easy to tap whenever the player is in one. Spec: client.md §11.1
and the touch bullet in §9.5; mmo.md §11.2.

- **Keyed on the party, not on the rows.** The old frame listed the other members only, so a party of one (the
  leader after the first invite) showed nothing. The frame now shows whenever the overview has a party, with a hint and
  Invite while alone, and a pending party invite shows as a badge even outside a party.
- **Class and zone in the overview.** A member row says level · class and the zone when it is not ours. The overview
  read them per member with one lookup each; it now does one batched `cards` read (the friends list's), so a party of
  five costs one query, not five.
- **No new socket message.** Joins and leaves reach the others through the overview: read every 10 s while in a party
  (30 s otherwise), and at once when a player in sight carries the party flag against the known list (or a listed
  member in sight lost it), at most every 5 s. A server push would be quicker but needs a new frame on the game node;
  the flag catches the common case (the new member is beside the leader) within a frame or two.
- **Tap targets, second tap acts.** A tap on a member in sight targets them, like a tap on their body; out of sight,
  or once targeted, it opens Whisper, Go to / follow and (leader) Kick. Go to uses the follow when they are in sight and
  the online list's walk otherwise, so there is one way to walk to a player.
- **Folded on a phone.** At 667 × 290 there is about 94 px between the compact tracker and the stick, so the frame is a
  36 px pill with a mark per member and unfolds on a tap; unfolded it stops above the stick and scrolls. On a 1150 ×
  500 desktop the left column has about 240 px, so the frame gives way before the chat's tabs and input (its rows
  scroll; the header stays). The chat used to slide over the party frame there.

## Friends are per character, and a request rides the invite marker (2026-11-30)

A friends list ("Kết bạn"): send, accept, decline, cancel, remove, and a list with online state. Spec: mmo.md §11.8.

- **Between characters, not accounts.** Party and guild membership are per character, and so is everything a friend
  row shows: the name, the realm, the level, the online state, the zone. An account-level list would have to pick one
  of several heroes to show (or leak the others), and would cross realms, which M16 keeps apart. A request across
  realms is refused (`REALM_MISMATCH`).
- **Two rows per friendship.** `friends` holds one row per side, so a list is one index read and removal is a pair of
  deletes in one transaction. `friend_requests` is unique per ordered pair; a request back to someone who asked first
  accepts theirs instead of making a second row. Two lists change under a transaction advisory lock on each id, in
  id order, so racing requests cannot pass a cap and cannot deadlock.
- **Caps: 100 friends, 20 requests sent, 50 waiting.** The waiting cap is higher than the sent one so a popular
  player is not made unreachable by a few spammers as fast; both are checked on the other side too.
- **No block check.** Moderation has mutes (on this device) and bans, no block list, so there is nothing to check. A
  player can decline, and the sender cannot ask again while a request waits. A block list is left for later.
- **Rate limit on the shared limiter.** Party invites have no server limit (one waits per target and expires); a
  friend request lasts until answered, so sending is limited to 20 per character per 10 minutes, keyed like the other
  limits and failing open like them.
- **No new socket message.** `FriendNotice` goes on the target's whisper channel with an `inviteId`, so the game node
  already reads it as an invite (`SocialEvent::Invite`) and sends the marker frame that makes the client read the
  overview. The node needs no change; the overview carries the waiting requests both ways, and a sent request that
  vanished tells the sender to read the list and say who accepted. mmo.md §11.2 said the node did not forward invite
  notices; it did since P30, and the spec now says so.
- **Zone is the last save.** The list shows the zone of the friend's last save; presence (one `MGET`) says whether
  they are online. An online friend saves on every zone entry, so it is where they are; a live roster read per friend
  was not worth it.

## Phone player menu as a sheet, a ✕ to drop the target, and the duel opponent before monsters (2026-11-30)

The owner's iPhone (the home-screen app, held sideways) showed three faults: the player menu cut off and over the
skill buttons, no way to drop a hero as the target, and the Attack button in a duel going for the nearest monster.
Spec: client.md §9.5 (Players, Player menu, Dropping the target, Hostile players), mmo.md §15.10 (Auto-target).

- **The menu is a sheet, not a taller banner.** The card lived in the landscape banner slot, whose `max-height` and
  `overflow: hidden` keep banners off the controls, so its rows were cut. On touch it is now rendered with the other
  sheets (`PlayerSheet` in `SocialOverlays`, `.mmo-panel`): full screen, the HUD hidden under it. A button that acts
  closes it so the player is back in the fight; the desktop card is unchanged.
- **The ✕ alone drops the target.** A tap on open ground is tap-to-move, and a fight moves (kiting, leaving a
  telegraph): dropping the target on every ground tap would lose it each time. So only the target frame's ✕ does,
  on touch only; with a mouse Esc and a click are as before. It stands at the frame's right edge over both rows,
  out of the flow: in the name row it made the frame taller and pushed the auto-walk banner out of the 667x290 slot.
- **Two causes of the duel bug, both client side.** The pickers took monsters only, and targeting a player sent the
  player's wire id, which the server refuses (it takes monsters only), so its old monster target stayed; a cast that
  names no target falls back to it (`skills::request`). Targeting a player now sends "no target" (`0xffff`), and in
  PK the pickers take hostile players (the duel opponent before any monster).
- **Hostility is decided on the client from what it already has.** The zone flags (`AGGRESSOR`, `SAFE`, `PARTY`), the
  hero's PK mode, the duel and the vendettas it declared. A per-viewer `HOSTILE` flag for avatars in the encoder was
  left out: it would run `can_damage` for every pair each tick for a picker read at input rate. The cost is that a
  Party, Guild or Faction foe who is not orange is not auto-picked (their mode is not on the wire); a tap and Attack
  on them still swing. No sim or server change: the server needs no redeploy.

## The online list is one line a hero; the chat tabs one row; a Send button on the phone chat (2026-11-30)

On a desktop at about 1150 px the online list wrapped each hero's buttons onto two lines and the level, class and zone
onto three, and the chat's "Online" tab fell to a second row. On a phone a player who missed the keyboard's return key
could not send a chat line. Specs: mmo.md §11.6, client.md §9.5 (Chat sheet).

- **The panel grows to its rows, not the rows to a fixed panel.** `.mmo-panel.online` is `max-content` wide inside the
  window, so a fourth button (friends) still fits on one line. Where the window is too narrow the buttons move under
  the name together; the details are cut with an ellipsis rather than wrapped.
- **Right of the chat column from 1000 px wide.** The wider panel, centred, covered the chat and its tabs (330 px from
  the left), which the list's Whisper button sends the player to. It is centred in the room right of the column and,
  when wider than that room, reaches over the right column (tracker) instead.
- **Tabs: tighter, not smaller.** 6 px side padding and a 3 px gap put the five channels and Online in the 330 px
  column (1081 px wide and up); narrower windows may still wrap to a second row, which starts on the left.
- **Send keeps the keyboard up.** The button does not take the focus on press (pointer and mouse down are cancelled)
  and the field is focused again after sending; the input asks for the keyboard's Send key (`enterkeyhint`). Touch
  only: on a desktop Enter is the way and the column has no room for it.
## The rotate hint names the rotation lock (2026-11-30)

A player turned an upright iPhone and nothing happened: Portrait Orientation Lock was on, the page never rotated,
and the "turn your phone sideways" hint gave no clue why. Spec: client.md §9.5 (Portrait).

- **The steps of the player's platform, not both.** The hint shows one card: iOS and iPadOS (swipe down from the top
  right, the padlock in a circular arrow; a Home-button note) or the rest (the notification shade, Auto-rotate).
  `appleTouch()` in `install-guide.tsx` picks it, the same check the install guide uses, now also true for an iPhone
  or iPad user agent: platform detection, which the "never read the browser language" rule does not cover. A wrong
  pick still says the lock is on; only the steps differ.
- **A CSS animation, not a timer, marks the card** four seconds after the hint shows: `display: none` stops CSS
  animations, so the delay counts from the moment the phone stood upright, with no script in the loop.
- **Not built: playing with the lock on** (the UI turned 90° in portrait). A separate, larger task.

## The sign-in card fits a phone held sideways (2026-11-30)

On an iPhone in landscape the sign-in card's inputs looked too big, and every screen of it scrolled (Sign in by
173 px at 844x390, Create account by 430 px). Spec: client.md §9.5 (Title cards).

- **Two columns, not a smaller one-column card.** A short landscape screen (`orientation: landscape` and at most
  500 px tall) has width to spare and no height: the title, tabs and Settings take a left column, the form the right,
  each label beside its field. One compact column could not fit Sign in inside 375 px; two fit every screen, Create
  account with a username (the longest, with the no-recovery note) included. The card body is one wrapper element in
  `mmo-sign-in.tsx` so the grid can place it; in the desktop's block layout it changes nothing.
- **Same numbers as the phone sheets.** Inside the safe areas, 8 px clear of the window, inputs 40 px and 16 px (no
  iOS zoom on focus), tap targets 40 px. By window size, not touch mode, so a short desktop window gets it too; the
  desktop at ordinary sizes is unchanged (`pnpm e2e auth-phone` measures the same cards before and after).
- **The create card keeps its preview beside it** on a short landscape phone. Under 760 px wide it went above the
  card as on an upright phone, which left the card 197 px tall at 667x375. It still scrolls: six classes and five look
  rows do not fit 375 px.

## The phone chat sheet reads like the desktop chat, and the iPhone app's bottom strip (2026-11-30)

The owner's iPhone (the installed app, held sideways) showed the opened chat as centred boxed notes under a large
empty area, the tabs on two rows, and a paper-coloured strip under the game. Spec: client.md §9.5 (Chat sheet, The
home-screen app's bottom strip).

- **The vendored landscape rules were the cause.** `features/world/styles/ui.css` lays out `#log` as the reference's
  toast column held sideways (`align-items: center`, each line a boxed note, `pointer-events: none !important`). The
  folded line needs some of that; the open sheet undoes it in mmo.css instead of changing the vendored file
  (look-port.md), including `pointer-events: auto !important` so the log scrolls under a finger.
- **`margin-top: auto`, not `justify-content: flex-end`.** A short log still sits at the bottom, but a long one
  scrolls up to its first line; with `flex-end` the overflow went out of reach above the box (the stray rounded bar
  under the ✕ was the bottom of such a cut line).
- **The sheet keeps the left half.** The other sheets are full screen; the chat stays a sheet on the left so the game
  shows beside it while typing, but takes their title row, 40 px close button and 36 px tabs.
- **The bottom strip is measured, not assumed.** It was about 20 pt on a 402 pt tall screen, the landscape home
  indicator inset, and the HUD's bottom-anchored controls stood above it too, so the layout viewport itself ended short.
  Only the iOS home-screen app measures it (`app/standalone-gap.ts`), and only a gap of at most 48 px on a window as
  wide as the screen is filled, so a browser tab, Android or an iPad window in Split View is left as it was. It could
  not be reproduced in headless Chromium (no WebKit standalone mode): the fix is checked on the owner's phone.

## A readable install guide on phones, and "Play on your phone" on the site (2026-11-30)

The install card on the title screen was small and hard to read. Spec: client.md §9.5 (Installing, The install guide).

- **A sheet, not a card.** The guide is a full-screen touch sheet with big print, numbered steps and one picture per
  step, over the rotate hint as well (z 110), so it reads held upright too. It opens by itself once on the title
  screen, waits for the loading screen, and opens again from the touch settings and the menu. It keeps the old
  localStorage key `mmo.install_hint` (now "the guide was closed or the game installed"), so a player who closed the
  card is not shown the guide again by itself, and the privacy page lists the same key.
- **Hand-drawn pictures, shared.** `shared/install-art.ts` draws a generic phone in the pencil look as SVG strings:
  the game renders them in the sheet and the site's build puts the same strings in the page (`site/render/phone.ts`),
  and the site reads each step's line from the game's locale with `c.ui()`, so the two cannot drift. No screenshot or
  logo of Apple or Google; the share square, ⋮, ••• and an open-out box are generic glyphs.
- **One user-agent check, for in-app browsers.** Touch mode and the platform tab go by features, but the browsers
  inside Zalo, Facebook and the like are only known by their user agent (`shared/in-app-browser.ts`). A match only
  adds a note ("Mở bằng Safari" / "Mở bằng Chrome") above the steps; a miss leaves it out and nothing else changes.
- **Quoted menu labels.** The iOS step quotes the system's own vi label "Thêm vào MH chính"; every other line writes
  "Màn hình chính" in full (docs/i18n-glossary.md). The Android button says "Cài đặt", Chrome's word.
- **e2e pages close the guide.** `Player.open()` seeds `mmo.install_hint`, like `game.cookieNotice`, so the guide is in
  no other flow's screenshots or clicks; `newVisitor({ installGuide: true })` leaves it to open (flows/mobile.mjs).

## A hidden tab keeps its place in the zone: keepalives from the socket's messages, 15 minutes (2026-11-30)

A hidden tab paused its tick loop and so sent nothing, and the server's 10 s idle timeout dropped it: every return
from a background tab cost a reconnect and a world rebuild, and a long outage could end at the modal (#101, after
the reconnect work below). Spec: mmo.md §9.5.

- **Driven by the server's own messages, not a timer.** The server sends a `ZoneDelta` every tick, and a hidden page
  still gets its socket events, so `NetClient.onmessage` runs the keepalive at most once a second. A hidden page's
  timers are throttled, on the main thread (tier D) to once a minute after five minutes, which is past the idle
  timeout; a worker timer would serve tiers A and B only. It adds no timer and no wake-up of its own. When the
  server goes quiet the link is dead anyway, and the tab shown again finds it in 2 s (`WAKE_GRACE_MS`).
- **A still `Input`, not only a `Ping`.** The room repeats the last input it got when one is missing, so a hero
  hidden while walking (the window minimised with a key down: no `blur`) walked on for as long as the socket lived.
  `zone_keepalive` (wasm, `ZoneClient::keepalive`) moves the input clock on by the due ticks and sends one `Input`,
  the last aim with no move and no button, and a `Ping`. The input clock and the lead stay where a shown tab's would
  be: after minutes hidden the client would otherwise be thousands of ticks behind, and the lead (saturating at about
  3.3 s, 64 ticks a snap) would take minutes to catch up, every input late meanwhile. The room counts the ticks with
  no input (`inputs_missing`), which a hidden tab now raises at 19 a second: that counter means "a quiet client",
  not loss.
- **No prediction and no events while hidden.** The prediction starts again from the next delta when the tab is
  shown. Events that came while hidden are not kept (nobody drew them; a shown tab would have played minutes-old hits
  and sounds at once, and the list overflowed). The replica, the owner state, the gear, the journal and the chat are
  kept current, so the tab shown again is current from its first frame. Nothing is drawn or heard (#99 stands).
- **15 minutes, then let go.** A hero in a hidden tab is AFK in the world as in a shown tab nobody plays: it can be
  attacked, and the room saves it every 30 s. A slot held for a tab that may never come back costs a zone's room
  (128 avatars) a place, so `HIDDEN_HOLD_MS` is 15 minutes, the middle of the 10–30 suggested: a meal, a meeting,
  another game's match. Past it the page closes the socket with `wsClose` 4002 (`WS_CLOSE_AWAY`); the server sees
  the client leave and saves, and the page takes the close as a network loss, so the tab shown again reconnects
  (tries wait for the tab to be shown, as before). The debug kit's `__debug.net('hold', ms)` shortens it for a flow.
- **Measured** (`pnpm e2e reconnect`, docs/performance.md "Hidden tab keepalive"). A tab hidden 3 minutes while
  walking comes back in 0.0 s with no reconnect, its hero where it was hidden. Two hidden tabs cost Chrome 7.4 % of a
  core kept alive, against 16.6 % for the same tabs with no socket (noise; renderers 5.2 against 7.1).
- **The flow's own id check.** `pnpm e2e reconnect` waited for `ownId > 0`, but wire id 0 is the first avatar slot. A
  hero that joined the room first never passed it, so it failed on this machine where it had passed elsewhere. The
  check is gone: the zone running means the welcome named the own hero.

## Auto-walk across zones: a zone graph from content, the walk carried through each gate (2026-11-30)

A quest or pin goal in another zone used to end the walk at the first gate (issue 102). Spec: client.md §9.6 "Other
zones".

- **The zone graph is the content's grid, not a table of gates.** Gates are not stored: the terrain generator lays
  them where roads cross a zone side (mmo.md §5.1). Generating 49 zones' terrain to list them would tie content_gen
  to the world generator and its seed. Every side of every zone has road gates with the shipped seed (checked with
  `rb_sim_world --example zone_gates` over all 49 zones), and `content/zones.json` names every cell, so the graph is
  the content's cells joined to the four beside them. Only the level gates are new generated data
  (`story.ZONE_MIN_LEVELS`). The zone's own gate list (`{kind:'gates'}`) still picks the gate, and a side with no gate
  in it is closed for the session, so a seed with a gateless side is walked round rather than walked into.
- **The route is a breadth-first pass from the goal zone**, over 49 cells in tables sized once, asked when the walk
  starts and once per zone it enters, never per frame. Of the gates into a zone one step nearer, the walk takes the
  one nearest the hero. Between two equally short ways, that picks the nearer gate, not a fixed order.
- **Level gates are checked before a step is taken.** A route only passes through zones the hero may enter. When
  there is none, the walk ends at once with "{zone} needs level {level}", naming the first closed zone on a shortest
  way, rather than walking to a gate whose warden turns the hero back. The server's own check at the gate is
  unchanged, so this is only advice.
- **The walk is carried on the page, not on the server.** `AutoWalk` already outlives a zone (mmo-boot keeps one).
  `unbind` keeps the target when the transfer comes on a gate leg, and `bind` of the zone behind that gate picks it
  up once the hero has stood 0.8 s inside that zone's cell, with a fresh A* route. (A fixed delay was not enough:
  the new zone can take longer to load, and a route asked from the old zone's last position fails.) A transfer to any other zone, or after 30 s, drops
  it.
- **In the gate the walk lets go of the hero.** The server freezes a hero for the transfer as soon as they stand in
  the gate, and the transfer reaches the page only after the save. A walk still steering then counted itself stuck
  and gave up before the transfer came, so nothing was carried (the first e2e run showed it). Inside three quarters
  of the gate's radius the walk stops steering and waits up to 10 s; a gate that turns the hero back ends it.
- **The cancel rules stay.** A key, a click into the world, a cast, an evade, a dialogue, a cutscene, death and the
  badge's cancel stop the walk in the 0.8 s between zones too. The earlier choice that "the walk stops at the gate"
  (below) is replaced.
## Default view is Tự do on both inputs (owner, 2026-11-30)

The owner asked for 'Tự do' (`free`), unlocked, as the camera view a phone and a desktop start in (client.md §9.7),
instead of 'Trên cao' with 'Khóa xoay' on for touch and 'Mặc định' for the mouse (the entry below).

- **Only the defaults change** (`DEFAULT_TOUCH.camera`, `DEFAULT_CAMERA` in `mmo-settings.ts`). A fresh device starts
  at the vendored pitch and distance, and keeps the tilt it is dragged to.
- **No migration.** A device that already stored a view (`mmo.touch.v1` `camera`, `mmo.camera.v1`) keeps its choice.

## A camera view setting: presets, a north-up lock, the zoom kept (2026-11-30)

The view could only be dragged and nothing was kept, and the minimap turned while the zone map stayed north-up. Spec:
client.md §9.7.

- **Three presets and a lock, not free sliders.** 'Mặc định' is the vendored view (and the desktop default, so a mouse
  player sees no change), 'Trên cao' is near top-down for a short phone screen, 'Tự do' keeps the tilt you drag to.
  The task named 'Mặc định' as today's view *and* 'Tự do' as today's free drag; the two differ only in that Tự do
  keeps its tilt across a reload, and 'Mặc định' always starts at 0.8 rad.
- **The vendored camera is wrapped, not edited.** `CameraControl` writes the camera's goals (turn, tilt, zoom within
  the preset's range) instead of calling `Camera.rotate`/`zoom`, so `vendor/gfx/camera.js` stays as it came.
- **North up is yaw 0.** The camera then looks along −z, the zone map's up. The minimap needs no change: it already
  draws along the camera's axes.
- **The zoom is kept per preset.** One distance for all presets would make 'Trên cao' no farther than the last
  'Mặc định' zoom. It is stored once a gesture settles, not per wheel tick.
- **Per input, per device.** Touch keeps it in `mmo.touch.v1` (default Trên cao, locked), the mouse in its own
  `mmo.camera.v1` (default Mặc định, unlocked), never the account's `mmo.settings.acct.*`: a phone and a desktop on
  one account want different views.

## Phone sheets, a compact HUD, and the touch rules winning in a production build (2026-11-30)

On a phone held sideways (667 × 290 to 932 × 430) panels opened as desktop windows, banners covered the controls and
the tracker clipped, and the HUD took 30 % of a 667 × 290 screen. Spec: client.md §9.5 ("Compact HUD", "Touch
settings", "Sheets", "Quest sheet", "Banners").

- **The touch rules lost in the live build.** The vendored sheets (`ui.css`, `game.css`) were imported from both the
  title and the zone chunks, so Vite put them in a shared chunk and linked it after `mmo.css` in production: the
  vendored rules won over ours, which the dev server (one sheet per import, in order) never showed. PR 131's map
  sheet rules were affected too. Now `features/world/world.css` `@import`s the vendored sheets in order, the title
  imports it and `mmo.css` starts with `@import '../world/world.css'`, so ours always come after.
- **The mobile flow runs on the production build.** A flow can ask for `web: 'build'` (`E2E_WEB=build|dev`
  overrides it): `vite build` with the debug kit, served by `vite preview`, so CSS order, chunks and minification are
  as deployed. `pnpm e2e mobile` does, so a rule that wins only in dev fails the flow.
- **Every panel is a sheet, and the HUD hides under it.** One rule set in `mmo.css` (`body.touch`) rather than a
  touch variant of each panel: the window fills the safe area, its body scrolls, its buttons are at least 36 px.
  `#ui` is `visibility: hidden` while a sheet is open (`:has()`), so nothing of the HUD shows through or takes taps.
- **The compact HUD is the default, and a device setting.** A slim strip instead of the frame, two menu buttons
  instead of seven, the tracker as a chip: 12.8 % of 667 × 290 instead of 30.3 % (7.5 % instead of 20.1 % at
  844 × 390). The full HUD stays one switch away. The touch settings are per device in localStorage (`mmo.touch.v1`)
  and never reach the account: a phone and a desktop want different HUDs, and the server has no use for them.
- **Banners share one capped column.** Rather than give each banner a place, the auto-walk, the target, invites,
  toasts and the guide stack in one top-centre column that stops above the action buttons and cuts what would go
  further. The guide note waits while an invite shows.
- **The tracker opens a sheet on touch.** Unfolding it in place pushed it under the controls; the quest sheet lists
  every tracked quest with 'Đi tới' per objective. A mouse still unfolds it.

## Windows: the world shader in two stages, programs that compile in the background (2026-11-30)

*The world shader went on 2026-12-03 ("The raymarched world is gone"); the background compiles and the figures' one loop stay.*

Issue 119. On ANGLE D3D11 (Chrome and Edge on Windows, most players) a first visit never reached the world: FXC, the
D3D shader compiler ANGLE hands its HLSL to, took 65–87 s on the world shader and the page waited on it, then the GPU
watchdog killed the GPU process. Measured causes and what changed (numbers in [performance.md](performance.md),
"Windows (geekom), the shader compile"):

- **FXC inlines every function call, and its time grows with about the square of the code.** The world shader called
  `propSdf` (every prop's SDF, 34 of them) eight times: the march, two shadow marches, four normal taps and the "open"
  tap. `traceScene` (`passes/world.js`) runs the march, the taps and the sun's shadow march as phases of one loop with one
  call; the entity shader's march and normal taps are one loop too (`passes/entities.js`). Each phase takes the same
  steps in the same order with the same limits. A loop starts at `uZero`, a uniform never set (so 0) that the compiler
  cannot see through, so it is not unrolled. The world shader went from 667 KB of D3D bytecode to 273 KB, the largest
  figure from 205 KB to 113 KB.
- **Both merged loops are for D3D11 only.** The world's one loop cost about 10 % more GPU time in the world pass on the
  780M, so only the D3D11 trace stage below uses it. The figures' one loop did not cost more there, but on ANGLE Metal
  (an M4) it moved pixels of the ink lines and made most creature figures 3 to 11 % dearer in the entity pass
  ([performance.md](performance.md) "macOS: the merged loops"). So the renderer picks both forms from the renderer
  string (`ENT_ONE_LOOP`, `WORLD_STAGE`), and every other platform, the Mac included, compiles the reference's march,
  `entNormal`, `marchScene`, `propNormal` and `shadowMarch`. A preprocessor branch: a machine compiles one form.
- **ANGLE compiles a program with several outputs twice.** The pixel shader it builds at link writes the first output
  only (`GetDefaultOutputLayoutFromShader`); a draw into four targets builds another, whole, on the GPU process' main
  thread at the first draw (the page and the browser's compositing stop meanwhile, and a long one trips the watchdog).
  So on D3D11 only (`WorldPass.split`, chosen by the renderer string) the world pass is two programs: a trace with one
  RGBA32UI output (it links in ANGLE's worker threads, with the SDFs) and a shading stage that reads it (its draw-time
  build has no SDF and no march). The packing rounds the prop normal to 16 bits a component, open to 10 bits and the
  sun's shadow to 16: below a visible step. macOS, Linux and Android keep the one pass. The world target's outputs are
  reordered (sheet first, lay last) so that ANGLE's link-time build, which writes only output 0, is quick.
- **Padded draw-buffer lists missed the link-time build.** `Target.bind(1)` passed `[ATT0, NONE]`, which never matches
  ANGLE's `[ATT0]`: the effects program compiled again on its first draw (the 0.7–1.1 s "first fight" hitch). The list
  is now only the buffers drawn (the same GL state).
- **No status read before the driver is done.** `Program` (`gl.js`) links without asking `COMPILE_STATUS` or
  `LINK_STATUS`; `poll()` asks `KHR_parallel_shader_compile`'s `COMPLETION_STATUS`, which does not wait. The renderer
  starts what a first frame needs (world, post chain, minimap, the humanoid figure, gear, sprite composite), draws
  nothing until those are linked (`Renderer.ready`), and starts the other 40-odd programs after its first frame; a figure
  or effect whose program is not linked yet is left out of its frames. A Graphics change draws with the old world
  program until the new one is linked. Without the extension it waits, as before.
- **A loading screen** (`graphics-ui.tsx`, en and vi) covers the page until the second world frame is drawn, with a
  pencil and a bar that move by CSS transforms. **A lost WebGL context** shows a notice with Reload instead of a white
  page; the renderer stops drawing (it does not rebuild its GL objects, so the page reloads).

- **The figures are warmed on the title.** A figure program (two outputs) is also built again at its first draw, 0.3–2 s
  each on the GPU process' main thread: the zone stalled 0.7–4 s on its first story objects and creatures. On the title
  (a first visit signs up there) `PencilView.warmNext` draws one figure program a time, a pixel of an empty instance into
  the figure target, story objects first. Warming all 40-odd at the loading screen would hold it about 25 s longer.

Left: a player who enters the zone within seconds of the title can still meet a figure that was not warmed yet (a short
stall the first time it shows). The loading screen waits for the second frame on every platform.

## The map on a phone: map left, list right, labels thinned (2026-11-30)

At 844 × 300 the map sheet ran off the bottom of an iPhone (its height was `min(720px, 100vh - 32px)`, and iOS's
`100vh` is taller than the visible page). It also drew a 148 px square map under its own hint, with zoom buttons
nearly as tall as the map. Spec: client.md §9.5 ("Map").

- **Two columns, not a stack.** A phone held sideways is wide and short, so the map takes the left column at its full
  height and everything else (title, close button, list) goes on the right. The map is about 546 × 255 at 844 × 300,
  instead of 148 × 148.
- **The canvas is no longer square.** The view keeps its width and height separately; the scale is the short side
  over the zone's size times the zoom, so a square canvas (the desktop) draws exactly as before.
- **Labels are thinned by rank, only on touch or on a small map.** Overlapping labels are left out in a fixed order:
  towns, places, warfronts, hunting areas, folk, regions. The desktop map keeps every label, so it looks unchanged,
  though a few labels still overlap there as they did before.
- **The pin choice moves to a corner.** On touch it opens in the top corner away from the tap, inside the map, not
  under the finger.
- **The other sheets were checked, not changed.** Bag, character, skills, journal, menu and settings already fit at
  844 × 300 and scroll their bodies (`docs/playtest/runs/mobile/check-sheet-*.jpg`).

## The game installs as an app, and the phone HUD fits 300 px tall (2026-11-30)

A phone plays best from the home screen (no browser bars), and an iPhone held sideways in Safari keeps only about
286 to 300 px. Spec: client.md §9.5 ("HUD", "Installing").

- **A manifest and no service worker.** `/play/` is the app (start and scope), `display: fullscreen` with
  `standalone` as the fallback, landscape. Chrome installs without a service worker, the game has no offline mode,
  and a worker in front of the page could cache the API or the socket by mistake, so there is none (privacy.md still
  holds: no Cache API, no worker). The installed app gets the same `_headers`, so it stays cross-origin isolated:
  checked in Chrome (CDP `Page.getInstallabilityErrors` lists nothing but `in-incognito`, the test browser's) and in
  the iOS 26.3 Simulator's home-screen app (`crossOriginIsolated` true, `SharedArrayBuffer` a function,
  `navigator.standalone` true; it reports `display-mode: fullscreen`, not `standalone`).
- **The install card goes by features.** iOS has no install prompt, so where `navigator.standalone` exists (WebKit
  only) the card shows the Share → Add to Home Screen steps; Chrome's `beforeinstallprompt` gives a button instead.
  It is only on the title screen of a touch page, left of the sign-in card, and one localStorage flag puts it away
  for good. It is never in the HUD, where every corner is taken. (Replaced by the install guide sheet, above.)
- **The right column is the minimap only.** Social, House, PK mode, Ladders and the mail count left their button rows
  under the minimap for rows of the menu sheet; the zone's name folds into the ring's foot (the clock is not shown
  on touch). This frees the space over the skills on every phone, so no "hide while the guide shows" rule is needed.
- **The game page cancels the browser's zoom itself.** iOS Safari ignores `maximum-scale=1` and `user-scalable=no`
  (an accessibility choice), so on an iPhone a quick second tap on Attack or a skill zoomed `/play/` in (the iOS 26.3
  Simulator: `visualViewport.scale` 1.6 after one double tap). `touch-action: manipulation` on the page and the HUD
  buttons and `preventDefault` on WebKit's `gesture*` events and `dblclick` (`app/no-page-zoom.ts`) keep it at 1
  after three double taps. Only `/play/` does this; the site pages stay zoomable.
- **The tracker starts folded** on touch: a phone's first view is the world, and the title is one tap from the list.
- **The Simulator cannot draw the game.** Its WebGL refuses the float render targets of the vendored pencil pipeline
  (`Render target incomplete: 0x8cdd`) although it reports `EXT_color_buffer_float`, so the Simulator checks stop at
  installing and isolation; drawing in the installed app on a real iPhone is still to be checked.

## Touch mode on phones and tablets, and a nearest-monster picker for the keys (2026-11-30)

Issue 122. A phone or a tablet held sideways plays with a stick, an Attack button and a compact HUD; on a PC a skill
key with no target and Tab pick a monster. Spec: client.md §9.5 (rewritten: the twin-stick `TouchDevice` and
`features/controls` it described were the arena shooter's and are gone).

- **The mode goes by the input, not the device.** `(pointer: coarse)` at start or the first finger turns it on, a mouse
  press or a key outside a text field turns it off, `?touch=1|0` holds it. No user-agent sniffing: a tablet with a
  keyboard and a trackpad gets the desktop HUD the moment it is used that way. The desktop layout is untouched; every
  touch rule hangs off `body.touch` (the vendored sheet already laid its touch HUD out by it; the additions are in
  `mmo.css`).
- **One picker for the button and the keys.** `target-pick.ts`: the zone loop fills a preallocated list of the live
  monsters in view each frame, and Attack, a skill key with no target and Tab read it. Players are never in it, so
  neither the button nor a key can start a fight with a player by accident (PK stays a deliberate click or tap on
  them). A skill key picks within the skill's own range (at least 8 u, the server's assist rule), Attack within 11 u,
  Tab within the 40 u the server allows a target, among what is drawn on the screen.
- **Quest objects are click and tap targets.** This closes the gap left on 2026-11-30 ("New-player guidance leads
  with the mouse"): a click or a tap on a board, a book, a plate or inside a quest spot's ring walks up and uses it,
  through the click-talk walk (`goalUse`). It needs no new pick target in the renderer: the quest store already knows
  each object's place and reach, so the ground point under the pointer is matched against them. The hints say so.
- **Phones start lighter.** A page that starts in touch mode builds the view `compact`: Graphics Auto starts at the lite
  render scale (0.62) and climbs no higher than the desktop start (0.8). This is a marked local change in the vendored
  `renderer.js` ([look-port.md](specs/look-port.md)). An explicit Graphics choice is kept.
- **Left out.** Portrait play (a hint asks to turn the phone), rebinding, and a gamepad.

## Wanderers: a separate service that plays real characters (2026-11-30)

Issue 116. When real players are online, one or two computer-played characters ("wanderers") come into their zone,
near their level, hunt, loot, take quests, chat a little and log off again. Spec: mmo.md §11.7; settings:
docs/deploy.md (Wanderers).

- **A separate service, as the load bot plays.** `rb_bin_wanderers` signs in, enters and plays through the REST API
  and a zone socket with `rb_sim_netcode::zone::ZoneClient`, like `rb_bin_loadbot` and the web client. No NPC-avatar
  kind was added to the sim, so the zone rooms, interest, saves, the online list (#115) and the World login line
  (#114) treat a wanderer as any hero, and the room's cost is that of one more player. The service is the game image
  with another entrypoint (`wanderers` in both prod compose files), 2 tokio workers, a 96 MB limit.
- **A reserved account per slot, a server-only flag.** The usernames `wanderer.<slot>` cannot be registered (the
  username shape refuses a dot); the internal routes that make the sessions and set the characters up need
  `WANDERERS_KEY` and answer 404 without it. `characters.wanderer` (an additive migration) is read only on the
  server: no DTO the web client sees carries it, so a player cannot tell from the wire.
- **Kept out of the economy and the rankings in the rules, not only in the bot.** The sim refuses a wanderer the
  market and stash clerk, trades, duels, vendettas and PvP damage either way (since 2026-12-05 Free-kill hurts one, and it takes some duels); ladders, season standings, the house
  cup and the demand read leave the flag out. The bot itself never mails, lists or invites. A request to it gets a
  short decline from the pool, or no answer, as a busy player would.
- **Chat is data, rare, and turn-based per zone.** The lines are `content/wanderers/<lang>.json` (Vietnamese
  without diacritics with typos and slang, 260 lines; English 61), validated and compiled by `rb_bin_content_gen`.
  They are game content but not `content/text`: they are not translations of one key, and a wanderer speaks one
  language. One shared turn per zone allows a line about every `WANDERERS_CHAT_EVERY_S` (180 s); a reply never goes
  to the same player twice in a row and at most one per 45 s.
- **They walk the auto-walk's routes.** A wanderer goes to a hunting ground of its level (content `spots`) along
  the same A* the web auto-walk asks (`terrain::path`, client.md §9.6), by stick input, so the server checks it as
  held keys. A straight walk stuck on the first town fence. The finder's tables are the size of a zone's grid
  (about 5 MB), so the service holds one for all wanderers behind a lock; a search is asked only for a new goal, at
  the end of a route or when stuck, at most once per 2 s each.
- **Reset by delete, not rename.** Every `WANDERERS_RESET_S` (3 days) a slot's characters are purged with all they
  own and the next one gets a new name, so no old wanderer gathers a history. A purge is refused while the character
  is online, so it runs at the start of the next session.
- **A name keeps its level, never down (2026-12).** Players spotted wanderers because one name showed lv 8, then
  lv 31, then lv 12: a random slot was bent to the level of whichever player it was sent to. Now a level never goes
  down and rises at most 1 per session and 1 per 2 h; the director sends a zone the free slot whose character is
  closest to the wanted level; a character more than 5 above or 4 below it is retired (reset, new name at the wanted
  level), and a retired name rests 24 h. State is in memory (`levels.rs`), so a restart only loosens the caps.
- **A busier early game (2026-12).** A player saw only 1 to 2 wanderers. Defaults are now `WANDERERS_MAX` 48,
  `WANDERERS_PER_ZONE` 8 and the new `WANDERERS_PER_ZONE_MIN` 4 (a zone wants 4 to 8, hourly). Below its minimum a
  zone gets the next wanderer about 15 s after the last, so a newcomer sees 4 within about a minute; above it, the
  old minute. They are placed 12 to 60 m from the player (was 35). When every pool name rests (48 slots, 157 names),
  the longest-retired names no slot holds are offered rather than none. Each wanderer is a real socket: at most 8 in
  a zone against the 80-player soft cap (two thirds of 120) and 128 avatars; 512 accounts. Wanderers of one zone
  spread over the hunting grounds (fewest taken first, and away from the player they were sent to), so they do not
  take every kill a player is chasing.
- **On by default, one switch.** `WANDERERS_ENABLED` defaults to `true` in the compose files, but the service also
  needs `WANDERERS_KEY`, which is empty by default: a deploy that has not set the key runs without wanderers instead
  of failing to start.

## New-player guidance leads with the mouse (2026-11-30)

Owner feedback: W A S D is secondary, players mostly use the mouse, and the opening guidance should say so.

- **Words.** The First steps hints (`quest.hint.*`), the title-screen line, the Keys list (mouse rows first), the site's
  Controls list and the first tutorial quest hints (`content/text`) name the click first; W A S D and E appear only as
  an optional alternative. Each mouse action was checked in `mmo-zone.ts`: a click on the ground walks, on a creature
  attacks, on a person walks up and talks, right-drag turns the view, the map's Walk there button and the tracker arrow
  auto-walk, and the HUD menu buttons open the sheets.
- **One gap closed.** A click on a far person only walked and showed "Walk closer"; it now walks up and opens the talk
  on arrival (`goalTalk` in `mmo-zone.ts`). The stash chest is an NPC (Pell): a click opens his talk (verified by `pnpm e2e click-talk`), and his "Open the market" button opens the stash.
- **Gap left.** A quest object (a board, a book, a gold plate) is not a click target in the world: the hero walks up
  (ground click, map or tracker auto-walk) and clicks the "E" prompt button that appears, which already works. The
  hints say "click the prompt (or press E)" for those. Clicking such an object in the world to
  walk up and use it was left out (a new pick target, the renderer's job).

## Online list and Follow: a cache roster, and the auto-walk follows (2026-11-30)

Issue 115. Online players ("Người chơi trực tuyến") opens from the Social panel and a button by the chat tabs; Go to
("Đi tới") walks to a hero and follows them; the player menu has Follow ("Theo sau"). Spec: mmo.md §11.6, client.md
§9.6.

- **A roster in the cache, not a table.** Each game server writes its loaded heroes to `mmo:roster:<server_id>` on its
  2 s heartbeat with a 6 s TTL, and the API reads the configured servers' keys at once. Nothing new is stored in
  Postgres and a dead server drops out by itself. The position comes from a round-robin `ZoneEffect::Seen` (one slot
  per tick), so the room pays a constant, tiny cost and no new message per tick.
- **Positions only for the same instance.** Players elsewhere see name, level, class, zone and marks; `x`/`z` are
  returned only to a caller in the same zone instance, where the hero is drawn anyway.
- **Follow is the auto-walk.** No new movement path: it is `AutoWalk` with a moving goal, the same A*, guide line,
  stuck checks and stop rules, plus Esc and the hero leaving. The goal comes from the drawn avatar when in view (each
  frame, no allocation) and from the list (every 3 s) otherwise. The server is never asked to move a hero toward
  another, so no new server rule was needed.
- **Another zone: the gate leg, then a 30 s resume.** A zone a road gate leads toward gets the existing gate walk;
  after the transfer the follow resumes when the list shows the hero in the new zone. A zone no gate reaches (a
  dungeon) disables Go to and names the zone.
- **Polling only while used.** The client polls every 3 s while the panel is open, a follow runs or a resume waits.
- **Switches.** `ONLINE_LIST` and `FOLLOW` in `features/mmo/online.ts` hide the button, the panel and the menu entry.

## Chat history in Redis, read over REST; a World line at login (2026-11-30)

Issue 114. A player who joins sees the last public lines, and World says who came online.

- **Where:** capped Redis lists `mmo:chat:hist:<scope>` (50 lines, 7-day idle expiry), written by the game node on its
  side runtime after the publish (`ChatHistory` port, `rb_game_app::CacheChatHistory`). Redis because the nodes share it
  and it outlives a node restart at no new cost; Postgres `chat_log` (the report archive) was not used: it has no index
  by scope, and a read per join would hit the database. A Redis without persistence loses the history on its restart.
- **What:** World (login lines), Zone (what the World tab sends), Party/Raid and Guild. Say and Yell stay room-local
  (keeping them would need a list per channel instance and a read path into the room), Faction is not kept, Whisper
  never is.
- **Delivery over REST, not the wire** (`GET /v1/mmo/characters/{id}/chat-history`): fifty lines at join would overrun
  the 32-deep social queue and change the netcode. The API filters senders under a mute or ban in force; the client
  filters its own mute list and merges by time. The key and line format are named twice (`rb_game_ticket::mmo` for
  the node, `rb_mod_social_port` for the API) because a module may not use `rb_game_ticket`.
- **Login line:** decided by the API at `/enter` (`CharacterDto::announce_login`), where it knows whether the same
  character was already online; the node publishes a marked World line (`\u{1}online`, level as
  the text) that the client words through `t()`. `MMO_LOGIN_ANNOUNCE=false` (API) turns it off. A hero whose node
  died without clearing presence is announced on its next entry only after presence expires.

## Health bars over heroes: on by default, a setting hides them (2026-11-29)

Issue 110. Heroes showed a bar only while hurt, and our own hero none. Settings > Health bars over heroes (On by
default, `MmoSettings.healthBars`, per device) draws a small bar over every hero, full health included.

- **Our own hero gets the bar alone** (`.np.bare`, `mmo.css`): no name, no level, unless the name has a PK colour, which
  shows the whole plate as before. Off returns to the old behaviour (a bar only below full health, no own plate
  without a PK colour).
- **No new per-frame cost**: the plates stay pooled; the flag only decides one `display` write, made when it changes
  (`PlateNode.barOn`). The zone reads the setting through `MmoZoneHandle.setHealthBars`.
- Quest marks and the duel UI sit on other nodes (NPC plates, the hero panel) and are not covered.

## The player menu is a right click, a long press or the target frame (2026-11-29)

Issue 107. A left click on a player used to target them and open their card, so click-moving through a crowd threw the
card over the screen and a duel or PK fight meant clicking the opponent again and again through it. Frontend only; the
server rules in `pvp.rs` are unchanged.

- **Left click on a player targets only.** The click that used to open the card now swings when a hit is lawful as far as
  the client can know: the duel with that player is on, or the hero is in a PK mode other than Peace and the player is
  not in the party. The server pursues monsters only (`monster_ref_live`), so the swing is the basic attack aimed at the
  player's point, with a walk toward them when they are more than 4 units away. The server still decides whether it hurts.
- **Right click opens the card**, on release with at most 4 px of travel since the press; past that it was the camera
  orbit as before. A press held still for 0.5 s with a finger (10 px of slack) does the same on touch; a tap only targets.
- **The target frame has a "⋯" button** for a player target (`hud.targetPlayer`, `HudActions.targetMenu`), the way in for
  a trackpad or any pointer without a right button.
- **A hint, once per browser** (`mmo.hint.player-menu` in `localStorage`, set when it is shown, in try/catch): "Right-click
  a player to open the menu." or, when the targeting press was a finger, "Press and hold a player to open the menu."
  It shows 7 s under the target frame and goes away when the menu opens.

## A cooler 60: held frames while the camera stands still (2026-11-29)

Issue 100: at 60 fps the GPU sat at 85–100 % busy in town and the field on an M2 at default settings, and the "Heat"
entry below found no setting that cools it without a visible change: Auto's floor still cost about 11 ms a frame.
Measured first (`pnpm e2e render-perf`, pinned at scale 1): the world pass (14–15 ms) and the final pass (8–10 ms)
were three quarters of a still town frame, and both draw the same picture again while the camera does not move.
Numbers in performance.md, "Held frames".

- **Held frames** (`packages/renderer-three/src/pencil/held-frame.js`). While the camera, the reveal, the paper, the
  size, the quality and the world textures are unchanged, the world and ink passes keep their targets and redraw only
  some tiles of a 16 × 12 grid: one band of rows a frame in turn (6 frames for the whole screen), and the old and new
  footprints of each shadow caster or light that moved, came or went. The world half of the final pass is kept in an
  RGBA8 "paper" target at the canvas' size (FINAL_FS compiled with `PAPER_ONLY`) and redrawn over the same tiles,
  padded by what the final pass reads around a pixel. A small composite pass lays the figures, the hurt edge and the
  minimap over it, with FINAL_FS's own code. The entity, gear and fx passes are drawn every frame as before. Anything
  else draws a whole frame through the unchanged code (the default compile of FINAL_FS is the same).
- **What it changes, and why that is accepted.** A still shot is the same picture: held against whole over 30 frames,
  mean difference 0.05–0.09 of 255 and 0.15–0.29 % of pixels over 8, at High, Medium, Low and Auto
  (`__debug.heldCheck`); the pixels over 8 are props the world pass sways with time, caught at another phase. What the
  world pass moves with time on its own (cloud shadows and the sky's clouds, the water's bands and wave lines, the
  props that sway or glow with time: trees, reeds, banners, rune stones) updates at 10 Hz in a held frame instead of
  60. That motion is slow (a cloud moves under a pixel a frame, a tree sways a few pixels a second). Figures,
  critters, pets and skill fx are not in the world pass and stay at 60. Toggling Dark nights (#109) changes the drawn
  night at once, a jump: that frame is drawn whole.
- **Crowds, fights and walking draw whole frames.** A frame with more than 60 % of its tiles dirty is drawn whole, and
  so are the next 30 (no flicker between the two paths in a busy scene). The 40-figure market, the boss fights and a
  walking hero cost what they cost before: this is a still-camera saving.
- **Auto leaves held frames out.** adapt() steps the scale by the frames drawn whole, so a still town does not climb to
  a scale that the first step of the hero cannot hold. In a still scene Auto now holds its start scale (0.8) where it
  used to drop to 0.68–0.73. The cost: after a fight has lowered it, standing still does not raise it again; the next
  walk does.
- **For every Graphics tier.** Held frames hold at High, Medium and Low alike, so nothing is behind a tier; the debug
  kit's `heldFrames(false)` turns them off for an A/B run.
- **Memory:** the paper target is made on the first held frame, about 20 MB at 2880 × 1800 (High on this MacBook).
- **Measured with watts and clock, not only busy.** The M2 lowers its clock until the GPU is about 70 % busy at any
  load (`ioreg`'s busy share is relative to the current clock), so busy % alone hides the gain. `pnpm e2e power` and
  `render-perf` now read the GPU's watts and mean clock from IOReport (`scripts/e2e/lib/gpu-power.c`, no root).
- **Not done:**
  - Baking the ground's shadow march into a texture: a cheaper whole frame, but the shadows would then be sampled,
    not marched, a change of the look.
  - Reprojecting the last world frame while the camera moves (walking): a redesign with its own artefacts at edges
    and under moving casters.
  - Merging the ink pass into the final pass: under 1 ms.
  - A GPU-time budget for Auto: tried in "Heat", it sent Auto to its floor.

## Night: the rules stay, the dark look outdoors is a setting, off by default (2026-11-29)

Issue 106. The outdoor night was too dark to read roads and monsters. The owner kept every night rule (mmo.md M15:
night aggro, damage, pay, night spots, elite chance, night-only quests, all on the server's real hour) and turned off
only the look.

- **Outdoors the drawn night stops at `READABLE_NIGHT` (0.4)** (`pencil-env.ts` `updateEnv(..., nightCap)`,
  `PencilView.setNightCap`): the night strength the shaders read is held there, a light blue tint with stars and the
  moon, lamps lit softly. The hour itself is untouched: the sun, the moon as key light and fireflies follow the real
  night (`env.hourNight`), and the HUD clock, the night sounds and everything the sim decides keep the real hour. A
  clamp, not a new shader: no cost.
- **Settings → Dark nights** (en "Dark nights", vi "Đêm tối"), Off by default, stored with the other settings; On
  draws today's full night outdoors.
- **Dungeons, raids, rifts, lairs and events** (any zone key not `ow:`) keep the full night. Found: they have no
  lighting of their own. The client draws them with the same pencil world and the same world hour as the overworld
  (bright at noon, full dark at midnight), while the server never applies night rules inside them
  (`stakes::night` is 0 outside the overworld). Kept as it was; a fixed cave darkness would be a look change of its
  own.
- **The HUD clock now says Night from sunset (20.5) to sunrise (5.5)**, where the rules' night factor passes one half.
  The table from procedural-rpg called 0 to 5 o'clock Dawn, so at midnight the clock read Dawn; with the dark look
  gone the clock is how a player knows the night rules apply.

## Heat: a frame cap, quiet screens at 30, nothing drawn or heard while hidden (2026-11-29)

The game made machines hot. Measured (`pnpm e2e power`, docs/performance.md "Heat"), not guessed: the GPU sat at
95–100 % busy on every screen, the sign-in card and the hero list included, because Auto (adapt()) climbs until frames
come late and the browser draws every display refresh; on a faster display (or Chrome's 60 Hz cap taken away) the
page drew as fast as it could, 100–116 % Chrome CPU behind the Esc menu or the map. A hidden tab kept the audio thread
working on silence, and a page that the browser still gives rAF while hidden kept drawing.

- **A frame cap, default 60** (`FramePacer`, `packages/engine/src/clock/frame-pacer.ts`): Settings → Frame rate
  (below Graphics), 30, 60 or Unlimited (en and vi), stored with the other settings. The engine's loop, the title's loop and the
  hero preview all go through it. It draws the rAF ticks nearest the cadence, so a 60 cap on a 120 Hz display draws
  every other refresh instead of every one.
- **Quiet screens draw at 30**: the title and hero list (the hero preview shares the WebGL context), the Esc menu,
  Settings, Account and the zone map over the world, and a window without focus. The bag, the character sheet and
  the other panels keep the setting: the world still moves beside them. The zone map's own marks redraw at 30.
- **Hidden: nothing drawn, nothing heard.** The frame loops return at once while `document.hidden`; the audio fades
  (as before) and the `AudioContext` is suspended 0.4 s later, and also while muted (`docs/audio.md`).
- **Auto keeps its look under a cap.** adapt() reads its frame time against the cap's interval (a 30 cap is not 'slow
  frames'), and does not climb under a cap slower than 60. It also steps down when frames drop at 60 with no step up
  to undo (the start scale on a heavier screen): it used to sit there, the GPU flat out at 52–55 frames a second.
- **The pixel ratio needed no new clamp**: High 2, Medium 1.5, Low 1, and Auto's follows its scale (round 1 of the
  pencil renderer).
- **Not done, with its cost: a GPU-time budget for Auto.** Holding the GPU to about 60 % of a frame by fence timing
  sent Auto to its floor (scale 0.45, ratio 1) everywhere, a visible change, and the GPU still read about 70 % busy
  at 60 fps (`docs/playtest/runs/power/auto-gpu-budget-60`): even the floor costs about 11 ms a frame at 1440 × 900 ×
  2. Cooler at 60 fps needs a cheaper frame (a half-rate world pass reprojected between frames, a cached world layer
  while the camera is still), a redesign, not a setting. 30 fps (the setting, or Low) is the cool choice today.
- **Leaks:** `pnpm e2e soak` (30 min of walking, panels, transfers, fights, reconnects and re-entries) found one: the
  DOM grew by about 8,300 nodes an hour. `pnpm e2e leak-dom` (each action three times on its own) traced it to zone
  entry: every zone makes its own `Plates`, whose pool appends 32 floater divs to `#floaters`, and nothing removed the
  last zone's. The zone start now clears `#floaters` with the plates (`mmo-boot.tsx`). The heap, listeners, audio
  nodes, the one `AudioContext`, live WebGL objects and the worker's memory held flat; numbers in performance.md.

## Quests easy to follow: words that say where, gold marks in the world, an area on the map

Players said quest items were hard to see and quests hard to do without guidance. Playing chapter 1 as a new player
(`pnpm e2e story-ch1`) and reading every objective line showed why.

- **Where the words came short.** A line said "Gather Oak Plank" and nothing more: no place, no source, no way to
  find either. A collect only counts the bag, so it needed no `area` and most had none; a kill counted anywhere had
  no mark at all (m2_07's 12 inkbound). The line now says the place and which way it lies from town ("The Orchard
  Wall, south-west of Hearthmere"), the monster a material drops from, and where the NPC of a talk or hand-in
  stands. The compiler works these out (`foes`, `near`, `dir` in `content-story.ts`) instead of the content saying
  them twice, so they stay right when a spawn or a drop table moves. They are client words only: `content.bin` and
  `CONTENT_FORMAT_VERSION` do not change.
- **A hint per stage, as text.** The rest ("about every other one drops a plank", "press E at the new bench") cannot
  be derived, so each stage may have `quest.<quest>.hint.<stage>` in the text bundle, shown under the objectives.
  It is text, not a table field: prose lives only in `content/text`, a missing one shows nothing, and the compiler
  refuses a key that names no stage. Chapter 1 has one for all 61 stages, in English and Vietnamese.
- **m2_06_whiting_bench took 125 s against 39 s expected.** Oak planks drop only from Bristlehogs, which stand at one
  spot about 250 m south-west of the plaza, at 40 %. The objective had no area, so no mark, and the line gave no
  source. Four planks at 40 % need ten kills on average with a long tail, which is the spread the runs show
  (125, 39, 31 and 43 s). Fixed with an `orchard_wall` area and mark at that spot, the words above, and the chance at
  60 % (about seven kills). m2_01's word scraps got the `cellar_steps` area for the same reason. m1_06 has the same
  luck problem: five Feverfew and three Millrace Mint at 35 % each need about 23 kills, and one run took 141 s against
  55 s for the one before. Both are now 50 % (about 16 kills). Measured with `pnpm e2e story-ch1` (Apple M4,
  the kit's level 20 hero): whiting_bench 43 and 45 s before, 34, 29, 26 and 48 s after; m1_06 55, 141 and 34 s
  before the herb change, 6, 23 and 38 s after. The whole chapter passes; `E2E_LOCALE=vi` gives the Vietnamese shots in
  `docs/playtest/quest-clarity/`.
- **Marks in the world for this hero only.** `quest-glow.ts` rings what the open objectives ask for in gold, with a
  bobbing star over it (a new `quest` effect that ignores `life`, so it can be held). It uses the pencil effects pool
  and moves held particles, so a frame allocates nothing. A drop's payload kind already arrives in `ZoneMeta.ACTION`
  and its material in the info, so no wire change was needed. It reads the flags from the same rule the marks use
  (not done, the first of an `in_order` stage), and only within 48 m: the map shows the area beyond that.
- **An area on the map, not only a pin.** A kill or collect spread over an area washes the area in red on the map and
  the minimap (a radius blip kind in the vendored minimap shader, marked `brushwild-online`).

## Auto-walk to quests and map pins: the choices

The behaviour is in [client.md §9.6](specs/client.md#96-auto-walk). These are the choices the task left open.

- **Steered by the stick, not by click-to-move or a server path.** The walk writes the same unit `moveX/moveY` the
  movement keys write, so it can never be faster than held keys. The server sees ordinary input and checks it the same
  way. There is no new server message and no position the server has to trust.
- **The A\* runs in the sim worker (wasm), over the same collision grid the sim moves the hero on.** A path in
  TypeScript would need a copy of that grid on the page. The search runs once per leg, not per frame. Its scratch
  tables are sized once to the grid, so a request allocates only the reply the worker posts.
- **A left click drops the pin.** The map had no click on the ground before, and a right click is not there on touch.
  Dragging still pans: a press that moves under 5 px is a click. A click on a quest mark walks to that mark instead,
  and a click on the pin removes it.
- **A walk keeps going when the hero is hit.** Stopping on every hit would end most walks through a hunting field
  at the first mob, and the player can take over with any key or click. A skill cast, an evade, a click into the world
  and a movement key do stop it, because those are the player taking the hero back.
- **A guide is not stopped by keys or clicks.** In guide mode the player does the walking, so the keys are how it is
  used. It asks for a new route when the hero strays more than 6 m, and only arrival, cancel, death or a transfer
  end it.
- **Gates only for another zone.** The gate's own check (level, edge) decides the transfer as it does for a walking
  player. (The walk first stopped at the gate; it now goes on through each zone to the goal, see "Auto-walk across
  zones" above.)
- **A quest click on the map closes the map**, so the walk can be seen. A pin's choice also closes it after "walk"
  or "show the way".
- **A pin is checked by asking for a route to it.** A route that reached a goal it had to move more than 2.5 m is
  water or a wall, and the pin is refused with a toast. No second walkability table is kept on the page.
- **Stuck handling is a fresh route, three times, then a toast.** The grid does not know about crowds or other
  players, so a new route from where the hero stands is usually enough. It does not try forever.

## A duel ground in Hearthmere, and PvP refusals that say where to go

Hearthmere is a `safe` zone, so a new player could not duel anywhere before Larkmeadow, and every refusal read the
same "this area is safe". mmo.md §15.12 has the rules; the choices behind them:

- **A new policy, not a new rule in code.** The ground is content: area kind `duel` with PvP policy `duel` (format
  19). `can_damage` treats `duel` as stricter than `safe` for everything but a running duel between two players who
  both stand in it, so no PK mode, vendetta, aggressor flag, point or splash can leak in. The rest of Hearthmere
  stays `safe`.
- **Both inside, to invite and to accept.** A pair with one foot in and one out would make the ground's edge a
  place to pull people out of safety. The accept is checked on its own, and a refused one keeps the invite, so the
  invitee can step in and try again.
- **Leaving the ground loses the duel** rather than ending it as a draw: it is the rule the duel ring already has,
  and a draw by walking out would let a losing duellist escape the result. A duel started outside a ground keeps
  the old ring rule only.
- **Only Hearthmere has one.** The validator asks for a ground in every zone whose own policy is `safe`; the other
  zones are `normal` outside their towns, so a duel is possible a few steps out. More grounds are a content change.
- **The place, (-36, -64), radius 10**, was picked by measuring the content and the generated road: flat, 30 units
  from the road, clear of the square, every story spot and every area, a short walk from spawn. It is in
  `content/areas.json` (the zone map reads only that file).
- **No monster spawns inside** (`spawner::clear`, 6 units of margin). Monsters can still follow a player in; a leash
  at the edge would be a new behaviour and was not asked for.
- **Refusal reasons are new codes in the same `u8`** of `PvpRefused`, so the wire, the snapshot and the contract
  stay as they were. `LEVEL` and the new `SAFE_ZONE` both name the duel ground; the vendetta's level refusal got its
  own code (it used to say "PK starts at level 20" for a level 30 rule).
- **A fix found on the way: a skill cast at a clicked player.** The hotbar sent the player as the cast's named
  target, and the server refuses a named target that is not a monster (`Invalid`), so the cast was dropped. It now
  names only a monster and aims at a player by the point. The debug kit's `target()` also sets the client's target as
  a click does, so the e2e casts aim at the other duellist rather than wherever the hero faces.

## The repository is MIT licensed and public

The code is released under the MIT license, copyright 2026 Dong Nguyen (`LICENSE`; `"license": "MIT"` in every
`package.json`, `license` in the Cargo workspace and `fuzz` manifest). Ported code keeps its own credit
(`THIRD_PARTY_NOTICES.md`; procedural-rpg is MIT). The About page has an "Open source" block and the site footer a
link to the repository. The ticket keys in the `.env.example` files, the test fixture `tests/fixtures/go-security.json`
and the test secrets in Rust tests are public by design: never deploy them (`docs/deploy.md`). Workflows stay
`workflow_dispatch` only.

## Zone reconnect after a long idle: the cause, a badge, and a modal when it gives up

The owner left the game open in a background tab for a long time and came back to a frozen world (the night tint of
the hour it froze) that never recovered.

- **The cause.** A hidden tab pauses the tick loop, and the client pings only from the tick, so the server's 10 s
  idle timeout drops every tab hidden longer than that. The reconnect then ran in the background: it got a ticket and
  called `NetClient.reconnect`, but with the loop paused no `NetInfo` report went to the page. When the new socket
  failed too (the game server not reachable yet, a ticket that timed out in a throttled tab), its close
  reached the page as the first report after the reconnect, and the page's `fresh` gate (which skips the old
  socket's late reports) took it for the old socket's and swallowed it. `ZoneReconnect` sat in `joining` for good,
  with no timer, and the last frame stayed drawn. `pnpm e2e reconnect` reproduces it on `main` as "a hidden tab whose
  game server refuses for 12 s": the probe reads `netState` 5, `wsClose` 1006, no reconnect, for 15 s after the tab is
  shown, and nothing changes after that.
- **The fix, in the path.** `NetClient.reconnect` sends a forced report, so the gate opens on the new socket's own
  first report. `ZoneReconnect` arms a `JOIN_MS` (20 s) watchdog while it joins, so a missing report can never strand
  it again. A hidden tab's tries wait for the tab to be shown (one try at once), so a night in the background spends
  none. A sleep gap now leaves the silence clock 2 s (`WAKE_GRACE_MS`) instead of a full 6 s, so a dead link is found
  quickly on return.
- **Giving up is the player's choice.** After 24 tries, or after three failed tries once the outage is past two
  minutes (wall time), a modal covers the stale world and takes the keys: Reconnect (a fresh round) or Reload. It
  stays up when the network returns, so a player is never dropped into a world while looking away. 401 goes to the
  sign-in card, 403 and 404 to the hero list, each with a line that says why.
- **Not done here: a keepalive for a hidden tab.** Done later: a hidden tab keeps its place for 15 minutes (the entry
  "A hidden tab keeps its place in the zone", above).

## Hero preview on the character screens: in the title's world, not a second renderer

Character create and select show the hero live (class, look, starting gear, the Tamer's companion, the typed name on
a plate), beside the card on a wide screen and above it on a phone.

- **One canvas, one WebGL context.** The hero and the companion are figures added to the title scene, and the title
  camera is framed on them the way procedural-rpg's `session.preview` does (`portrait`, `shift`). A separate three.js
  or pencil canvas would have meant a second context, a second world build and a second shader compile. The preview
  pane is an empty element the world shows through; `hero-preview.ts` computes the camera distance, `shift` and the
  new `lift` from its rectangle when the layout changes, not every frame.
- **`camera.js` gets `lift`** (marked `brushwild-online:`): the vertical twin of `shift`, so on a phone the hero stands
  in the top part of the screen above the card. With `lift` and `shift` at 0 the camera is the reference's.
- **Same looks as the world, no fork.** `heroLookWords` packs a `CharacterLook` the way the server's `look_word` does,
  `applyHeroLook` dresses the figure, `starterGearWords` builds the outfit words of a new hero's starting gear (common,
  item level 1; legendary at its level for a class that starts high), and `applyPetLook` (moved from `mmo-zone.ts`)
  dresses the companion. `CLASS_INFO` in the generated content now carries each class's `gear`, `startLevel` and the
  `pet` of its first summon skill (no table changed shape, so no format bump).
- **Lazy.** `hero-preview.ts` is its own chunk, loaded by `hero-stage.ts` when a character screen first opens; the
  sign-in card does not load it. A frame allocates nothing; the plate's transform string is written only when the
  plate moves (the camera settles in about a second).

## The intro video: no voice, Vietnamese captions burned into the picture (changes the voice decision below)

The owner dropped the voice: the video has the game's own music and sound and nothing else, and the Vietnamese
captions are part of the frames, so they show in every player, on every page and in a shared clip.

- **Burned in by Chrome and ffmpeg `overlay`.** The local ffmpeg has no libass and no drawtext, so
  `scripts/e2e/lib/intro-captions.mjs` draws each line to a transparent PNG in the headless Chrome the flow already
  uses (paper plate, pen border, ink text, safe margins; Chrome gets the Vietnamese diacritics right) and the cut
  overlays it for the cue's time. One cue list feeds both the picture and the WebVTT file.
- **The plate sits above the hotbar and skill bar** (96 px above the foot: they start at y 634 of 720), under the quest
  tracker and the chat box (both end at y 480). Two long camera captions were cut to one line so they clear the
  drawn camera hints (which end at y 544). A modal the game opens (the sign-in card, a dialog, the map, the market)
  can still lie under the plate: it is the scene, and the hotbar is the part kept clear. The talk prompt ("E ...")
  just above the hotbar is covered for a moment near an NPC.
- **No default caption track.** A default Vietnamese track would double the burned text, so `intro.vi.vtt` is gone.
  `intro.en.vtt` stays as an optional English translation, listed on English pages only and never `default`; its cues
  sit at the top of the frame (`line:4%`) so they do not cover the burned line. It can touch the drawn
  labels near the top for a moment: the reader chose it.
- **The voice is an opt-in** (`INTRO_VOICE=1`, the offline macOS voice Linh; the code stays, it was cheap to keep).
  Segments keep their planned length, which a voice line used to stretch.
- **The raw material is kept, outside git.** Each run writes the clips (full length, with the game's sound, no
  captions), the sound track, a clean master, the caption cues and a manifest to `.local/intro-video-source/`
  (`.local/` is gitignored, so a large file never gets committed), and `intro-cut.mjs --from` cuts again from it with no
  recording. The committed files stay the two encodes, the poster and the English track.

## The intro video: recorded by an e2e flow, Vietnamese voice, captions in the page's language (superseded above)

The home and How to play pages show an 80 to 90 second tour of the game. It is recorded from the real UI by
`pnpm e2e intro-video` on the throwaway stack and cut by ffmpeg (docs/debug-kit.md "Re-recording the intro video"), so
a re-record after a UI change is one command and needs no video editor.

- **Spoken in Vietnamese, the game's default language.** What the flow draws over the picture is Vietnamese. The voice
  is the offline macOS voice Linh (`say -v Linh`), never a cloud service; without it the cut keeps captions only.
- **Two caption tracks, the page's language on by default.** `/vi/` shows Vietnamese captions, `/` English ones, the
  other track one click away. An English reader with no captions would hear only Vietnamese.
- **Nothing loads before play.** `preload="none"` and a WebP poster: the page costs the poster (about 100 kB) until
  the reader presses play. No autoplay, muted or not. WebM (VP9 + Opus) first, MP4 (H.264 + AAC) for Safari; each is
  sized to stay under 8 MB.
- **The media are committed** in `apps/web/public/site`, like the site's pictures.

## Zone reconnect: the client finds a dead link, asks for a fresh ticket and rebuilds from a full join

After a network drop the hero stood in an empty world until they left the zone. The server's resume path was right:
a new `Hello` restarts the slot's sync, so every entity in interest is sent in full. The client never came back:
nothing noticed a link that went silent, and a closed socket was not reopened. Design: mmo.md §9.5.

- **The client watches the link.** `NetClient` closes a socket that has been silent for 6 s (`WS_CLOSE_SILENT`, the
  server sends at 20 Hz) or not opened in 8 s (`WS_CLOSE_CONNECT_TIMEOUT`). A gap of over 1 s between ticks (a tab that
  slept) restarts both clocks, so waking is not mistaken for a dead link.
- **A fresh `/mmo/enter` ticket for every try, no `resume_tick`.** The old ticket is spent and expires in 30 s, and a
  long outage outlives it. `/mmo/enter` replaces the old session if the server still holds it and usually places the
  hero on the same instance; then the zone engine is kept (`handle.reconnect`), otherwise the zone starts afresh. The
  rejoin is a fresh join, not a delta resume: the replica, the predictor and the page's slot tables are cleared and
  the first snapshot carries everyone in full. That is a few kB once per reconnect, and it needs no ack state kept.
- **Backoff 0.5, 1, 2, 4, then 5 s, 24 tries (about two minutes).** `online` and `visibilitychange` try at once.
  401, 403 and 404 from `/mmo/enter` give up at once. So do the final close codes (protocol or fingerprint mismatch,
  a protocol error, `Replaced` by another tab, a ban): going back would only be refused or would fight the other tab.
- **No wire, contract or fingerprint bump.** The protocol is unchanged.
- **Faults are faked in the client** (`__debug.net`, `net-fault.ts`, debug builds only). A headless browser cannot cut
  one socket, and `stall` keeps the real socket open so the server's own idle timeout is exercised as well.

## Vietnamese by default, no language guessing; an informing cookie notice

- **Order: `?lang=`, then the saved choice, then Vietnamese** (owner). The browser's languages are no longer read, by
  the game or by the site's redirect. This replaces the language notes of the two earlier entries on languages and the
  site. English stays the source language (`SOURCE_LANG`); `DEFAULT_LANG` is only what an undecided reader sees.
- **URLs did not move.** English stays at `/` and Vietnamese at `/vi/`, so links keep working; `x-default` now points
  to `/vi/`. An English page with nothing saved and no `?lang=en` redirects in the browser. **Risk:** a crawler that
  runs scripts has nothing saved, so it may treat the English pages as redirects and index only Vietnamese. The head
  still pairs them with `hreflang`. If English search traffic matters, the fix is Vietnamese at `/`.
- **A `/vi/` page now follows a saved `en`** (before, a `/vi/` link always stayed).
- **The language switch links to the twin with `?lang=`**, so it works with storage blocked, and saves the choice from
  the inline head script, so an early click counts. A `?lang=` seen with nothing saved is saved by the site, or the
  next nav link of an English reader would go back to Vietnamese. The game does not save it: it is one URL.
- **The notice has one button and gates nothing** (owner: the consent is symbolic). The app stores only what signing
  in, the language and settings need, and loads nothing from third parties ([privacy.md](privacy.md)). Optional
  storage or analytics would need a real choice first.

## Zone map, chat bubbles and fullscreen

- **The map paints the vendored chart once per zone** and keeps up to three in a module cache. The chart's paint
  (procedural-rpg's generator) allocates, spread over frames at 6 ms each; that is a one-time cost per zone, not a
  per-frame one. The per-frame marker layer is a second canvas that allocates nothing: strings are built when the
  map opens and the frame data is a fixed `Float32Array` (`MapFrame`, eight party slots).
- **Places come from content first, then the world generator.** A generator site within 30 units of a content area
  is the same place and is dropped. A wild region whose name a hunting area also has keeps only the hunting area's
  label. The side list shows one row per NPC name and role (story NPCs stand in one area per chapter), while the map
  still marks each one.
- **The minimap does not show party members**; the full map does. The minimap was left alone.
- **Typing is a room event, not a field of the entity record.** It is rare and short-lived, so an event (kind 47) with
  an "on" repeat every 3 s for avatars that come into view costs less than a bit in every snapshot. The room
  validates and rate-limits it, and ends it on the client's "off" (sent with the line), death, leave or 8 s without a refresh.
- **Fullscreen is on `document.documentElement` and its key is F10.** Alt+Enter is taken by some browsers and
  systems, and F11 is the browser's own fullscreen, which the page cannot see as element fullscreen. The game has no
  pointer lock, so there is nothing to restore after Esc. Browsers refuse fullscreen without a gesture, so the saved
  setting is a wish: it enters at the first click or key after load, and leaving fullscreen turns it off.

## Passwords and usernames: a credentials table beside the code sign-in

[mmo.md §3.1](specs/mmo.md#31-passwords-and-usernames) is the reference. User management follows
rust-ts-boilerplate (the hasher pool, the session issuer, the Redis limiter and the audit writer are reused as they
are); member password sign-in is new code.

- **One `credentials` row per member with a username or a password**, not columns on `users`: accounts that only
  use a code or a provider have no row, so the migration changes nothing for them. A username account gets a
  synthetic `users.email` (`user-<id>@username.invalid`, like the phone accounts' `@phone.invalid`) because
  `users.email` is `NOT NULL`; it is never mailed or shown.
- **Email sign-up is the email code plus a waiting hash.** The hash is kept in Redis under the challenge for the
  code's 10 minutes; verifying the code stores it. A known address gets the same answer and the code is proof of
  ownership, so it may replace that account's password. This keeps one verification path and names no account.
- **Forgot password is a code to the recovery address**, never a link: the same mail, limits and `/debug/otp`.
- **Accepted leaks and costs.** The 60 s code cooldown is per address across kinds (sign-in, sign-up, reset), so a
  reset right after a sign-up code waits. A lockout of a real account writes an audit row (one database write an
  unknown name does not cost; the answer is the same). Password sign-in has its own limit (20 per address per
  10 min) instead of the shared public limit of 10, because one typo-prone player should not lock out a household.
- **`AUTH_EMAIL_BYPASS` is untouched**: nothing here uses or extends it.
- **Not in scope** (follow-ups): an admin users page, bans and moderation from it, Google and Apple sign-in in the
  MMO client, a device sessions page.

## Sound: creatures, bosses, story and PvP; two event fixes

[audio.md](audio.md) has the table of events and sounds.

- **A boss's fight is judged by the client** from the events and figures it already has (a boss within 30 m that
  notices, strikes, is struck or telegraphs): no new wire field. Its theme is a `battle` mood and a drum pulse added to
  the vendored music, and it starts at once instead of at the next bar line.
- **A mail's event is kept for the next tick,** as a debug op's already was (below), and the two now share one mark in
  `ZoneWorld`. The node delivers a mail between two ticks and `tick` started by clearing the event buffer, so the "mail
  arrived" event never reached a client. This changes production builds.
- **`MonsterSpawned` now carries the rank** in `other`, as its docs and the wire encoder already said; the sim sent
  "none", so the boss spawn sound never played. No layout change.
- **A `play_cue` sound is chosen by cue id on the client** (`CUE_SOUNDS`): the generated contract does not carry a
  cue's kind.
- **More voices:** the interface bus holds 16 instead of 8 (market, mail, trade and dialogue share it with clicks), the
  long-reverb `chime` bus 32 instead of 16. The e2e run caught both: a sale silenced the mail claim after it, and quest
  and cutscene chimes silenced a level up fanfare.
- **Left:** direct trade has sounds but no client UI to start one (done: see "Direct trade UI", 2026-12-06).

## Arena shooter removed: the MMO is the only game, at `/play/`

The boilerplate's demo, a top-down arena shooter, is gone, so only the MMO (The Unfinished Hand) remains.

- **Modes 1 to 4 are removed from every mode table.** That is `arena8`, `duel` (`duel-dev`), `arena8-sync` and `open`.
  The tables are matchmaking `MODES`, the game app's `MODES`, `rb_sim_netcode` and loadbot `SCENARIOS`. The lobby's
  `MODES` and `MODE_HZ` went with the lobby; the tick rate per mode name is now `ZONE_MODE_HZ`
  (`apps/web/src/features/mmo/zone-ticket.ts`).
  - `online_world` and the arena `World` are gone. `online_zone` is the netcode table.
  - Zone PvP `arena1` to `arena3` (ids 8 to 10) stays: it is a zone room, not the shooter.
  - No layout changed, so `RENDER_CONTRACT_VERSION` and the wire versions are not bumped. `NET_PROTO_VERSION` still
    numbers the shared control messages.
- **Removed with it:**
  - the arena sim, the relay and state-sync `Room`, rollback;
  - the open room, its directory keys and bots;
  - the fill wait (`MATCHMAKING_FILL_WAIT_MS`);
  - `Sim`, `NetSim` and the snapshot and merge code in `rb_bin_wasm`;
  - the arena benches, `check-wasm-hash` and `bench-wasm`;
  - the arena loadbot scenarios;
  - the host and room arena tests;
  - `docs/specs/open-room.md`.
  - **web:** the single-player boot and `?online` lobby (`features/match`), the arena HUD, camera and touch controls,
    `app/config.ts`, the engine's keyboard, mouse and touch input, and the arena `NetPort`.
  - **renderer-three:** its root export (the arena `ThreeRenderer`). `./pencil` and `./gear` remain.
- **`MatchSpecDto.bots` is kept** as an always-zero field with `#[serde(default)]`, so a spec written by an older API
  still reads during a rolling deploy.
- **Routing.** The site owns `/` and the game page is `/play/`, which now always boots the MMO (the site task).
  - `?mmo`, the MMO's old switch, is dropped from the address with `history.replaceState`. The site already forwards
    `/?mmo` to `/play/?mmo`.
  - **Play now** and the 404 page link to `/play/` without it.
  - `?world` and `?bestiary` still boot from `/play/`.
- **The web client no longer calls `POST /v1/auth/email-bypass`.**
  - The MMO signs in with the e-mail code.
  - `email-sign-in.ts` became `features/mmo/api-error.ts` and keeps only the error helpers and `normalizeEmail`.
  - The API route and `AUTH_EMAIL_BYPASS` stay until they are removed before real users.
- **The Playwright suites in `apps/web/e2e` are deleted** (`test:e2e`, `test:perf`, `test:online`), because every spec
  drove the arena. `pnpm e2e` (the debug kit) is the client's end-to-end test. `@playwright/test` stays in `apps/web`
  because `scripts/e2e` loads it from there.
- **The wasm size baseline was stale.** It was 36 727 B brotli, from before the zone sim. It is now the measured
  74 050 B, and `max` is 150 000 B ([performance.md](performance.md#wasm-size-after-the-arena-removal-2026-11-29)).
- **Left as they are:**
  - `pnpm gen renderer` and `scripts/strip-terms.mjs`, the fork tooling: the guide's term list still names the
    removed demo (`docs/new-project.md` says so).
  - The specs (`client.md`, `server.md`) keep their arena chapters as history, under a note saying what is gone.
  - The arena-era measurements in `performance.md` are kept as records.

## The site: static pages at `/`, the game moved to `/play/`

The game's public name is **The Unfinished Hand** (the repository keeps its name). The site is six pages (home,
about, story, classes, how to play, crafting rates) in English at `/` and Vietnamese at `/vi/`.

- **The game moved from `/` to `/play/`** (`apps/web/play/index.html`). The pages must not boot the game or the WASM,
  and the game reads its mode from the query string, so they cannot share one HTML file. Old links still work: the
  English home page sends any query other than `lang` on to `/play/` with the same query (`/?online` →
  `/play/?online`). **Play now** opens `/play/?mmo&lang=<lang>`, the real e-mail code sign-in and realm list.
- **Static HTML from a Vite plugin, no framework** (`apps/web/src/site/build/plugin.ts`). `vite build` renders every
  page in every language to a file; the dev server renders one per request. Each page loads one script of about
  0.5 kB (the language switch and the scene fade), the game's own fonts and `ui.css` and a small `site.css`: the
  same paper, ink and hand fonts as the HUD, no new UI kit. The plugin collects CSS through the entry's imported
  chunks, because the fonts and `ui.css` are shared with the game and Rollup gives them chunks of their own.
- **Language.** The pages and the game share one rule and one saved choice (`game.lang`); see the entry at the top.
  Each page has its `hreflang` pair, canonical URL and Open Graph picture; `VITE_SITE_URL` makes
  them absolute (`docs/deploy.md`).
- **The site's text is in `apps/web/src/site/text/<lang>.ts`, not the game's locale files.** It is long (the story
  alone is eleven chapters) and only the build reads it, so it would only weigh down the game's bundle. One typed
  object per language: a missing Vietnamese line fails the type check. Names of classes, skills, items, materials,
  gems and tiers come from `content/text/<lang>.json`, so the pages and the game cannot disagree.
- **The rates page is the sim's own numbers.** The upgrade, socket, imprint, reroll and drop tables are Rust
  constants and functions in `rb_sim_world`, not content, so `rb_bin_site_rates` writes them to
  `content/gen/site-rates.json` (`pnpm generate:site`, part of `generate:content`) by calling the same functions the
  game uses; recipes and gems come from `content/`. `pnpm --filter web test:site` renders the page in both languages,
  reads every keyed number back and fails on any missing, extra or different one (also in `gates:game`). It is not
  in `pnpm check`, which runs no tests. The socket count of the add-socket material is a literal in the crafting
  system and is not exported, so the page names the material without the count.
- **Pictures are taken in the real game** by `pnpm e2e site-shots` with two new debug commands, `pinHour` and
  `camera` (`docs/debug-kit.md`): WebP at 1200 px plus a 720 px copy for phones, 4.1 MB in all, none over 200 kB. The story's
  illustrations are in-game scenes, not drawn art, so the site shows exactly what a player sees.
- The about page and every footer credit Brushwild (kevintngo/procedural-rpg, MIT) and link the third-party notices,
  which the build publishes as `/third-party-notices.txt`.
## The target frame names a monster by its content row

The wire names no monster, and the frame showed the look key (`bristlehog`). The client takes `monster.<id>.name` from
the content text by the row the zone frame already carries. Not by look: several rows share one (`bristlehog` and
`linnet_duelist`).

## MMO HUD on short and phone-width windows

All of it is CSS in `features/mmo/mmo.css`; the vendored sheets stay as they are.

- **The right column no longer stops above the whole dock.** At 600px tall that left the quest tracker one clipped
  line. From 1024px wide the column runs to the bottom of the window; narrower, it stops above the hotbar and menu row
  and the first-steps plate is held between the two side columns.
- **The bounty board puts each button beside its offer** and uses a smaller portrait, so three offers fit in a 720px
  window. In a window 660px tall or less its sheet also covers the hotbar and menu row, so Back shows at 600px without
  scrolling. Only the board does this: other dialogues stay above the hotbar.
- **The first-steps plate is hidden under a dialogue,** where its edge read as more of the dialogue.
- **A phone-width portrait window (700px and under) is a narrow desktop HUD,** with side sheets across the whole
  window. The MMO has no touch mode: `features/controls` adds `.touch` only in the arena app, so there is no touch
  stick and the tutorial still names keys. This is layout only, not phone support, and it was checked at 390 x 844.
  Shorter phones and phone landscape are not handled.

## Companion slots by class; meditation's sounds

- **Which classes keep companions comes from content**: one with a `summon` skill. `pets::slots` gave every class one
  slot, so every hero had an empty pet frame with order buttons. No new content field, so the content format is
  unchanged.
- **Meditation's breath is the client's.** The sim reports sitting down and getting up (`Meditation`); while the hero
  sits, the client plays `meditate:tick` every 6 s. The server's own one-second count would be far too often.

## Sound wave 2: class voices built from content, and debug ops keep their events

[audio.md](audio.md) is the reference.

- **Built, not written one by one.** 102 skills share 17 behaviour shapes on six class instruments, coloured by element
  and pitched by their place in the class. A new skill sounds with no code; one that deserves more is overridden in
  `SKILLS`.
- **Client only, from what is already sent.** Blows take the class from the actor's last `SkillCast` (a `Damage`
  carries none), a companion's attack from its animation in the frame, the resource cues from the owner message. A
  companion's blow is attributed to its tamer by the sim, so it also plays the tamer's `hit`.
- **Resource "not enough" is judged by the client** with the skill's base cost; the server sends no refusal event.
- **Debug ops keep their events** (`debug-tools` only). The room applies an op between ticks, and the next tick cleared
  the event buffer before anything was published, so `addXp` levelled a hero without a `LevelUp` (the same for a
  spawn's or a quest's events). `ZoneWorld::debug_apply` now marks where they start and the tick keeps them. (A mail's
  delivery uses the same mark since the entry above.)

## Sound: the reference's synth, vendored into the web app

[audio.md](audio.md) is the reference.

- **In `apps/web/src/shared/audio`, not a package.** Only the web client plays sound, and the vendored file is one
  JavaScript module with a typed boundary beside it (`audio.d.ts`), as the pencil renderer's vendor code is.
- **Client only.** Sounds come from the zone events and the replicated figures the client already has; the wire and
  the sim are unchanged. So a few are approximations: a telegraph's `slam` is scheduled for the end of its wind-up
  and still sounds if the wind-up is cancelled, and `site:enter`, footsteps and the land's music come from the pencil
  world on the client, not from the server.
- **A timer, not the frame.** Music and ambience are scheduled by a 120 ms timer, so they run on the title and through
  a zone transfer, and the frame only moves the listener and counts footfalls.
- **Listener at the camera's focus.** Distance from the camera itself (10 units behind the hero) would quieten the
  hero's own fight; the focus is the distance, the camera's yaw is the pan.
- **The one Audio volume setting is replaced** by mute and five levels; a stored value becomes Master.
- **Only `?mmo` has sound.** The arena and the `?world` demo stay silent.
- **Left for later:** bosses, quest steps, PK, the market, cutscenes and `play_cue` sounds (all added in wave 2).

## Capacity ramp: zone rooms per shard is a setting; late inputs were the clients', fixed

The numbers are in [performance.md](performance.md#capacity-measured-2026-11-29).

- **`GAME_ZONES_PER_SHARD` (default 4) replaces the `ZONES_PER_SHARD` constant.** At 2000 bots the node refused new
  channels (`busy`) at 6 shards × 4 rooms while its busiest shard was 7 % busy: the 4 is mmo.md §0's worst-case
  budget (4 × (4 + 5 ms) < 50 ms), and measured rooms take about 1 ms a tick. The default stays at the spec's 4: a
  room that fights a world boss or holds 120 players in one view has not been measured near the cap, and the spec
  sets it. A deploy that runs zones on few cores raises it (a 4 vCPU host has one shard, so 4 rooms, about 320
  players); `ShardConfig::max_zones` carries it, and it must be at most `GAME_MAX_ROOMS_PER_SHARD`.

- **The first ramp counted up to 50 000 late inputs a second** (1400 bots), with the server's own tick on time. Two
  client bugs, both fixed:
  - **The load bot stalled its own threads.** Its zone client generated the zone's terrain (about 160 ms of CPU) on
    each welcome, on a tokio worker, so the other bots on that worker missed their ticks (`MAX_DUE` drops anything
    past 4 ticks) and fell seconds behind. The load bot now generates a terrain once per zone and hands it to the
    client before the welcome (`ZoneClient::preload_terrain`, `zone_terrain`); a welcome keeps a preloaded terrain of
    its key. A browser has one avatar and is not affected.
  - **The zone client lost the rest of a clock snap.** A snap of N ticks ran at most `MAX_DUE` (4) extra ticks and
    dropped the rest, so a clock seconds behind (a stalled thread, a tab back from the background) caught up 4 ticks
    a snap, one snap every 2 s, and sent late inputs all that time. It now keeps what a snap owes and pays it 4 ticks
    an advance (`MAX_OWED` 64, about one saturated lead feedback), as the arena client does; a negative snap holds
    up to 16 ticks the same way.
  - At 800 bots late inputs went from 28 275/s to 37–98/s, upload from 1452 to 384 B/s per client (the input
    redundancy follows the acknowledged tick) and the bots' CPU from 100 % to 84 %.
- **A third bug, one the faster welcome exposed.** The node subscribes a character's debug channel after its
  welcome, and Redis pub/sub drops what nobody listens to. The load bot used to spend the 160 ms on the terrain first;
  now its setup ops (`ch1-done`, level 10) went out at once and were often lost. Those bots then travelled at level 1
  and the API refused them ("the zone needs a higher level", 392 of 1022 transfers at 800 bots). The bot
  now waits until its own level shows the setup, sends the ops again after 3 s (`debug_ops.setup_resent`, about one
  bot in nine), and runs its setup again after a refused transfer. The API logs a level-refused transfer with the
  saved and needed levels. The GM channel has the same window for a shipping `gm/*` command sent in a character's
  first moments; it is not changed here.
- **The bots run in one process at nice 0.** The ticket asked for lower priority or two processes so the bots do not
  starve the server. With the bugs fixed, nice 10 no longer hurts the bots (late inputs 33/s at 800), but it did not
  help the server either: one shard thread ran 139 µs late at p99 where nice 0 had 3 µs. On this Mac a shard thread's
  lateness depends on where the scheduler puts it, not on the bots' nice level. `--procs` and `--nice` stay for a
  Linux host or a second machine.
- **Two more load bot fixes.** The server closes a socket right after a transfer's last frame, so an input written in
  between failed and the bot re-entered without its token. A failed write now reads what came first, as a browser
  does. A bot that lost its socket during setup now runs its setup ops again when it comes back.
- **Late inputs and failed transfers do not break a ramp step**: they are in the table, and a regression shows there.

## Story objects are drawn as figures, on the client

- **Entity pass, not world props.** The world raymarch keeps one prop per 4 × 4 cell, shared with trees and houses
  whose collision the server's terrain generates. A story prop there could hide a tree that still blocks the hero.
  The entity pass draws free-standing shapes with the same pencil shading, and lets each hero see their own story.
- **Two archetypes** (standing, flat) for every shape, so two programs compile at load (`warm()`), not twenty.
- **Per client.** The story changes the plaza only for who played it (main-act-1.md), so no server or wire change.
  After the turn-in the server no longer says which line was mended: the client keeps it per character in the
  browser, and a new browser shows the three lines torn again.
- **`ghost_cross` moved** from (−18, 6) to (−16, 0): a town house stood between it and the camera, hiding the hero
  and whatever was drawn there.
- **No collision:** the hero walks through a door frame or a bench.

## Pencil renderer round 2: figures from a sprite cache, a cached minimap, packed uniforms

The numbers are in [performance.md](performance.md#pencil-renderer-round-2-sprite-cache-minimap-cache-packed-uniforms-2026-11-29).

- **Figures are drawn from a sprite cache** (`packages/renderer-three/src/pencil/sprite-cache.ts`). The pencil look
  draws figures on twos (pose and time change at 12 Hz), so most frames marched the same picture again. A figure that
  is not too near (2.2 radii of its bounding sphere) and not larger than 560 px on the entity target gets a cell in an
  atlas (shelf rows, one cell size per row, 18 sizes from 48 px, about 15 % apart). It is marched into its cell, colour
  and aux, and every frame the cell is composited at the figure's place, moved and scaled with it. The depth is stored
  relative to the figure's centre and the composite adds the current one, so figures still sort and ink against each
  other and the world. A cell is marched on plain paper and the composite puts the screen's grain back, so a figure that
  walks does not drag its grain along.
- **A cell is marched again when it is out of date:** any of the figure's look floats changed (colours, flags, scale, gear), the pose
  changed (its 12 Hz step), the view of it turned or its size changed by more than about 1.5 px of the picture, or it
  is 0.25 s old (the idle bob and blink run on the shader clock). The most out of date go first, weighted 4× for the
  player and 2× for the target or a hovered figure.
- **The march budget of a frame is 9 % of the entity target's pixels** for cells that already have a picture; a new
  cell is always marched. Past the budget a figure shows its picture from a frame or two before. A figure without a
  cell is drawn live, as before, so the worst case costs what the old pass did.
- **Level of detail:** a figure under about 120 px across is marched with fewer steps (down to 65 % below 40 px) and,
  under about 60 px, with one shade lay instead of two. Both are below what the eye resolves at that size.
- **The atlas is 4096 wide and 2048 high, 4096 once a layout fails at 2048.** In the 40-figure market every figure is
  160–560 px at Medium, and one row per size needs about 3 200 px; at 2048 the cells were laid out again about once a
  second, each a frame that marched everything (p95 33 ms). The atlas grows once and stays (colour SRGB8_ALPHA8 and
  aux RG16F, 8 bytes a pixel: 134 MB of GPU memory at 4096 × 4096, 67 MB at 2048). An entity target over 3
  Mpx (High on a Retina screen) starts at 4096.
- **The minimap is cached** (`passes/minimap.js`), which reverses the earlier "stays per frame" below. Once the
  entity pass got cheap it was a visible share of the final pass (0.2–0.6 ms). Its disc is drawn into its own
  texture, pixel for pixel at the screen position, so paper and hatch match, and the final pass reads it back with the
  same soft edge. It is redrawn when the player moves or turns, the camera heading or the rect changes, a blip comes
  or goes, or 0.25 s has passed (other figures' blips move at 4 Hz).
- **Scalar uniforms go in through preallocated Float32Arrays.** `Program.set` with a number boxed it in V8 (a heap
  number per call), and a plain array was read element by element. `renderer.js` packs the frame's uniforms once into
  one `Float32Array(64)` with views made once (`packFrame`); the passes and the gear pass keep their own one-element
  arrays. `minimap.add` takes the position object instead of two doubles, `sites.near` and the minimap's site list use
  a numeric map key (`inRangeInto`, no string per call), and copies use an index loop instead of `subarray`.
- **Vendored files changed** (`passes/entities.js`, `minimap.js`, `post.js`, `fx.js`, `world.js`, `renderer.js`,
  `world-textures.js`, `world/sites.js`), each change marked `brushwild-online:`. Entity shader changes are only in
  the sprite mode (`uSprite.x`) and the level of detail; a figure drawn live at full detail is the reference's.

## One Vietnamese glossary, and class names are translated

The Vietnamese text had several names for one thing (classes, dodge, sockets, statuses, the bounty board) and lines
that followed the English word for word. [i18n-glossary.md](i18n-glossary.md) now fixes the terms, the voice and the
spelling for `content/text/vi.json` and the web locale.

- **Voice:** game terms lean on Vietnamese wuxia games (short Hán-Việt names for classes, PK states and item grades);
  dialogue and story prose stay plain, spoken Vietnamese.
- **Class names are translated** like other game terms: Hộ Vệ, Hỏa Sư, Du Hiệp, Thuần Thú Sư, Chú Giải Sư. Cyborg
  stays as it is.
- **Townsfolk keep their whole names.** Surnames that had been dropped or translated (Eskil Deckle, Hobb Wick,
  Juniper Sail, Maud Wash, Perpetua Stipple) are back. Titles, jobs and epithets around a name are translated.
- **Not checked by a tool.** `pnpm check` finds missing keys and wrong `{slots}`, not a second name for a term: a
  reviewer compares new lines with the glossary.

## Story pieces: bounty board, companions, cutscenes, loadouts, meditation

Scope is what chapter 1 and the little chapter 2 content reference. The wire is in [mmo.md](specs/mmo.md) §9.1.

- **Cutscenes are content beats played by the client.** The server already sends the `CUE` event; the lines, speakers
  and camera points are `cues.json` beats, so they are translated and checked like dialogue. `CONTENT_FORMAT_VERSION`
  18. Nothing pauses (the zone is shared), a missed cue is not replayed, and sound and music cues are still silent
  (there was no audio then; see "Sound" above).
- **The camera keeps to the hero past 30 units,** where the world around the point may not be built.
- **Companions are NPCs, not pets.** Tamer companions carry an owner state section, a roster and a HUD that a story
  companion has no use for. They take no damage: a companion that can die would need a rule for what its death does
  to the quest, which the story does not give.
- **Dunstan only stands where the quest puts him.** His one line is spoken on the cellar stair, so the standing NPC and
  the companion are the same row. Linnet keeps her place in the practice yard and has a second row for the cellar.
- **The board is only offered where it is.** Offers ride the journal message only while the hero stands at a board;
  filling them walks the terrain's sites, so nearness is checked first. The held bounty's target and count ride it
  too: the owner state did not carry them, so a tracker could only say "finish the bounty".
- **Meditation stays off** (owner answer 8). The controls appear only when the room runs with `MMO_AFK_XP`.
- **Cyborg stays locked** (owner answer 1). The debug kit's `/debug/unlock` opens it to one account while the API
  process runs; the code is behind the `debug-tools` feature and `check:prod-build` looks for the route.
- **Not drawn then:** the story's own objects came afterwards (above).

## Every zone room has a uid block of its own (follow-up to the entry below)

**More than 64 rooms could be built between two tickets.** The 64 slots were topped up when a ticket was issued, not
when a block was taken. A ticket lives 30 s, a node runs 4 zone rooms per shard, and several nodes drew from the one
pool. So 65 tickets into new instances, all issued before any of their players connected, left the 65th room without
a block (`Reject` internal). A larger pool only moves that number. How it works now is in mmo.md §8.6.

- **A block per instance, made sure of at every ticket.** When a ticket is minted its room's key exists with a full
  life, and only a node that builds the room removes it (or Redis loses it). So no number of rooms waiting to be built
  can empty another's key. `characters/tests/uid_blocks.rs` and the node's adapter test give 193 rooms their tickets
  before any is built, and each finds a block; `zones` tests that the block is there before a ticket is minted.
- **`GETEX`, not read then write.** Writing the block back to renew it could revive one a node took in between, and
  give it out twice. `Cache::touch` renews a key only if it is there. Two tickets for a new room at once may both
  reserve: one block is wasted, none repeats.
- **The pool stays as spares.** A room's key is gone once taken, so a room built again with no ticket since, or a
  build retried after its take, needs another source. It also keeps old and new `api` and `game` working together.
- **Cost:** an `INFO` and a `GETEX` more on every zone ticket, and a reservation in Postgres per room that has none
  waiting. A ticket into a running room leaves a block that may expire unused. Blocks are 24 bits, 16.7 million.

## Season-end reads in GM gifts and seasonal creates (follow-up)

Both read a realm before their transaction, as the journey claim below did. `characters/tests/seasons.rs` forces each
against the merge in both ways, overtaken by it and caught before the commit; all four tests failed before the fix.

- **A GM gift** now takes the realm from the character's row, which it locks. Without that its mail and items could be
  left in a merged season.
- **A seasonal create** was the worse one: a character committed into a merged season stayed there, since no later
  run looks at it. The create now picks the season inside its transaction with `FOR SHARE`, and the close, which holds
  the row `FOR UPDATE`, checks again that nothing is left. The lock alone is not enough: the merge looked before it
  asked for the row. A test with only the recheck removed fails.
- **A share lock on the season, not a second check of the clock.** The merge decides by its own clock and the create
  by its own, on two machines.
- **Market mail needed no change.** A save takes the realm from its locked character, and cancel and expiry from the
  listing row they hold, which the merge must lock before it moves the seller.

## Pencil renderer: the output pixel ratio is the main quality knob

The numbers are in [performance.md](performance.md#pencil-renderer-frame-2026-11-29).

- **Auto and the Graphics presets set the output pixel ratio, not only the render scale.** The world raymarch runs at
  the render scale, but the entity billboards and the final pass ran at the screen's pixel ratio whatever the scale.
  On a Retina screen those two were most of a crowded frame, so adapt() reached its floor (0.45) and the frame still
  took 50–60 ms. Now the canvas and entity target are drawn at `dprCap` (Auto: 2 at scale 1, 1.5 at 0.75, 1 at
  0.55 and below) and the browser scales the canvas up. HUD, plates and picking use CSS pixels, so nothing else changes.
- **adapt() goes by the frame time on ANGLE Metal.** There a `TIME_ELAPSED` query spans whole command buffers and
  reads about a frame's interval even on an idle GPU, so adapt() lowered the scale to its floor (0.45) in every
  scene, an empty field included, and never raised it. The whole-frame query is not made on a Metal renderer (the
  name from `WEBGL_debug_renderer_info`), and elsewhere a reading above `1.3 × frame time + 3 ms` is ignored.
- **Two fixes to the reference's frame-time path.** A step down is 0.12 (was 0.06), so each crosses a pixel ratio
  level: a smaller one changed only the world pass, which frame times quantized to the refresh rate did not show, and
  two such steps counted as futile. And a futile hold now skips the decisions: before, each held period counted as
  futile again and renewed the hold, so the scale stayed at its start for as long as frames were slow. At the floor
  the scale is no longer sent back to the start.
- **A step up that costs frames is taken back.** The reference does nothing between 17.6 and 21.5 ms, so a step up
  into that band stayed and dropped frames (the quiet field sat at 19 ms). Now the step is undone and the next try
  waits about 14 s: a short hitch that often, instead of a steady loss.
- **Graphics setting (Settings, per device and account): Auto, High, Medium, Low.** High is scale 1, pixel ratio up
  to 2 and the full shaders; Medium 0.75, 1.5, fewer march and shadow steps, 70 % of the thin particles; Low 0.55, 1,
  the reference's low shaders, 45 %. Auto starts at High's look and adapts. The stored `quality: 'lite'` reads as Low,
  the old `'high'` (which adapted) as Auto. `?lite` still forces Low.
- **Culling.** Figures outside the view frustum (a sphere round the archetype's bound) and fx particles outside it are
  not uploaded. Their poses still advance and their shadow casters are still written, so what enters the view and the
  shadows on screen look the same.
- **The entity billboard is an octagon** round the cone to the bounding sphere the shader marches, not a square: the
  same pixels, about half the fragments.
- **World raymarch:** the march stops where the ray leaves the height bound towards the sky, and pixels in the
  fade ring past 97 % of the view distance skip their shadow rays (fully faded there). Both are exact; neither moved
  the measured field much, because the cost is the shadow march of near terrain, not steps or sky.
- **Not done, on measurement:** the minimap is drawn in the final pass for 0.2–0.5 ms; caching it at a lower rate
  would save about that and make the player arrow step, so it stays per frame (since cached; see round 2 above, which
  redraws on the player's own movement, so the arrow does not step). Chunk uploads were already only of
  missing slots (`WorldTextures.update`), so there was nothing redundant to remove. Chunk uploads were already only of
  missing slots (`WorldTextures.update`), so there was nothing redundant to remove.
- **Vendored files changed** (`passes/world.js`, `entities.js`, `fx.js`, `post.js`, `minimap.js`, `gl.js`, `camera.js`,
  `renderer.js`, `world-textures.js`), each change marked `brushwild-online:`. Besides the above, the per-frame arrays
  they built (uniform pairs, draw buffer lists, camera vectors, the paper hold) are written in place, and Map
  iterators, closures, `for…of` and `Math.hypot` left the frame path. The renderer still allocates about 3 KB a frame
  (main: 7.5 KB), mostly V8 boxing scalar uniforms on their way to `gl.uniform*`: not the spec's 0, recorded as a miss
  in performance.md. Removing it would mean typed-array storage for every scalar uniform.

## Two season-end races (T1 follow-up)

Both were first seen by reading `season.merge`. `characters/tests/seasons.rs` forces each with a row lock the test
holds, and both tests failed before the fix.

- **A journey claim could put its mail in a season that was already merged.** The claim read the season and then
  wrote in a transaction that locked no character. It now locks its character and checks the realm again: it commits
  first and the merge moves its mail, or it is refused with `SEASON_ENDED`. The effect was small (an open mail is
  listed and taken whatever its realm), and it took a claim that stayed in flight through the whole 10 minute grace.
- **Two merges could mail one stash twice** when the account had no character in the season's realm, so there was no
  character row to queue on: the second run mailed the same items again and left the first mails empty (4 mails for 9
  items; no item was doubled or lost). The stash rows are now read `FOR UPDATE`. No path of the game leaves a stash
  without a seasonal character (deleted ones keep their realm; the account purge removes both), so this guards rows
  changed by hand or by a later bug.
- **Left for later, fixed since** (above): `gm/give` and the seasonal character create had the same kind of read.

## Item uid blocks are reserved in Postgres (T1 bug 7)

How it works is in mmo.md §8.6, the upgrade in [deploy.md](deploy.md).

- **A mark in Postgres, not `max(uid)` at boot.** A running room holds a block that no saved row shows, and Redis can
  be lost while rooms run, with no service booting again. So a block is recorded before it can be used.
- **The nodes take blocks from Redis; they get no database.** Game crates may not use sqlx, and a database pool on
  every node for one number per room is not worth changing that rule. A call from the node to the API would need a new
  authenticated route and an HTTP client. The nodes already read Redis when a room is built.
- **The pool is filled when a zone ticket is issued**, so every room a ticket leads to has had a top-up just before,
  with no timer and no new job. A top-up reads the 64 slots with one `MGET` plus the server's `run_id`, and writes only
  the empty ones. Cost: those two round trips on every zone ticket. (One top-up per ticket did not keep up with many
  new rooms at once; each room now has its own block, above.)
- **Losing a pool key is always safe; keeping an old one is not.** A restart can bring back keys that were already
  taken (a `GETDEL` not yet on disk). `rb_infra_cache::supply` puts the server's `run_id` in the keys and checks it
  again after a take. Blocks are 24 bits (16.7 million), so those a restart leaves unused do not matter.
- **Not covered:** a Redis that goes back to older data without changing its `run_id` (a restart, a restore and a
  failover to a replica all change it), and old and new versions running side by side.

## Quest, dialogue and tutorial UI

- **The server says which quests are open.** `requires` reads flags, house, counters and the world hour, which the
  client does not hold. A `Journal` message carries the done and open sets instead of the web evaluating conditions.
- **The web reads content rows, not prose, from the compiler.** `content-story.ts` (gitignored) is emitted next to
  `content-ids.ts`. The skill tree's node order moved to `rb_sim_content::tree`, which the sim and the compiler share.
- **Pencil look: reference markup where the reference has the screen.** Tracker, tutorial plate, prompt, guide arrow,
  skill tree, character sheet and the sheet frame are the reference's markup on the vendored styles. It has no dialogue
  window or NPC portrait: the window is its `.panel` sheet, and the portraits are drawn with its canvas pencil engine
  (`src/ui/art.ts`) ported to `portrait.ts`; the busts are ours.
- **Tutorial prompts are state, not events.** A stage's `hint_*` cues are read from content, so a reload mid-stage
  still shows them. The words are web UI text, not the reference's.
- **Folk on one spot.** NPCs can still share a point although the `at` offsets spread those of one area (a quest
  spawns one where another stands). A click or E goes to the one with a quest, and the window lists the others under
  "Also here".
- **Zone WASD fix.** The client sent `moveY = -wz`, but `zone_input` takes `move_z = move_y` with no flip, so keys
  walked the wrong way on the north-south axis. Click-to-move (the playtest fix PR) already sent it unflipped.
- **The under-figure's name** (`{under_name}`, `{under_trade}` in dialogue) is picked from six web strings by the
  character id until the content gives it.
- **The HUD clock is the world clock** (M15). The zone ran its own day timer, so the clock could read Midday while a
  night-only quest was open. It now takes its place in the world day from the server's time in the zone welcome; the
  device's clock only stands in until then.
- **Entity info is asked for again** until it arrives: an NPC whose first answer was lost had no name, no mark and
  could not be talked to.
- **NPC slots have generations.** NPCs went out with generation 0, so a quest NPC that took a slot freed since the
  last frame arrived as a change of the old one: the client kept the old name and look, and the escort in
  `m2_02_the_herald` could not be found. The frame now bumps a slot's generation when its occupant changes (no wire
  format change, fixed arrays).
- **Left out:** the bounty board's offers (not on the wire), ally NPCs and cutscene cues (no art), and loadouts and
  meditation.

## Worn gear is rasterized, not raymarched

- **Measured first** ([performance.md](performance.md#worn-gear-gpu)): the raymarched gear of the first version cost
  4.5 to 5 times the frame with 40 geared players, and about a quarter to a third more with nobody geared. The limit
  set for it was 10 %.
- **Tuning could not close that,** so the same part lists are now tessellated and drawn as instanced meshes
  (`pencil/gear/mesh.ts`, `pass.ts`), with a depth pre-pass so that the pencil shading runs once a pixel.
- **The outline is an inked hull,** not the raymarcher's near-miss line. It reads close to it, with a little aliasing.
- **The vendored humanoid is back to the reference** but for putting away the class kit and hood; `passes/entities.js`
  has one line calling the gear pass. The gear pass repeats the entity pass's shading: a change there needs one here.
- **Vendor stock and recipes** now include the regional bases; recipes gate on chapter flags content really sets.
- **Hob's Halt has a smith** because the generated world puts no village in any Deepfir zone, so that country's make
  could not be bought. One content NPC and a small safe area; the rest of the town is not built.

## Pursuit prediction: the client predicts the walk to its target

The numbers are in [performance.md](performance.md#pursuit-prediction-2026-11-29); the wire is in
[mmo.md](specs/mmo.md) §9.1 and §9.3.

- **The client predicts the pursuit walk (move to attack).** It made about 5.5 corrections a second per fighting bot
  in the T2 load test: the server walked an avatar to its clicked target and the client did not. The walk is now a
  shared sim path: `movement::pursuit` (target and stop distance), `pursuit_input` (the step toward it) and
  `step_pursuit` run on the server and in `OwnPredictor`, with the same inputs. The client's inputs are the server's
  pursuit from `OwnerState` and the target's position from its replica (`PursuitTrack`: the newest frame, moved on by
  the replicated velocity for the ticks the client is ahead, 8 at most).
- **`OwnerState` gains section `PURSUIT` (bit 7).** It carries the target's wire id and the stop distance (6 bytes,
  only on change). It is the last bit of the section mask, so a ninth section needs a wider mask. `ZONE_PROTO_VERSION`
  3, `ZONE_WIRE_FINGERPRINT` …000c.
- **The reconcile waits for the next `advance`.** A tick's `OwnerState` is sent after its `ZoneDelta`, so reconciling
  as the delta arrived replayed with the previous tick's pursuit. `ZoneClient` now holds the delta's tick and
  reconciles before the next local step, once both are in.
- **The pursuit walk is not slowed by a cast.** The stick walk during a cast's wind-up stays at 20 % speed, and the
  pursuit walk now ignores it (`PURSUIT_SLOW` 1.0). The client cannot know when the server's next basic attack starts
  (it starts when the target comes into reach, after damage the client does not predict), so a slowed pursuit could
  not be predicted. It shows when the target moves off during a wind-up (or the swing started in the 0.35 between
  reach and the stop distance): the avatar now follows at walking speed instead of a fifth of it. Making the pursuit client-steered instead (the client sends the
  walk as stick input) was rejected: it lets a client skip the cast slow.
- **Not predicted, accepted:** the start of a pursuit and the death of its target. The server applies a `Target`
  action on the tick it arrives, which the client learns a round trip later, and damage is not predicted. Each costs
  one smoothed correction at most. Applying `Target` on the client's input tick instead was rejected: it reorders
  actions against each other and delays a cast by the input buffer.

## Zone load test (mmo T2): what it changed and why

The numbers are in [performance.md](performance.md#mmo-t2-zone-load-test-2026-11-29); how to run it is in
[debug-kit.md](debug-kit.md#the-zone-load-test-pnpm-loadzone).

- **A ready cooldown is 0, not the current tick.** `OwnerState` stamped a ready bar slot, evade and tonic with
  `tick + 0`, so its bytes changed every tick and the owner's state went out every tick (92 B a client a tick, 11 % of
  the zone budget) instead of on change (mmo.md §9.1). 0 means ready; the client already tests `readyTick > tick`.
  `owner_state_of_an_idle_avatar_does_not_change_between_ticks` and the crowd test (`OwnerState` < 8 B a client a tick)
  pin it.
- **A zone session's outbox holds 16 frames, not 4.** A zone tick sends one client up to 5 frames when steady and 7
  while it joins (delta, entity info, events, owner state, gear, dialogue, action results), so the match depth of 4
  dropped frames inside one tick on the busiest shard (19 drops/s at 400 bots). Events are not resent, so a dropped
  frame is lost game information, not just a late one. `ZONE_OUTBOX_DEPTH` is 16; match sessions keep 4. The cost:
  a slow writer can hold two ticks of frames, which keeps the room's frame arena from reclaiming its buffer
  (`game_arena_grew_total`, watched by `pnpm load:zone`). A client that stays behind is still kicked after
  `kick_after_drop_ticks`. The crowd test asserts a tick's frames fit in half of it.
- **Redis without a connection pool.** deadpool-redis sends `UNWATCH` + `PING` on every checkout (its `recycle`), which
  was 224 of 522 Redis commands a second at 400 bots. A redis-rs multiplexed connection is shared by design, so the
  cache and the pub/sub publisher now hold one `ConnectionManager` each (reconnects on its own; the pub/sub subscribe
  connection is unchanged). `deadpool-redis` is gone from the workspace. `a_call_sends_no_checkout_commands` pins it.
- **Not fixed: prediction corrections while fighting.** About 6 a second per fighting bot; a wandering run without
  fights has 4 in 20 s for 20 bots. The server walks an avatar toward its target and the client does not predict that
  walk (`predict.rs` predicts the stick and dashes). A correction folds into a decaying visual offset, so a player sees a short glide, not a jump; worth a
  look when the prediction of pursuit is designed. (Fixed since: "Pursuit prediction" above.)
- **The load bot talks REST.** The zone scenario signs in, creates characters and enters through `/v1/mmo/enter` like
  a player, so the structure rule for `bins/loadbot` now allows serde_json and the reqwest client (still no server
  framework). Its match scenarios still sign their own tickets. `--origin` sets the socket's `Origin`, since the game
  node checks `GAME_ALLOWED_ORIGINS`.
- **`GAME_DEBUG_ZONE_SOFT_CAP`** (debug-tools only) lets placement put 100 bots in one instance: the shipping soft cap is
  80 (two thirds of the slots), and T2 asks for 100 per instance. It is read once at start and cannot exist in a
  production binary.
- **Bots walk with the stick and the kit fixes the fence.** The zone wire has no `MoveTo` (click-to-move is
  client-side), so a market bot steers toward the clerk; when the market fence stops it for 2 s, it asks the kit's
  `teleportArea` for the market. Respawn is automatic, so a dead bot only waits.

## T1: test hardening (mmo.md §19)

Tests only, plus the bugs they exposed. The GM edit fix is in the GM bullet below, the panic fixes in "A panic in a
join, a social message or an adoption".

- **Once-only rows are ordered with `requires_seq`, not merged into the next save.** A save applied ahead of an
  earlier one dropped its market ops, mail claims, PK kills and cup points (a listed item destroyed, a mail's gold
  paid twice). Repeating the rows in later saves until one is acknowledged would need an acknowledgement path from the
  worker back to the room, and every settlement to be idempotent on its own. The wait the trade save already uses
  needs neither (mmo.md §4.4). Cost: after such a save, a later one may wait a retry. A required save that was
  **refused** releases the order: its rows are lost with it, and holding the rest would freeze the character until
  the job gave up.
- **Zone rules parity compares two builds, not golden files.** `scripts/check-rules-parity.mjs` runs the same scripts
  natively and in wasm32 and compares the traces, so a rules or content change moves both sides and nothing needs
  re-recording. The scripts live in the wasm bin behind its `parity` feature, so the shipped wasm has none of them.
- **The quest fuzz has two stages** because `rb_sim_world` may not depend on the content compiler: the compiler's test
  mutates the sources and writes what it accepts, the sim's test runs the engine over it. It found that
  `start_dialogue` node actions may not form a cycle (the sim recurses while a node opens); the compiler now refuses
  one whatever its conditions say, which is stricter than the sim needs and simple to explain.
- **`fault-injection` instead of a fake room.** A leave, a drain and an adoption have nothing a test can break from
  outside, and the shard takes the concrete rooms. The feature of `rb_game_room` is turned on only by
  `rb_game_shard`'s dev-dependencies, so no release build compiles it.
- **Two transfer runs, one per question.** `apps/rust-api/scripts/transfer-e2e.sh` drives the protocol with its own
  client over real processes (no containers, no browser, no debug kit): token reuse and loss, the `/enter` fallback,
  node drains. The kit's `pnpm e2e transfer` walks the real web client through the gates. The script's test does
  nothing without `STACK_API_URL`, so `cargo test --workspace` stays self-contained.
- **The kit also runs on a Postgres and Redis you give it** (`E2E_DATABASE_URL` and `E2E_REDIS_URL`), for machines
  without Docker. Both or neither, so a run never mixes a given store with a container.
- **A debug op that does not decode is logged on the game node.** The API answers 200 before the node reads the op,
  and a fractional `x` was dropped without a word. Checking the shape in the API would need `rb_app` to use a
  `rb_game_*` crate, which `check:structure` forbids; the rule stays.
- **Item uid blocks came from Redis alone** (found by the transfer run: an old Postgres with an empty Redis answered
  character creation with `items_pkey`). Fixed afterwards: "Item uid blocks are reserved in Postgres", above.

## Content variety: class boards, the Glossator and more looks

The design and the numbers are in [content/variety.md](content/variety.md); these are the reasons.

- **`CONTENT_FORMAT_VERSION` 17** (16 went to Monster and boss variety, which landed first).

- **Skills are data on the existing 14 behaviours.** 42 skills, one of them the whole kit of a new class, need no
  new sim code, so the tick order, the wire and the allocation rules stay as they were.
- **A mastery board may belong to a class** (`MasteryBoardDef.class`). One list of shared stat nodes could not tell
  builds apart. The sim checks the class both when a point is spent and when a saved allocation is loaded (the Tamer
  landed first with the same field, and its code for both checks is the one kept).
  `MAX_MASTERY_NODES` goes from 64 to 128 (73 used with the Bestiary).
- **A hero's look needs no new wire field.** The cloak travels in an avatar's `EntityInfo.rank` and the face and hair
  style in `affix_mask`, both unused for avatars, so item variety's tunic, hair and worn-gear digest stay in `look`.
- **Quills and inkwells have their own item forms** (`pinion`, `inkwell`): item variety draws every base from its
  form, and two bases may not share a silhouette.
- **The Glossator's shader branches test kit 5 exactly** (`glossator()`), so the Tamer (kit 6) keeps the tall boots
  and short tunic it shipped with.
- **`TreeAllocation::maxed` skips an upgrade whose skill it did not learn.** With a second ultimate in a class, the
  maxed tree (the Cyborg, tests) took upgrades of the one it had not picked, which `allocate` would refuse.
- **New look fields are optional.** `face`, `hair_style` and `cloak` default to the old figure, so saved characters
  and older requests load unchanged. House cloaks cannot be picked: a house member wears its cloak.
- **Basics with damage over time cast slower** than the older basics, to keep damage per second in the old range
  without taking their burn or bleed away.
- **Scattered ultimates are judged by expected damage.** Palimpsest and Call the Storm have higher upper bounds than
  Avalanche but land less on one target, so they were not lowered.

## The Inkwell never rose: its spill basin was a site the terrain does not have

`the_inkwell`, the larkmeadow world boss, spawns its boss `at: spill_basin`. The area was defined as a terrain site of
kind `spill`, but the terrain generator has no such site, so the area was never placed in the zone and the spawn
action returned without spawning: the warning toast fired every four hours and nothing came. Found by driving the
event with the debug clock (`pnpm e2e world-boss`) and pinned by `the_inkwell_warns_twenty_minutes_ahead_and_rises_in_the_basin_at_its_window`.

- **A fixed circle, not a site.** `spill_basin` is now a circle (20, -970), r 30, on open ground
  (`the_overworld_areas_lie_in_their_zone_on_open_ground` lists it). The `spill` site kind stays in
  `content/site_kinds.json`; nothing references it any more.
- **The room clock was already driven (#53), the flow was not.** The warning fires only on the minute that is
  `warn_min` before a start, so a warp that jumps over that minute shows nothing. The flow lands inside it
  (start - 20 min + 5 s) and then warps 20 minutes into the window.
- **`teleportArea { area }`** is a new kit op: the centre of a named area of the zone, so a flow does not hard-code
  coordinates. `DebugEntity.archetype` lets a flow tell the event's boss (`inkwell`) from ambient monsters, which carry
  no wire name.
- **The duel 1-hp stall needed no new code.** The tamer PR (#49) added the `finished` flag that ends a duel when a
  blow takes the rest of the life, fractional or not; `a_duel_ends_on_fractional_life` pins it.

## Debug kit: test the game end to end, compiled out of production

What it is and how to use it is [debug-kit.md](debug-kit.md); these are the reasons.

- **Two gates, and a third at boot.** The kit needs the cargo feature `debug-tools` (off by default, so the code is not
  in a normal binary) **and** `DEBUG_TOOLS=1` at runtime, and the API and the game server refuse to start with the flag
  when `APP_ENV` or `GAME_ENV` is `production`. The web half is `VITE_DEBUG_TOOLS=1` through `import.meta.env`, so
  Rollup removes it from every other build. `pnpm check:prod-build` builds both sides without the gates and looks for
  marker strings, and with `--control` builds with them to check the markers still exist. It runs by hand: no GitHub
  Actions.
- **Ops travel on the GM bus, not through the admin API.** `/debug/*` publishes `{"debug": {...}}` on
  `mmo:gm:<character_id>`, which the game server already listens to for `gm/teleport`; the app adapter turns it into a
  `SocialEvent::Debug` and the room runs it in the character's zone. Ops therefore work for a character that is online
  in a zone room, are fire and forget, and add nothing to the shipping GM code. The admin `gm/level` and `gm/zone`
  (offline, audited, saved-character edits) are kept as they are and not reused: the kit must work on a live avatar and
  must not write the audit log of a real staff feature.
- **Loopback and a log line per call.** `/debug/*` answers only 127.0.0.1 and ::1 and logs every call (also refused
  ones) under the target `debug_kit`, so a misconfigured local server is visible and a remote one is not usable.
- **The sign-in code is read, not mailed.** `/debug/otp` finds the six digits by matching the cached HMAC, so a run
  needs no Mailpit and no worker, and the account still goes through the real OTP flow.
- **A debug transfer waits in `pending`.** `zones::run` clears `outs` at the start of each tick, so a transfer raised
  between ticks by an op was lost and the hero stood "leaving" for ever. A debug transfer goes into a gated list that is
  appended after the clear.
- **The room now sets the world clock every step.** Nothing in `crates/game` called `ZoneWorld::set_clock` on
  `origin/main`, so `w.unix_ms` (`quests::now_ms`: event windows, the world hour, daily limits, the rift nonce) stayed 0
  in a running zone room. The room now calls it at the start of each step (one store). This is a behaviour change in
  production builds, found while building `warp`; check it when you measure events. `warp` is an offset added to that
  value, held in the room and compiled only with the feature.
- **`window.__mmo` is removed, `window.__debug` replaces it, and `moveTo` is the client's own walk.** The old probe was in
  every build. Click-to-move stays client-side as decided in the playtest fixes (`MoveTo` is still `Unsupported` on the
  server); `__debug.moveTo` calls the same steering a canvas click uses.
- **`pnpm e2e` drives the real UI up to the world, then the kit.** Realm card and hero card are clicked, so the lobby is
  exercised; from there `__debug` and the stores are used, because a canvas has no DOM to click. Players are signed in by
  seeding `localStorage` after the real OTP flow over REST, which is faster and as true to the server.

## Monster and boss variety

What was built is [docs/content/bosses.md](content/bosses.md); these are the reasons.

- **Five new specials in code, everything else in data.** `volley`, `summon`, `burrow`, `frenzy` and `bulwark` are
  coded because each needs a rule the six reference specials do not have (a fan of shots, a capped add count, being
  untouchable, a pack-wide haste, a facing-based block). Which monster uses which, with what numbers, and every boss
  phase stay in `content/`. Boss phases gained `barrier_pct` and the `bursts` fields instead of a new system: an
  arena hazard that a player can read is a Telegraph event followed by the existing floor-hazard pool, so no new
  wire event and no new render path.
- **No wire change for shields and burrows.** `GUARD` and `INVULN` already existed in the zone entity flags, so a
  shield up sets `GUARD` and a burrow sets `INVULN`; the client turns them into `entity.extra` bits. `ZONE_RULES_VERSION`
  stays, since no existing rule changed for old content (a monster without the new kinds plays as before).
- **A shield blocks by facing, not by chance.** The block applies to blows from the half plane in front of the monster
  and not to those from behind, so the answer to a shield-bearer is positional and readable in the pencil look.
  The shield lowers into a slam that is telegraphed, so the window to hit it is also the window it is dangerous in.
- **Archetypes are keyed by the monster row, not by a client table.** `archetype` is a field of the monster row and
  the compiler writes `MONSTER_LOOK`, so adding a monster needs no client change. The cost is that the content
  compiler cannot tell whether the renderer knows an archetype id; the `?bestiary` page (every id in use, drawn) is
  the check, and `variety-archetypes.js` exports the list (`VARIETY_ARCHETYPES`).
- **Original silhouettes, not ports.** The 28 figures are new code, so they carry no credit line. They reuse the
  reference's shader conventions only (see look-port.md §7).
- **Uniques sit on existing bases.** Another worker adds item bases in parallel, so each of the 20 boss uniques names
  a base that exists on main; their effects use existing trigger and stat vocabulary.
- **`CONTENT_FORMAT_VERSION` 16 (14 went to item variety, 15 to the Tamer).** The monster row gained `drop_unique`, the special row `group`, and the boss phase
  row `barrier_pct` and the `bursts` fields; the new special kinds are appended to `SpecialKind`, so old `content.bin`
  files fail to load instead of decoding wrongly.
- **Spots sit on clear ground and the xp is set by the pace test.** The first 38 spots were placed on a grid without
  looking at the terrain, so 23 stood in water or on blocked ground and `every_spot_fills_inside_its_band` found them
  empty; each now uses the grid point nearest the old rule that `spawner::clear` accepts all round. Six caster and
  summoner families paid 1.5 to 1.8 times too much xp for their hp (`a_level_takes_its_bands_time_at_a_spot`), so their
  xp was cut by that ratio; the Inkmidge spots no longer straddle the level 19/20 band edge.
- **Pumice Thumb starts at item level 97, not 99.** Only the last zone band (95-99) rolls level 99, so the
  `random_drops_keep_to_level_bands_zones_and_sources` sweep dropped it only by luck of the seed, and the Tamer's new
  bases moved the seed. At 97 it still drops only in the last zone and is a late chase.
- **A world boss needs no new rule.** The Old Hog and the Amber Matron are `bosses` rows with the existing world rule
  and an event with a daily schedule; the zone bosses are events without it.

## The Tamer and its companions

What was built is [variety.md](content/variety.md) (Tamer); these are the reasons.

- **Companions are their own pool, not monsters.** Monster code assumes a hostile with a threat table, loot, kill
  credit and quest counters at every turn; a flag on monsters would have to be checked in all of them. A fixed
  `Pets` pool (avatar slot `a` owns slots `3a..3a+3`) needs no free list and no allocation, and gets its own wire kind
  (`ZKind::Pet`, ids 2240..2624, `Kind::ZonePet`). The monster AI only learned one thing: a companion with more
  pet threat than the avatar is fought instead (`MonsterAi.pet`, `pet_threat`, `on_pet`).
- **The save is in `journey.pets`, not a new column.** The journey is already JSON and travels with every save and
  transfer, so no migration and no new DTO path; the node's shape check (`domain/save.rs`) bounds it.
- **Companion PvP is the owner's PvP.** A companion hits a player only through `pvp::can_damage(owner, player)` and
  `pvp::pet_hit_avatar`, so modes, safe areas, duels, wars, arenas and the level floor need no companion rules of
  their own; the owner carries the flag and the kill. Companion damage on players is scaled by 0.4, measured so a
  starter tamer wins fewer than half its duels against a starter warden (numbers in variety.md).
- **A duel now ends on the blow that would take the last life.** Life is fractional (regeneration), so the clamp to
  `hp − 1` could leave 1.4 life and `hp <= 1` never held: duels ran forever once both were low. Both PvP hit paths
  end the duel when the blow covers what is left. This was a bug for every duel, found by the tamer's duel test.
- **Class boards use `MasteryBoardDef.class`.** The class-5 work named the field; the tamer's Bestiary is the first
  board with it. Spending refuses another class's node, the build skips its ranks and a load drops them.
- **Companion terrain collision uses the avatar's radius.** The hound (0.69) stuck in gaps its owner (0.36) walked
  through; the drawn size stays.
- **The humanoid kit 6 is a marked branch in the vendored `humanoid.js`.** The skeleton is private to that file, so a
  separate archetype would copy it; the branch only adds shapes for `eExtra > 5.5` (hat, quill, satchel, lash).
- **Everything that hits an avatar hits a companion in its place:** special rings, charges, clouds and monster
  shots (`pets::area_hit`, `pets::first_within`, `pets::hurt_by_monster` from `specials`), and players' missiles
  (`PET_CONTACT` contacts in a shot's sweep, a per-shot bitset of companions already hit). A charge and a shot still
  test avatars first, as before. Pet gear is bond levels, not items.

## Dungeon doors off the zone edge, saved spots snap to free ground

- **A dungeon site exactly on a zone edge moves 24 m inside** (`edge_inset` in `terrain/sites.rs`). Sites sit on a
  256 m grid and zone borders are at 512 mod 1024, so the Hoarwood door (`ow:2:-1`, x=1536) sat under the zone gate.
  The grid and the JS demo port are untouched; the height sample stays at the grid point.
- **The zone join snaps `EntryPoint::Saved` with `walkable_near`**, like the teleport and the entry point already did,
  so `gm/zone` and a stale save never land inside a prop or water.

## Playtest fixes: GM level and zone, click-to-move on the client, zone names

- **`gm/level` and `gm/zone` edit the saved character, offline only.** `gm/teleport` can reach a live room over
  pub/sub, but a level or a zone change of a live avatar would need new room commands and a hand-off of the avatar's
  zone. Writing the saved row (read and written under its lock, audited in the same transaction) needs none of
  that. It takes no `save_seq` (T1 fix): a node clears presence before the leave save is even queued, so an edit
  counted as the next save made that save stale and lost its progress and once-only rows. Now a save still on its way
  applies after the edit and wins. The cost: the GM kicks the character first (409 `CHARACTER_ONLINE` otherwise) and,
  in that short window, may have to edit again. Zone is limited to overworld keys, so `enter_target` takes the saved position. `x` and `z` are world metres (a zone is 1024 m wide, centred on `zone * 1024`) and default to the zone centre, which can lie
  inside a prop; the room join snaps the saved spot to the nearest free walkable point (`walkable_near`, 32 m).
- **Click-to-move is client-side.** The server answers `MoveTo` with `Unsupported` by design (movement is the input
  stick, which is rate-checked and predicted). The client now steers the stick at the clicked point and stops on
  arrival, on a key press, or after a second without getting closer (a wall). The sim already slides along walls
  (`move_circle`); a head-on push into a wall stops, a diagonal one slides.
- **NPCs get an `at` offset** (`content/npcs.json`, `CONTENT_FORMAT_VERSION` 13), so the NPCs of one area (the market,
  the square) do not stand on one point and can each be picked.
- **The client names a zone from content text.** `content_gen` writes `ZONE_BY_INSTANCE` (`ow:x:z` to zone key) into
  `content-ids.ts`; `zone.<key>.name` does the rest. Unmapped keys (dungeons, rifts) show as before.
- **The level race is for the cap** (level 99, `RACE_LEVEL`), so it is empty for a fresh character by design (not the
  hourly snapshot). The ladder now opens on it and says how to get on a board.

## Item variety

The design is [content/variety.md](content/variety.md); these are the reasons.

- **One part list per item, read by the shader and the icon.** Two hand-made drawings of 400 looks would drift. The
  cost is that icons are flat front views.
- **Worn gear was first raymarched inside the humanoid** (parts in a float texture); replaced, see above.
- **`shape` on item bases is gone** (nothing read it) in favour of `form`, `tint`, `levels` and `zones`. Content
  format 14.
- **Appearance travels in `EntityInfo`, not in frames.** It changes rarely. `EntityInfo.look` now holds tunic and
  hair as bytes and a digest of the gear, so the render contract stays v2 and the page sees a change in the frame.
  Zone wire fingerprint bumped.
- **Set pieces are uniques that name a set,** so saves, trade, mail and the market need nothing new.
- **Regional bases have an open top level** because world tiers III and IV raise every zone to 75 and 99.
- **Uniques without sources keep dropping anywhere,** as before. A unique roll is now weighted, so loot sequences
  for one seed differ from earlier builds.

## MMO phase P26: seasons

What was built and what is left is [mmo.md §14.9](specs/mmo.md); these are the reasons.

- **The realm is the season number.** `seasons.id` is the realm, so a character, item, mail or listing names its
  season with the column it already had (M16), and no join is needed to keep realms apart.
- **Realm checks stay where the shared space is decided.** Placement already keyed instances by the character's
  realm. Party and trade check the realms of both sides. A refused trade reuses the existing abort path: the items
  come back by refund mail, as for any failed pair.
- **The season ends at `ends_at`, not when the job runs.** The lease and `put_ladder` compare with the season row
  themselves, so a late or stopped worker cannot let a seasonal character play on or improve a frozen ladder.
  Only seasons with a `seasons` row are checked, so a realm with no row (tests, older data) is unaffected.
- **Every step of `season.merge` is fenced in the database,** so a second run changes nothing. The ladder titles
  and the cup title are keyed by `season_rewards (season, reward, character)`, inserted before the mail. The freeze
  and the close set `frozen_at` and `merged_at` under a row lock. The merge moves rows out of the realm, so a merged
  account is not found again.
- **The merge waits out a grace and online characters.** The kicked node saves within seconds, but moving
  characters under a live lease would fence that last save out. An account with a character still online is left
  for the next run (every 5 minutes); the others merge one account per transaction.
- **The seasonal stash comes by mail,** 8 items a mail, because the eternal stash's slots may be taken. It goes to
  the oldest live seasonal character, which is the one the player most likely plays next.
- **The house cup is closed at the merge, not at `ends_at`.** The cup has no realm, so its season is the season
  that closes it. Its standings are kept in `house_cup_seasons`, and only the awards of the open cup count. The
  winners are in the eternal realm by then, so their title mail is in realm 0.
- **Rift affixes come from the level, not from an item.** The keystone is a number, not an item that could carry
  affixes. The host picks them with the key's seed when it builds the room, so the zones module needs no content
  and a rebuilt room runs the same affixes. `zone_instances.key_affixes` stays a dungeon key's.
- **A season kick is not a ban.** The game node used to read every `KickNotice` as `Banned`. A `season_ended`
  reason now closes the session with `MatchEnded`, and the next `/enter` reports `SEASON_ENDED`. The web client
  shows the same line for every kick, so the wire format is unchanged.
- **Item uids are stored as their 64 bits.** Blocks from 2^23 give uids over `i64::MAX`. Reinterpreting the bits
  keeps `bigint` and every index, and the migration rewrites nothing for uids already below 2^63.

## A panic in a join, a social message or an adoption

- **Every control call on a room is under `catch_unwind`**, match rooms included: join, leave, social, transfer,
  drain and the adoption of a new room (T1: a panic while the shard took a room in still ended the thread). A panic
  there used to end the shard thread, and with it every room on it and their queued saves.
- **The host records a zone instance as open before it sends the room** to the shard, and takes it back when the send
  fails. In the old order a room that failed at once could report closed first, and leave an instance advertised that
  no shard holds (T1).
- **Same rollback as a step panic** (mmo.md §4.4). A control call queues its effects after the last completed step,
  so the committed cut-off already drops them.
- **The failing join gets no answer.** The request was moved into the room; its channels close, which ends the
  session, and the client enters again.
- **No pool for the record copies.** They are one buffer per slot, built in `ZoneRoom::new`; ticks that copy were
  measured at zero allocations (`keeping_record_copies_does_not_allocate`).

## Zone saves from rooms that panic or cannot finish their abort

- **A panicked room is rolled back, not saved** (mmo.md §4.4). An earlier version of this change wrote its live state,
  so a trade, craft or market step stopped half way could be persisted and duplicate items or gold. Characters now
  keep their last good save, as after a node crash.
- **What completed steps queued still goes out.** Those saves and their ledger, market and mail rows were already
  owed. A save ticket holds no data and `write_save` reads the live world, so each completed step keeps a copy of
  every record with a save queued, and the flush writes only those copies. The cost is a 17.7 KB buffer per room slot
  (about 2 MB for a 120-slot zone) and one more record copy per save.
- **A trade of the panicking tick is lost on both sides**, queued pair included. One completed before it goes out
  whole.
- **Both drains run on the side runtime**, with their own record: they need neither the save pool nor the effect
  queue, and may allocate.
- **The zone protocol is numbered apart** (high bit of `Hello.proto`). `NET_PROTO_VERSION + 1` was the zone version,
  so the next match bump would have made the node read match clients as zone clients. Zone clients built before this
  are refused with `ProtoMismatch`.

## MMO phase P25: rifts, keystones, ladders, capstone quests

What was built and what is left is [mmo.md §14.8](specs/mmo.md); these are the reasons.

- **A rift is a dungeon with one more setting.** It stays `ZoneKind::Dungeon` with `ZoneConfig.rift`, so terrain,
  exits and loot need no new zone kind. The system runs in the fixed tick order and allocates nothing.
- **Placement uses one fixed tier for rifts.** Instances are filed per tier, and party members can play different
  tiers. Filing every rift under tier 3 keeps the party in one instance; P24 dungeons and lairs still split such a
  party.
- **The keystone drops when the rift opens.** Lowering it only on failure would let a player keep the level by
  leaving, disconnecting or crashing the run. Opening takes one level and only a clear in time gives it back and more.
- **The keystone is one number in the quest log's journey.** It is saved by the path that already saves the character,
  so it needs no new column, job or fence.
- **Solo means nobody else ever entered.** Counting who is present at the end would let a helper fill the bar and
  leave before the guardian dies. Only members present at the clear get a ladder row.
- **Normal and late runs do not rank,** and a room that closes on an unfinished run still reports it, so `rift_runs`
  counts failures.
- **Four boards on one route.** Arena ratings and the house cup already live in their own tables (P28): the cup has
  its own route (`/v1/mmo/houses/cup`) and ratings have no REST read yet. Copying either into `ladder_entries` is left
  for later. The realm is a query parameter because boards are per realm and a viewer may look at another realm's.
- **Rift gold is a faucet** in the economy rollup, as other rewards are.
- **The capstone is two quests, not the whole story.** `m6_09_not_him` and `m8_02_the_gutter` are authored so tiers
  II to IV open in play. The Gutter also sets `chapter_4`, because the story's order puts it there and nothing else
  sets it. The 70–99 chapter's done flag moved to `dog_ears_done`: it shared `chapter_5` with the capstone, which
  would have finished that chapter before it began.
- **The statue and the obelisk are real props,** with the same type ids and sizes in the Rust terrain and the pencil
  renderer, so what blocks the way is what is drawn. They live in `pencil/endgame-props.js`; the vendored `sites.js`
  only imports and places them.
- **Content format 12, zone wire …0008, quest code 25.** `ZONE_RULES_VERSION` stays: avatar prediction did not
  change.

## Broken tests on main, and zone saves under a full effect queue

- **The shard holds a refused save instead of rebuilding it.** `ZoneRoom::write_save` clears the once-only rows, and
  the shard used to put the record back in the pool when the queue refused it, so the rows were gone (gold, items).
  Clearing them only after the send was not enough: market and mail rows left in the sim have nowhere to go when an
  avatar leaves while its record is still full. So the written record is the retry (mmo.md §4.4).
- **Shutdown has no time limit on saves, zone effects or zone rooms** (it was 2 s, then dropped). The side runtime
  reads while the shard threads are joined. A side runtime that stops reading now holds the node until it is killed.
- **`story_chapter1` set the clock by search** for world hour 18 at UTC midnights, where the world hour is always 0
  (a world day is 2 h). It ended only when the multiplication overflowed: a panic in debug builds, minutes of
  spinning and then a clock near 1970 in release. It now computes the time.
- **`users_auth_flows` reads rows with sqlx**, not the `psql` program.
- **Ring 1 needs level 10** (P18), so the gate test's character has it.

## MMO phase P24: world tiers, dungeon keys, world bosses, boss lairs

What was built and what is left is [mmo.md §14.7](specs/mmo.md); these are the reasons.

- **A tier is a property of the instance, never of a monster or a player.** `ZoneConfig.world_tier` replaces the
  difficulty that the host derived from the tier. Rooms run the reference's Normal difficulty and `tiers.json`
  multiplies it, so II is the spec's +20 % and not the reference Veteran's ×1.6. The old mapping and mmo.md's "Story ≈ I …
  Nightmare ≈ III" sentence disagreed with the table; the table won. The reference's per-difficulty magic find and shorter
  Nightmare telegraphs are gone with it: the tier's rarity weights do the loot's job.
- **Loot rules are code, tier numbers are content.** The rarity, quality and XP rules per tier already existed in
  `rpg::items::WorldTier` (P3) with parity tests, so `tiers.json` does not repeat them.
- **III needs the capstone's flag.** The story's Gutter sets `chapter_5` one term after `chapter_4`, and mmo.md §13.9
  and §14.1 put tier III after the capstone. `chapters.json` (P18) also names `chapter_5` as the 70–99 chapter's done
  flag; nothing sets either flag yet, so P24 leaves it for the capstone's quests.
- **The statue is a transfer, not a switch.** The save carries the tier and placement reads it, so a tier change uses
  the handoff path that gates use and needs no new API call.
- **A spent key picks its instance by exact affixes.** Without that, a keyed door could drop a party into an unkeyed
  channel of the same site and waste the key. A member who walks in without a key takes the row's affixes from the
  spec, so the room is the same whoever causes it to be built.
- **The lair key carries a nonce** (the summon's second): a second summon never lands in the first fight's room.
- **Keys name a theme.** A site-bound key would be useless outside one overworld zone and needs a site picker the
  client does not have.
- **World boss loot is damage and a saved daily claim,** not the 12 s kill credit; the claim is per UTC day, as daily
  resets are.
- **The boss warning stays in the zone.** `mmo:world` carries raw chat lines, and sending prose through it would
  hard-code English. A server-wide notice needs a typed message there and a client that renders quest notes; the web
  client renders none today. The text (`boss.<id>.warn`) is in content.
- **Content format 11, zone wire …0007, quest codes 23 and 24.** P28 and P29 landed first and took format 10, wire
  …0006 and quest codes 21 and 22. `ZONE_RULES_VERSION` stays: avatar prediction did not change, and the
  fingerprint already moves with the wire constant and the content hash.

## MMO phase P31: anti-cheat and ops

Numbers and routes are in mmo.md §16 ("As built (P31)").

- **Buckets live in the room, not in each zone system.** The room is where every client action enters and is answered,
  so one fixed array per slot covers all systems; the sim stays the judge of the game rules. Rates sit far above what
  the web client sends. Silent sim refusals (cooldown, range) are not counted.
- **A speed hack needs no movement check.** The server moves the avatar and applies one input a tick. A sped-up client
  only runs its inputs ahead, which is what gets counted and flagged.
- **Flags never punish.** A flag is a row for an admin; thresholds are untuned first guesses. `refused` (a sim
  `OpResult`) is counted but cannot flag, because honest play produces it.
- **Kill trading only flags.** mmo.md said "rewards withheld"; no reward is tied to the check, so nothing is withheld.
- **Hourly sums are written by `apply_save`**, not recomputed from the ledger by the worker: the ledger is not kept
  whole, and the save transaction has the old and new state. The cost is one count query and one upsert per save with
  gains. Xp across a level up is a lower bound.
- **GM commands are admin REST calls on the characters module**, with a small `Audit` port per module (characters,
  social) that `rb_app` adapts to the admin module's recorder. Writes fail closed without it.
- **Teleport is in-zone and at most once** (pub/sub to the holding node). A character changing zones at that moment
  misses it; the admin repeats it. Cross-zone moves would need a transfer and were left out.
- **GM give is gold and plain items only**: the worker and API have no content, so the allowed bases are a list that a
  test compares with `content/item_bases.json`.
- **Kick reuses the social kick channel**, so the client shows the ban text and the player may enter again.
- **Left as it was:** the existing social sanction routes ask only for an admin session, not a permission key.

## MMO phase P22: economy rollup

- **Gold by reason, not per action.** The ledger had no rows for loot, quest, vendor, repair, respec, vendetta or
  satchel gold, so a rollup of it would have shown no faucets. The sim now adds each change to a fixed per-avatar
  array, and a save writes at most one `gold` row per reason (no allocation, bounded ledger growth).
- **The job lives in `rb_mod_characters`** (it owns the tables) and `bins/worker` runs it, like the market expiry.
  It deletes and rebuilds a whole day, so a rerun or a late save needs no cursor. A worker down for more than a day
  leaves older days unbuilt; `roll_up_day` rebuilds any one of them.
- **Market tax comes from `market_listings`**, as no ledger row carries it.
- **Metrics are log fields** (`metric = "economy_gold_net"`), as for the other worker metrics. `market_listings_open`
  and `mail_unclaimed` (mmo.md §18.2) are not added here.
- **Shard timing tests.** The lateness p99 and the strict room turn order are measurements of an idle machine: they
  moved to an `#[ignore]` test. The drain test queues `Drain` and `Adopt` before the loop runs, because on a running
  shard the empty draining loop could exit after the send succeeded and before it read the room. The other shard
  tests wait for what they assert instead of sleeping a fixed time.
  The allocation test required equal counts for its short and long runs; under load either run could make 2 more
  one-off blocks (144 bytes), so it now allows a difference of 4 blocks.

## MMO phase P28: house wars and territory, house cup, arena

- **One war event, many places.** The story asks for one event row per territory because of the level windows; the
  window sits on the zone instead (`territory.window`), so `the_hanging` is one row with 15 places and one quest.
  It replaces the P23 placeholder in Hoarwood (not a territory), whose `stones_held` flag nothing read.
- **War by membership.** `war` policy follows the run's members, not the area, so visitors and characters outside
  the window are never drawn in (critique-log G-8). The story's separate war and `pve` channels are not built.
- **Totals, not deltas.** The spec said each channel saves its score delta. Cumulative totals with a per-room `seq`
  are idempotent and reorder-safe with an at-least-once queue.
- **Settlement is by the clock** (90 s after the end), not by counting channels: a channel that closed or crashed
  cannot hold the war open. A report later than that is dropped.
- **A tie among challengers changes nothing.** "Ties go to the holder" does not say what happens when the holder is
  behind a tie; nobody beat the others, so the holder stays and earns no cup points.
- **The owner row is its own `zone_state` key** (`territory`), not a field of the rooms' `world` row, which every
  state save of channel 1 would overwrite with what that room last knew. `ZoneStateDto.war_score` stays unused.
- **The cup award goes through the zones module's own transaction** (a consumer trait adapted in `rb_app`), so the
  owner and the points commit together; no outbox event.
- **An arena saves nothing.** The room takes a copy of the character, so normalised gear, damage, trades and market
  or mail ops made inside can never reach the database, and "comes back to the same spot" needs no return transfer.
- **Arena gear is one item level for all brackets** (60): the spec's bracket is the team size, and a level bracket
  is not designed. Ratings are per team size.
- **A dodger is not rated.** The room knows only the characters that joined, so a match with an empty side moves no
  rating. A leaver penalty needs the character at queue time (not designed).
- **Matchmaking's v1 ticket is unused for arena queues**; the node refuses it for a zone room.
- **Holding buffs are small statuses** (one per house, the spec's boon flavours). None gives xp or loot, so no house
  is a required pick.
- **No tax share yet.** The market (P21) burns its tax realm-wide and there is no house treasury to pay into.
- **Content format 10.**

## MMO phase P29: economy UI

- **One PR.** The wire work (`OwnerGear`, calls through wasm and the engine) is in its own first commits, the UI and
  the P30 follow-ups come after. Splitting would have left a server message with no reader.
- **`OwnerGear` (tag 0x47) is sent on change only.** The room's `GearSync` compares the avatar's gear sequence and
  touched bits; the engine posts `zone-gear` to the page only when they move. Layout: tag, tick, section mask, then
  items (slot + 96-byte block), counts, progress. No allocation on the hot path. Progress is 76 bytes (8 attributes,
  stat points, mastery level as u16, one rank byte per mastery node); an earlier constant said 74, `apply` returned
  `BadLength` and the client never got its gear. `writer_and_view_agree` in `netcode/src/zone/gear.rs` round-trips it.
- **Invite push.** The host sends a marker chat frame (`guild_tag "\u{1}invite"`, empty text) when an invite arrives;
  the client fetches the list on it. Polling stays only as a 30 s fallback. Party and guild invites got decline routes.
- **Content ids for the UI.** `content_gen` also writes `NPC_ROLE` and `MASTERY_NODE_INFO` to `content-ids.ts`, so the
  client knows which NPC opens which panel without a content table.
- **Tier field is minimal.** A read-only world tier line in the character panel; no statue (P24 runs elsewhere).
- **Not built:** ladders (no endpoint exists), training-spot marks, and a surface for rejected actions: the zone
  answers a refused vendor, craft or market op with an `OpResult` event, and the UI shows nothing for it yet.

## MMO phase P16: story content (tutorial, chapter 1, side chains, Long Walk)

Content only, from `docs/story/saga.md` and `docs/story/quests/*`: the tutorial chain, chapter 1 to the Mending,
m3.01, the Long Walk, Hearthmere's side quests and the first two steps of the Under chain.
`crates/sim/world/tests/story_chapter1.rs` plays the tutorial and chapter 1 to the end with each class and each Mending
choice. Where the engine or the world cannot yet do what the story says:

- **Replaced samples.** P1 sample quests that contradicted the story are gone, with their areas, puzzle and text. Other
  sample areas moved into their zone's square; chapter 1 areas sit on P18's Hearthmere spots.
- **Long Walk cairns** are at the first spot's centre in each of the 16 real zones. They stand in for the story's
  "90 % of cells", which the engine cannot count.
- **Mapping to engine verbs.** Quest items are materials and "collect" is a monster drop. Custom discover sites are
  interact objects, ghost objects use existing object kinds, and brewing is an interaction with the still. The ghost
  well moved so that it can be reached on foot.
- **Chapter 1 staging.** m1.04 is one quest per class (signature and second skill are the `core` tag). m1.01 spawns no
  sweeping Bram, m1.10 does not despawn the blot, and the armour roll is a chest piece. m2.02 has one extra
  `announce` stage that stands Corvin up again (the end of an escort removes its NPC). Voice lines in m2.03, m2.07
  and m2.08 are dialogues. m2.04 starts at the swept step. m2.05 is an order puzzle, not a match. m2.06 has an extra
  `ask` stage, and its defence is three small waves with no elite.
- **No story instance or NPC allies yet.** The m2.07 cellar is Hearthmere areas reached by teleport, with three small
  packs that one player meets one at a time.
- **The Heart of the Cellar** has no phases. Its row is small (hp 55, atk 4) because the `boss` rank multiplies both,
  and its slam is 1.2, so that one player of any class can win.
- **Spawn levels** in quest spawn groups are offsets from the owner's level, set below it.
- **Mending and after.** m2.09 uses a `mending_choice` NPC over three robe stages and sets the studio flag and
  reputation only (the server's `sort_house` picks the house). m2.10 unlocks and marks the Larkmeadow areas, as there
  is no Fallowgate yet. "After" lines are gated by flags. The Linnet at the gate is a second NPC row.
- **Not yet ported:** Under steps 3 and later. Side quests have only the lines their beats need. The client must fill
  the `{player_name}`, `{under_name}` and `{under_trade}` slots.
- **Engine fix:** `place_npcs` no longer places an NPC that belongs to a spawn group, which would stand it twice.

## MMO phase P21: mail and marketplace

- **Market ops and claims ride the save as structured lists, not only ledger refs.** `CharacterSaveDto.market`
  (`MarketOpDto`) and `mail_claims` (`MailClaimDto`) carry what settlement needs: a listed item may never have been
  saved (picked up and listed in one save window), so the List op carries its `ItemDto`, and the worker has no
  content, so it also carries the search columns (`slot_kind`, `power = ilvl + 25 × rarity + 5 × upgrade`). The
  ledger keeps `MarketList`/`MarketBuy`/`MarketCancel`/`MailClaim` rows for the audit.
- **Settlement order in `apply_save`** (fixes the order in mmo.md §4.4): mail claims before the item upsert, market
  ops after it and before the delete of unlisted rows. The spec's ledger order would refuse every claim as a foreign
  item and delete every listed item.
- **Racing buyers.** The listing row is locked `FOR UPDATE` inside the buyer's save transaction (after its character
  row): the first commit sells, the next buyer waits on the lock, sees `sold` and gets a refund mail. Two saves
  buying the same two listings in opposite order can deadlock; Postgres aborts one and the job retries.
- **A failed claim gives nothing instead of refusing the save.** A mail can disappear between delivery and claim
  (the expiry job, a duplicate notice in another room): the claim's gold and items are taken out of the save and
  the character flagged `mail_claim_failed`. A claim that disagrees with the stored mail (gold or uids) refuses the
  save (`bad_mail_claim`).
- **Mail expiry deletes** (mmo.md said "returns it (sales)"): returning an unclaimed purchase would give the seller
  the gold and the item. Mail of characters online at that moment is kept (they may be taking it).
- **Notices carry the mail.** `MailNoticeDto.mail` holds the whole `MailDto`, sent by an `after_commit` hook of the
  save transaction (also when `/enter` applies a handoff save). The node converts it to a `MailDelivery` (plain
  data, inline in `SocialCtl::Mail`) so the shard never allocates.
- **Mailbox.** 32 mails sharing a pool of 16 item slots per avatar (a full 8-item mail per slot would be 27 KB per
  avatar); a mail that does not fit stays in Postgres for the next entry. The record carries the mailbox for the
  join only.
- **Clerk and mailbox NPCs.** Generated towns have no market clerk: the site stash NPC stands in, as the warden
  stands in for the sage (P17). Content `market_clerk` and `stash` NPCs both serve.
- **Wire.** `ActionOp::Market` and `ActionOp::MailTake` are appended after P27's `Pvp`, and `OpResult` codes
  `BadPrice`…`NoMail` after P27's `Outlaw`, so no earlier code moves; `ZONE_WIRE_FINGERPRINT` moves to …0005 (P30 took …0004). The
  client UI is P29: the web locales already carry its text keys (en, vi).
- **Outlaws at the clerk** (left open by P27): the clerk and the mailbox refuse `pvp::outlaw` (≥ 3 points) with
  `OpResult::Outlaw`, wherever they stand.

## MMO phase P30: PK and social UI

- **The social HUD polls.** `GET /v1/mmo/characters/{id}/social` every 5 s and after each action carries party, guild,
  invites and the mail count. Forwarding invite and mail notices over the zone socket needs a new wire message and a
  node path for a list the REST API already owns; the cost is up to 5 s before an invite shows.
- **No decline call.** "Not now" hides an invite on that client; it expires on the server.
- **PK timers travel as end ticks** in a new `OwnerState` section (`PVP`), so the wire only changes when a timer starts
  or stops. The client estimates the current tick from the last owner state and its own clock.
- **Whispers need an id.** The client learns ids from chat and party lines and asks `/mmo/social/lookup/{name}` for
  the rest; `ChatSend` keeps its character-id target.
- **World tab sends on the zone channel**, since clients may not post on `World`.
- **PK name plates are their own pooled nodes** (`avatar-plates.ts`, class `.np.pc`): the vendored `Plates` draws the
  reference's actor type, and zone avatars are not actors. Same markup and sheet, plus colour rules in `mmo.css`.
- **Party health bars show members in sight only**, matched by name against the entities the client already holds.

## MMO phase P23: world events, event instances, boss phases, saved world state

- **The gate is the only thing an instanced event has in the overworld.** The instance's key carries the scheduled
  minute, so every gate of that run leads to the same rooms and a room knows when to start without a message. The
  room builds its world before the clock is set, so the run starts from the scheduler, never at load.
- **Tickets are taken on joining the run,** not at the gate: a failed transfer costs nothing. A member who leaves a
  running instance has no ticket left and cannot rejoin.
- **Instances have no owner.** Solo and party entrants share channels up to `max_players`; nothing keeps a party
  together when a channel fills. `zone_instances.kind` 7 (6 is the boss lair of §14.4).
- **One writer for zone state: channel 1, tier 1.** Several channels writing one row would overwrite each other.
  A world flag or counter changed in another channel or tier lives until that room closes. Placing the owner bumps
  the epoch from the database row; a save still queued for the previous owner is then refused (the window is the
  queue's lag after an empty room closes).
- **World state is a `u64` and 16 counters.** `ZoneEffect` sits inline in the room's effect queue, so a 4 096-bit
  flag set and 64 counters grew every `ZoneRoom` from 182 KB to 535 KB and overflowed the test threads' stacks.
- **Odette's Clock is per zone, not per server** (E3 asks for a server counter): `open_spill` and `spill_night` run
  in Larkmeadow and share its counter. A Spill Square kill cannot drain it, because an instance saves no zone state.
- **`heal` scores nothing.** The sim has no heal on another player; crediting self-heals would score potions.
- **The Rub-Out fights through the instance.** P27 calls every dungeon `pve`; the instance of an `arena` event
  reports `arena` while its run is on, so P27's rules apply (party members spared, no points, no penalties). P27's
  event-area policy now reads the run's own area, so it holds in every place of a multi-zone event.
- **Content format 9.** P23 and P27 each took 8 for a different shape.
- **P27 owns the NPC id `mottram`** (the jail desk), so Hearthmere's Register keeper is `clerk_mottram`.
- **Errands are plain `chain` quests.** A quest with a `bounty` template is only taken from the board, so the
  errand clerk cannot hand one out (G2 still open). Clerk Mottram gives one set of event tickets a day.
- **Left open:** the ticketed xp limit (E10: the daily ticket supply bounds it for now), a time-left bonus for
  materials, world boss hp by crowd and contribution as a share of hp (P24), the Rub-Out's shrinking floor and
  Wipers' healing chalk, house sides (P28), North Light, attendance and caskets that open (G5–G7). The gate has no on-screen notice:
  walking into the area during the window with a ticket moves the character.

## MMO phase P27: PK system

- **Mode switches are instant anywhere safe.** §15.1 says so for safe areas; the build reads it as "the policy where
  the avatar stands is `safe`" (a town site's ring, a waystone ring, a `safe` content area or a `safe` content zone),
  so all of Hearthmere switches at once, and the cooldown is skipped there as well.
- **Guild mode compares guild ids only.** `guild_house` is `NONE` until guilds pick a house (P28), so the "and not of
  my faction" clause of §15.1 waits for P28.
- **Colour on the wire is two existing bits.** `ZEntity` flags `RED_NAME` and `AGGRESSOR` already had their slots
  (P10); orange is `AGGRESSOR`, red `RED_NAME`, dark red both, so no layout change and no `RENDER_CONTRACT_VERSION`
  bump. `ZONE_WIRE_FINGERPRINT` moves to …0003 for the new action and events; `ZONE_PROTO_VERSION` stays 2.
- **The jail reuses dungeon mode 6.** One `lockup` content zone with `jail: true` on the `jail` zone key
  (`zone_instances.kind` 4) runs as a dungeon room on one fixed crypt layout. It is `pve` (no fights in jail), and
  its door refuses while points > 0. A new mode id and its five tables were not worth a room that differs by a flag.
- **Jail penance is survive + talk.** The §15.6 "gather and deliver" chain needs items the jail does not drop;
  Mottram's `jail_sheet` asks for time at the desk, then a talk, and takes a point. The daily `penance` is Bram's
  (Hearthmere has no shrine NPC yet).
- **Vendettas:** the per-day count is not saved, so a relog resets it (the gold cost still applies); the
  `Vendetta` event's time is f32 unix seconds, about 2 min of precision, which is enough for a 30 min timer shown to
  players. Targets are keyed by the save key of the target, so a relog of either side keeps the vendetta.
- **Kill rows are capped.** A tick records up to 32 kills; one save carries the last 8 of a character
  (`PK_KILLS_KEPT`). A failed save loses its rows (they are an audit trail, not state).
- **Penalties stay PvE-free.** The red-name xp and item loss runs on player and guard kills only; a monster kill keeps
  the reference rule (§15.5 row one). Guards, vendor refusals and the outlaw waystone refusal read `life.safe`, so
  they act in town rings and not in the wild.
- **No market clerk yet.** The outlaw refusal covers waystones and vendors; the clerk comes with the market (P21).

## Ambient and den levels follow the zone's bands

- **In a content zone, `levelAt` no longer sets any ambient or den level.** `levelAt` stops near 37 while the zone
  bands run to 99, so kills between spots paid off the pace of grind.md.
- **The range of the nearest spot** (by the distance to its edge), not the whole band: a roll over Hearthmere's 1–10
  would put level 10 packs beside a new character. Every spot's range is inside its zone's band and a zone's spots
  cover it (both checked by `content_gen`), so all zones keep to their band with no new content.
- **Ambient** packs roll any level of that range, as spot packs do (the old 30 % `+1` is gone there). A **den** elite
  is one above the range, capped at the band's top. Which monsters appear still comes from the biome.
- **Unchanged:** a world without a content zone keeps `levelAt`. So do discovery xp and cache gold
  (`systems/discover.rs`), which spawn no monsters.
- **Spot map marks stay unbuilt (P29).** The client loads no spot data and has no map screen.

## Training spots fill (the gap P18 left)

- **A system of its own, inside the spawner pass** (`zone/systems/spots.rs`). `ZoneWorld::set_zone` takes the zone's
  spots, so only a content zone's overworld instance has them; each channel is its own `ZoneWorld`, so counts and caps
  are per channel. The state is fixed in size (8 spots × 24 pack slots) and part of `state_hash`.
- **Tuning is a new block, `content/spot_rules.json`** (content format 7): radii (active 60, despawn 82), party scaling,
  `channel_cap` 320 of the 768-monster pool, elite and champion chances, pack spread.
- **Elite and champion packs.** One roll per new pack: 1.5 % champion (3 elites of one kind with the same affixes),
  else 5 % elite leader, plus 8 % at full night (the ambient spawner's numbers). A pack-table member with
  `rank: elite` is always an elite; `boss` is now rejected there. There is no new monster rank, so the wire does not
  change. `pace.rs` counts the day-time promotions; no spot needed retuning.
- **A pack is one slot.** Its respawn timer starts when its last member dies. A cooling slot still counts against the
  pack target, or the spare slots kept for party scaling would refill a cleared pack at once.
- **Parties** are counted within the circle plus `party_margin` (12); an avatar without a party counts as one. When
  parties leave, extra packs stay until killed. When `channel_cap` is full, spots take turns.
- **Nobody near.** Past `despawn_radius`, idle packs are removed. An untouched pack can come back at once; one that
  had lost a member waits its respawn time.
- **Ambient packs keep out** of spot circles plus 10 units, so `levelAt` packs do not break a spot's levels. Outside the
  circles the ambient and den spawners use biome packs (they can wander in); for their levels see the entry above.
- **Night spots** fill only while it is dark; packs already out stay after dawn until killed or left behind.
- **Not built:** the spots' map mark on the client.

## MMO phase P19: crafting, upgrading, socketing, and balanced sinks

- **Dedicated `gems` and `recipes` tables (`CONTENT_FORMAT_VERSION = 6`).** Added `GemDef` (5 kinds × 5 grades: `vermilion`, `ultramarine`, `viridian`, `ochre`, `bone_white` × `grain`, `chip`, `flake`, `cake`, `pan`) and `RecipeDef` (chapter + house reputation + optional codex aspect gating) in `rb_sim_content` and `content/{gems,recipes}.json`. Unsocketed gems live in `Inventory.gems` (`CharacterStateDto.gems`) rather than `Inventory.materials` so `VendorOp::SellMaterials` never sells gems.
- **Balanced gold & material sinks (`zone/systems/crafting.rs`, `OP_CRAFTING = 0x0400`).**
  - **Upgrade (`+0 → +10`, +5% base weapon/armor/implicit stats per level):** success rates `100/100/100/100/80/65/50/40/30/20%`; gold cost `25 * next^2 + ilvl * 4 * next` (e.g. +1 at ilvl 10 = 65g; +5 at ilvl 30 = 1,225g; +10 at ilvl 60 = 4,900g); materials `soot` + `scrap` (+1..+4), `oak_gall` + `thread` (+5..+7), `lampblack` + `inkstone` (+8..+10). Failure at +7 and above drops 1 level (never destroys) unless `fixative` (ward scroll) is used.
  - **Imprint:** `150 + ilvl * 12` gold (×2 when promoting Rare → Legendary) + `thread` + `inkstone`.
  - **Reroll (enchant):** `(40 + ilvl * 6) * rarity_mult * 2^reroll_count` gold (`Magic=1, Rare=2, Legendary=3`) + scaling `thread` (+ `inkstone` for Legendary); locks the chosen affix slot after the first reroll.
  - **Sockets & gems:** `AddSocket` costs `200 + ilvl * 10` gold + 1 `burin_point`; `SocketGem` is free; `UnsocketGem` costs `50 * grade^2` gold (50..1,250g) and returns the gem; `CombineGem` takes 3 gems + `100 / 400 / 1500 / 5000` gold.
- **SavePipe integration.** `ItemInstance` carries `upgrade`, `sockets`, `reroll_slot`, `reroll_count`, synced through `ItemDto` (`convert.rs`); `JourneyDto.codex` persists unlocked aspect keys. Crafting ops spending `> 1,000` gold trigger `SaveReason::Priority` in `ZoneRoom::step` and emit `LedgerKind::Craft` entries.

## MMO phase P18: progression content

- **Code beside the content.** Nothing read `spots.json`, `xp_scale.json` or `vendors.json`, so P18 also added their
  schema (`content.bin` format 5), compiler checks, the xp multiplier in `spawner::spawn_monster` and vendor stock
  and prices read from content. `chapters.json` and `flags.json` changed too: the chapter table lives there.
- **Zones.** All 49 launch zones are placed from the saga's zone table, which owns the bands (not `levelAt`). The
  saga bands whole Dog-Ear countries only; the twelve zone sub-bands and their spot names are new. `larkmeadow` is
  now The Lea (`ow:0:-1`, 10–13) and `hoarwood` Rimeholt (`ow:2:-1`, 30–32); Hearthmere is 1–10.
- **`min_level` is the chapter's ring** (1, 10, 25, 45, 70), not each zone's band: inside a ring the monsters are the
  soft gate. `vendor_tier` is the chapter number (1–5). Gates themselves are P12.
- **Chapters.** `first_term`, `low_tide`, `overdrawn`, `margin`, `dog_ears`; chapter 1 keeps its flag
  `first_term_done`, the others set `chapter_2`…`chapter_5` as the story's quests name them (the story's `chapter_1`
  is `first_term_done`). The Margin zone (67–70) belongs to chapter 4.
- **Training spots.** 202, with the story's `ts.*` names, families and levels for Acts I–IV. Story families without a
  monster yet (revenants, Scrapers, knights, studies…) use inkblots, craglings and the like, so there are only the
  eight monsters P2 ported. Glimmerwisps give about 1.6 times the xp for their hp, so wisp spots mix in craglings.
  Centres are fixed world coordinates, checked once against the terrain of world seed `20261123` (mostly walkable dry
  ground, clear of safe sites); they are not tied to generated camps, ruins or groves. **No sim system fills spots
  yet**: the spawner still uses biome packs and `levelAt`.
- **Pace** (`xp_scale.json`, minutes a level at a spot): 3–6 at levels 1–4, 10 at 5–19, 40 at 20–44, 100 at 45–84,
  120 at 85–98, after [grind.md](story/quests/grind.md#1-the-pace-it-aims-for). `tests/pace.rs` takes the kill xp from
  the spawner and models the kill rate: 540 unscaled monster hp a minute (about 12 kills), a solo hero at the
  monster's level, no rested xp, party, night or xp gear. It measures no real fights. Result:

  | Levels | Target (min) | Spots, fastest to slowest | Median |
  | ------ | ------------ | ------------------------- | ------ |
  | 5–19   | 10           | 8.1–11.2                  | 10.2   |
  | 20–44  | 40           | 31.7–44.9                 | 41.1   |
  | 45–69  | 100          | 81.5–109.4                | 102.1  |
  | 70–84  | 100          | 95.7–110.3                | 102.9  |
  | 85–98  | 120          | 116.5–131.7               | 124.3  |

  Levels 1–4 have medians of 1.7–7.3 minutes (xp is a whole number, so the first levels are coarse). The multiplier
  applies to every monster, bosses and quest spawns included.
- **Vendors** (replaces P7's constants). Five tiers: stock level capped at 10, 25, 45, 70 and 99, rare weight 0, 8,
  20, 28 and 40 %; tier 1 sells no greatsword, greataxe or wand. Stock stays 8 smith and 4 alchemist rows, buy price
  sell value × 4 (§13.5), tinker `60 + 14 × level`, brewing costs the reference's, a boon 1 gold per 10 s. Refills
  went from 3/9/27/81/243 to 3/10/30/75/160 a charge, because monster gold grows only linearly with level. These
  numbers are not tuned against an economy measurement (P22). The tier cap does not touch the tinker.
- **P12's gates now follow the table.** P12 merged while this was built and read the first row of a ring.
  `zones::zone_def` now finds the row by `at`, so ring 1 needs level 10 (it was open at 1). A zone's `chapter` is the
  one that takes you there, so a dungeon door asks for the flag of the chapter before it (chapter 1 zones: their
  own, as before). Hearthmere and ring 1 doors keep `first_term_done`; ring 2 doors, open before, need `chapter_2`.
- **Left for others (done in P16).** The P1 sample's areas and chapter 1 quests now lie inside their zones.

## MMO phase P12: zone transfer, gates, instances, waystones, drain

- **Zone keys.** Overworld `ow:<zx>:<zz>`; dungeon `dg:<zx>:<zz>:<site>:<theme>` and raid `rd:…` name the overworld
  zone and site of their door, so `/mmo/enter` can put a character saved inside one back at that door (an instance
  belongs to its party and does not outlive it). Any other key enters at the start zone's waystone.
- **Level gates.** `min_level` of an overworld zone comes from its `zones.json` row (P12 took the row of its ring
  from three sample rows; P18 placed every zone and the lookup is now by `at`). The sim refuses a gate below it (one
  `TransferRefused` while the avatar stands in it), and `/mmo/transfer` checks it again against the leased state.
- **Dungeon and raid instances are per owner.** Placement keys them by `(zone_key, realm, tier, owner)`, the owner
  being the party of the leader at the door, else the character; overworld instances stay shared.
- **The token** is 32 lowercase hex chars, stored at `mmo:transfer:<token>` for `TRANSFER_TTL_S` (60 s) and read
  with `Cache::take` (`GETDEL`), so a replay or a double click finds nothing. When the lease answers
  `SavePending` (a P20 trade save still queued) the API puts the token back and answers 409; the client retries a
  few times, then falls back to `/mmo/enter`. Every other refusal rolls the epoch bump back.
- **A leaving avatar ignores commands.** From `TransferOut` until the room takes it out, its inputs, vendor and trade
  ops are dropped in `apply` and the latches, so nothing moves or changes hands after the handoff snapshot.
- **The drain is a channel transfer.** Each avatar gets `TransferTo::Channel` with entry `Saved` and
  `skip_instance` = the draining instance, `DRAIN_PER_TICK` (4) per tick; the room takes no joins and closes once
  empty. A `Failed` handoff kicks the session, whose client then enters through `/mmo/enter`.
- **Chapter gates read the quest log (P15).** A dungeon whose content row names a chapter opens when that chapter's
  `done_flag` is set in the avatar's `QuestLog`, so a chapter finished this session opens the door at once; no copy of
  the flags is kept for transfers. A dungeon or raid room has no content zone: P15's zone areas match the overworld
  terrain.
- **`social_e2e` speaks the zone protocol.** It still sent the match protocol, which zone rooms refuse since P10.

## MMO phase P15: quest engine

- **One engine for every story quest kind, closed sets only (M13).** The quest step reads the content tree in place
  (`&'static`, no copies) and keeps fixed per-avatar `QuestLog`s and per-zone tables sized in `ZoneWorld::new`; the
  zero-allocation test drives accepts, talks, an escort walk and its end. Listener index: a counting sort by event
  kind, runs in avatar order and binary-searched, rebuilt only when an objective set changes (§12.5).
- **Content gaps closed in the schema (format 4), so P16, P18 and P23 add data only:** counters with a daily, weekly or
  season reset and `counter_ge` / `counter_lt` / `counter_add` (grind G1, events E3 with a `counter` schedule),
  `per_counter` and `chance` rewards (G3, G9, E9), `quests_done` objectives (G10), score tiers `rank_le` (E2), puzzle
  kind `quiz` with `bell_s` (E4), a stage `requires` (class C3), `carry.fragile` (C1), `escort.alone_s` (the story's
  30 s, the spec's 60 s default), `fail_quest`, seven object kinds (Q3: book, bell, easel, painting, rope, bed,
  grave), and `zones.at` (the `ow:<zx>:<zz>` a content zone is; only Hearthmere is placed, P18 places the rest).
  Left for their phases: event instances (E1), multi-zone events (E6), house sides (E7, W1), boss phases (Q5, D2),
  PK-mode conditions and vendettas (W7, W8), courier, ask and pay bounties (G2), attendance and xp windows (G5, G7).
- **Shared event phases.** A world event's quest stages are counters of the run, not of each member's slot; members'
  slots mirror them for the journal and are not saved. Score is per member; `contribute` counts everyone's score. The
  tiers pay at the end whether or not the run succeeded (the success flag is the difference).
- **Escort damage without NPC combat.** Monsters do not target NPCs (P5 AI); an escort takes `atk × dt` from attacking
  monsters within 2.2 units, against `60 × level` hit points. Enough for "the escort dies" until NPC combat exists.
- **Turn-in.** A quest with no `turn_in` completes where its last stage ends (as `rb_sim_content` documents); the spec's
  "the giver when absent" is fixed in mmo.md §12.1. A `choose` reward needs `QuestTurnIn{pick}`; otherwise a `Talk` to
  the turn-in NPC hands it in.
- **Saves without a DTO change.** `QuestDto` keeps its fields: a ready quest is bit 15 of `stage` (bit 14 since 2026-12-01, see the top entry), a bounty's fill and
  the picked branch ride after the four counters, an active quest's fail time is `available_unix_ms`. Saves upsert
  only rows that changed since the load. Account flags and counters live in the character's log for now; world
  flags and counters in the zone (not persisted yet: §5.4 zone state takes them with P23/P28).
- **Reputation and PK points in the log.** House reputation (`rep`, 100 points a level) and `pk_points` are kept in the
  quest log so conditions and rewards work now; `pk_points` is saved through `state.pk_points`, reputation is emitted
  as `Quest` events (`REP`) for the social module to persist (P13 owns the column).
- **Visibility by owner and party.** Quest spawns carry `personal_to` + `party_to` (monsters) or `owner` + `party`
  (NPCs) and their spawn group; AI, skills and the interest encoder read them through one rule
  (`systems::may_engage`, `ZoneFrame::visible_to`).

## Languages: English and Vietnamese

- **A reload changes the language.** The client reads it once, so every string is resolved while the UI is built and no
  frame allocates for text. The pickers are on screens where a reload loses nothing but a typed email.
- **The browser's language is not read:** `?lang=`, then the saved choice, then the default (Vietnamese since the
  entry at the top).
- **The fallback happens in the compiler** for content (each bundle is complete) and at lookup for web UI text, where
  `vi.ts` is a `Partial` so a missing line warns instead of failing.
- **The vendored world generator keeps its English.** `features/world/names.ts` translates its hour words, townsfolk
  roles and site name patterns, so `pencil/vendor` stays close to the reference. A new pattern there needs a row here.
- **The demo takes monster and skill names from the content bundle,** so it and the game name them alike.
- **Left in English:** the F3 debug table, internal errors on the fatal screen (its title and button are translated)
  and the API's problem `detail`.

## MMO phase P10: zone netcode, `ZoneSim` and render contract v2

- **Zone frame slot = wire id.** `ZoneSim` writes each replicated entity at instance slot `id` of
  `zone_slot_layout()` (`ZONE_INSTANCE_CAP` 2 240 = `ZONE_MAX_IDS`), so the static ranges are the wire id blocks and
  no slot map is kept. A removed id is hidden by a per-frame `seen` counter. Missiles and areas share the hazard
  block, so their two ranges overlap: the renderer's shader also checks `Meta.kind` against the range kind (every
  arena path already writes `Meta.kind` per slot, so arena modes are unchanged).
- **`ZoneMeta` instead of new pose fields.** The per-entity fields renderers need (archetype, look, action and phase,
  hp and flags) are four packed `u32`s at `FrameHeader.zone_offset` (the former `reserved`); arena frames leave it 0.
  `RENDER_CONTRACT_VERSION` 2.
- **Pose mapping.** x = zone x, y = −zone z, z = `terrain.height_at`, rot = −yaw − π/2: the arena's renderer
  convention, with no change in `renderer-three`. The statics have `arena_half` 0 and no walls; P11 draws the
  terrain from `ZoneChunks`.
- **Events and owner state as flat words.** `ZoneSim` copies `ZoneEvents` into 8 words per event and `OwnerState`
  into 28 words each advance, for the page to read without a decoder in JS. The worker ↔ page protocol for these
  and for actions is left to P11; `SimRunner.zone` exposes the handle in the worker or inline host.
- **Not replicated yet.** Avatar skill missiles, areas and traps are local to the sim in P10 (monster hazards are
  sent). `FIRE` held is "stand still" (`input_flags::STAND`).
- **`NetClient` over a `NetPort`.** The arena and zone sims differ in method names and stats; `arenaPort` and
  `zonePort` adapt them, so one `NetClient` drives both.
- **Placeholder geometries.** The zone kinds draw as simple bodies (capsule-like for avatars and monsters, cylinder
  NPCs, octahedron drops, icosahedron missiles, flat disc areas) until the pencil look port takes them.
- **Fit around P14, P17 and P20 (merged first).** P14 took tags `0x0B` and `0x0C` for `Chat` and `ChatSend`, so the
  zone control tags moved to `0x0D..=0x11` and P10's placeholder chat structs were dropped for `rb_sim_netcode::chat`.
  `Action` gained `Trade` (P20 `TradeOp`, the partner as a wire id) and `Progress` (P17 `ProgressOp`), appended so
  older variants keep their numbers. A `Trade` event goes only to the two traders (`Scope::Pair`), `MasteryUp` to its
  owner and `Meditation` to the interest set. `ZoneRoom::act` stays for host-side callers; client actions come
  through the session inbox (`Inbound::Action`).
- **Spec fix.** The `mmo.md` P10 row named `crates/game/room/src/zone/publish.rs`; the publish code is in
  `zone/net.rs` and `zone/room.rs`.

## MMO phase P14: the social bus on game nodes

- **`rb_infra_pubsub` is in `GAME_SAFE_API`** (M11). `rb_game_app` adapts it (`PubSubSocial`, Redis driver on the
  node's `REDIS_URL` and prefix, the same as the API's pubsub); `rb_game_host` sees typed topics and events only
  (`SocialBus`, `SocialTopic`, `SocialEvent`), since it may not use `serde_json`. No new variable: a zone node
  (`GAME_ZONES=1`) always runs the bus.
- **Topics and payloads are spelled twice.** Game crates may not use `rb_mod_social_port`, so the channel names and
  `ChatBusDto` / `MailNoticeDto` live in `rb_game_ticket::mmo`, and the adapter reads `PartyChanged`, `GuildChanged`
  and `KickNotice` with its own serde structs. Tests on each side pin the names and shapes.
- **Subscriptions per character, counted per node.** At `Entered` a character holds its kick, whisper and mail
  topics, its party, guild and house, its zone's chat and `mmo:world`; a topic is subscribed once per node and
  dropped with its last character. A lost subscription is tried again every second.
- **Joining a party or guild.** The node is not subscribed to a party none of its characters is in, so
  `rb_mod_social` now also publishes `PartyChanged` on every member's whisper channel (parties have at most 20) and
  `GuildChanged` on the creator's or joiner's whisper channel (`SocialBus::publish_guild_to`). Changes after that
  arrive on the party and guild channels. Older versions are ignored.
- **Party ids in the sim are node-local `u16`s** (the sim's `party` field), given on first use and forgotten with the
  party's last member here. Two nodes may number one party differently; nothing compares them.
- **Kick delivery and the P20 kick window.** A kick reaches every lease of the character on the node (`max_epoch` =
  the newest loaded when the kick arrived, so a kick that is late never hits a newer lease). The room kicks the
  session, saves the avatar with a `Leave` save (a pending trade pair first) and takes it out at the next step. Two
  orderings close the window: presence is written only after the kick topic is subscribed (or after 2 s), and
  presence is cleared only after the `Leave` handoff is written (`ZoneBook::left_after_handoff`). `/enter` therefore
  ends its kick wait with the handoff in place; a handoff that still waits on a queued trade pair answers
  `SavePending` (P20) instead of bumping the epoch, so the pair commits instead of being aborted as
  `lease_replaced`. `/enter` now also kicks **the same character** when it is still online (a reconnect, a second
  tab), which before went ahead at once and left the old lease playing; the cost is one save round trip on such a
  re-entry, or the 3 s wait against a node without P14. `trade_aborts` stays for crashes and old nodes.
- **`Kick{Banned}`** is a new `KickReason` (appended) for `KickNotice` (a ban); `/enter`'s raw `replaced` stays
  `Kick{Replaced}`.
- **Wire.** `Chat` (`0x0B`, S→C) and `ChatSend` (`0x0C`, C→S) are postcard control messages; `WIRE_FINGERPRINT`
  bumped, goldens remade. `Chat` carries `from_character` (a reply target) besides the name and guild tag, and an
  `Offline` channel answers a whisper to a character with no `mmo:online` key: the client words it, so no prose
  leaves the server. The arena client ignores `Chat`; the zone chat UI is P30.
- **Rate limits.** `ChatSend` is limited in the session reader (`SessionConfig::chat_rate`, 1/s burst 5) instead of
  `rb_infra_ratelimit` per user: one online character per account makes the session the user, and the reader drops
  the line before it costs the node anything. House chat adds 1 per 10 s on the node. Lines past a limit, from a
  muted user (`mmo:mute:<user_id>`), empty or too long after NFC and control stripping, or on `System`/`World` are
  dropped (`game_chat_dropped_total`); a mute-check outage lets chat through (logged).
- **Local chat in the room.** Say (30 units, `SAY_RANGE`) and yell (the instance) come in as `SocialCtl::Chat` with
  inline text (no box: it would be freed on the shard, D1) and are fanned out in `ZoneRoom::publish`: one frame per
  line from the room's arena, shared by every reader; at most 64 lines a tick. `ShardCtl` grows to about 900 bytes
  (about 0.9 MB of queue per shard). The counting-allocator test covers say, yell and kicks.
- **Mail notices** (`mmo:mail:<character_id>`, `MailNoticeDto`) reach the room as `SocialCtl::Mail`, which only
  counts them: the sim mailbox is P21. Invite notices on the whisper channel are not forwarded to the client yet (P30
  adds a notice message); the client can list invites over REST.
- **`chat.log`.** Every accepted line (whispers under their target, say and yell under the instance, others under the
  party, guild, house or zone key) is batched and enqueued every 2 s; the channel number is the `ChatChannel`
  order (say 0 … world 9). Bus lines from other nodes are logged by their own node.

## MMO phase P20: item saves and direct trade

- **Items are saved** (the P9 gap): `convert.rs` maps `ItemDto` ⇄ `ItemInstance` by content key (M5). Bag, gear,
  materials, purse, buy-back, today's vendor purchases, the journey and the satchel ride `AvatarRecord` and every
  save. Columns the sim does not carry (sockets, upgrade, set, source, the stored `durability_max`) are kept from the
  last stored row of the same uid (the character's, a trade partner's, or the buy-back list). A row whose base left
  the content is kept as it was. New uids take their source from the sim (see item source below).
- **Durability scale.** The sim counts 0..=100; a stored row keeps its own `durability_max` and the save scales
  back (rounded up), so 37/80 loads as 46/100 and saves as 37/80.
- **Two item columns** (`20261128100700_items_rolls.sql`): `power_roll` (a unique's power) and `rare_name` (a rare's
  name indices). Both are gameplay or display state the P8 table had no place for.
- **Journey keys.** Sites and finds are indices of a zone's terrain (stable per content version), stored per zone key
  in `journey.zones` (`ZoneMarksDto`); lands are biome keys; the boon is its key and seconds left. The satchel and the
  vendor marks name the zone they belong to and are restored only there.
- **Buy-back** lives in `journey.buy_back`: a sold item's row left `items` with the sale; buying it back writes it
  again. The save rejects a uid that is both in buy-back and a bag.
- **Loadout gear** (P17) names uids: a save clears a uid the character no longer owns (sold, traded, dropped).
- **Trade** (`zone/systems/trade.rs`, spec §16.2): mutual `Open` instead of an invite message (the zone messages are
  P10); 8 items a side; a commit id from the room's uid counter. `ZoneRoom::act` queues actions (256 a step) for
  P10 to call; it is also what the tests use.
- **No dupe, no loss on crash.** A trade is saved as one pair job (both or neither) and later saves wait on it
  (`requires_seq`, spec §4.4). A crash before the pair reaches the queue loses the trade and everything after it for
  both (their later saves wait and then go stale with the next lease): both load as before the trade.
- **Aborted trades** (`20261128100800_trade_aborts.sql`). A pair that will never commit (the other side's lease was
  replaced, e.g. an `/enter` elsewhere inside the 3 s kick wait before P14 delivered kicks, or on a node without
  P14; or the pair was refused)
  is aborted at once, without waiting for kicks: each side that still holds its lease gets a `trade_aborts` row, and
  its later saves that require the trade save apply right away. They apply without the trade: the uids it got are
  dropped from the save (they stay with their owner), the gold it got comes off the purse (not below 0), and what
  it gave (items still its rows, gold) comes back in a refund mail (kind 3). The replaced side loaded the state
  before the trade. A pair also checks that every given uid is the giver's row right now (`not_owned`), so an item
  stripped by an abort cannot be passed on. Residual: gold the side got and spent before the abort is not taken
  back below 0, and an item it got and sold to a vendor in that session pays its sell value; refund mail is claimed
  in the zone once P21 lands.
- **Item source.** `ItemInstance::origin` (`ItemOrigin`) is set by the sim: vendor stock and tinker gambles are
  `Vendor`, starters `Starter`, everything else `Drop`. A new uid saves with it (`items.source = vendor`); a traded-in
  uid with no stored row saves as `trade`; a stored row keeps its own source.
- **Full effect queue.** A room whose effect queue is full holds one pending trade per slot (the commit is saved next
  tick; no other save of the pair goes first).

## MMO phase P17: progression

- **One place for xp.** `zone::systems::progression::grant_xp` replaces `combat::grant_xp`. Only kill xp draws on the
  rested pool; discovery, meditation and (later) quest xp never do. Xp left over from level 99 starts the mastery bar.
- **Mastery content** is two tables, `mastery_boards` and `mastery_nodes` (`CONTENT_FORMAT_VERSION` 3), with a point
  gate (`requires_points` on the same board) instead of a paragon adjacency graph. The compiler writes
  `mastery_xp_to_next`, so the sim never calls `powf` for it. The four boards (Edge, Binding, Wellspring, Wayfarer)
  and their numbers are a first pass and hold 368 points against the cap of 300.
- **Respec prices.** The spec's "gold × level² / 10" is read as `level² / 10` gold (90 at level 30, 980 at 99), and
  "a single node for less" as a tenth of that. Both are free below level 20. The reference's `refundCost` is not used:
  from level 20 it costs more than a full respec. The mastery boards can be reset too, at the same full price; the
  spec did not say. All the numbers are in `content/progression.json`.
- **The sage.** Respecs need an NPC with the `sage` role. Generated towns have none until content NPCs are placed, so
  a town's warden stands in.
- **Meditation** needs a safe town: the house common rooms and town shrines are not in the terrain yet. "Below the
  max level reached minus 5" is the account's highest live character in the realm (`CharacterDto.account_max_level`,
  read at lease time).
- **Rested xp** is computed by the node at load from `rest.saved_unix_ms`, the time of the last save (new
  `characters.rest` column). Any time without a save counts as offline, so a node crash also counts as rest from the
  last periodic save.
- **Derived points.** Unspent stat points are recomputed at join (`5 · (level − 1) − spent`), so characters levelled
  before P17 get theirs. A save with more points than its level earned is rejected by `rb_mod_characters`.
- **Loadouts hold the skill bar and gear only** (owner decision, replacing "tree, attributes, bar, gear"). With
  points in a loadout, a build saved early or right after a respec was a free respec on every switch. Skill ranks,
  stat points and mastery are shared; respec keeps its gold price.
- **Switching needs 5 s out of combat** (`OUT_OF_COMBAT_S`: no damage dealt or taken), instead of a safe area. The
  clock is its own per-avatar tick, not `AvatarLife::calm`, which only counts damage taken and which casting resets.
  Gear is stored by uid in `EQUIP_SLOTS` order; 0, a missing item or one that cannot be worn leaves that slot as it
  is, and a bag with no room changes nothing.
- **Outcome op codes** are `range | index`, one range of 256 per system, listed in `vendors.rs`: inventory
  `0x0000`, vendor `0x0100`, progression `0x0200`; the next takes `0x0300`. `OP_VENDOR` was `0x01`, so vendor codes
  collided with inventory ones. No client reads the codes yet.
- **Not here yet.** `Action::Progress` has no wire message until P10, and items do not reach the zone sheet yet, so
  loadout gear only takes effect once they do. Season resets of mastery are P26. North Light, Strong Tea and the
  repeatable xp cap (`docs/story/quests/grind.md` gaps G4–G6) belong to P15/P23.

## MMO phase P9: zone rooms, saves, ticket v2, `rb_mod_zones`

- **Room kinds.** A shard holds a `RoomSlot` enum (M1): match rooms and `ZoneRoom`s side by side. Zone rooms are
  capped at 4 per shard (`ZONES_PER_SHARD`, §0) and need `GAME_ZONES=1`; a node without zone providers rejects
  v2 tickets. Zone modes 5, 6, 7, 11 are in every mode table; only mode 5 (`zone`, 120 slots, soft cap 80) is
  placed by the API in P9.
- **Saves** leave the shard in pooled `Box<AvatarRecord>`s (`SavePipe`, `SAVE_POOL`): the shard fills one when it
  forwards `ZoneEffect::Save`, so a save allocates nothing on the shard. The side runtime merges the record onto
  the loaded `CharacterDto` (`convert.rs`), writes the handoff on `Leave`/`Drain`, and queues the
  `characters.save` job with retries. The node now waits up to 10 s at shutdown for saves still being queued
  (spawned tasks would otherwise be cancelled with the runtime, losing `Drain` saves).
- **`/v1/mmo/enter`** (`rb_mod_zones`) follows §4.3: row lock, one online character per account (publish
  `mmo:kick:<char>`, wait up to 3 s), the handoff applied by `rb_mod_characters` (M18), epoch bump,
  `mmo:char:<id>:<epoch>`, placement, `game:match:<instance>`, a v2 ticket. It reuses the `MATCHMAKING_*` ticket
  key, kid, game servers and proto: one signing key for both ticket kinds. The module needs `rb_game_ticket`
  (`MODULE_GAME_EDGES.zones`); `rb_app` gets the DTOs through `rb_mod_zones::app`.
- **Placement** (§6.4) admits on `load + pending ≤ soft_cap` (`incr game:zone:<id>:pending`). Instances are
  ranked by party, guild, fullest, then channel, but party and guild counts are 0 until presence carries them
  (P13/P14). A new instance takes the lowest free channel under `game:zone:new:<key>:<realm>:<tier>`. The server
  pick is lowest `rooms / capacity`, not `rooms × step_p99`: `ServerStatusDto` has no step time yet. A live row
  with no `game:zone:<id>` for 20 s is closed; a newer one counts as empty. `game:match:<instance>` is written on
  every placement (its TTL would end a long-lived instance otherwise). The skip key comes from the client's
  `skipInstance` hint ("try another channel").
- **Zone names.** The module cannot read content, so `zone.name` in the answer is the zone key; the client shows
  the text from `zone.<key>.name` (P10).
- **Reject codes.** P9 has no zone messages: a missing `mmo:char` answers `MatchNotFound` (the client calls
  `/enter` again) and a full room `Busy` with a retry. P10 adds the zone codes.
- **The kick is published, not received** (until P14, which delivers it). Nodes subscribe to `mmo:kick:*` with the
  social bus (P14); until then the 3 s wait ends at the timeout when the old character is on a node, and its saves
  are fenced by the epoch (M7).
- **Zone state** (`ZoneEffect::ZoneStateSave`) is dropped: `mmo:zone:<key>:state` lands with world events.
- **Only overworld keys** (`ow:<x>:<z>`) are built and placed; dungeon, raid and rift keys come with P12.
- **From P7:** the room sets its item uid block (`set_uid_block`) and carries gold and the vendor `stock_key`
  (the first 4 bytes of the character id) through `AvatarRecord`. Gold above `u32::MAX` stays out of the zone
  and is kept in the save.

Left for later phases:

- **Items in the zone** (done in P20). The sheet starts with an empty `Inventory` and the save copies the loaded item rows, so
  loot, purchases, durability and sales are in no save yet; the journey (`set_journey`), the satchel
  (`restore_satchel`, read `satchel()` before `leave`) and buy-back are not saved either. Mapping `ItemDto` ⇄
  `ItemInstance` (with `durability` and uids from the block) is the next persistence step (P10/P11 owner to pick
  it up before loot matters).
- **Gear swaps heal** (the P5 recompile rule, see P7 below): untouched, still to gate before PvP (P27).

## MMO phase P7: loot, vendors, durability, discovery, stakes

- **Files.** `zone/systems/{loot,vendors,discover,hazards,stakes}.rs`. Hooks outside them: `world.rs`; `combat.rs`
  (`slay` rolls the loot, `fall` takes the death wear and drops the satchel, a build skips broken items, and loot
  shares the kill-credit rule); `skills.rs` (a `potion_tier` getter); `rpg/items.rs` (`ItemInstance::durability`).
  Loot and death costs are direct calls, not reads of the capped event buffer, so a full buffer cannot lose them.
- **Durability belongs to the item**, as the `items.durability` column does. A per-slot counter would not survive a
  save, and would let a cheap item stand in for a costly one at the smith.
- **Operations are latched.** `apply` queues inventory and vendor operations (256 per tick) and the vendor step runs
  them, so their events are not cleared by the tick. `outcomes()` holds the last tick's results.
- **Tonics** (count and tier) stay in the P6 skill state; respawns and waystones refill them as P6 does.
- **Ground hazards** share the monster hazard pool and its step (before `combat`). Nothing spawns one yet.

Not in the reference or the spec (tune with the vendor content, P18):

- Vendor stock: 8 smith rows, 4 alchemist rows (amulets and rings), none for the tinker; common/magic/rare weights
  by `ZoneConfig::vendor_tier`. It is rolled from `Goods::stock_key` (the room sets one per character), the NPC and
  the UTC day, at the character's level, so a level-up also rerolls it.
- Alchemist refill: 3, 9, 27, 81 or 243 gold per charge by tonic tier. A timed boon costs 1 gold per 10 s.
- Tonic tier costs are constants in `vendors.rs` (the reference's `TONIC_TIERS`), not content yet.
- A discarded item despawns like any item (the reference keeps it): the 1024-drop pool is shared. Since drop
  lifetimes (2026-12-01) that is by its rarity.
- A full drop pool refuses new drops. A satchel that does not fit leaves the gold in the purse.

Left for later phases:

- **P9 (rooms and saves)** calls `set_uid_block`, `set_goods` (gold, `stock_key`), `set_potions`, `set_journey` and
  `restore_satchel`, and maps `ItemInstance::durability` to the item rows. A leaving avatar's drops and satchel
  are removed, so the room must read `satchel()` before `leave`. Today's stock purchases are in no save, so a
  rejoin restocks them. `Journey` holds this zone's site and find indices; the save stores keys.
- Equipping and unequipping `+maximum life` gear adds the difference to current life each time (the P5 recompile
  rule), so swapping gear heals. Inventory operations work in combat. Gate this before PvP (P27).

## MMO phase P6: skills and behaviours

- **Files.** `zone/systems/skills.rs` (actions, the cast, aim, evade, tonics, triggers) and `behaviors.rs` (the 14
  behaviours, the pending queue, missiles, blasts, areas, traps, dashes). Their state is one `Skills` field of
  `ZoneWorld`, defined there and not in `zone/state.rs`. The hooks outside them are in `world.rs`, `combat.rs`
  (the P5 basic attack is gone; a hit is now a `HeroHit` and fires triggers), `movement.rs` (dashes, waystone
  tonics) and `respawn.rs`.
- **Tick order.** Latched casts, evades and tonics run before `movement`; dashes move in `movement`; `skills` (casts,
  pending actions, missiles, areas) runs before `combat`, which keeps regeneration and hit resolution.
- **Volley missiles keep the reference's hit radius (parity).** `launch` reads the skill's `radius`, which for
  `hundredarrows` and `droneswarm` is the area's (10 and 14). A missile therefore hits what is already that close
  when it is fired, in list order (here: slot order, which is spawn order until slots are reused), whichever foe it
  was aimed at: the random pick sets only its direction. A drone laser (`pierce` 2) reaches three foes anywhere in
  the radius, and its `explode` upgrade bursts where the laser is at the hit, which can be beside the caster.
- **Hit order of a swept missile.** A missile takes foes in the order its path first comes within reach of them;
  those in reach at the same moment go in slot order. This is the reference's per-frame list order with no frame
  length.

### Deviations from Brushwild

Timing and motion (20 Hz server):

- Delayed actions, cooldowns and trigger cooldowns last whole ticks, rounded up (a 0.08 s beam gap is 0.1 s).
- Missiles sweep their path: at 20 Hz a laser moves 3 units a tick. They check the ground every unit, and in a
  dungeon a blocked cell also stops them.
- A dash moves in steps of at most 0.4 and stops exactly at its distance (the reference moves a whole last frame).
  Its contact hits cover the whole path, the last tick included.
- `singularity`'s pull moves monsters through the collision grid; the reference sets their position directly.

Rules:

- **Two tonics share one count.** The HUD has R and F (look-port spec); the reference has one healing tonic and the
  save has one `potions` column. F is new: it restores `potion_heal × tier` of the maximum resource. Both share the
  count and the 1.2 s cooldown.
- **Waystones and a respawn refill up to half the full count** (mmo.md §13.5); the reference refills all. A join
  starts full until the caller sets the saved count (`set_potions`).
- **`on: evade` triggers fire.** The reference fires evading only as a cast, so the one rule on `evade` (the
  `wayboots` unique) never ran. Evading now fires both.
- **A queued skill gets one try.** An enemy skill cast out of range walks in first (`controls.useSlot`); after that
  try the basic attack resumes. The reference keeps it queued, which stops auto-attack while it cools down.
- **A fallen caster stops acting.** Its pending swings, volleys, nova pulses and beam ticks are dropped and its
  following areas end; in the reference all but the beam go on. Missiles, blasts, traps, fixed areas and chain
  jumps go on here too. A caster who leaves the zone takes all of them along.

Server (§16.3) and limits:

- A named target must be within 40 units, `mark` within its range (+2 and the target's radius), points within ±10⁶.
- Aim assist uses the reference default (0.6); it is not a per-player setting.
- The pools are fixed (2 048 pending actions; 512 missiles, 256 blasts, 128 areas, 128 traps) and one missile takes
  at most 48 foes a tick; a full pool drops the new entry and counts it (`Skills::dropped`).

Not ported:

- The Twin Cut `lunge` upgrade. The content sets the parameter and the reference never reads it.

## MMO phase P5: `ZoneWorld` core

- **Tick order.** `movement`, `ai` (with `specials`), monster hazards, `combat`, `status`, `spawner`, `respawn`
  (`zone/world.rs`). The §8.3 steps P5 does not own (skills, loot, discover, quests, pvp, zones) slot in later.
- **The avatar attack is the class's basic skill only**, hitting at its reach (melee) or at once (ranged). Skill
  behaviours, costs, cast-bonus statuses and the pending-action queue are P6.
- **DoTs use the reference formula**, `potency × tick × (1 − resist) × vulnerability`, not `resolve_hit` with
  `dot: true` as §8.3 said: `status.ts` never crits, dodges or blocks a tick. mmo.md §8.3 is fixed.
- **Monster hazards (clouds, fire patches, shots) are in `systems/specials.rs`** and run right after `ai`, at most
  `MAX_HAZARDS` (256; a full pool drops the hazard with a `HazardDropped` event). P7's `hazards` keeps the
  environment hazards.
- **Threat.** Four entries per monster (§8.4); a full table replaces its lowest entry when the new value is higher.
  Healing adds 0.5 × healed to every monster that targets the healed avatar. Kill credit is a 128-bit set of avatars
  that hit; a credited avatar and every member of its party within 50 units of the kill share the xp
  (`(1 + 0.1 × min(n − 1, 4)) / n` each) and gets a `Kill` event.
- **Spawner biomes come from `WorldGen` climate** sampled once per 16-unit cell in `ZoneWorld::new`; the reference
  reads the biome of the player's chunk. Ambient monsters despawn 82 units from every avatar unless they are
  fighting; den elites are resident and restock once every avatar is 200 units away. Night elders and loot are P7.
- **Boss health scales with the zone population**: × (1 + 0.75 × (avatars − 1)); the reference has one player.
- **`MonsterRef { slot, generation }`.** `gen` is a reserved word in edition 2024.

## Story: premise A, Pentimento (docs/story)

- **The story is docs, not content rows yet.** `docs/story/saga.md` and `docs/story/quests/` are written as
  data-ready blocks (ids, kinds, objectives, rewards in P1's vocabulary) with dialogue drafts; porting them into
  `content/` is later work, and text goes to `content/text/en.json` then.
- **Zone bands are content.** The story's 7 × 7 world runs 1–99, so `zones.json` should own each zone's level band
  and `levelAt` stays the generator's default (saga.md "Contract with mmo.md", 1–2).
- **Proposed: `quest_xp_k` per quest kind** (P1 has one value, 0.6): 1.0 for `main`, `raid` and `coop` (term
  bosses, the Gutter, the Master's Piece), 0.3 for `weekly` and `event`, 0.1 for `daily` and `bounty`. The band's daily sum is the
  design budget and the per-kind cap the safety net (saga.md, 12; grind.md G4).
- **Schedules in UTC.** P1's `daily` and `weekly` schedules already fix the spec's world-time cron; the event
  calendar is written in UTC.
- **Format gaps are listed per file** with a workaround each (Q, G, E, W, D, C, X, M); none blocks porting.

## MMO phase P8: persistence

- **Every §4.2 migration landed in P8**, the zone and social tables too (P9 and P13 build on them): files
  `characters_core`, `characters_economy`, `zones_instances`, `social_core`, `characters_pvp`, named for
  `check:migrations`. The users registry lists the member-data tables; `social_sanctions` is `Purge("social")` for
  the P13 listener.
- **Job names are `characters.save` and `characters.save-pair`.** The spec said `character.save` and
  `character.save_pair`; the queue allows `<lane>.<kebab-job>` only and the lane is the module. mmo.md is fixed.
- **`items` slot key is `DEFERRABLE INITIALLY DEFERRED`** (`items_place`). A save writes all of a character's
  items in one `INSERT … ON CONFLICT (uid)`; with an immediate key two items swapping slots fail. The arbiter is
  the primary key, so deferring the slot key is allowed.
- **`character_flags` is a new table** (spec §16.3 named a `characters_flagged` list but no table). A rejected save
  rolls back to a savepoint and leaves only its flag row; the job then succeeds (running it again changes nothing).
- **Ownership check in SQL.** The item upsert updates a stored row only when it is the character's or its realm
  stash's, or its uid has a `trade` / `pk_loot` ledger entry and it is not bound; `RETURNING uid` shows which rows
  were someone else's. Rows of the character and the realm stash that the save does not list are deleted. Quests are
  upserted and never deleted by a save.
- **Fencing is checked twice**: `lock_lease` (`FOR UPDATE`) compares epoch and seq first, then the `UPDATE … WHERE
  lease_epoch = $epoch AND save_seq < $seq` is the guard of record. A deleted character makes its saves stale.
- **The lease lives in `rb_mod_characters`** (`UseCases::lease`, in the caller's transaction): lock, apply the
  handoff save when `epoch = lease_epoch AND seq > save_seq` (M18), bump the epoch, build `CharacterDto`.
  `rb_mod_zones` (P9) calls it from `/enter` and `/transfer` and writes `mmo:char:*` and the ticket.
- **The starter kit is a table in the module** (`domain/starter.rs`), not read from `content.bin`: a module may not
  depend on `crates/sim`. A unit test compares it with `content/classes.json`, `item_bases.json` and `looks.json`; a
  new creatable class needs its row. Rows: Warden, Emberwright, Strider, Glossator (Cyborg is not creatable, §20). Starter items are common, ilvl 1, bound, durability 100/100 (durability
  rules are P7). A new character stores `hp`/`resource` = `i32::MAX` (`FILL_AT_LOAD`), which the node clamps to
  the maximum, as the reference's `1e9`.
- **Names**: NFKC, trimmed, 3–16 letters, one space, `'` or `-` between two letters, no digits, no staff words;
  `name_key` is the lowercase NFKC form. 8 live characters per account and realm (advisory lock per account).
- **API uid blocks**: one block per API process, its counter in memory; a restart takes a new block. (The block
  came from `incr mmo:uidblock`; it is now reserved in Postgres, above.)
- **Save metrics** are in-process counters and structured log events (`metric = "characters_save_stale_total"`);
  the API side has no metrics registry yet.
- **Left for later phases**: market and mail settlement in `apply_save` (P21; the entries are already in the
  ledger), the `characters.save-pair` handler (P20; the DTO exists), party and guild ids in `CharacterDto` (P13),
  seasonal realms at creation (P26).

## MMO phase P4: terrain port, collision grid and wasm chunk export

- **Reference spatial hash and `mulberry32` ported into `rb_sim_rng` (`mmo.md` §5.3 updated).** The pencil world in
  `packages/renderer-three/src/pencil/vendor/world` already runs the reference generator on seed `20261123`. Porting
  `hashInt`/`hash01` and `mulberry32` (`rb_sim_rng::hash_int`, `hash01`, `Mulberry32`) with the reference decimal
  constants (`1.4142`, `6.28`, `6.2832`, `3.14`) and `rb_sim_math` `f32` functions gives 100 % biome and prop placement
  agreement with the pencil demo terrain (`scripts/check-terrain-parity.mjs`) while keeping native and `wasm32`
  bit-identical. `u32_to_01` clamps the top 128 `u32` values to `f32::from_bits(0x3f7f_ffff)` so `[0, 1)` indices never
  round to `1.0`.
- **Shared continuous heightfield; zone bounds enforced by `ZoneTerrain` (`mmo.md` §5.1 updated).** Zone borders at
  `±512` sit on `2 × ROAD_L` (`256`), where reference roads and even-ring sites lie; stamping a 24-unit cliff band into
  `WorldGen` would bury those sites and diverge from `packages/renderer-three/src/pencil`. `WorldGen` stays identical
  to the reference, while `ZoneTerrain` enforces the `1024 × 1024` 1-unit walkability bitgrid (`16 384` `u64` words =
  128 KiB), builds the `257 × 257` 4-unit height grid for line-of-sight checks, and locates road `ZoneGate` crossings
  along all four borders.
- **`ZoneChunks` wasm class (`feature = "zone"`, on by default).** Like `Sim` and `NetSim`, `ZoneChunks` owns reusable
  `WorldTextures`-shaped buffers in wasm memory (`height`, `color`, `mat`, `props_a`, `props_b`, `biome`, packed
  `props`) so `zone_chunk(cx, cz)` allocates nothing per call without `unsafe`. `@repo/sim-wasm` wraps it with
  `createZoneChunks`, `createDungeonChunks` and `createZoneChunkOut`.

## MMO phase P3: rules port (`rb_sim_world::rpg`)

- **Fixed-size, heap-free rule types.** `ItemInstance`, `Tree`, `TreeAllocation`, `Build`, `CompiledParams`,
  `DropList`, `SalvageYield` and `DamageStatList` hold inline arrays (`Copy`, no `usize`/`isize` fields, no `HashMap`).
  Every rule entry point (`derive`, `resolve_hit`, `generate_item`, `roll_drops`, `equip_from_bag`, `unequip`,
  `sort_bag`, `build_tree`, `can_allocate`, `can_refund`, `compile_build`) runs with zero heap allocations so P5's
  `ZoneWorld` can recompile dirty builds and roll loot inside `apply`/`tick`.
- **Attributes, quality and greater affixes.** Allocated stat points (`Attributes`, 5 per level above 1, §13.3) feed
  `Totals` as synthetic `add` modifiers in `gather_effects`, leaving `derive` unchanged. Affix and aspect rolls are
  quantized to `u16` (`0..=65535`); World Tier III drops `ItemQuality::Sacred` (+5 ilvl, 15 % per-affix greater-affix
  chance, aspects × 2) and World Tier IV drops `ItemQuality::Ancestral` (+10 ilvl, 25 % greater-affix chance, uniques
  × 2), where a greater affix multiplies the rolled value by `1.5×` before whole-number rounding (§13.4, §14.1).
- **Reference parity fixes.** `mmo.md` §13.4 now states the exact reference smart-loot numbers (`0.85` class pass in
  `loot.ts` × `0.75` usable-base roll in `items.ts` ≈ 64 %). `content/classes.json` dropped the leftover P1 sample
  `"bar": ["strike", "bash", "cleave"]` on `warden` (which put an unlearned skill on a level-1 Warden's bar) to match
  `warden.ts`, where only `cyborg` overrides `bar`.

## MMO phase P1: content format and compiler

- **One serde type set, two forms.** `rb_sim_content` types read JSON (string keys, through the `author` resolver
  behind a feature only `rb_bin_content_gen` turns on) and postcard (dense ids = the row's index in file order). The
  sim reads tables by index and never parses JSON. No generated Rust ids: Rust code finds a key with `Table::find`
  once at load. The format and every check are in `content/README.md`; the Rust types are the schema.
- **`content.bin`** is `RBCT`, `CONTENT_FORMAT_VERSION` (u32 LE), the FNV-1a 64 of the body (u64 LE) and the postcard
  `ContentDb`. `CONTENT_HASH` is that hash: `Content::hash` at runtime and a const in `content-ids.ts`, not a Rust
  const. Outputs are `content/gen/content.bin`, `content/gen/text/en.json` and
  `packages/contract/src/gen/content-ids.ts`, all gitignored and written only when the bytes change. `pnpm check`
  always validates and writes (there is no separate check mode); `--check` and `--write` are accepted and ignored.
- **Text.** No prose in `content.bin`: rows carry derived keys `<kind>.<id>.<field>` (checked to exist), dialogue
  names its keys. `TextId` is the index in the sorted bundle. The TS file holds no text keys.
- **Houses: 3** (Sepia, Graphite, Chalk), from the owner's answer (§20.2); §11.4 said 4 and is fixed.
- **Schedules are a closed set**, not cron: `every {minutes, offset}`, `daily {at}`, `weekly {day, at}`,
  `world_hour {from, to}`, `trigger`. Cron is more than the zone needs and a parser to trust.
- **Quests gained what the story quests, dailies and events needed:** kinds `world_boss`, `cargo`, `treasure`;
  objectives `hold`, `carry`, `signal` (a dialogue choice or node completes it; `talk` takes an NPC only) and `bounty`
  (filled from a template); conditions `rep_ge`, `escort_lost`, and `house_is` in place of `faction_is`; actions
  `offer_quest`, `signal`, `choose` (picks a `by_choice` branch); a required `level` (the xp budget), `turn_in` and a
  `bounty` template. Events point at a quest whose stages are their phases, with `duration_s`, reward `tiers`, a
  `pvp` override, `success_flag` and `memory`. Dialogue has conditional `entries`. Puzzles have an area, placed
  elements and a `fixed` or `seeded` solution. Daily pools and board slots are new tables. §12 is updated.
- **A file in `content/` that no table reads is an error**, so a misspelt table name cannot drop its rows.
- **Sample rows** are one vertical slice (the Warden, chapter 1, a quest of every kind, three events, the board); P2
  ports the rest. Their numbers and names come from procedural-rpg (MIT), credited in `THIRD_PARTY_NOTICES.md`.

## MMO phase P0: 3D only

- **`pnpm gen renderer --keep 3d` ran.** `packages/renderer-pixi`, its web dependency, its ESLint glob and the
  `gen:renderer-*` blocks are gone; `loadRenderer` is `load3d`. `?renderer=2d` no longer exists and touch mode
  opens three.js too (touch mode still lowers decorations and the canvas size). Render contract changes from here
  on touch one renderer (`docs/specs/mmo.md` §0). The PixiJS rows in `docs/performance.md` and `client.md` §10.2
  stay as the record of what was built and measured.
- **Third-party notices are unchanged:** PixiJS was an npm dependency, never ported code, so it had no row.

## Pencil look: vendored WebGL2 renderer, Preact HUD (`?world`)

- **Vendored, not rewritten in three.js.** The Brushwild look is one raymarched SDF pass with hatching, paper grain,
  ink outlines and day/night in its shaders. A three.js port would change the pixels, and the task is to look the
  same, so the reference `gfx`, `world` and `core` JS lives in `packages/renderer-three/src/pencil/vendor` behind a
  typed `PencilView` (`@repo/renderer-three/pencil`). The package gains `allowJs` (with `checkJs` off) for it, and
  ESLint and Prettier skip the vendor folder and the vendored CSS. It does not implement `RendererAdapter`: it draws
  a `PencilScene`, not the arena render contract ([spec](specs/look-port.md)).
- **Preact for this HUD only.** The reference HUD is Preact with signals; keeping it lets the vendored CSS apply
  unchanged. `preact`, `@preact/signals` and three `@fontsource` packages (Alegreya, Patrick Hand, Atkinson
  Hyperlegible) are added to `apps/web`, loaded only in the `?world` chunk. The arena HUD is untouched.
- **Accepted per-frame allocations** (`client.md` §0.2): the vendored camera's small vector maths, the copies in
  `renderer.holdPaper` and the `uMapRect` array in `minimap.bind`, left as in the reference so the files stay
  comparable. In our code: the HUD signals redraw only on a changed value (primitives, rounded with `quant`), and
  plates and damage numbers reuse pooled DOM nodes but write a `transform` string per shown node each frame.
- **Reference-picture choices.** The camera after the title is the `above` view (pitch 0.8), as in the reference
  screenshots; `view=behind` gives the reference's default. The hotbar has four skills plus R and F tonics as in the
  pictures (the current reference has one tonic and an evade slot).
- **Game rules are a local stand-in.** `apps/web/src/features/world/demo-game.ts` keeps the reference's movement,
  walk cadence, camera-relative keys and spawn layout, with placeholder numbers, until server state drives the scene.

## MMO-lite spec

`docs/specs/mmo.md` (design only) makes these choices; the numbered rows there (M1–M18) give the reasons.

- **Zones are a second room and world kind.** `ZoneRoom` sits beside `Room` (the shard holds a `RoomSlot` enum) and
  `rb_sim_world::zone::ZoneWorld` beside the 8-player arena `World`. Arena modes are unchanged.
- **The MMO world is bounded**: 7 × 7 zones of 1024 units at launch, generated from one fixed seed; borders are
  transitions at gates, not seamless.
- **Zones use state sync with interest only** (no relay or rollback); the client predicts only its own movement.
- **Content is data** (`content/*.json` compiled to `content.bin`); behaviours stay a closed enum in code; no
  scripting language in quests.
- **Game nodes still have no database access.** Loads come through the cache, saves go through the queue; every
  save is fenced by `lease_epoch` and `save_seq`; the API applies the handoff save at transfer.
- **Ticket v2** adds `character_id` and `lease_epoch`; nodes accept v1 and v2.
- **`rb_infra_pubsub` joins `GAME_SAFE_API`** so nodes carry cross-zone chat, party, mail and kick messages.
- **One online character per account**; the stash is per account and realm.
- **Personal loot**, except items a red-named player drops on a PK death.
- **The reference's per-hero difficulty becomes world tiers per instance**; **seasons are realms** that never meet
  and merge into the eternal realm at season end.
- **Mail and the marketplace settle inside the save transaction** (escrow without database access on nodes).
- **Factions are the houses of the magic academy.**
- **Ported code keeps its MIT credit** in `THIRD_PARTY_NOTICES.md` and a header line per file.

## No owner-specific deploy values in the tree

- **`GHCR_OWNER` has no default.** Both production compose files require it (`${GHCR_OWNER:?…}`), so a deploy sets
  it in its environment. A missing value stops compose instead of pulling someone else's images.
- Domains, hosts and storage endpoints in docs and example files are placeholders (`*.example.com`) or localhost.
- The comments in the three applied migrations are left as they were: sqlx checksums each file, so any edit would
  fail `migrate` on a database that has run them.

Deviations from `docs/web-game-boilerplate.md` and choices the spec leaves open, newest first.

## Join latency: fill wait, long poll, lobby preload

- **Where the time went** (from the code, with the production drivers): a solo `arena8` player waited `max_wait` 3 s;
  then for the next 1 s cron tick (0–1 s); then, with `QUEUE_DRIVER=redis`, for the queue worker to pick the job up
  (apalis-redis polls every 1 s, 0–1 s); then for the client's next 500 ms poll (0–500 ms, plus a round trip). The
  inline `form_matches` of the enqueue never helps a solo player, because nothing has waited yet.
- **Fill wait.** `Mode.max_wait` is gone. A mode that fills with bots waits `MATCHMAKING_FILL_WAIT_MS` (default
  1000, 0 allowed) from the oldest queued request; a human-only mode forms as soon as `min_players` are queued. The
  trade-off: players who queue more than about a second apart now get separate rooms. Raise the variable to bring
  back a longer window.
- **Long poll, not SSE or a WebSocket.** `GET /v1/matchmaking/requests/{id}?waitMs=` holds a queued request for up
  to 5 s (`MAX_POLL_WAIT`, well under `REQUEST_TIMEOUT_MS` and the shutdown budget). It is the same operation, auth
  header and response, so no new contract surface: `EventSource` cannot send the bearer header, and a socket would
  need its own auth. Version skew is handled in both directions (by design; neither pairing was run): without
  `waitMs` the API answers at once, and the web client keeps its status requests at least 500 ms apart, which is about
  the old poll against an API that ignores the parameter.
- **The held request forms the match.** When its fill wait ends it runs `form_matches` itself (a transaction with
  `FOR UPDATE SKIP LOCKED`, so replicas and the cron job may race it safely). No new timer task, and the match no
  longer depends on the cron tick or the queue poll. The cron job stays for clients that do not hold a request, and
  for expiry.
- **Wake-up is in-process:** a broadcast of the request ids that were matched or cancelled. A match formed by
  another API replica is seen at the next recheck (500 ms, `POLL_RECHECK`). Redis pub/sub was not wired for this:
  a replica's own held request forms the queue when its fill wait ends, so the recheck matters only for players who
  share a match formed elsewhere.
- **`created_at` comes from the application clock** (it was the database's `now()`), because the same clock
  measures the fill wait; with a 1 s wait, skew between the two hosts would show.
- **Lobby preload:** an `?online` page loads the renderer chunk and the sim wasm while the player is in the lobby
  (`preloadSim` in `@repo/engine`; assets are immutable), so those downloads are not between the ticket and the
  socket. The sim worker script is still fetched at boot.
- **No netcode change.** The room, `Hello`/`Welcome` and `NET_PROTO_VERSION` are untouched. `packages/contract` is
  the sim ↔ renderer layout only and holds no API types, so it did not change; the web's request types are in
  `apps/web/src/features/match/match-api.ts`.
- **Timings in the logs:** `match formed` has `waited_ms`, `pick_us` (game server status), `spec_us` (match spec
  write) and `form_us`; debug lines give the ticket's `sign_us` (API) and the join's `route_us` and `admit_us`
  (game node).

## Front-end runtime performance pass

- **three is patched** (`patches/three@0.187.0.patch`, `pnpm patch`). Most of what a 3D frame allocated (the total
  fell by 77–89 %) came from a few lines in three r187 that allocate for no result: a closure that made `Attributes.update` create a
  context on every call, string keys built per draw and per pass, `array.length = 0` and `Set.clear()` freeing
  storage that the next frame allocated again, a new state object per WebGPU pass, hashes recomputed from
  unchanged numbers, a frustum built although nothing is culled, and `for…of` in the per-object loops. No option
  turns these off. Each hunk keeps three's behaviour and is marked `[patch]`; patched and unpatched builds drew
  pixel-identical frames (docs/performance.md). **Cost:** the patch is tied to the exact pin. When three moves,
  redo it or drop it and measure again (`heap.spec.ts` fails if the allocations come back). `pnpm gen renderer
  --keep 2d` removes it with the renderer. Rejected: writing our own WebGL2/WebGPU renderer (0 bytes of ours,
  but it drops three, which the spec names), and overriding three's private methods at run time (breaks
  silently).
- **What is not zero is explained, not hidden** (docs/performance.md, "What is left"): GPU API wrapper objects, one
  GPU fence per frame (`gpu-queue.ts`, which prevents the uncapped 0.8 s stalls), one view per WebSocket message,
  and numbers V8 boxes. Removing the fence or marking only every nth draw would change the stall bound, so it stays.
- **3D backend: WebKit starts on WebGL2, and WebGPU must pass a test frame.** On an iPhone (iOS 26, Chrome, so
  WebKit) the 3D view showed only the clear colour while the match ran. The cause is **not confirmed**: Playwright's
  WebKit on this macOS has no `navigator.gpu`, and no device was at hand. So WebKit (detected by
  `navigator.vendor`, which every iOS browser reports as Apple) gets WebGL2, which draws the scene in Playwright
  WebKit; `?backend=webgpu` still asks for WebGPU. Whenever WebGPU is about to be used, a test frame is drawn on a
  scratch canvas first (a canvas that had a `webgpu` context cannot give a `webgl2` one) and checked for GPU errors
  and for a blank picture; failure falls back to WebGL2 with a console warning. The test costs start-up time on
  WebGPU browsers (docs/performance.md, startup).
- **Touch mode caps the canvas at 1920 × 1080 pixels** on top of the DPR cap of 2. A flat 2 let a 1366 × 1024
  tablet draw 5.6 MP. Under the budget a phone stays at DPR 2 (844 × 390) or nearly (932 × 430: 1.97); that tablet
  gets about 1.22. It is a pixel budget, not a lower DPR, so phones lose no sharpness. `?dpr=` overrides it for
  comparing on a device. Desktop is unchanged. **Not measured:** any phone or tablet GPU.
- **The sim and the renderer start side by side** (`createEngine` accepts a promise of the renderer): before, the
  renderer chunk, then the worker and wasm, then the GPU set-up ran one after another. A failure on either side
  disposes the other. This moves when the sim's first tick falls relative to the display's frames, which showed
  up in `perf.spec` as a steady tier B 2D difference; it is the start offset, not the code (docs/performance.md,
  "Two upload speeds"). Running only `init` after the sim did not change it and cost about 100 ms of first-frame
  time on a slow link in 2D, so it was not kept.
- **Net panel:** under the scoreboard on every screen size (the two overlapped on desktop); styles in `hud.css`.
  Its graph still samples at 4 Hz and is redrawn at 1 Hz, because each redraw of this rarely run code allocated
  about 10 KB.

## Browser tests (T7, T8)

- **Playwright in `apps/web/e2e`**, on the installed Google Chrome: `test:e2e` (smoke + real hidden tab),
  `test:perf` (frames, heap, wasm timing). Both need a build first and are not part of `pnpm check`; no workflow
  runs them. `pnpm --filter web check-types` type-checks them. Numbers: `docs/performance.md`.
- **A really hidden tab needs raw CDP:** Playwright reports every page it controls as visible, so
  `hidden.spec.ts` starts its own Chrome. The per-tier smoke check overrides `document.hidden`.
- **`?zoom=` (4..400, default 28):** 220 shows the whole arena, so all 50k entities can be measured on screen.
- **`?debug` also measures:** `EngineOptions.profile` emits `frame:acquire|app|draw|total` marks and counts
  `EnginePerf.tornDraws` (a held slot that changed during `draw`); `window.__game.read()` exposes the numbers.
  Both allocate, so the heap test runs without `?debug`.
- **Fixed (M3 had never run tiers B and D in a browser; they run now):** a page opened in a hidden tab kept
  ticking; the first frame after a return could get a wrong or negative `frameMs`; a worker failure during
  renderer start-up was dropped; `percentiles` allocated every 30 frames after warm-up; `InstancedRange.subsOf`
  allocated an iterator per upload and `SlotRingWriter.commit` a subarray per tick; the debug HUD clamped
  tick µs to 9999; every load logged a favicon 404.
- **Budgets missed, accepted for now:** 0 allocations per frame (mostly inside three.js and PixiJS) and, in
  some runs, 2D instance upload ≤ 1 ms. The frame totals are well inside 6 ms. Spec budgets left as they are.

## Netcode polish (M6: prediction, jitter buffer, lead feedback, C14, session resume)

Scope narrowed by the coordinator: delta/interest/state sync (C11/C12) and `bins/loadbot` (C13) are another task.
Prediction/reconciliation, the per-player jitter buffer and lead feedback were already in M5; this pass fixes them
and adds the M5 gaps (C14 smoothing, session resume).

- **Jitter ring bound (fix):** an input for `last + 1 + 64` shared its ring index with `last + 1` and could overwrite
  it before the room took it. Inputs more than 64 ticks ahead (`ft > last + 64`) now count as early and are dropped.
- **`inputs_late` counts the newest frame only:** older redundant copies in a packet are always behind the room;
  counting them made the metric useless. A late *newest* frame is what says the client's lead is too small.
- **Server-initiated state while Running (fix):** when a relay range leaves the applied ring (slow socket, resume
  out of range) the room sends a full state without a Welcome; the client used to reject those chunks. It now
  treats a chunk at offset 0 in Running as a resync (`stats.resyncs` + 1, local clock kept).
- **Session resume without a proto bump:** `Welcome.state_len = 0` means "no state, relay from `state_tick + 1`";
  the server only sends it to a `Hello` with `resume_tick`, which older clients never set. `JoinRequest` gained
  `resume_tick`; `Player.resume_from` holds it until the Welcome is out. The client sends `resume_tick` only while
  its confirmed state is good (not after a resync request), and checks `state_tick == confirmed_tick` and the slot.
- **Relay catch-up frames:** `send_relay` sends up to 4 frames of `MAX_FRAME_TICKS` per tick (was one frame, more →
  full state), so a resume up to 56 ticks old and a briefly full outbox recover without a state transfer.
- **Resume catch-up:** `start_running` counts the initial catch-up from the predicted tick (already past
  `state_tick` on a resume), not from `state_tick`.
- **C14 smoothing in `bins/wasm/src/smooth.rs`:** around each message, the drawn position of every remote avatar is
  kept; after a rollback the correction becomes a render offset decaying with τ = 33 ms (≈ 5 % left after 100 ms),
  added to the pose block after `SnapshotWriter::write`. Own avatar, respawns (generation change), teleports, dead
  avatars and corrections > 4 world units snap. A resync clears all offsets.
- **Reconnect UX:** `Engine.netReconnect(url, ticket)` (all tiers) reconnects in place; the overlay shows a banner
  ("reconnecting (n/4)…", "connection lost", "disconnected") and a 30 s graph of RTT, lead and rollback ticks per
  4 Hz sample (canvas 2D, fixed Float32Array rings).
- **Not done here (later tickets):** T3/T8 tests for the fixes above, a manual two-browser resume check (no
  browser and server pair in this run).

## Game server, matchmaking and online client (M5)

Server crates (`docs/specs/server.md` fixed in the same PR where an API differs):

- **`Room::new` returns `Result<Room, WorldError>`:** `World::new` can fail on a bad mode config; the shard maps
  the error to a failed adoption instead of panicking.
- **`Room::join` returns the request on error** (`Err((RoomJoinError, JoinRequest))`), so the shard can hand the
  rings back in `Effect::JoinFailed` without a clone.
- **`SessionParts` carries `session`:** the host needs the id to close the right connection.
- **`Effect::Stopped { shard }`:** the shard thread reports that it left its loop, so shutdown can wait on it.
- **Effects are boxed in the host pump** (`Effect(Box<Effect>)`): `Effect` holds a `Box<Room>` path and is large.
- **`JoinFailed` mapping:** `NotInRoster` and `BadSlot` become `Reject{BadTicket}` (a valid ticket for a slot the
  room does not know is a bad ticket from the client's point of view).
- **Shutdown uses a `watch::Receiver<bool>`** passed to `serve` and `run`; there is no `HostHandle`.
- **`ModeSpec` has no `quant` field:** `QuantConfig` belongs to the state-sync codec (C11), not the room table.
- **`NetStats` is not in the render-contract registry:** it is a wasm-local view (`Layout` derive), read by a
  hand-written TS reader (`packages/engine/src/net/net-types.ts`) until contract_gen emits it.
- **`ClientConfig::default()`** uses `online_world` and `max_predict_cap 16`.
- **A StateSync room still publishes relay frames** (C12 replaces that path); `Room::step` ignores `now_us` until
  then (time comes in the packets).
- **Game config without figment:** `rb_game_app::config` reads `GAME_*` env by hand (a dozen keys; figment would
  pull JSON/TOML crates into the game side). `GAME_REDIS_URL`/`GAME_REDIS_KEY_PREFIX` fall back to the API's
  `REDIS_URL`/`REDIS_KEY_PREFIX`.
- **Dockerfile path:** `apps/rust-api/docker/game.Dockerfile`, next to the API's docker files.
- **`GAME_ADMIN_BIND` is `127.0.0.1:7002` in `.env.example`:** the default 7001 clashes with the API's HTTP port
  when both run on one machine.

Matchmaking (`rb_mod_matchmaking`):

- **JSON is camelCase** like the rest of the API (`requestId`, `serverUrl`, `ticketExpiresAt`); the spec table
  names fields in snake_case.
- **`slot` in the ticket body** (poll and rejoin): the client needs its player index for camera and HUD before
  `Welcome`.
- **`matchmaking_matches.server_url`:** stored at match time, so poll and rejoin answer without a directory read.
- **No FK from `matchmaking_requests.user_id` to `users`:** the repo has no cross-module FKs; the table is in the
  users registry as `Keep`. An extra partial index on `match_id` serves rejoin and `slot_in`.
- **Migration name** `matchmaking_queues` (check-migrations needs `<module>_<what>`).
- **`DEFAULT_REGION = "local"`**, region `[a-z0-9-]{1,32}`.
- **New error codes** `ALREADY_QUEUED`, `UNKNOWN_MODE`, `NOT_QUEUED`, `MATCH_NOT_LIVE`.
- **Dev signing seed:** without `MATCHMAKING_TICKET_KEY` the module signs with a fixed dev seed (its public key is
  the `GAME_TICKET_KEYS` value in `.env.example`); production refuses to boot without the key (validate.rs).
- `form_matches` runs every second (6-field cron) and inline after each enqueue (best effort).

Online client (C10, flag F1):

- **`NetSim` class instead of free `net_*` functions:** like `Sim`, a wasm-bindgen class owns the session,
  inbox, snapshot, statics and events. It also has the `Sim` surface (`step` is a no-op), so `SimRunner`, the
  ring/pool pipelines and the worker are reused; online is `SimConfig.net` plus a branch in `SimRunner.tick`.
- **`net_advance(now_ms)` uses a latched input:** `push_inputs` keeps the newest `Input` command (buttons OR-ed),
  so the engine's input ring stays the only input path; the spec's `in_lo/in_hi` arguments are gone.
- **Feature `net` is on by default** in `rb_bin_wasm`, so `build:wasm` and the wasm32 clippy cover it.
- **First frame before `Welcome`:** header, statics (version 1) and one frame come from a placeholder world of
  mode 1, so the engine's contract check passes; the slot keeps that image until `Running`.
- **Tick-loop re-anchor:** the predicted tick moves by 0..4 per wakeup (stalls, catch-up, start at the server
  tick); `TickLoop` re-anchors the epoch after a wakeup where the tick moved by ≠ 1 (RESYNC when it moved
  backwards or by more than 4). Offline the tick always moves by 1, so nothing changes there.
- **Gaps:** no online decor world (F1's second, deco-only world) — online frames have no decor; no remote-avatar
  smoothing (C14); reconnect re-boots the engine (new `NetSim`, full state from the room) instead of `Hello` with
  `resume_tick` on the same session; the lobby takes a bearer token from `?token=` or an input (no login UI).
- No tests in this run (later ticket): netcode golden vectors, room/shard tests, loadbot (C9/C13) and Playwright.

## Client tiers B and D, clock, hidden tab (M3)

- **Clock offset sign (spec fixed):** `SimClock` takes `offsetMs = mainTimeOrigin - workerTimeOrigin`. The spec
  had the reverse; a worker starts after the page, so its `performance.now()` reads less at the same instant,
  and `now_main + offset` must give worker time.
- **Epoch pickup (A/D):** the ring source compares `EPOCH_SEQ` each frame (one `Atomics.load`) and re-reads the
  seqlock when it moved, besides the re-read on a RESYNC frame. Before any epoch, `renderTick` is `+Infinity`.
- **One tick loop for all tiers:** `shared/tick-loop.ts` (`TickLoop`: due ticks, max 3, backlog drop + RESYNC,
  pause/resume without catch-up, telemetry) drives a `TickPipeline`: `RingPipeline` (A in the worker, D on
  main) or `PoolPipeline` (B). The worker wraps it in `setTimeout`, the inline host calls it from rAF.
- **Host interface:** `host/sim-host.ts` (`SimHost`) is what the engine sees; `TierAHost`, `TierBHost`
  (`worker-host.ts`) and `InlineHost` implement it. `beforeFrame` (D ticks) and `afterFrame` (B posts input).
- **Tier B frame buffer:** `[slot image | 32 B telemetry | events]` (`shared/pool-layout.ts`). Tier B has no
  shared control block, so tick µs, drops, skipped snaps and worker-side lost events ride in each frame; main
  mirrors them into a plain `Int32Array` at the `CTRL` indices, so `EnginePerf` reads all tiers the same way.
- **Tier B seq:** the worker stamps `seq_begin`/`seq_end` (never 0) in each frame, because renderers key
  their upload policy on seq.
- **Tier B first frame:** the worker posts tick 0 right after `ready`; `TierBHost.start` waits for it so the
  contract is asserted before the first rAF.
- **Tier B allocation:** besides the `postMessage` clone, main makes a `FrameView` and one `Uint32Array` per
  received frame, and the worker rebuilds two views per returned buffer (a transfer arrives as a new object).
  Message objects and transfer lists are reused.
- **Tier B skipped snapshot:** a RESYNC flag of a tick whose snapshot found no free buffer is carried to the
  next posted frame; events keep accumulating (cap 1024, overflow counted).
- **Tier B input:** the batch keeps its cull rect as f32 and posts only on a command or a rect change; the
  worker's cull stays wide open until the first rect arrives.
- **Tier D clock start:** the inline loop starts on the first rAF frame, not at load, so there is no startup
  backlog. `stepTicks(n)` runs `n` ticks, flags the last snapshot RESYNC and restarts the clock.
- **`preview:noisolation` / `dev:noisolation`:** Vite `--mode noisolation` drops COOP/COEP, so the page gets tier
  B. Forcing `?tier=A` on such a page fails with an `unsupported` fatal.
- **Not done here (later tickets):** runtime smoke of B/D (T7, no browser was available to this run), the
  `SimClock`/pool unit tests (T6).
## 2D renderer (M2b)

- **`autoDensity: false`** (client spec §10.2 said `true`; spec fixed): `autoDensity` writes inline px sizes on the
  canvas, which would override the page CSS and stop the `ResizeObserver` from seeing window resizes.
- **Integer attributes:** PixiJS 8.23 binds `uint32x4` instance attributes of a `uvec4` input with
  `vertexAttribIPointer`, so the §15 fallback (float + `floatBitsToUint`) is not needed.
- **Ping-pong:** as in 3D, two fixed attribute pairs and a `uPrevIs1` uniform; each upload copies into the
  buffer's own array, so GL never sees a `SharedArrayBuffer` view.
- **Frame allocations:** `draw` passes one reused options object to `renderer.render` (passing the stage makes
  Pixi allocate one per call). Pixi's own internals are not audited for per-frame garbage.
- **Draw count:** 4 (ground and walls batch into one, plus decorations, projectiles, players). With `?debug`
  the count wraps the two GL indexed draw calls (`draw-counter.ts`); otherwise `stats` reports the planned
  count (static as 2).
- **Renderer switch:** `loadRenderer(location.search)` owns `?renderer=2d`, so `start.ts` needs no `gen:`
  markers. After `pnpm gen renderer --keep`, it is a constant pointing at the kept loader.
- **Verified:** `pnpm gen renderer --keep 2d|3d` only by `pnpm check` + `vite build` in a scratch copy; the 2D
  scene by a one-off headless Chrome screenshot (tier A, WebGL2). No Playwright, benches or T9.

## Client engine + 3D (M2)

- **Instanced ranges:** `Mesh` over `InstancedBufferGeometry` (with `instanceCount`), not `InstancedMesh`: the
  transform comes from the pose attributes, so `instanceMatrix` would be dead weight.
- **Ping-pong:** two fixed attribute pairs (`aPose0/1`, `aMeta0/1`) and a `prevIs1` uniform that picks which
  pair is `prev`, rather than swapping `setAttribute` each frame (WebGPU bindings stay stable). Upload policy as
  §9: same pair → nothing, one step → upload `curr` into the older pair and flip, else upload both.
- **Hidden instances:** scale 0 (degenerate triangles), not a clip-space collapse; same cost, simpler TSL.
- **`Uint32Array` meta:** read in TSL as `uvec4` (`gpuType = IntType`). Verified at runtime in headless Chrome,
  WebGPU and WebGL2 backends (kind, tint, flags and generation all render correctly).
- **three `info` counters:** `info.autoReset = false` with a manual `reset()` per `draw()`, because three's own
  rAF loop zeroes the counters between our draw and `stats()` (they read 0 otherwise).
- **Input merge:** commands other than `Input` (Join, Leave, invalid) queue in a 64-entry system queue in
  arrival order; the world validates and counts the invalid ones.
- **Projectile tint:** set from the owner's player tint on the spawn tick (snapshot writer), not stored in the
  sim.
- **Worker typing:** `sim-worker.ts` casts `self` to a small `WorkerScope` interface instead of adding the
  `webworker` lib, which conflicts with `DOM` in one tsconfig.
- **Tiers:** M2 implemented tier A only; M3 adds B and D (above). `?tier=` and `?backend=webgl2` override
  detection.
- **HUD pulled forward:** HP bar, respawn countdown, scoreboard, killfeed and the F3 debug panel ship in M2
  because the brief lists HUD; M3 keeps its accessibility and layout work.
- **Not done here (later ticket):** Playwright smoke, benches, the tier B/D paths, M2b replay.

## Sim core (M1) and server chunk C0

Where the code departs from `docs/specs/client.md` / `server.md`, or settles what they leave open. The specs are
updated to match.

- **`gen` fields are named `generation`.** `gen` is a reserved word in Rust 2024.
- **`pnpm generate:contract` writes by default; `--check` is appended by the gates.** The spec put `--check` in the
  script, but its own failure messages tell you to run the script to record a new version.
- **`Join` marks a pending teleport mask** that the next tick's prologue moves into `players.teleport`. Setting
  the bit in `apply` would be erased by that prologue before any snapshot saw it.
- **`Join` for a connected player and `Leave` for an absent one are rejected** and counted, like other invalid
  commands. This keeps a duplicated system command from respawning a player.
- **Capacity limits live in `rb_sim_contract`** (`PROJECTILE_CAP[_MAX]`, `DECO_CAP_MAX`, `EVENT_CAP`), so
  TypeScript gets them from the generated `C`.
- **An event's `tick` is the tick count of the snapshot that first shows it.**
- **A `FrameView` needs a filled slot header when it is built.** It reads capacity and offsets from it, so the M2
  worker must write the header of every slot before `ready`.
- **The state hash is word-wise FNV-1a 64** (one xor and multiply per u32), the cheaper of the two variants the
  spec allowed.
- **C0: one field walk feeds `state_hash`, `save_into` and `state_size_max`**, so they cannot cover different
  fields. `load` is two-pass (check everything, then store) and adds `WorldError::StateValue`: its input comes from
  the network. `Projectiles` and the event buffer implement `Clone` by hand to keep capacities for `copy_from`.

## Server spec (M5/M6): `docs/specs/server.md`

Design only; the implementation chunks C0–C14 follow these. Numbers match `docs/specs/server.md` §1.

- **D1, the shard never allocates or frees.** Rooms are built as `Box<Room>` on the side runtime and adopted by
  the shard. Closed or failed rooms and replaced sessions go back through the effects channel and are dropped on the
  side runtime. This is stricter than §3.2, which only rules out allocation inside the loop.
- **D2, accepted by `try_send` counts as delivered over WS.** Relay frames carry ticks `sent_upto+1..=t`, and
  state-sync deltas are encoded against the last value sent. The ack-based history-ring baseline in §16.2 is deferred
  to the datagram transport (M11). The ack fields stay in the wire format.
- **D3, a full input ring drops the incoming packet, not the oldest.** `rtrb` cannot evict from the producer side.
  §16.1 says "drop oldest"; the effect on the room is the same, since the ring is only full when the shard has stalled
  for about 1 s.
- **D4, input redundancy is 2 over WS**, sent in `Welcome`. It will be 4 over datagrams.
- **D5, catching up past 3 ticks shifts the room's epoch instead of skipping sim ticks.** Relay mode needs every
  tick simulated. Skipped wall-clock slots are counted in `ticks_dropped`.
- **D6, the WebSocket library is `tokio-tungstenite` 0.30**, for both the server and the loadbot.
  `Message::Binary(Bytes)` avoids a copy. `fastwebsockets` remains possible behind the `Transport` trait.
- **D7, the admin endpoint (`/metrics`, `/healthz`, `/readyz`) is a hand-written HTTP/1.1 responder in
  `rb_game_host`.** check-structure denies hyper and axum to every game crate.
- **D8, the API knows game servers from a static list `MATCHMAKING_GAME_SERVERS`** and reads their `game:srv:<id>`
  heartbeats through `rb_infra_cache`. That trait has no SCAN or sets. Agones or a registry stays open (§19 q6).
- **D9, the API ↔ game DTOs (`MatchSpecDto`, `ServerStatusDto`) live in `rb_game_ticket::directory`.** That crate
  is the only game crate the API may use.
- **D10, `bins/loadbot` gets the `game/ticket` edge.** It signs its own tickets with a load-test kid and runs
  against a node with `GAME_DIRECTORY=dev`. The `GAME_BINS.loadbot` rule in check-structure changes in chunk C8.
- **D11, online worlds run with `deco_count = 0`** on both the server and the client's predicted world, so decor
  is not ticked on the server, hashed, saved, replicated or rollback-copied. Online render decor comes from a
  separate local deco-only `World`. client.md keeps decor in `World` for offline M1–M3; this is the online config
  only. Since the online-bots change, D11 also covers bots (section "Online matches with bots" below).
- **D12, the room ticks from creation and has no lobby state.** Every join receives a full state transfer. Match
  phases are sim state.
- **D13, the room and the session share an `Arc<TickTimeline>`** (atomic epoch) so that `Pong` reports the room's
  fractional tick without a lock.
- **D14, no ts-rs for control messages.** The wasm decodes every server message, so TS only moves bytes between
  the WebSocket and the wasm.
- **The sim API follows client.md.** `server.md` §2 uses its `Command`, `WorldConfig`, `World` and `MAX_PLAYERS = 8`
  as they are, and asks for four additive `rb_sim_world` items (chunk C0): `save_into`/`load`, `copy_from`,
  `state_size_max` and `RULES_VERSION`.
- **The wire `InputFrame` is 8 B** (`buttons u16`, `move_x i16`, `move_y i16`, `aim u16`), which maps losslessly
  to `Command::input`. Relay tick blocks are therefore at most 72 B.
- **Match end is a room rule** (`ModeSpec.match_ticks`, scores = kills), so the sim needs no outcome API.
- **The 100-player row needs a contract change (flag F3).** The world is fixed at 8 players. M6 runs state sync for
  real as `arena8-sync` (8p @ 30 Hz, since 20 Hz is not an allowed `tick_hz`). The §16.6 100p @ 20 Hz budget is
  measured on the world-agnostic encoder with a synthetic crowd (B3).
- **State-sync mode is interpolation-only on the client in M6.** Own-entity prediction for that mode is an open item.

## Client spec (M1, M2, M2b, M3): `docs/specs/client.md`

Design decisions for the client rows. Each item points at the spec section that defines it.

- **M2b is not a v4 row.** This run defines it as renderer-pixi plus `pnpm gen renderer --keep`, because the
  worker rules say both renderers ship (v4 puts pixi in M9). (§0, §13)
- **Instances channel = two blocks**, `pose[N]` (f32×4) and `meta[N]` (u32×4), same stable slot index, same
  32 B per instance. Each block uploads with one native copy, with no JS de-interleave loop. (§4.4, §7.4)
- **Layer order from fixed slot ranges** (players, projectiles, deco by kind), not a per-tick sort, which
  would break stable slot indices. Renderers draw one mesh per range in that order. (§1, §10)
- **`seq_end` is a trailer word** at the end of the slot. **The slot ring adds a `WRITING` claim word**:
  HELD/WRITING form a Dekker handshake with seq-cst Atomics, and seq_begin/seq_end stay as a second check. (§8.2)
- **Events go in an SPSC ring in the SAB** (tier A/D), not a per-slot block, since the reader skips slots when
  frames drop. Tier B carries every tick's events in its frame buffer. (§8.3, §8.4)
- **The static channel is its own SAB region**, written once per `static_version`. (§7.5, §8.2)
- **ts-rs is not used in M1–M3.** `Command` is a byte layout in the input ring and uses the same `Layout`
  derive as the render contract. ts-rs returns with postcard control messages (M5). (§4)
- **New bin `rb_bin_contract_gen`** (`crates/bins/contract_gen`) writes `packages/contract/src/gen/layout.ts`
  (gitignored) and checks `crates/sim/contract/contract.fingerprint` (committed). A proc-macro must not write
  files, and `rb_bin_cli` may not depend on sim. `pnpm check` runs it before the `tsc` steps, so a fresh clone
  typechecks. (§5)
- **Renderers are workspace packages**, `packages/renderer-three` and `packages/renderer-pixi`, not
  `templates/`. Both ship and both are type-checked. `pnpm gen renderer --keep` deletes one and strips the
  marker blocks in `apps/web/src/app/renderer.ts`. (§10, §12)
- **No `vite-plugin-wasm`.** wasm-bindgen `--target web` loads the `.wasm` by URL. (§7.6)
- **wasm rustflags live in `apps/rust-api/.cargo/config.toml`** (`+simd128`, `--max-memory=64MB`), so clippy
  wasm32 and the build share artifacts. Rust never contracts to FMA and wasm SIMD f32 lanes are IEEE, so
  determinism holds. glam is not used in M1–M3. (§7.1)
- **`World::tick()` takes no dt.** dt is fixed by `WorldConfig::tick_hz`. (§6.2)
- **TS interpolates on `tick × 1/tick_hz` in f64**, and `header.sim_time` (f32) is debug only. (§8.5)
- **HUD is vanilla DOM** (v4 open question 3) and uses prebuilt string tables. (§11)
- **Tier B GC exception.** Tier B allocates per frame (postMessage wrappers and one FrameView per transferred
  buffer). The zero-allocation rule holds for tiers A and D. (§0.2, §8.5)
- **New determinism lints**: the f64 twins and the remaining transcendental methods go in
  `crates/sim/clippy.toml`, and check-structure rejects `usize`/`isize` struct fields in sim state. (§2.3)

## M0 foundation (S0 check script + M0)

### Fast gate: `pnpm check`

- `scripts/check.mjs` runs: `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`,
  `cargo clippy --target wasm32-unknown-unknown -D warnings` on the wasm crates (every non-proc-macro crate
  under `crates/sim/` plus `crates/bins/wasm`, found with `cargo metadata`), check-structure, ls-lint,
  `prettier --check`, `eslint`, and `tsc --noEmit` for every `apps/*` / `packages/*` with a `tsconfig.json`.
  No tests, no builds. Cargo steps run in series (they share the target lock); Node steps run in parallel.
- Each failure prints as one line `<step>  <file:line>  <message>`; `--scope rust|web`, `--only` and `--list`
  select steps. `gates:game` and `gates:web` call it with a scope, then build.

### check-structure: §3.2 rules

- Direct edges are read from each `Cargo.toml`; the transitive rules (sim on wasm32 stays inside an
  allowlist; room/shard pull no tokio; no game-side crate pulls axum, sqlx or utoipa) use
  `cargo tree -p <crate> -e normal` (wasm32 for sim), as §3.2 says.
- The sim external allowlist is the spec's (`glam`, `libm`, `serde`, `postcard`, `rand_core`, `bitflags`,
  `ts-rs`, plus `proc-macro2`/`quote`/`syn` for `contract_derive`) and their known transitive crates. A new
  sim dependency means adding it to `SIM_EXTERNAL_ALLOWED` on purpose.
- Source scans (HashMap, `Instant::now`, threads, serde_json in sim; clock in ticket/room; threads in
  net/host) repeat the clippy.toml bans as a cheap text check, so a crate without a clippy.toml is caught too.
- Sim layers (§3.5): math, rng, contract, contract_derive = 0; world = 1; netcode = 2; a crate may depend only
  on a lower layer. An unlisted sim folder is layer 1.
- `check-structure.test.mjs` covers the game-side rules since the M0 follow-up. Its external crates are empty
  path stubs, so it needs no registry cache (`node --test apps/rust-api/tools/check_structure/check-structure.test.mjs`).

### clippy.toml

- `crates/sim/clippy.toml` and `crates/game/room/clippy.toml` repeat the root settings, because clippy does
  not merge them. `hashbrown::HashMap` and `ahash::AHashMap` use `allow-invalid = true`: neither crate is a
  dependency, and without the flag clippy warns that the path does not resolve.

### API scope

- Contents: kernel (all), infra audit, cache, events, mailer, observability, pubsub, queue, ratelimit, security,
  sms, storage; modules auth, users, admin, appconfig (+ ports); `rb_app`; bins api, worker, cli.
- There are no chat, file, moderation, notification, photo, realtime, safety, subscription or support modules, and
  no image, push or store-receipt infrastructure. A game that adds such a module also adds the consumer ports it
  needs, with their adapters.
  - **There is no ban list.** A banned or suspended account is refused by its status, but nothing stops a purged
    banned member from signing up again.
  - The data export holds `account.json` and `consents.json`. The admin member search has no tier, flagged or
    open-report filters, and the directory returns no photo.
- The baseline migration holds only the tables of these modules.
- **Mail templates are vendored** in `crates/infra/mailer/templates/gen` (the four the kept modules send:
  `admin-invite`, `data-export-ready`, `email-changed-notice`, `otp-code`), because this repo has no email
  exporter. `build.rs` fails without a `manifest.json`. Edit the files by hand.

### Running the gate on Windows

- `.gitattributes` pins LF: with `core.autocrlf`, prettier failed on every file and `build-wasm.mjs` could not
  read `Cargo.lock`.
- `check.mjs` uses a shell only for the `.cmd` shims, so a Node path with a space works.
- `tsc packages/sim-wasm` needs `pnpm --filter rust-api build:wasm` once on a fresh clone.

### Web and workspace

- `apps/web`: Vite + TS, `src/{app,features,shared}`, COOP `same-origin` / COEP `require-corp` on dev and
  preview. Root `package.json`, `pnpm-workspace.yaml`, `turbo.json` rewritten for this repo; root
  `eslint.config.mjs`, `.ls-lint.yml`, `.prettierrc.json`, `.prettierignore` added. Prettier ignores Rust,
  TOML, SQL and `docs/` (spec documents keep their own layout).

## Sim test and bench tickets (client.md §14: T1–T5, T10, T11 for `rb_sim_*`)

- T2 tests the derive `compile_error!` rules with unit tests on the two expansion functions
  (`contract_derive/src/tests.rs`), not `trybuild`: no `.stderr` files tied to a floating `stable` compiler.
- T4 uses `allocation-counter` (dev-dependency): it owns the `#[global_allocator]`, so no crate of ours needs
  `unsafe` (the workspace forbids it), and it counts per thread.
- T10: native and wasm are compared through the same committed replays
  (`crates/sim/world/tests/fixtures/replay-*.txt`). `cargo test` holds the native build to their hashes,
  `scripts/check-wasm-hash.mjs` holds the shipped wasm to them.
- T11: `bench-gate` limits are absolute medians in `apps/rust-api/bench-gate.json`, about 2× the baseline and never
  above the spec budget (docs/performance.md). T8 (Playwright) numbers are not in it. No workflow was added.
- `pnpm gates:game` now also runs `pnpm test:game`, the wasm build, the hash check and `bench-gate`.
  `rb_sim_netcode` is not in `test:game`: its tests belong to the netcode tickets.

## State sync and loadbot (M6, chunks C11–C13)

- **Baseline = last accepted frame (D2).** "Delta against the client-acked baseline" (§16.2) is met by D2 on the
  WebSocket transport: a frame `try_send` accepts is acked, so `SyncClientState::commit` makes its records the
  baselines and a refused frame commits nothing. The ack history ring stays with the datagram transport (M11).
- **State sync sends no full state.** `Welcome` (`state_len = 0`) then full records; a resync is answered by a new
  `Welcome`. A full world transfer would also bypass interest management.
- **Shared `Bytes` covers events and state chunks only.** A `StateDelta` header has per-client fields, so equal
  whole frames cannot occur with the §4.6 layout.
- **The own entity is written before removals**, so it is current even under a very small budget.
- **A projectile's `QEntity.flags` is its owner slot** (the client needs it for the tint).
- **State-sync render time subtracts half the RTT** as well as the 2 interpolation ticks.
- **Loadbot** takes `lexopt` 0.3.2, signs its own tickets (D10) and writes HdrHistogram percentiles into
  `report.json`, plus `.hgrm` files with `--hdr-out`. No load was run in this change.

## Server test and load tickets (server.md §10: T1–T10, B1–B3, L1–L5)

Numbers are in docs/performance.md ("Server").

- **The LeadController gain spans the feedback delay.** `rate = 1 − clamp(error / ((32 + 2 × rtt/dt) × dt), ±0.03)`
  instead of `error / (8 × dt)`. The lead feedback is a minimum over 32 input packets and comes back after one RTT,
  so at 8 × dt the clock kept speeding up through that delay and the lead swung between −0.6 and +8 ms. With the new
  gain every T8 case settles within 2 s (±200 ppm, 0–40 ms jitter, 20–200 ms RTT). §5.10.3 is updated.
- **Session resume keeps the client clock and waits for fresh lead feedback.** Three faults made a resumed client
  run late or early, found by T3 at 100 ms RTT and confirmed in the browser:
  - The resume reset `ClockSync`, so the restart target came from a single Pong. A resume now keeps the samples
    when the tick rate is the same (`ClockSync::has_rate`).
  - The room's lead window still held the packets sent before the outage (−85 ms), and the client snapped on it.
    Lead feedback now counts once the room's `newest_tick` reaches `lead_from` (the restart target + 32), so the
    window holds only packets sent after the restart.
  - `catch_up` was capped at `max_predict` (16) and did not count the confirmed ticks of the resent backlog that move
    the prediction forward. It is now capped at `MAX_OWED = 64` (the room's applied ring) and reduced by the ticks
    `reconcile()` jumps. Ticks past `max_predict` stall and stay owed.
  Result: the T3 resume restarts with 0 stalls and the lead at its 2 ms target; in the browser the lead is 2.8 ms
  3.5 s after the resume.
- **The browser worker wakes on the net deadline.** `TickLoop` slept on the fixed 60 Hz grid, so the rate-adjusted
  net clock was sampled up to one frame late and the lead swung by a tick. The worker now asks the wasm for
  `net_next_wakeup_ms` and sleeps until then (engine `net-client`, `sim-runner`, `ring-pipeline`, `pool-pipeline`,
  `tick-loop`, `sim-worker`).
- **Contact corrections are rollback, not snapping.** When the own player touches a remote player that was
  predicted one RTT late, the confirmed collision moves the own player. T10 counts those frames apart (`CONTACT`)
  and moves the duel players mirrored so they never touch; it fails on any other jump over 3× the normal step.
- **T10 runs on the real stack through a TCP delay proxy.** The game socket is opened in the sim worker, where
  Playwright's WebSocket routing does not reach, so each page gets its own Node TCP proxy that holds every chunk
  50 ms each way. `page.route` rewrites `serverUrl` in the matchmaking answers to the proxy. Sign-in uses the stub SMS
  driver's log and a random `X-Forwarded-For` per user (the API runs with `TRUST_PROXY_HOPS=1`), so reruns stay
  under the per-IP OTP caps. `pnpm test:online` is a separate Playwright project, skipped without `ONLINE_API` and
  `ONLINE_API_LOG`. `E2E_ISOLATED_URL` and `E2E_NOT_ISOLATED_URL` move the two previews off 4173/4174 so another
  checkout's previews can stay up.
- **`?mode=<id>` picks the Quick match mode** in the lobby (`apps/web/src/features/match/lobby.ts`), so T10 can queue
  `arena8-sync` without a UI for it.
- **The debug probe reads the own slot and every player's x** (`playerX`, `playersX`). It read slot 0, so the page in
  slot 1 checked the other player's movement.
- **T9 uses a recorded net replay.** `client_e2e.rs` records one client's session (seed 0x7E9, 3 players on
  different simulated links, a join mid-run, 305 rollbacks) as text: every server message, every input and every
  stepping advance with its predicted tick and state hash. `UPDATE_GOLDEN=1` rewrites
  `crates/game/room/tests/fixtures/net-replay.txt`; otherwise native must reproduce it. `check-wasm-hash.mjs` feeds
  the same messages and inputs to the shipped wasm `NetSim` at the same times and compares every advance and the end
  stats. A change to the netcode or the sim that alters timing needs the fixture regenerated.
- **The fuzz crate is outside the workspace** (`apps/rust-api/fuzz`, own `[workspace]`, crate `rb_fuzz`): it needs
  nightly and `libfuzzer-sys`, which `pnpm check` and stable clippy must not build. It runs locally only (`cargo +nightly fuzz run
  <target>`); there is no fuzz workflow.
- **Loadbot `--rematch`** starts a new match id for a room when its match ends, so a soak keeps 40 rooms for an hour
  with matches shorter than that. Per-bot `joined_us` and the verify bot's `resyncs` are summed over the matches
  (they were overwritten on each match, which inflated the 1 h report's kbps about 200×).
- **macOS load runs use `GAME_SPIN_US=6000`.** macOS coalesces the shard's timers, so lateness p99 was about 1 ms
  with the default 250 µs spin even with the shard thread at the top QoS class. Linux is the reference platform for
  lateness.
- **A slow reader is closed by the writer's `write_timeout` (2 s), not by `Kick{SlowConsumer}`.** On a real socket
  that stops reading, the writer's flush times out first and the session ends; the room's `kick_after_drop_ticks`
  (also 2 s) only fires when the outbox fills without the flush blocking. T6 accepts either and checks that the slow
  reader is dropped while the other player keeps playing. §5.3.2 now says so.
- **The input rate limit drops messages, it does not kick.** §10 T6 said "rate limit → kick". A flood past the
  reader's limit is dropped silently and the session stays; T6 tests that. A kick for sustained floods is left open.
- **arena8-sync costs more than relay** (publish p99 about 4×, 220 against 280 stable rooms, downlink 2.8 against
  1.3 KB/s), so the §8 rule "at most the relay column's costs" is not met. It stays far inside the absolute budgets;
  §8 now records the measured cost.
- **Sync mode has no kills, deaths or match events on the client.** State sync sends entity records only, so the
  browser shows no score changes in `arena8-sync`. Reported, not built (out of scope here).
- **Notes, not changed:** the client's `stalls` counter counts once per `advance` call while prediction sits at
  `max_predict`, so an outage reads as about 50 stalls; the shard makes 17 one-time allocations at start-up (T4
  counts from after them); the shard's 64-slot effects retry array drops effects when it is full; `put_zigzag`
  masks values that do not fit their bit width without an error; random per-tick bot input makes nearly every tick
  roll back (597 of 600), so T3 and T9 use it as a worst case.
- **Not run:** L4 (`tc netem` needs Linux), mimalloc for L5 (no feature in `bins/game`; jemalloc and the system
  allocator were compared), the T10 GC check over 10 s (the net path runs in the worker, outside Playwright's heap
  metrics), and ticket verify timing.

## Deploy prep (Cloudflare Pages + Dokploy, docs/deploy.md)

- **Rust 1.99.1 is pinned for deploy builds** (both Dockerfiles and `scripts/build-pages.sh`, over `channel =
  "stable"` in `rust-toolchain.toml`): the newest stable at the time did not compile `apalis-redis` 0.7.4 (never-type
  fallback). Raise the pin together with that dependency.
- **The runtime images are `debian:trixie-slim` with `curl`, running as uid 65532.** The game image was distroless
  bookworm under a newer-Debian builder, and distroless has nothing to run a compose healthcheck with. The builder
  and the runtime are now the same release.
- **Migrations and the seed are a one-shot `migrate` service** that `api` waits for, not part of the API's start.
- **A web build with `VITE_API_URL` ignores `?api=`.** The lobby stores the access token, so on a deployed page a
  crafted link would otherwise send it to another host. Builds without the variable (dev, e2e) keep the override.
- **No `VITE_GAME_WS_URL`:** the match ticket already carries `serverUrl`.
- **COOP/COEP come from Cloudflare Pages `_headers`** (spec §15's first option), so `coi-serviceworker` is not used.

## Renderer upload and allocation (follow-up to T8)

- **2D uploads go straight to GL.** `InstanceUpload` writes the frame view into the buffers Pixi created, in
  place of `data.set` + `Buffer.update()` (client.md §10.2 updated). The CPU copy of up to 1.6 MB was half of
  the main thread's upload bytes. It uses `renderer.buffer.updateBuffer(...)` and Pixi's `GlBuffer.buffer`:
  recheck both when the Pixi pin moves.
- **2D bounds the GPU queue.** Uncapped, the page issued draws faster than the GPU ran them and a later
  `bufferSubData` blocked for up to 1 s. `GpuQueue` fences uploading draws and skips `draw` when the GPU is
  two draws further behind. The canvas keeps its last image. With vsync nothing is skipped. Uncapped rAF rates
  therefore count skipped draws too.
- **3D bounds the GPU queue the same way.** The cheaper 3D frame no longer throttled itself against the GPU:
  uncapped, single `render` calls blocked for 0.2–0.8 s (`origin/main`: longest frame gap 14–18 ms). The 3D
  `GpuQueue` marks every submitted draw (a fence on WebGL2, `onSubmittedWorkDone` on WebGPU), because a 3D draw
  costs the GPU much even without an upload. The two renderer packages share no runtime package, so each has
  its own small file.
- **3D renders straight to the canvas.** three's sRGB output drew a second full-screen pass into the canvas from
  a half-float target. The materials now encode sRGB themselves (client.md §10.1 updated): 8 draws, as the
  draw plan says. MSAA resolves in sRGB instead of linear, so edge pixels differ slightly.
- **3D has no three lights.** With `lighting.enabled`, three r187 walked the lights node graph on every render
  (`LightsNode.getCacheKey(true)`). `shading.ts` reproduces the Lambert result; a new light or a lit material
  has to be written there.
- **`StreamDrawUsage` for 3D instance attributes.** three re-uploads `DynamicDrawUsage` attributes on every
  render: 3.2 MB per frame at 100k instances, about half of it unchanged.

## Soak follow-up: L3 disconnects, outbox drops, macOS spin default

- **The L3 1 h soak's outbox drops came from the server's io threads.** With 10 CPU-bound processes beside the node
  (the shared machine's load peaks), 320 bots saw 2 924 outbox drops in 7 min while the shard thread, at the top
  priority since a63e193, kept its ticks. The session writers run on the `game-io` runtime at the default
  priority, so they waited behind the other processes, and a 4-frame outbox (about 67 ms at 60 Hz) filled. On
  macOS the `game-io` workers now start at the top thread priority, like the shard: same load, 0 drops. Linux is
  unchanged: a node there does not share its cores, and raising a normal thread's priority there needs
  `CAP_SYS_NICE`. The outbox depth stays 4.
- **The 10 disconnects came from the room's send order, and the drops set them off.** A room sent each tick's
  relay (or delta) and then the pending `MatchEvent::Ended`. With a writer that frees one outbox slot per tick, the
  relay took that slot on every Ending tick, so `Ended` was refused each time. A successful relay send also reset
  the drop timer, so `Kick{SlowConsumer}` never fired. The room then closed at `until_tick` and the bot saw a close
  without `Ended`, which it counts as a disconnect. The server logged nothing, which matches the 1 h run. Now
  `Ended` goes right after the frame of the end tick and before the Ending ticks' frames, in relay and sync. The
  order a client sees (ticks up to the end, then `Ended`) does not change. Test
  `ended_goes_out_through_a_slow_writer` fails on both modes without the change. §5.3 step 6 now states the order.
- **Default spin per OS:** `DEFAULT_SPIN_US` (rb_game_shard) is 6000 µs on macOS and 250 µs elsewhere. It replaces
  the earlier rule "macOS load runs use `GAME_SPIN_US=6000`": the default config now meets the lateness budget on
  macOS without env changes. The cost is the shard spinning the last 6 ms of each 16.7 ms tick, about a third of a
  core per shard. That is acceptable for a dev machine, and Linux keeps 250. `GAME_SPIN_US` still overrides it.
- **The loadbot reports why each bot disconnected** (`disconnect_reasons` in the report: connect, no_welcome,
  not_welcome, closed, kicked, send, session) and logs a kick's reason. The 1 h report had only the total.
- **Two flaky shard tests made deterministic** (`rooms_tick_on_their_deadlines_in_phase_order`,
  `drain_refuses_new_rooms_and_exits_when_empty`). The first counted ticks against "about 1 s" of eleven 100 ms
  sleeps, which overshoot under load; it now counts against the measured window. In the second, an empty draining
  shard may exit before the `Adopt` arrives, and the send handing the room back now also counts as refused. Both
  also failed now and then with the old 250 µs spin.
- **Drops at loadbot teardown, not explained:** after a run the server's `game_outbox_drops_total` rose by 0 to 44
  (31 after the 25 min soak; 4, 44, 0 and 8 after four 60–90 s runs), each time within the second in which the 320
  sessions closed, after the report's last scrape. Drops during the runs were 0. The bots now keep reading until the
  close; closing the writer's outbox before the close handshake did not stop them and was reverted. The count is
  teardown-only and not in the report.
- **Left as recorded:** the sync mode's publish cost against relay, and sync mode having no kills or match events on
  the client.

## Mobile web: touch controls and defaults (client spec §9.5)

- **Detection without user-agent sniffing:** `(pointer: coarse)` at start, then the last used input kind;
  `?touch=1|0` forces it.
- **Mobile defaults apply only when the page starts in touch mode:** PixiJS 2D if present (fill and draw cost
  on phone GPUs), else three.js; 8 000 decorations instead of 50 000. Query parameters win (`?renderer=`,
  `?deco=`, also spelled `?decos=`). The device pixel ratio cap of 2 already applied to every device and stays.
- **Aim from a stick is a direction in `ActionState`**, not a screen point, so neither renderer takes part.
- **Aim stick dead zone 20 %** (move stick 10 %), so a tap with a little jitter still counts as a tap.
- **Online held fire:** `NetSim::net_advance` used to clear the latched buttons after every call. It now keeps
  the held ones, and clears a short press only after a tick has run it, like the offline sim.

## Online matches with bots (server spec D11)

- **Bots fill the free slots of `arena8` and `arena8-sync`.** Matchmaking forms these with `min_players: 1` after
  `max_wait` 3 s (was 2 players, 10 s); 8 queued players still start at once. The match spec carries
  `bots: u8` (bit i = slot i, the slots `n..size` the roster leaves empty), `#[serde(default)]` so an older API's spec
  means no bots. `fill_bots`, `min_players` and `max_wait` are per mode in `domain/mode.rs`. `duel-dev` stays
  human-only, and so does the dev directory (its roster is open, so no slot is known to be free).
- **The mask reaches the clients through the state, not the wire.** The room builds its world with
  `bot_mask = connected_mask = bots`, so the bots exist from tick 0 at the spawn point of their slot. Every relay
  client loads the room's full state before it simulates (D12), and that state holds each player's flags (`BOT`) and
  bot fields (`bot_timer`, `bot_target`, wander point) and the `rng_bots` stream. The config masks are read only by
  `World::new` and are neither saved nor hashed, so a client that builds `online_world` with masks 0 and loads the
  state is the same world as the room's. A state-sync client renders the bots from the replica's player flags. No
  `Welcome` field was added, so `NET_PROTO_VERSION` (and `MATCHMAKING_GAME_PROTO`) stay 1 and the goldens hold.
- **Determinism.** Bots write their `Input` in `systems::bots`, the first system of `tick()`, from world state and
  `rng_bots` only, in every peer's sim. They are never in `TickInputs::active` (the room never issues a bot `Join`, and
  `TickInputs::from_world` now leaves bots out), so no bot input goes over the wire and a bot slot cannot cause a
  rollback. Prediction and rollback re-run the bots with the rest of the world.
- **No takeover.** A rostered human who has not connected yet, or who left, keeps today's behaviour: the slot stays
  empty (or in the world, idle, until the grace `Leave`). A bot never takes a human slot mid-match: that would need
  a bot `Join` at a confirmed tick and a way back for the human, which the room does not have. A session cannot
  join a bot slot (`RoomJoinError::NotInRoster`, rejected as `BadTicket`).
- **The room still closes when no human is connected** for `empty_close_ms`; bots do not keep it alive.
- **HUD:** the scoreboard and killfeed name slots from the frame's player flags: `You`, `BOT n`, `Pn`
  (n = slot + 1). Empty slots hide their row. The offline demo now shows `BOT 2`..`BOT 8` where it showed `Bot 1`..`Bot 7`.
- **Left as is:** the match result does not mark bot slots (a bot may be the `winner`; its roster entry is `None`).
  No backfill: a player who queues after a match formed gets the next match, not a bot's slot.

## Temporary email-only sign-in (`AUTH_EMAIL_BYPASS`) — remove before real users

- **What:** `POST /v1/auth/email-bypass` (`signInWithEmailBypass`, `{ "email", "consent"?, "device"? }`) signs in
  by email alone: no code, no mail. It normalizes and checks the address like `requestEmailOtp`, then runs the same
  sign-in as a verified email code (`UseCases::sign_in`, provider `EMAIL`): the member is found, linked or created,
  and the response is the token pair of `verifyEmailOtp`. A sign-up without a consent pair takes the current
  Terms/Privacy versions; without a device it opens a session on a fresh `WEB` device id.
- **Why:** the owner wants the online lobby playable now (type an email, press play) before the OTP UI exists.
- **Guard:** `AUTH_EMAIL_BYPASS` (default `false`; the route answers 404 when off). Production is allowed to turn it
  on (no boot refusal); the API logs a warning at startup when it is on. Rate limited per hashed client address
  like the OTP request route (10 per 10 minutes).
- **Risk:** while on, anyone can sign in as any address, including an existing member's. **Turn it off and delete
  the route, the flag and the lobby's email field before real users**; the lobby then needs the email-OTP flow.

## Open room (drop-in mode `open`, docs/specs/open-room.md)

- **A fourth mode, not a flag on `arena8`.** API `open` → game mode id 4 `open` (relay, 60 Hz, 8 slots, 30 min). A
  room that never fills up with a roster needs a different join rule (any user, a bot slot is taken over), and
  `arena8` keeps the D11 rule "no takeover" its matches were tuned for.
- **Takeover through the relay system commands already on the wire.** A bot slot becomes a human with
  `Leave{slot}` then `Join{slot, bot: false}` on the next tick (one system command per slot per tick); a human slot
  goes back with `Leave{slot}` then `Join{slot, bot: true}`. Every peer applies them like any join, bots stay out of
  `TickInputs::active`, so there is no new message, field or proto bump. The joining client gets the full state of
  the normal join path. The room's system queue grew from 8 to 16 commands (a takeover queues two).
- **Slots are claimed in the directory, not in Postgres.** The node publishes the human-held seats of each open
  room (`game:open:<id>`, TTL 6 s), and the API claims a free slot with the cache's atomic `incr`
  (`game:open:<id>:slot:<n>`, TTL 35 s, first caller wins). Room creation takes `game:open:new:<mode>:<region>` the
  same way, so two concurrent first Plays make one room. No new table or column: the request row is inserted
  already `matched`, so poll and rejoin read it as before.
- **The ticket comes in the create response** (`status: "matched"`, `match`), with no queue and no poll. The
  other modes still answer `queued`.
- **Shorter grace in open rooms (10 s, was 30 s):** a dropped player's slot goes back to a bot sooner. Inside it
  the slot stays theirs (rejoin keeps the slot); after it, rejoin answers `MATCH_NOT_LIVE` when someone else has it.
- **Lobby:** "Dev duel" shows only in a dev build: production refuses `duel-dev` (`UNKNOWN_MODE [422]`), and the
  button was visible there.
- **Left as is:** a room whose node dies is skipped once its seats key expires (6 s) and the match is older than
  20 s, then marked `ended`; its players see "connection lost" and press Play again. Open match results record
  the last human of each slot only.

## Netcode at real-world RTT: adaptive input delay and prediction window

- **Problem:** the client predicted at most `max_predict` = 16 ticks (267 ms) past the confirmed tick. At a steady
  depth of about `(RTT + lead) / dt + 1`, a 150 ms player sat at 15 of 16 and any jitter or TCP retransmit (which
  holds the relay stream about one more RTT + 20 ms) stalled the picture: 8 % of the time frozen at 150 ms / 1 %
  loss, 17 % at 300 ms (docs/performance.md, latency matrix).
- **Window:** the ring is now sized for 48 ticks (`max_predict` 48 in `RoomDefaults`, `MAX_PREDICT_CAP`), and the
  client adapts the window it predicts into: `ceil((2 × rtt + 20 ms + 4 × jitter + lead target) / dt) + 4 − D`,
  between 16 and 48. A LAN player keeps 16, so a held stream stalls as early as before. The resim cost of a full
  48-tick rollback is 40 µs native (`predictor_reconcile_48`, budget 4 ms). The predictor keeps 64 ticks of input
  history, so 48 is the largest window that leaves room for the queued own inputs.
- **Input delay `D` (0..=4 ticks):** one tick per 4 × dt (67 ms) of RTT, with hysteresis. The own input is sent for
  `input_tick` as before, but simulated D ticks later, so a 150 ms player predicts 2 ticks less and a 300 ms one 4
  less. That shortens every rollback and cuts the window needed. A LAN player has D = 0 and feels no change. It is
  a client-only change (`input_tick` is paced by the same lead controller), so the protocol is unchanged.
- **Jitter is the median absolute deviation** of the 16 RTT samples, not the mean: a retransmit-held Pong inflated
  the mean about 4× and the lead target, the window and the input delay followed it.
- **Lead snaps wait once settled.** On TCP a retransmit makes a burst of inputs late; the room's lead feedback is a
  minimum over 32 inputs, so the spike stays in it for a while and the old controller snapped the clock a full RTT
  early, then held it back, which froze the picture again. After 120 feedbacks within the threshold a large error
  now has to last 160 + rtt/dt feedbacks before it snaps; the rate (±3 %) still follows drift. The clock unsettles
  (snaps at once again) at start, resume, and when the tab dropped ticks. The 200 ms / 40 ms jitter case of
  `lead_settles_under_drift_jitter_and_rtt` still settles within 2 s.
- **`NetStats`** gains `input_delay` and `window` (appended; the TS reader and the wasm hash check read by index,
  so earlier fields keep their place). The net overlay shows them.
- **Left:** late inputs under 1 % loss at 300 ms (about 8 per second over 4 players) are TCP head-of-line blocking
  on the uplink: the input sits behind a lost segment for an RTT. The input delay cannot cover that without being
  RTT-sized itself. See the transport note below.

## Transport: stay on WebSocket for now; WebTransport datagrams are the next step if high-RTT play matters

- Measured (latency matrix, in-process TCP model): with no loss, a 300 ms player now has 0 freezes and 0 late
  inputs. With 1 % loss, the remaining freezes (0.2 % of the time at 150 ms, 1.7 % at 300 ms) and the late inputs
  are all head-of-line: a lost segment holds every message behind it for one RTT + 20 ms in both directions.
- **WebTransport** (HTTP/3, QUIC) datagrams would remove that: inputs are already redundant (each `Input` carries
  the last `input_redundancy` frames) and the relay can resend the missing ticks, so a lost datagram costs nothing
  but the next one. It runs in Chromium and Firefox; Safari support is recent, so check the target versions first. The cost:
  a QUIC server (`quinn`/`wtransport`), UDP through Dokploy/Traefik, a certificate the browser accepts for UDP,
  and keeping WebSocket as the fallback.
- **WebRTC data channels** (unreliable, unordered) give the same property, but need ICE/DTLS/SCTP and a signalling
  step on every join; heavier than WebTransport for a client–server game.
- **Decision:** not now. The adaptive window and input delay fix the steady case, which is what most players see
  (loss on a decent connection is well under 1 %). Revisit WebTransport when players at ≥ 150 ms RTT on lossy
  links (mobile) are a real share, measured from the client's `NetStats` (`stalls`, `snaps`, `window`).
