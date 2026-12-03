# Monster and boss variety

Six new monster families, eight new bosses, and a silhouette of its own for every boss that existed before. Content is
data in `content/` (files `*/p26_variety.json`), the behaviour is five new coded specials, the drawing is 28 new
procedural pencil archetypes. This file is the coordinating list of names (ids, keys, places), so other content
work can pick names that do not collide, and the record of how the pieces fit.

The picture of all of it is [bosses-sheet.png](bosses-sheet.png). To see it live, open the web app with `?bestiary`
(it draws one figure per archetype on the town plaza; params below).

## Story fit

Everything stays inside the Pentimento story ([docs/story](../story)): the world is a drawing, the Hand drew it and
rubbed parts out, the Inkbound are what the smudges grew into. Nothing here is a person or a real beast. Each family is
a thing a drawing keeps getting wrong (a horn that remembers charging, a moth that learned fire from a wick, a
needle that learned to mend by cutting). Every boss has a short lore line (`monster.<id>.lore`, English and
Vietnamese) and one unique that drops only from it.

## Families

One archetype (silhouette) per family, three monsters per family that share it and differ in colour, scale, level
band and special. All are tagged `inkbound` plus one behaviour tag (`charger`, `caster`, `summoner`, `burrower`,
`swarm`, `shieldbearer`; `tags/p26_variety.json`).

| Family (archetype) | Monsters (special)                                                                       | Behaviours                                                                                           |
| ------------------ | ---------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `scrawlhorn`       | Scrawlhorn (charge), Hatchhorn (frenzy), Slaghorn (slam)                                 | Charger: a telegraphed lane run, then winded. Hatchhorn hastens the pack. Slaghorn stamps.           |
| `wickmoth`         | Wickmoth (shot), Candlewright (volley), Gloam Cantor (cloud)                             | Caster: stays at range, flies a little above the ground. Volley is a fan of 3 shots.                  |
| `needlewife`       | Needlewife (summon), Bobbin Sexton (summon), Quill Widow (summon)                        | Summoner: calls a spawn group up to a cap, never past it.                                            |
| `rubworm`          | Rubworm (burrow), Shaleworm (burrow), Chalkworm (cloud)                                  | Burrower: goes under (untouchable), surfaces under its target's ring and hurts whoever stands in it. |
| `midge`            | Inkmidge (leap), Lintmoth (frenzy), Paperwasp (charge)                                   | Swarm: spots hold 6 to 8 per pack, 3 packs. Fast, thin, flying.                                      |
| `mantlet`          | Mantlet (bulwark), Frame-Bearer (bulwark), Gilt Warden (bulwark)                         | Shield-bearer: a shield held up, blows from the front mostly blocked, then a slam when it drops.     |

Placement is by level band, in `spots/p26_variety.json` (38 spots, each 3 to 5 monsters, 4 packs, 30 s respawn; swarms
6 to 8 and 3 packs). Positions are chosen on the grid in the zone square farthest from the spots already there, so the
old spots keep their ground.

| Monster       | Zones (level band of the spot)                                           |
| ------------- | ------------------------------------------------------------------------ |
| Scrawlhorn    | kitefield 12-15, petalwood_verge 13-16, withy_fens 19-22                 |
| Hatchhorn     | hoarwood 30-32, the_rooting 31-33                                        |
| Slaghorn      | kilnside 40-42, cinder_wall 42-44, the_clinker 43-45                     |
| Wickmoth      | coldframe 27-29, lantern_hollow 32-34                                    |
| Candlewright  | tollbridge 35-37, the_amber 36-38                                        |
| Gloam Cantor  | old_court 47-50, umber_orchards 49-52                                    |
| Needlewife    | firstsnow 25-27, winter_studio 28-30                                     |
| Bobbin Sexton | the_overdraw 38-40, the_ashfall 41-43                                    |
| Quill Widow   | the_studies 59-62, hatchwood 61-64                                       |
| Rubworm       | strand 21-24, tidestones 22-25                                           |
| Shaleworm     | the_scree 63-66, hands_stair 65-68                                       |
| Chalkworm     | the_washes 57-60, the_margin 67-70                                       |
| Inkmidge      | shallows 17-19, withy_fens 21-22                                         |
| Lintmoth      | leafmould 37-39, the_thaw 33-35                                          |
| Paperwasp     | strawmere_stubble 70-73, gleaning 75-78                                  |
| Mantlet       | redfield 51-54, the_muster 53-56                                         |
| Frame-Bearer  | queens_road 45-48, sanguine_keep 55-58                                   |
| Gilt Warden   | briar 77-80, the_hips 79-83                                              |

## New bosses

| Boss (archetype)                        | Kind                                | Where, level                                          | Unique (drop chance)           |
| --------------------------------------- | ----------------------------------- | ----------------------------------------------------- | ------------------------------ |
| The Old Hog (`old_hog`)                 | **World boss**, daily 19:00         | the_rooting arena, 32                                 | Wallow-Plate (15 %)            |
| The Amber Matron (`amber_matron`)       | **World boss**, daily 21:00         | the_amber arena, 38                                   | The Matron's Amber (15 %)      |
| The Poser (`hush_poser`)                | Zone boss event, every 150 min      | the_hush arena, 28                                    | The Poser's Cuff (15 %)        |
| Lantern Mother (`lantern_mother`)       | Zone boss event, every 150 min      | lantern_hollow arena, 34                              | The Mother's Wick (15 %)       |
| Gall the Unwashed (`gall_the_unwashed`) | Zone boss event, every 180 min      | the_clinker arena, 44                                 | Gall's Slag-Hand (15 %)        |
| The Undermarker (`undermarker`)         | Boss lair (cave theme, tier III+)   | `bosses.json` lair rule, `study_scrap`                | The Undermarker's Pencil (20 %) |
| The Thread Widow (`thread_widow`)       | Boss lair (crypt theme, tier III+)  | `bosses.json` lair rule, `study_scrap`                | The Widow's Thread (20 %)      |
| The Last Frame (`the_last_frame`)       | Boss lair (cave theme, tier III+)   | `bosses.json` lair rule, `study_scrap`                | The Last Frame (20 %, lair 30 %) |

Zone and world bosses are quest events (`events`, `quests`, `areas`, `spawn_groups`: pack = boss + a few of its adds),
with a title for a top-tier score (`title.<id>.name`). World bosses are also `bosses` rows with the world rule (20 min
warning, one per channel, scaling with players) and set a world flag on success.

### Phases (data, `monsters[].phases`)

The phase fields of [content/README.md](../../content/README.md) cover what existed (special, speed, attack, summon,
hazard, enrage). New: `barrier_pct` (a barrier worth that share of max HP goes up on entering the phase) and the arena
burst fields `bursts`, `burst_every`, `burst_r`, `burst_warn`, `burst_mult`, `burst_element` (circles land on the arena
floor: the first under the boss's target, the rest scattered round the boss; each is drawn `burst_warn` seconds ahead
as a Telegraph event and then hits once).

| Boss           | Phase 1                                        | Phase 2                                               | Phase 3                                      |
| -------------- | ---------------------------------------------- | ----------------------------------------------------- | -------------------------------------------- |
| Old Hog        | 70 %: litter of hogs, 2 bursts                 | 40 %: 10 % barrier, 3 bursts, slam                    | 15 %: 2 more adds, enrage after 45 s         |
| Amber Matron   | 70 %: 15 % barrier, poison pool, poison cloud  | 40 %: brood, 3 poison bursts, bulwark                 | 18 %: 2 adds, summon special, enrage 50 s    |
| The Poser      | 70 %: 2 shadow bursts, charge                  | 40 %: 12 % barrier, volley of shadow                  | 15 %: 4 bursts, enrage after 40 s            |
| Lantern Mother | 65 %: moths, fire pool                         | 35 %: 12 % barrier, 4 fire bursts, 5-shot volley      | 15 %: 2 more moths, enrage after 50 s        |
| Gall           | 70 %: guards, fire pool                        | 40 %: 15 % barrier, 2 fire bursts, slam               | 20 %: 2 more guards, enrage after 45 s       |
| Undermarker    | 66 %: grubs, 3 bursts                          | 33 %: 10 % barrier, 4 bursts, burrow special, enrage 75 s | -                                         |
| Thread Widow   | 66 %: shadow pool, 5-shot volley               | 33 %: 12 % barrier, threads, 4 bursts, enrage 75 s    | -                                            |
| The Last Frame | 70 %: frame guards, pool                       | 40 %: 15 % barrier, 3 bursts, slam                    | 20 %: 2 more guards, enrage after 70 s       |

A new phase drops any held stance (shield, burrow, guard) so a special cut short does not leave a boss untouchable.

## The five new specials (sim)

All in `crates/sim/world/src/zone/systems/specials.rs`, no allocation, no new wire fields.

| Kind      | Params (defaults)                              | Rule                                                                                                      |
| --------- | ---------------------------------------------- | --------------------------------------------------------------------------------------------------------- |
| `volley`  | `count` (3, 1-9), `spread` (0.3), `speed`, `r`, `life` | After the windup `count` shots fan out on the target's bearing.                                  |
| `summon`  | `cap` (4), special `group`                     | Spawns the group's members round the caster; never more than `cap` alive of that group.                   |
| `burrow`  | `r` (2.6)                                      | Untouchable and lowered at once; surfaces where the target stood, hurting everyone in the ring.            |
| `frenzy`  | `r` (6), `hold` (5), `haste` (1.6)             | The caster and every monster of its own kind within `r` get `hold` seconds of haste and half cooldowns.  |
| `bulwark` | `r` (2.8), `hold` (2.4), `block` (0.85)        | A shield up for `hold` seconds: a blow from the half plane in front loses `block` of its damage; then a slam of `r`, shown first. |

The render flags that exist already carry the state: `GUARD` is set while a shield or guard is up and `INVULN` while
burrowed, so the pencil client draws the shield plate or the mound with no wire change.

## The four drawn monsters (2026-12-03)

`content/monsters/p27_drawn.json`: ordinary monsters, drawn only as meshes made from CC0 models (`THIRD_PARTY_NOTICES.md`,
`pencil/baked/drawn-monsters.ts`). They use the kinds of special that were there; a `slam` gained `arc` and `stun` for them
([how they are drawn](skill-effects.md#48-the-monsters-with-one-or-two-attack-clips)).

| Monster | Special | Where (levels) |
| --- | --- | --- |
| Plumb-Knight | `slam` in 150° ahead, 3.0 m | Kitefield (12–14), the Withy Fens (20–21), Redfield (51–52) |
| Charcoal Hound | `charge`, 6 m | Larkmeadow (12–13), Kitefield (13–14), Hoarwood (31–32), Stubble (72–73) |
| Lock-Box | `slam` in 70° ahead, 2.6 m, stuns for 0.6 s; `still` | the Strand (22–23), the Overdraw (38–40), Old Court (48–50) |
| Blot-Ogre | `slam` all round, 4.0 m, 1.5 s wind-up | Kilnside (41–42), the Clinker (44–45), Sanguine Keep (56–58) |

They stand in spots that were there, in place of a share of each one's pack: no spot has more monsters than before, and each monster that gave up
room is still in its pack.

## The five beasts (2026-12-03)

`content/monsters/p28_beasts.json`: five more, made the same way (`pencil/baked/beasts.ts`,
[how they are drawn](skill-effects.md#48-the-monsters-with-one-or-two-attack-clips)). Their one addition to the sim is a `cloud`'s `burst`:
a hit as it lands, on everyone in its circle.

| Monster | Special | Where (levels) |
| --- | --- | --- |
| Sketch-Wyvern | Charcoal Gust: `slam` in 150° ahead, 3.4 m | the Scree (63–65), the Margin (68–70) |
| Charcoal Manticore | Nib Pounce: `charge`, 10.5 m, winded after a miss | Rimeholt (30–32), Kilnside (40–42) |
| Ink-Drake | Wet Ink Spit: `cloud` with a `burst`, 2.5 m, 4 s | the Shallows (17–19), the Tidestones (22–24) |
| Crosshatch Fiend, always an elite | Ink-Crack Slam: `slam` all round, 3.2 m | the Cinder Wall (42–44), Sanguine Keep (55–57) |
| Tatter-Cloak, always an elite | Redline Seal: `cloud` with a `burst`, 2.4 m, 3 s. Quill-Dart: `shot`, its `near_special` | the Overdraw (38–40), the Studies (60–62) |

Radii and lanes are those of an ordinary monster; an elite's are larger, as everywhere. They too took a share of packs that were there. The two elites stand in the packs with `rank: elite`, one in five, and nowhere else.

## Pencil look

`packages/renderer-three/src/pencil/variety-archetypes.js` registers 27 ray-marched SDF archetypes (the same
technique and prelude as the existing ones; no meshes, no bitmaps). They read `entity.extra` (bit 1 shield up, bit 2
burrowed) for the shield plate, the sink and mound, and the usual action ids for telegraphs of the body itself.

- The six families first, then the eight new bosses, then 13 for the older bosses and the lair bosses (Inkwell, Varnam's
  Shroud, Pourer, Grandmother Blot, Mother Rasp, The Pumice, Gilt Kite and the five Studies).
- The Ink-Horned Warden (`overdrawn_colossus`, archetype `colossus`) is drawn only as meshes (`pencil/baked/horned-warden.ts`,
  [its moves](skill-effects.md#47-the-ink-horned-wardens-moves)).
- Each monster row carries an `archetype` key and `MONSTER_LOOK` (generated, `packages/contract/src/gen/content-ids.ts`)
  gives the client `[archetype, scale, radius, height, stride, glow, colours]`. `mmo-zone.ts` maps it with
  `creatureFromRow`. `wickmoth`, `midge` and `gilt_kite` fly (`FLYING_ARCHETYPES`).
- Telegraphs of boss phases are the same ground circles and lanes the renderer already draws; the pencil look shows
  them as hatched rings.

`?bestiary` params: `set=families|new|older|drawn|all`, `cols`, `sp` (spacing), `dist`, `pitch`, `yaw`, `act` (action id),
`rank` (1 elite or 2 boss ink, rim and ring; default 0),
`guard=1`, `under=1`, `t` (0 to 1: the action held there), `walk` (how fast they go on the spot), `x`, `z`, `look`, `face`, `hour`, `lite`. The sheet was shot with
`?bestiary&set=families&cols=6&sp=3.8&dist=11&pitch=0.55&look=0&x=0&z=2&face=0`, then `set=new` and `set=older`
(see the sheet's three bands).

## Uniques

20 uniques in `uniques/p26_variety.json`, one per boss (the 8 new and the 12 older ones), each on an existing item
base so no new bases are needed, with a `mark` and `tint` from the item variety set ([variety.md](variety.md)) so
it is drawn on the figure that wears it. Their `power` text uses `{v}` for the rolled value. Name, flavor and power texts are
in `content/text/{en,vi}.json` (`unique.<id>.name|flavor|power`).

## Tests

`crates/sim/world/src/zone/variety_tests.rs` (`cargo test -p rb_sim_world --lib variety_tests`): charge, frenzy (its
kin, not strangers), bulwark (front vs back, drops at the end), burrow (untouchable, surfaces and hurts), volley (fan),
summon (cap), phase barrier and adds, phase bursts (telegraph then hazard, and the hit), enrage timer, held stances
dropped by a new phase, and a check that every new special kind and phase field is used by the shipped content.
