# Side quests, exploration, puzzles, escorts and treasure maps

Everything off the main road from 1 to 70 (the Dog-Ears' side content is in [dog-ears.md](dog-ears.md)). Ids follow
[README.md](README.md#ids): side quests `s.<zone>.<slug>`, exploration `x.<slug>`, puzzles `pz.<slug>`.

**Density.** Each zone has 3–5 side quests and one side chain per country (3–5 steps), all given in the zone's town
or at a landmark; together they are about a third of a term's xp ([reward budget](README.md#reward-budget): 0.1–0.3 L
per quest at its level). A side quest is never required, and none sends the player out of the zone they are in.

**The rules for writing them** (from the critique rounds): every side quest has one person who wants one thing; it
says something about the two drafts or the Erased; it ends with a line, not a speech; and a quest that kills
twelve of something says why twelve.

---

## 1. Exploration

| Id                  | Level | Where                                              | What                                                                                                | Reward                                                                            |
| ------------------- | ----- | -------------------------------------------------- | --------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `x.long_walk`       | 10+   | every ring                                         | [The Long Walk](#the-long-walk): fill the Field Term map, ring by ring                              | per ring: 0.3 L, a map frame; all four: _Walker_ and the _Crown of the Long Walk_ |
| `x.waystones`       | 1+    | every zone                                         | unlock every waystone (`unlock_waystone`), 1 per zone, 37 at launch                                 | per 10: a Strong Tea; all: _Wayfarer of Record_                                   |
| `x.standing_stones` | 10+   | the Lea, Firstsnow, the Hush, Old Court, the Scree | touch 12 standing stones at night; each shows one line of a First-Draft map                         | the map (a wall cosmetic), 0.2 L                                                  |
| `x.vistas`          | 5+    | one per zone                                       | stand at a vista (`reach`) and the camera pulls back over the zone; the reference's postcard frames | per vista 0.05 L; all: a sketchbook cosmetic                                      |
| `x.ghost_lines`     | 20+   | Act II zones                                       | heat-read 30 ghost-line walls (any class; Emberwrights at twice the speed)                          | a First-Draft alphabet (journal), 0.3 L                                           |
| `x.the_two_drafts`  | 45+   | Act III zones                                      | find the 24 places where a First-Draft building stands inside a second-draft one                    | title _Of Both Drafts_                                                            |
| `x.lost_kites`      | 12+   | Kitefield, then every ring                         | 20 kites stuck in trees, cliffs and once the Muster's flagpole; each has a child's name on it       | a kite cosmetic that follows the player                                           |

### The Long Walk

**`x.long_walk`, from `m3.01`** (the Field Term map, `it.field_term_map`, a blank sheet that fills in as the player
walks). Master Tib Farrow gives it to every class, not only Striders: "Walk till you're bored. Then walk a bit more."
The quest has one stage per ring; a ring is done when 90 % of its cells are explored (a client view of the explored
cells; the server counts cells visited, gap X1).

```yaml
- id: x.long_walk
  kind: explore
  level: 10
  giver: npc.tib_farrow
  requires: quest_state(m3.01.field_term, done)
  stages:
    - id: ring_1
      objectives:
        [
          Reach area.lea.walk_cairn,
          Reach area.pressing.walk_cairn,
          Reach area.withy.walk_cairn,
          Reach area.tidestones.walk_cairn,
        ]
      on_complete: [give_item(it.map_frame_1)]
    - id: ring_2
      requires: level_ge(25)
      objectives:
        [
          Reach area.coldframe.walk_cairn,
          Reach area.lantern.walk_cairn,
          Reach area.overdraw.walk_cairn,
          Reach area.clinker.walk_cairn,
        ]
    - id: ring_3
      requires: level_ge(45)
      objectives:
        [
          Reach area.old_court.walk_cairn,
          Reach area.muster.walk_cairn,
          Reach area.studies.walk_cairn,
          Reach area.margin.walk_cairn,
        ]
    - id: ring_4
      requires: level_ge(92) & flag(f.dog_ears_open)
      objectives:
        [
          Reach area.rick.walk_cairn,
          Reach area.hips.walk_cairn,
          Reach area.ring_hollow.walk_cairn,
          Reach area.paperbark.walk_cairn,
        ]
  rewards: { xp: 0.30L, title: walker, unique: longwalk }
```

The last ring is the Dog-Ears, and its reward is the _Crown of the Long Walk_ (`unique.longwalk`, "woven from a
thread of every country"): the Walk is done when every country has given it a thread. The cairns stand in for "90 % of cells" until the server counts cells. Each cairn has a line of Farrow's in it (`talk`
to the cairn): "Still bored? Good."

---

## 2. Side quests by country

Each row is one quest; the **bold** chain is the country's side chain. Monsters are the zone's training spots
(the main-act files list them).

### Hearthmere and the Commons (1–10)

| Id                                  | Level | Giver            | What                                                                                                                                                                     |
| ----------------------------------- | ----- | ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `s.hearthmere.marls_cellar`         | 3     | Marl (innkeeper) | rats in the cellar are blots in the shape of rats; kill 8 (Marl counts them on the tab)                                                                                  |
| `s.hearthmere.the_millrace`         | 5     | the miller       | the millwheel turns backwards at night; clear the Shellsnaps jamming it, then watch it turn                                                                              |
| `s.hearthmere.brams_first_board`    | 4     | Bram             | the first board bounty (the tutorial for [Bram's Board](grind.md#brams-board))                                                                                           |
| **`s.hearthmere.ghost_fountain.*`** | 6–9   | the fountain     | **The Ghost Fountain** (3 steps): the plaza fountain is a First-Draft well; coins thrown in come back with First-Draft faces; who threw the first one (Ysolde, at seven) |

### Larkmeadow: the Lea and Kitefield (10–15)

| Id                                | Level | Giver                       | What                                                                                                                                                               |
| --------------------------------- | ----- | --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `s.kitefield.lost_kite`           | 12    | Wren, a child at Fallowgate | her kite is in the barrow-gorse; get it back (a Bristlehog elite sleeps under it). Starts `x.lost_kites`                                                           |
| `s.lea.the_lark_count`            | 11    | the vicar                   | count larks at dawn (`interact` ×10 nests, `world_hour_in(5, 8)`); two of them are sketched                                                                        |
| `s.lea.haystack_hide`             | 12    | Farmer Tunn                 | something is sleeping in the haystacks; it is a Cragling that wants to be a haystack                                                                               |
| **`s.kitefield.barrow_wights.*`** | 13–15 | the barrow-keeper           | **The Barrow Names** (3 steps): the barrows have names carved and rubbed out; rub them back with charcoal (a `match` puzzle); the last is a First-Draft kite-maker |

### Petalwood (13–18)

| Id                                | Level | Giver                   | What                                                                                                                                                        |
| --------------------------------- | ----- | ----------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `s.verge.bellflower_ring`         | 14    | the bell-ringer         | ring the bellflowers in the order the chapel bells ring (`pz.bellflowers`, an `order` puzzle)                                                               |
| `s.verge.pressed_letters`         | 15    | Marrowby's postmistress | letters pressed into the Verge's pages; collect 6, deliver them, one comes back "no such person"                                                            |
| **`s.pressing.the_bookbinder.*`** | 15–18 | Hester Spine            | **The Bookbinder** (4 steps): she binds the Pressing's loose pages; the last page is a portrait she cannot bind because it keeps getting finished by itself |

### Reedmarsh (17–22)

| Id                            | Level | Giver                   | What                                                                                                                                               |
| ----------------------------- | ----- | ----------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| `s.shallows.eel_weirs`        | 17    | Sallow Ferry's ferryman | the weirs are full of ink; clear them (`interact` ×5) before Grandmother Blot's hour                                                               |
| `s.shallows.the_ferry_toll`   | 18    | the ferryman            | escort the ferry (`escort` a raft) through Shellsnap reeds                                                                                         |
| `s.withy.first_red_name`      | 20    | Proctor Hask            | the Withy Fens open to PK at 20; Hask explains the name colours and the Wash ([pk-and-war.md](pk-and-war.md#6-penance-the-way-back-from-red))      |
| **`s.withy.withy_weavers.*`** | 19–22 | Old Osier               | **The Withy Weavers** (3 steps): weave the territory's banner for whichever Studio holds it (a `craft`); the weavers do not care which, and say so |

### Saltreach (21–25)

| Id                              | Level | Giver                     | What                                                                                                                       |
| ------------------------------- | ----- | ------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `s.strand.sea_lavender`         | 21    | Gullhaven's herbalist     | the first Odette errand, from the other side (it feeds `n.odette.01`)                                                      |
| `s.strand.message_in_a_bottle`  | 22    | the beach                 | a treasure map in a bottle (the first [treasure map](#5-treasure-maps))                                                    |
| `s.tidestones.bell_at_low_tide` | 24    | the sexton's widow        | listen for the drowned bell at low tide (`survive` 60 s in the tide, `world_hour_in(tide_low_1)`)                          |
| **`s.strand.gullhaven_nets.*`** | 21–25 | Mother Kelp, a net-mender | **The Nets** (3 steps): nets that catch ghost-fish; the last catches a First-Draft sailor's hat with Aldo's initials in it |

### Deepfir (25–30)

| Id                                | Level | Giver                         | What                                                                                                                                                                                    |
| --------------------------------- | ----- | ----------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `s.firstsnow.footprints`          | 25    | Hob                           | snow rubs out footprints; walk Hob's post-route before the snow fills it (`reach` ×4, 3 min)                                                                                            |
| `s.hush.the_birdless_wood`        | 27    | a hunter                      | find out why no birds sing in the Hush (a Glimmerwisp elite eats the songs; kill it and the songs come back, all at once)                                                               |
| `s.coldframe.fogged_glass`        | 28    | the glasshouse keeper's ghost | wipe the fogged panes (`pz.fogged_glass`, `toggle`); it is also step 5 of the under-figure chain on its seed                                                                            |
| **`s.firstsnow.the_snow_post.*`** | 25–29 | Hob                           | **The Snow Post** (4 steps): letters that were never delivered because the road was rubbed out; deliver them now, 100 winters late; one is to the Winter Studio, from Ysolde, aged nine |

### Hoarwood

Hoarwood (30–35) carries the main quest's `m5.06`–`m5.08`, whose short entries are in
[main-act-3.md](main-act-3.md); here are their full drafts and the zone's side quests.

```yaml
- id: m5.06.rimewick
  kind: main
  level: 30
  giver: auto(quest_state(m5.05.coldframe, done))
  stages:
    - id: arrive
      objectives: [Reach area.rimeholt.rimewick_gate !, UnlockWaystone ws.rimewick]
    - id: wallows
      objectives: [Kill fam.bristlehog ×20 @area.rooting.wallows]
      on_enter: [mark_map(area.rooting.wallows)]
  rewards: { xp: 0.25L, glint: 120 }
  dialogue: d.m5.06

- id: m5.07.the_old_hog
  kind: coop
  level: 32
  giver: npc.reeve_ashby
  requires: quest_state(m5.06.rimewick, done)
  group: Party { min: 1, max: 5, shared_credit: true } # scales with nearby players
  stages:
    - id: wake
      objectives: [Interact obj.stone @area.rooting.old_sty]
      on_complete: [spawn(grp.old_hog_story, area.rooting.old_sty, party)]
    - id: fight
      objectives: [Kill boss.old_hog_story ×1]
  rewards: { xp: 0.40L, glint: 200, items: [rolled(any, rare)] }
  dialogue: d.m5.07

- id: m5.08.lantern_hollow
  kind: escort
  level: 33
  giver: npc.pip_guide
  requires: quest_state(m5.07.the_old_hog, done) & world_hour_in(20, 4)
  stages:
    - id: walk
      objectives: [Escort npc.pip_guide path.lantern_hollow r10 → area.lantern.far_mouth]
      on_enter: [spawn(grp.wisp_ambush_1, area.lantern.mid, personal)]
  fail_if: escort_lost(npc.pip_guide)
  rewards: { xp: 0.25L, glint: 140 }
  dialogue: d.m5.08
```

```text
d.m5.06 (Reeve Ashby, a charcoal burner, black to the elbows, at Rimewick's gate)
  start   ASHBY      You'll be from the Atelier. You look like you've been rubbed with a cloth. (He spits.) Wallows.
                     The Bristlehogs are digging. When they dig deep enough, the Old Hog wakes up, and then we have
                     a bad winter. Twenty. Twenty's enough to make the rest think.
    c1 "Why twenty?" → twenty
    c2 "On my way." → go
  twenty  ASHBY      Because nineteen didn't work last year.

d.m5.07 (the Old Hog, waking; no words. Ashby, after)
  after   ASHBY      (Looking at the mustard mark the size of a door.) My grandad said it had that mark when he was a
                     boy. His grandad said the same. (He puts his hand on it.) It'll be back. They always come back
                     here. It's the only place they know.

d.m5.08 (Pip Marrow at the mouth of Lantern Hollow, a lantern on a pole, his shoulder grey)
  start   PIP        It's you! Look at you. (He holds the lantern up.) I'm a guide now. Couldn't go back to the farm
                     with a shoulder like this. Cows don't like it. Stay in the light. The wisps go for the ones at
                     the back.
  mouth   PIP        (At the far mouth.) That's the Hollow. (He looks north, past the trees, to where the map ends.)
                     One day will you walk me to the edge? The Margin. I want to say I saw it.
    c1 "I will." → yes {set_flag(f.promised_pip)}
    c2 "Maybe." → maybe
  yes     PIP        Good. I'll hold you to it. I'm a guide. I hold everyone to everything.
  maybe   PIP        That's what my mother said about the sea.
```

| Id                                | Level | Giver                     | What                                                                                                                                                    |
| --------------------------------- | ----- | ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `s.rimeholt.charcoal_burners`     | 30    | the burners               | charcoal from rime-wood draws in two colours; bring 10 logs, get a two-colour pencil (a cosmetic tool)                                                  |
| `s.rooting.truffle_pig`           | 32    | Mab, a truffle-hunter     | her pig, Duchess, ran into the dells; find her before the Puffcaps do (`escort` a pig, which stops to eat)                                              |
| `s.lantern.the_wisp_jar`          | 33    | a child at Rimewick       | catch one Glimmerwisp in a jar (`use_skill` with a net item); let it go at the end, or keep it (a light cosmetic)                                       |
| `s.thaw.meltwater_messages`       | 34    | the Thaw's camp           | messages frozen in the ice come out as it melts; 5 floes, 5 lines of someone waiting for someone                                                        |
| **`s.rimeholt.the_frost_book.*`** | 30–35 | Rimewick's schoolmistress | **The Frost Book** (4 steps): frost writes on Rimewick's windows every night; she copies it; it is the Hand's handwriting, practising one word: "sorry" |

### Amberwood (35–40)

| Id                              | Level | Giver                                 | What                                                                                                                                                                                  |
| ------------------------------- | ----- | ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `s.tollbridge.two_tolls`        | 35    | the toll-keepers (two, one per draft) | the overdrawn town has two tollkeepers on one bridge; settle it (`talk` both, choose; a `faction_rep` row each)                                                                       |
| `s.amber.caught_things`         | 37    | Tollbridge's antiquary                | free 6 things caught in resin (`interact`, a short `defend` while it cracks): a bee, a ring, a First-Draft coin, a child's shoe, a letter, a key (the key opens a treasure map chest) |
| `s.leafmould.puffcap_fields`    | 38    | a mushroom-picker                     | the Puffcap fields grew over a road; burn a path (an Emberwright line), or cut it                                                                                                     |
| **`s.overdraw.the_red_line.*`** | 38–40 | Sepia's surveyor                      | **The Red Line** (3 steps): the overdraw's front moves daily; plant markers (`interact` obj.banner ×5); the surveyor finds his own house on the wrong side of the line                |

### Cinderfell (40–45)

| Id                           | Level | Giver                | What                                                                                                                                                          |
| ---------------------------- | ----- | -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `s.kilnside.the_vaults`      | 40    | the Kilnside potters | opens [the Kiln Vaults](dungeons-and-raids.md#the-kiln-vaults): something in the old kilns has been throwing pots back                                        |
| `s.ashfall.grey_snow`        | 42    | Ashfall's warden     | the grey snow is erased ground; mark 5 patches before a player walks into one (`interact` obj.banner)                                                         |
| `s.cinder_wall.the_wall_tax` | 43    | Sepia's captain      | carry bricks up the wall (`carry` ×4); the wall is a Sepia idea and the other Studios mock it; the captain does not care                                      |
| **`s.clinker.slag_men.*`**   | 43–45 | the last slag-miner  | **The Slag Men** (3 steps): figures in the slag hills are miners who were half-erased in the First Draft; give them names, any names, and they stop wandering |

### Umberlea

Umberlea (45–52), the First-Draft country in brown ink, alive again. Umber Cross hands these out in `m7.03`.

| Id                                  | Level | Giver                   | What                                                                                                                                                                                                                                  |
| ----------------------------------- | ----- | ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `s.queens_road.a_new_coat`          | 45    | Nell Ambergate          | she put her coat on the player in `m7.03`; get her a new one (bring wool from the Orchards' sheep; Ottery sews it); she gives the old one back "for when you're cold" (a cloak cosmetic)                                              |
| `s.queens_road.milestones`          | 46    | Corvin (in passing)     | read the Queen's Road's 10 milestones (`interact`); each has a First-Draft distance to a place that is no longer there                                                                                                                |
| `s.old_court.the_portraits`         | 48    | the court's housekeeper | 8 portraits in the Long Gallery have blotted faces; the portrait blots there are them; kill them and the faces come back, one of them Odette's                                                                                        |
| `s.old_court.kennels`               | 49    | the kennel-master       | Ysolde's hounds, Bristlehog-sized and sweet; walk three of them (`escort`, they run off after Shellsnaps)                                                                                                                             |
| `s.umber_orchards.windfalls`        | 50    | Goody Gosling           | pick windfalls with the Goslings (`collect` 20); Isel's brothers ask the player what she was like; there is a right answer only if the player saw Isel's turn in `m6.09`                                                              |
| **`s.umber_cross.the_brown_ink.*`** | 45–52 | Ottery the smith        | **The Brown Ink** (5 steps): First-Draft people fade if they leave Umberlea; Ottery wants to see the sea; find a way (a Fixative, the Strand, a long walk); at the end he stands in the surf for ten seconds, laughing, and goes home |

### Sanguine March (51–58)

| Id                               | Level | Giver           | What                                                                                                                                                               |
| -------------------------------- | ----- | --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `s.redfield.the_trenches`        | 51    | Sergeant Ochre  | sanguine revenants in the trenches still fight a war nobody remembers; read their orders (`collect` 6) and tell them it is over                                    |
| `s.redfield.horse_lines`         | 53    | the farrier     | a red-chalk charger with five legs (the world boss's foal); shoe it (`pz.five_shoes`, `plates`)                                                                    |
| `s.muster.roll_call`             | 54    | Sergeant Ochre  | the Muster's roll: wake 10 knights by name (`talk` ×10); one is missing and is the under-figure for some players (seeded)                                          |
| **`s.sanguine_keep.the_well.*`** | 55–58 | the keep's cook | **The Well** (3 steps): the keep's well is drowned; the Well-Keeper in the dungeon; the cook's First-Draft recipe book was thrown in it; get it back, cook from it |

### Bistrewood (57–64)

| Id                                | Level | Giver                  | What                                                                                                                                                                      |
| --------------------------------- | ----- | ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `s.washes.washed_thin`            | 57    | Old Teasel             | the Washes are washing out; peg 8 lines of washing back up (`interact` obj.banner); each sheet has a ghost of a word                                                      |
| `s.studies.walking_studies`       | 60    | Quillon's archivist    | the Hand's early studies walk about; catch 6 (a hand, an eye, a horse's leg, a tree, a girl's ear, a face with no mouth)                                                  |
| `s.hatchwood.the_hatched_dark`    | 61    | a lost charcoal-burner | opens [the Hatched Dark](dungeons-and-raids.md#the-hatched-dark)                                                                                                          |
| **`s.studies.the_first_study.*`** | 59–64 | the archivist          | **The First Study** (4 steps): find the Hand's very first drawing (`pz.first_study`, a `match` puzzle with the walking studies); it is the first thing he drew after the scraping: a tea cup, badly drawn; he kept it |

### Skyfell (63–70)

| Id                        | Level | Giver                      | What                                                                                                                                                                       |
| ------------------------- | ----- | -------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `s.scree.the_climb`       | 63    | Last Light's quartermaster | carry supplies up the Scree (`carry`, falls drop them); a Strider can rope the party (once)                                                                                |
| `s.hands_stair.the_steps` | 66    | nobody                     | the Stair has 1,000 steps in both drafts; on the 500th a step is missing; draw it in (a Re-ink at an altar)                                                                |
| **`s.margin.the_edge.*`** | 67–70 | Pell, at Last Light        | **The Edge** (3 steps): Pell asks the player to bring back something from the Margin's white: three things that are almost nothing (a dust of graphite, a crease, a sound) |

---

## 3. Puzzles

Puzzles use the four P1 kinds (`order`, `toggle`, `plates`, `match`) on the 12 object kinds. A wrong step resets when
`reset_on_fail`; seeded answers are per player or party. Each band has a hint system in text: a nearby NPC line, a
mural, or a note, never a guide-only answer except the seeded under-figure ones.

| Id                 | Kind   | Where                  | Level | The rule the player learns                                                                  |
| ------------------ | ------ | ---------------------- | ----- | ------------------------------------------------------------------------------------------- |
| `pz.bellflowers`   | order  | Petalwood Verge        | 14    | ring the bellflowers in the chapel's order (the chapel rings it at noon)                    |
| `pz.barrow_names`  | match  | Kitefield              | 14    | rub the barrow names in the order of the rhyme on the keeper's door                         |
| `pz.heat_writing`  | order  | Brinewick (the sample) | 23    | heat the runes in the order the ghost-lines are drawn (sample content)                      |
| `pz.fogged_glass`  | toggle | Coldframe              | 28    | wipe panes; each wipe fogs its neighbours (a lights-out board)                              |
| `pz.kiln_latches`  | plates | the Kiln Vaults        | 42    | two players on two plates at once (closes the Firing's door)                                |
| `pz.five_shoes`    | plates | Redfield               | 53    | the five-legged foal stands on five plates; one of them is a trick (it lifts the fifth leg) |
| `pz.mirror_court`  | match  | Old Court              | 48    | turn the Long Gallery's mirrors so each portrait sees its own name                          |
| `pz.first_study`   | match  | the Studies            | 62    | match each walking study to the outline it was drawn for                                    |
| `pz.ysoldes_hands` | order  | the Gutter (`m8.02`)   | 70    | the hands: the line Grisaille cannot draw; no fail                                          |
| `pz.folio_cipher`  | toggle | (the sample)           | —     | seeded, len 3                                                                               |

```json
{
  "id": "fogged_glass",
  "kind": "toggle",
  "area": "coldframe_glasshouse",
  "elements": [
    { "object": "mirror", "at": [-2, -2] },
    { "object": "mirror", "at": [0, -2] },
    { "object": "mirror", "at": [2, -2] },
    { "object": "mirror", "at": [-2, 0] },
    { "object": "mirror", "at": [0, 0] },
    { "object": "mirror", "at": [2, 0] },
    { "object": "mirror", "at": [-2, 2] },
    { "object": "mirror", "at": [0, 2] },
    { "object": "mirror", "at": [2, 2] }
  ],
  "solution": { "seeded": { "len": 4 } },
  "reset_on_fail": false
}
```

(Panes are `mirror` objects: P1 has no `pane`; the neighbour-fogging rule of a lights-out board is client feedback
over a `toggle`, gap X2.)

---

## 4. Escorts

| Id                          | Level | Who             | Path                              | Twist                                                 |
| --------------------------- | ----- | --------------- | --------------------------------- | ----------------------------------------------------- |
| `s.shallows.the_ferry_toll` | 18    | the ferry raft  | Sallow Ferry → the far landing    | the raft stops when Shellsnaps hold it                |
| `m5.08.lantern_hollow`      | 33    | Pip             | Lantern Hollow at night           | the wisps go for the back of the party                |
| `s.rooting.truffle_pig`     | 32    | Duchess the pig | the truffle dells                 | stops to eat every 20 s; feed her to hurry her        |
| `m7.02.the_queens_road`     | 45    | Corvin          | the Queen's Road                  | he talks; the road remembers it is a road as he walks |
| `s.old_court.kennels`       | 49    | three hounds    | the court gardens                 | they chase Shellsnaps off the path                    |
| `n.linnet.06.the_goose`     | 50    | Isel's goose    | the goose pond → the Gosling farm | the goose bites the escort                            |
| `c.strider.4.the_margin`    | 70    | Pip             | Last Light → the Margin           | Pip wants to stop at every view                       |

Escorts follow the P1 `escort {npc, path, follow_radius}`: the escorted NPC walks only while a party member is inside
its follow radius, and `fail_if: escort_lost` fails it if it dies or the party leaves it for 30 s.

---

## 5. Treasure maps

**Treasure maps** (`it.treasure_map.<band>`) are rough sketches of a place: the reference's `scout` bounty with a
`dig` object, also a drop (elites 1 %, Errand caskets, the first from the bottle in `s.strand.message_in_a_bottle`). The
map shows a sketch of a landmark from an angle; the player finds where it matches and digs.

| Band  | Map                 | Where it can point | Chest                                                   |
| ----- | ------------------- | ------------------ | ------------------------------------------------------- |
| 15–30 | _A Child's Map_     | ring 1             | glint, a magic roll, 10 % a Strong Tea                  |
| 30–45 | _A Surveyor's Map_  | ring 2             | glint, a rare roll, 5 % a Gilt casket                   |
| 45–70 | _A First-Draft Map_ | ring 3 sides       | a rare roll, 3 % a Folio Key (tier III), 1 % a cosmetic |
| 70+   | _A Folded Map_      | the Dog-Ears       | a rare+ roll, Gold Leaf 2 %                             |

Digging takes 3 s and can be interrupted; at war-policy territories, the dig is public: a column of dust shows on the
map for 10 s (the PK tie, [pk-and-war.md](pk-and-war.md)). Three a day count toward the bounty cap.

---

## 6. Gaps

| #   | Gap                                                            | Workaround                                            |
| --- | -------------------------------------------------------------- | ----------------------------------------------------- |
| X1  | "90 % of cells explored" as an objective                       | cairns (`reach`) per zone, as above                   |
| X2  | Per-element feedback rules for puzzles (lights-out neighbours) | client feedback over `toggle`                         |
| X3  | A public dig column in war territories                         | a `cue` with server visibility                        |
| X4  | Seeded NPC rows per under-figure (the Muster's missing knight) | a `show_if` on the seed's country, as in `n.under.07` |
