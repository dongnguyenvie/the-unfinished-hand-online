# Dungeons, raids, Folio Keys, Spills and Sealed Studies

The instanced content of the saga, by band. Every chapter dungeon is first met in the main quest (its first clear is
the story run) and then stays open as a repeatable party dungeon at its band (spec §14.2). From tier III on, the same
dungeons take **Folio Keys** with **Stains** (spec §14.2 keys and key affixes); **Spills** are the rifts (§14.3);
**Sealed Studies** are the boss lairs (§14.4); **the Gutter** is the raid. Event instances (the Unfinished Gallery,
Spill Square, the Rub-Out) are in [events.md](events.md); the training rooms in [grind.md](grind.md#4-training-rooms-party-training-dungeons).

**Common rules.** Party 1–5 (spec §5.2), raids 6–20. A solo player in a story run gets NPC fillers (classmates, the
Studio master); in a repeatable run there are no fillers, and the dungeon scales to the party size. Dungeon areas are
`pve`. Layouts come from the reference dungeon generator seeded per instance; the **set rooms** below (the boss room,
the story room) are fixed. Bosses follow spec §14.4 (`bosses.json`: 2–3 phases of the reference specials: leap,
charge, cloud, shot, slam, guard, plus adds, enrage and hazards).

---

## 1. Chapter dungeons

| Dungeon                                       | Levels | Zone                    | Story run                                  | Boss(es)                                                     | Signature drop                            |
| --------------------------------------------- | ------ | ----------------------- | ------------------------------------------ | ------------------------------------------------------------ | ----------------------------------------- |
| [The Cellars](#the-cellars)                   | 10–15  | Hearthmere              | `m2.07` (story instance), opens at `m2.10` | the Cellar Mother                                            | _Red-Chalk Stub_ (a magic off-hand)       |
| [The Flower Press](#the-flower-press)         | 15–20  | the Pressing            | `m3.09`                                    | the Pressgang (3 elites), Bindweed                           | _Pressed Violet_ (a ring)                 |
| [Brinewick Deep](#brinewick-deep)             | 22–27  | the Tidestones          | `m4.10`                                    | the Bell-Ringer, Sir Brannoc (story) / Brannoc's Memory      | _Door-Ward_ (Warden off-hand, rare+)      |
| [The Winter Studio](#the-winter-studio)       | 30–35  | the Winter Studio       | `m5.10`                                    | the Lay Figure                                               | _Hand's Mahlstick_ (a staff)              |
| [The Kiln Vaults](#the-kiln-vaults)           | 38–44  | Kilnside                | side, `s.kilnside.the_vaults`              | the Kiln-Wife, the Firing                                    | _Saggar Helm_                             |
| [The Atelier at Night](#the-atelier-at-night) | 45     | the Atelier (phased)    | `m6.09` (story only)                       | the Night Court, the throne-room choice                      | —                                         |
| [The Palace at Night](#the-atelier-at-night)  | 45–50  | the Atelier (tier II+)  | repeatable after `m6.09`                   | the Night Chamberlain, the Mirror of Not-Him                 | _Not-Him Mask_ (cosmetic 2 %)             |
| The Long Table                                | 51–52  | Old Court               | `m7.08` (story only)                       | Lord Steward Ambry Umbrage                                   | —                                         |
| [Sanguine Keep](#sanguine-keep)               | 55–58  | Sanguine Keep           | `m7.13`                                    | the Castellan, the Well-Keeper, the Knight of the Empty Door | _Empty Door_ (a shield)                   |
| [The Hatched Dark](#the-hatched-dark)         | 61–65  | Hatchwood               | side, `s.hatchwood.the_hatched_dark`       | the Hatcher                                                  | _Hatched Cloak_                           |
| The Top Flight                                | 68     | the Hand's Stair        | `m7.24` (story only)                       | Linnet (duel)                                                | —                                         |
| [The Gutter](#6-the-gutter)                   | 70     | from the Margin         | `m8.02` (story), raid                      | the Pumice                                                   | raid uniques                              |
| [The Granary](#2-dog-ear-dungeons)            | 74–78  | the Rick (Strawmere)    | `md1.*`                                    | the Thresher                                                 | _Flail of the Last Sheaf_                 |
| [The Hothouse](#2-dog-ear-dungeons)           | 80–85  | Stillgarden (Roseheath) | `md2.*`                                    | the Head Gardener                                            | _Secateurs_ (a dagger)                    |
| [The Fairy Ring](#2-dog-ear-dungeons)         | 87–92  | Ring Hollow (Capwood)   | `md3.*`                                    | the Dancers (a council of four)                              | _Starglass Ring_ (`unique.starglass`)     |
| [The Last Fold](#2-dog-ear-dungeons)          | 94–99  | the Last Fold           | `md4.*`, then the Master's Piece           | the Folded Men, the Fair Hand (99)                           | _the Hand Without Doubt_ (Master's Piece) |

Signature drops are uniques (`{"unique"}`; the six ported in P2 are `hearthkeeper`, `ashenstaff`, `wayboots`,
`starglass`, `bottomless`, `longwalk`, the rest are new rows), rolled per player at the boss with a low chance (2–5 %); the dungeon's
loot otherwise is rolls of its band (spec §13). First clear of each in a week gives a **Weekly Sealed Satchel** (a
rare roll and the band's upgrade material).

### The Cellars

**10–15, Hearthmere.** Under the Atelier, a First-Draft staircase leads into rooms drawn in red chalk: the cellars of
Ysolde's palace, the Atelier's foundations. The story run (`m2.07`, `dn.cellar_story`) is short and shows the mural of
the girl with scribbled hands; the repeatable version (`dn.cellars`) goes deeper.

- **Rooms:** the Stair (blots), the Wine Store (bottles that roll), the Mural Room (the mural, `interact` for a
  Memory), the Cistern (the boss).
- **The Cellar Mother:** a blot made of a hundred small Spills, the one Mother Rasp's Scrapers left in the foundations.
  Phase 1 _splits_ (spawns blots at 75 / 50 %); phase 2 floods the floor (ink pools that slow) and \_shot_s.
- **Story tie:** the mural has more detail each time a player clears it in a new term (a `flag` per term shows
  another line: the girl holding a cup she can't hold; a man beside her with a brush, his back turned).

### The Flower Press

**15–20, the Pressing (Petalwood).** Where Petalwood's pages press together. A dungeon of pressed flowers the size of
houses, between sheets of blotting paper that close like jaws.

- **The Pressgang:** three pressed-flower elites (a poppy that bleeds, a fern that lashes, a violet that heals the
  others); kill the violet first.
- **Bindweed** (`m3.09`): a creeper that holds the press shut. It \_guard_s with a wall of vines, \_charge_s along its
  own stems; at 30 % the press begins to close (the arena narrows; a soft enrage).
- **Story tie:** Linnet and Pip fill the story run; Linnet keeps a pressed violet from it in her notebook, and the
  player finds it there in Term 6, after she has gone.

### Brinewick Deep

**22–27, the Tidestones.** Under drowned Brinewick, the keep where Sir Brannoc kept a door that is no longer there.
The entrance is at the end of the causeway; the story run needs low tide ([Low Tide Crossing](events.md#low-tide-crossing)),
the repeatable one does not (a diving bell in Gullhaven harbour).

- **The Bell-Ringer:** a drowned sexton who rings the keep's bell; each ring spawns Shellsnaps; break the bell rope.
- **Sir Brannoc** (`m4.10`, story): the Act II boss, a Warden in barnacled armour; `guard` and `slam`; he fights
  harder the closer the party gets to the doorway he guards. He dies in the story ([class-threads.md](class-threads.md#warden)).
- **Brannoc's Memory** (repeatable): the keep remembers him. The same fight, his outline in grey, and he says the first
  half of his oath at the pull ("I keep the door.") and, when he falls, nothing.
- **Signature:** the _Door-Ward_, a Warden off-hand.

### The Winter Studio

**30–35, the Winter Studio (Deepfir).** The Hand's studio under the snow, guarded by the Lay Figure. The last room is
the studio itself: the cold stove, the unsent letters, the drawing table; in the story run (`m5.10`) always in the
player's own phase.

- **Rooms:** the Drift (snow that rubs out footprints: the minimap blanks behind the party), the Plaster Gallery
  (casts that move when not watched), the Model's Stand (the boss).
- **The Lay Figure:** a jointed wooden artist's model that takes the pose of whatever the party fears: each phase it
  copies one player's class (its specials become that class's skills, telegraphed in that class's colours). Phase 3
  it takes the pose of Grisaille, and does nothing for 5 seconds; then it fights on.
- **Story tie:** an Emberwright can relight the stove in any run (the [Cold Stove](class-threads.md#emberwright) step) and
  read a different unsent letter each week.

### The Kiln Vaults

**38–44, Kilnside (Cinderfell).** Under Kilnside's kilns, the vaults where the First Draft fired its pottery, still
hot. A band dungeon between the Winter Studio and the Atelier at Night.

- **The Kiln-Wife:** a potter who never stopped firing; throws hot clay (`shot`), and her kiln breathes fire every
  20 s across the room (move behind a pillar).
- **The Firing:** a kiln that came alive when a Spill touched it; it \_cloud_s ash, \_slam_s and at 40 % opens its door:
  the arena fills with heat (damage over time) until the party closes the door again (two players `interact` on the
  latches at once).
- **Story tie:** the [Emberwright's Kilns](class-threads.md#emberwright) step; the vault's oldest kiln was lit from
  the First Draft and is dying. An Emberwright can feed it a coal from the Firing.

### The Atelier at Night

**45, the Atelier, phased** (`m6.09`, story only, `dn.atelier_at_night`). At night, in the player's phase, the Atelier
becomes Ysolde's palace: corridors drawn over in sanguine, classrooms a court, walls hung with sketches of hundreds of
Wayfarers, each with Ysolde's note: _"Not him."_ The player's own sketch is there, and Dunstan's. In the throne room,
the choice (see [main-act-3.md](main-act-3.md)).

**The Palace at Night** (repeatable, 45–50, from world tier II): the same palace without the throne-room scene, a
generated layout through the court's corridors.

- **The Night Chamberlain:** Corvin's First-Draft deputy, who still runs the palace's night; announces every player
  as they enter his room (as Corvin does) and summons guests: adds who come in pairs.
- **The Mirror of Not-Him:** a court mirror that shows each player their under-figure; it copies the party (a shadow
  of each player, at half their damage) and must be broken from the back.
- **Story tie:** each clear adds one sketch to the walls with the player's name (`memory`, personal): after enough
  runs, the player's own corridor.

### Sanguine Keep

**55–58, Sanguine Keep (Sanguine March).** Sir Brannoc's keep, where Ysolde's knights were knighted and where, after
she woke, the Erased came to kneel. Story run `m7.13`.

- **The Castellan:** a knight-shaped blot of the old garrison; calls the garrison in waves.
- **The Well-Keeper:** a Shellsnap queen in the drowned well; the floor floods in phase 2. She drops the _Bottomless
  Quiver_ (`unique.bottomless`, 2 %): the well's bucket, which nobody has ever seen the bottom of.
- **The Knight of the Empty Door:** Brannoc's sworn brother, who still keeps the door Brannoc died keeping in
  Brinewick; he fights holding a door frame as a shield (`guard` from the front only: flank him).
- **Story tie:** after Act IV, Dame Hollis holds court in the keep's hall; a Warden who brings the _Door-Ward_ from
  Brinewick and the _Empty Door_ from here hangs them together over the keep's gate (a title: _Keeper of Both Doors_).

### The Hatched Dark

**61–65, Hatchwood (Bistrewood).** A maze of trees drawn in crosshatch so dense the light can't get in. A band
dungeon between Sanguine Keep and the Hand's Stair.

- **Rooms:** the layout is a maze generated per instance; the party carries a lantern (`carry`) whose light is the
  only safe ground; the crosshatch dark damages over time.
- **The Hatcher:** a figure who draws the dark; it hatches lines across the arena that become walls; phase 2 it
  hatches over a player (the player must be cut out by the others).
- **Story tie:** the [Strider's Pip](class-threads.md#strider) step: Pip knows a way through the Hatched Dark, and a
  Strider can lead the party by it (a shortcut, once per run).

---

## 2. Dog-Ear dungeons

The four corners' dungeons, 74 to 99, all at world tier III+ (the Dog-Ears open after the Gutter). Each is a
step of its Dog-Ear's main chain ([dog-ears.md](dog-ears.md)) and then a repeatable party dungeon.

| Dungeon        | Levels | Boss                                               | Mechanic in one line                                                                           |
| -------------- | ------ | -------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| The Granary    | 74–78  | the Thresher                                       | a harvest that does not stop: the floor is cut into squares each phase                         |
| The Hothouse   | 80–85  | the Head Gardener                                  | finished plants: what is killed is traced back to full hp unless burned or cut in the same 3 s |
| The Fairy Ring | 87–92  | the Dancers (four)                                 | a ring dance: the four rotate around the arena; break the ring by killing two at once          |
| The Last Fold  | 94–99  | the Folded Men; the Fair Hand (Master's Piece, 99) | the arena folds: half the room flips over every 30 s, and what is on it goes with it           |

**The Master's Piece** (99, `md4.06.the_masters_piece`): the Fair Hand, a perfect copy of Grisaille's hand without his
hesitation; the Dog-Ears finale. The party holds the corner while the Fair Hand traces it shut: a fight in three
phases where each of its specials is one of the game's own bosses' specials done perfectly (no telegraph shake, exact
timing). It is the most dangerous fight in the story because it never doubts. Its lair version is the uber of the
[Sealed Studies](#5-sealed-studies).

---

## 3. Folio Keys and Stains

**Keys** (spec §14.2): from world tier III, elites and bosses drop **Folio Keys**: a torn folio page that names one
dungeon from the tables above (band ≥ the player's level − 10) and carries **1–3 Stains** (key affixes). A Folio Key
opens a sealed run of that dungeon: the Stains apply, loot quality goes up per Stain.

| Stain             | Effect on the run                                                                                     | Loot         |
| ----------------- | ----------------------------------------------------------------------------------------------------- | ------------ |
| **Scorch**        | burning ground under elites when they die                                                             | +15 % rarity |
| **Grudge**        | elites enrage when another elite dies near them                                                       | +15 %        |
| **Damp**          | ink pools spread from every kill; standing in them slows                                              | +10 %        |
| **Foxing**        | brown spots on the floor that explode after 3 s                                                       | +15 %        |
| **Tide-Line**     | the room floods every 60 s from one side                                                              | +15 %        |
| **Bleed-Through** | the boss's specials from the dungeon below this one also appear                                       | +25 %        |
| **Erasure**       | healing reduced 40 %                                                                                  | +20 %        |
| **Overdraw**      | monsters +25 % hp and an extra elite affix                                                            | +20 %        |
| **Fold**          | the layout folds once, mid-run: the party is moved to the far end                                     | +10 %        |
| **Ghost-Line**    | season 1 only: elites carry a First-Draft affix that can be read for bonus loot (the season mechanic) | +20 %        |

A Folio Key is consumed on entry, account-bound, and stacks to 99. **A Folio a Week** (a weekly,
[grind.md](grind.md#3-every-week)) gives a two-Stain key. Pell keeps a shelf of the folios each player has used:
after 100, the title _Collector of Folios_.

```yaml
- id: x.folio.sanguine_keep
  kind: explore
  level: 58
  giver: item(it.folio_key.sanguine_keep)
  requires: world_tier_ge(3)
  repeat: { cooldown: 0 }
  group: Party { min: 1, max: 5, shared_credit: true }
  stages:
    - id: open
      on_enter: [take_item(it.folio_key.sanguine_keep), teleport(dn.sanguine_keep)]
      objectives: [ClearDungeon site.sanguine_keep ×1]
  rewards: {} # loot comes from the bosses; the Stains raise its quality
```

(The Stains on a key are instance state, spec §14.2 `zone_instances.key_affixes`; P1 has no key-affix table yet: gap
D1.)

---

## 4. Spills

**Rifts** (spec §14.3). A Spill is where the ink of the First Draft comes up through the second: a mouth of black in
the ground, open in the world on its own timers ([Odette's Clock](events.md#odettes-clock)). A party plugs it with a
**Stopper** (a rift key) and goes down to close it from inside: a 15-minute timed run through a generated dungeon, a
progress bar filled by kills, and a **Spill guardian** at 100 %. A **Depth Stopper** (a keystone) sets the depth,
1–150: monster hp and damage × 1.17^depth.

- **Levels:** from 30 (normal Spills with Stoppers); Depth Stoppers from 70 (after the Gutter). Party 1–5.
- **Entry:** a Stopper from Odette's counter (glint) or from Spill guardians; a Depth Stopper from a successful depth
  run (the next depth + up to 5 by time left, spec §14.3).
- **Themes** (the generator's palettes, one per ring and Dog-Ear): _the Wet Cellar_ (ring 1), _the Frozen Ink_
  (Deepfir, Hoarwood), _the Overdraw_ (Amberwood, Cinderfell), _the Sanguine_ (ring 3), _the Tracing_ (Dog-Ears,
  season 2 Tracer Spills).
- **Guardians** (one of the pool per run): the Spill-Mother, the Inkhorn, the Unfinished Sentence, the Blot Choir,
  the Drowned Sexton's Bell, the Pressed Man, the Pumice-Chip (depth 50+), the Draft Dog (depth 90+, a dog sketched
  in both drafts at once).
- **Rewards:** Inlay upgrade attempts (spec §14.3 gem upgrades), legendary chance by depth, **Inkbound** pieces from
  depth bosses (saga economy table), and the rift ladders (spec §14.6). A failed run pays half and no depth.
- **Story tie:** a Spill closed in Studio colours gives Laurel points; Odette thanks the player by name for their
  hundredth; at depth 100 a player hears, once, the Pumice grinding far below ("It's gone. It's gone. Then what is
  that?"): the season 3 hook.

---

## 5. Sealed Studies

**Boss lairs** (spec §14.4 lair bosses, "uber"): the Hand's sealed studies of the worst things he drew, kept face
down in a portfolio in the Margin outpost (Last Light) under Pell's care since Term 7. A party summons one at **the
Easels** in Last Light with three **Study scraps** of its kind (tier III+ drops from the named sources), and fights it
in a fixed arena.

| Study                          | Levels | Scraps from                                                                                              | The fight                                                                                                                             | Chase drops                                               |
| ------------------------------ | ------ | -------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------- |
| **Study of a Flood**           | 75+    | Brinewick Deep, the Tidestones' elites (tier III)                                                        | Brinewick drowning, the hour it happened: rising water, the bell, the town's people to save                                           | _Brinewick Bell_ (amulet), drowned-bell dye               |
| **Study of a Fire**            | 80+    | the Kiln Vaults, Cinderfell's elites                                                                     | the Kiln of the First Draft, at the moment it was lit; a fire that copies the party's paths                                           | _First Coal_ (Emberwright unique)                         |
| **Study of a Grief**           | 85+    | the Palace at Night, Umberlea's elites                                                                   | the Hand's first portrait of his daughter, before the hands; the fight is in the studio, and the boss is the sketch's eraser          | _Left Hand_ (ring), a Studies portrait frame              |
| **Study of a Road**            | 90+    | the Hatched Dark, Capwood's elites                                                                       | Aldo's first road off the page; the floor is drawn as the party walks it and erased behind                                            | _Long Road Spur_ (Strider unique)                         |
| **Study of the Pumice** (uber) | 99     | one chase drop's **Sealed Corner** from each of the four, and a Fair Hand's Nail from the Master's Piece | the Hand's study of the tool itself, before it was a tool: a hand of stone, three phases, each of the four Studies' mechanics in turn | the season's top cosmetics, _the Pumice's Grain_ (unique) |

The weekly **Sealed Studies** ([grind.md](grind.md#3-every-week)) pays for one lair kill a week on top of its drops.

---

## 6. The Gutter

**The capstone (70).** The fold between this page and the next, where the Pumice has ground for a hundred winters on
every erasure and every unlawful kill. Reached from the door at the Margin (`ow:1:-3`) after Term 7.

### The story run

`m8.02.the_gutter`, party 1–5, `dn.gutter_story`, with allied NPCs (Linnet with Isel, Pell, the player's Studio
master) for short parties. Four phases: the lower fold (silt adds), the Pumice (scrape, grind, forget; the floor
shrinks at 80, 60 and 40 %), the hands (`pz.ysoldes_hands`, no fail), the stone. Written in full in
[main-act-4.md](main-act-4.md#term-8-the-gutter-70-the-capstone). Sets `chapter_5`, world tier III.

### The raid

`rd.gutter`, **raid 6–20**, level 70, world tier III and IV, a weekly loot lockout per character. The same fold, the
Pumice at full strength, no NPC allies, and the role checks of spec §14.4:

| Phase                 | What the raid does                                                                                                                                             | Role check                                                                              |
| --------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| 1. The lower fold     | three silt banks, each a wave of erased adds, cleared at once (three groups)                                                                                   | split: three groups of 2–7                                                              |
| 2. The grinding floor | the Pumice: _scrape_ (a third of the arena, telegraphed by dust), _grind_ (erased ground: no healing)                                                          | tank threat: the knuckle must face the tank or it grinds the raid                       |
| 3. The erasure        | the Pumice turns the floor to erased ground in rings from the edge in; _forget_ on a quarter of the raid                                                       | spread: _forget_ splashes; soak: two "ink pools" must be stood in to keep a safe circle |
| 4. The hands          | no puzzle in the raid: the hands are already drawn. The Pumice tries to scrape the raid's own outlines: each player gets a mark that must be soaked by another | soak: pairs                                                                             |
| 5. The stone (enrage) | at 10 %, the Pumice shrinks to a stone that grinds faster every 5 s; kill it before the 3-minute enrage                                                        | burn                                                                                    |

- **Rewards** (weekly per character): raid uniques (_Ysolde's Thimble_, _the Grinding Floor_ boots, _Silt-Line_ chest,
  one per class), Inkbound pieces at tier III+, Gold Leaf, Lampblack, the raid title _Of the Fold_ for a first kill.
- **Story tie:** the raid is set "the night after": the Pumice is broken in the story, but its grain is still in the
  fold. Ysolde comes to the door of the Gutter before each pull and wishes the raid luck in a different way each week
  (there are 12 lines).

```yaml
- id: e.gutter_raid
  kind: raid
  level: 70
  giver: area(area.margin.gutter_door)
  requires: flag(chapter_5) & level_ge(70)
  repeat: Weekly
  group: Raid { min: 6 }
  stages:
    - id: fold
      on_enter: [teleport(rd.gutter)]
      objectives: [ClearDungeon site.gutter_raid ×1]
  rewards: { xp: 0.50L, glint: 5000 }
```

---

## 7. Gaps

| #   | Gap                                                | Workaround                                                       |
| --- | -------------------------------------------------- | ---------------------------------------------------------------- |
| D1  | Key affix table (Stains) and keys naming a dungeon | spec §14.2 instance state; a `stains.json` table later (P24)     |
| D2  | Boss phase data (`bosses.json`, spec §14.4)        | the descriptions above are the brief for P24                     |
| D3  | Weekly loot lockout per character for a raid       | `repeat: weekly` on the raid's quest; loot rule in the raid code |
| D4  | A dungeon's set rooms inside a generated layout    | a fixed boss room appended by the generator                      |
| D5  | Summoning a lair at an object with three items     | a `puzzle` kind `match` at the Easels + `take_item` ×3           |
