# Main quest, Act II: Low Tide (levels 10–25)

Terms 3 and 4 of [the saga](../saga.md#act-ii-low-tide-levels-1025-ring-1), spec chapter 2 (§13.9). Ring 1: Larkmeadow,
Petalwood, Reedmarsh and Saltreach, clockwise from the north. PK modes open at level 20 (spec §15.2); the Withy Fens
and the Tidestones are the first territories. Format: [README.md](README.md).

**Budget.** Term 3 is levels 10–17 (about 2.3 L of main quests); Term 4 is 17–25 (about 2.7 L).

**Training spots** per zone (spec §13.2), each with a waystone in reach:

| Zone            | Spots (family, levels)                                                                                                                                                         |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| The Lea         | `ts.lea_kite_hill` (Sproutlings, 10–11), `ts.lea_stone_ring` (Craglings, 11–12), `ts.lea_millstream` (Shellsnaps, 11–13), `ts.lea_haystacks` (Bristlehogs, 12–13)              |
| Kitefield       | `ts.kite_barrows` (Craglings, 12–14), `ts.kite_gorse` (Bristlehogs, 13–14), `ts.kite_spill_edge` (blots, 14–15), `ts.kite_high_wind` (Glimmerwisps, 13–15, night)              |
| Petalwood Verge | `ts.verge_bellflowers` (Puffcaps, 13–14), `ts.verge_presses` (Sproutlings, 14–15), `ts.verge_brook` (Shellsnaps, 14–16), `ts.verge_hollow_oak` (Bristlehogs, 15–16)            |
| The Pressing    | `ts.pressing_dried_beds` (Puffcaps, 15–16), `ts.pressing_sheaves` (Sproutlings, 16–17), `ts.pressing_seams` (blots, 16–18), `ts.pressing_gloam` (Glimmerwisps, 17–18)          |
| The Shallows    | `ts.shallows_reeds` (Shellsnaps, 17–18), `ts.shallows_weirs` (Shellsnaps, 18–19), `ts.shallows_bog` (Puffcaps, 18–20), `ts.shallows_stilts` (blots, 19–20)                     |
| The Withy Fens  | `ts.withy_willows` (Sproutlings, 19–20), `ts.withy_peat` (Craglings, 20–21), `ts.withy_marshlights` (Glimmerwisps, 20–22), `ts.withy_drowned_lane` (blots, 21–22)              |
| The Strand      | `ts.strand_dunes` (Craglings, 21–22), `ts.strand_wrack` (Shellsnaps, 22–23), `ts.strand_gull_cliffs` (Bristlehogs, 22–24), `ts.strand_tidepools` (Shellsnaps, 23–24)           |
| The Tidestones  | `ts.tide_outer_ring` (Craglings, 22–23), `ts.tide_kelp` (Shellsnaps, 23–24), `ts.tide_brinewick_gate` (drowned blots, 24–25, low tide only), `ts.tide_reef` (Craglings, 24–25) |

---

## Term 3: Field Term (10–17)

| #   | Id                       | Name                    | Lvl   | Where                      | Type                  | xp    |
| --- | ------------------------ | ----------------------- | ----- | -------------------------- | --------------------- | ----- |
| 1   | `m3.01.field_term`       | Field Term              | 10    | the Atelier                | talk; Long Walk start | 0.10L |
| 2   | `m3.02.fallowgate`       | Past the Last Line      | 10–11 | Fallowgate (the Lea)       | explore               | 0.20L |
| 3   | `m3.03.the_child_waved`  | The Child Waved         | 11–12 | the Lea's stone ring       | discover, memory      | 0.20L |
| 4   | `m3.04.kitefield_spill`  | The Barrow Spill        | 12–14 | Kitefield                  | co-op (solo path)     | 0.30L |
| 5   | `m3.05.marrowby`         | Pressed for Luck        | 13–15 | Marrowby (Petalwood Verge) | side-style main       | 0.20L |
| 6   | `m3.06.the_pressing`     | The Order of Flowers    | 15–16 | the Pressing               | puzzle (Order)        | 0.25L |
| 7   | `m3.07.not_him`          | Not Him                 | 16    | the Pressing               | personal boss event   | 0.30L |
| 8   | `m3.08.marrowby_inn`     | The Best in Our Year    | 16    | Marrowby inn               | talk                  | 0.05L |
| 9   | `m3.09.the_flower_press` | Bindweed                | 16–17 | the Flower Press (dungeon) | dungeon boss          | 0.60L |
| 10  | `m3.10.aldos_road`       | A Road You Never Walked | 17    | the Atelier                | talk; cliffhanger     | 0.05L |

Sum: 2.25 L.

### m3.01 Field Term

```yaml
- id: m3.01.field_term
  kind: main
  giver: npc.grisaille
  requires: flag(chapter_1) & level_ge(10)
  stages:
    - id: brief
      objectives: [Talk npc.grisaille]
      on_complete: [give_item(it.field_term_map), set_flag(f.paired_linnet)]
    - id: north_gate
      objectives: [Reach area.hearthmere.north_gate !, Talk npc.linnet]
      mode: InOrder
  rewards: { xp: 0.10L, glint: 50 }
  dialogue: d.m3.01
```

`it.field_term_map` is a quest item: a blank sheet that fills in as the player walks (a client view of the explored
cells). The Long Walk explore quest ([side-and-exploration.md](side-and-exploration.md#the-long-walk)) starts here.

```text
d.m3.01 (Grisaille, in his classroom, which has no drawings in it, only books)
  start   GRISAILLE  Field Term. Every first-year spends a term outside, drawing the world, and walking it bigger. You're
                     with Linnet.
    c1 "Linnet?" → linnet
    c2 "What do we bring back?" → bring
  linnet  GRISAILLE  She asked not to be paired with you. You'll have asked not to be paired with her. That's why.
          → bring
  bring   GRISAILLE  Three things you've never seen. Not the same three as her. Here: a map. It's blank. Fill it.
    c1 "Master, Corvin said to ask you when you last drew a line." → line
    c2 "We'll fill it." → End
  line    GRISAILLE  (He does not look up.) Did he. (A long pause.) Herald Corvin announces people. It doesn't make him
                     right about them. North gate, please, she's waiting, and she hates waiting nearly as much as she
                     hates you.
d.m3.01.linnet (at the north gate)
  start   LINNET     You're late. You're not late. I was early. Don't tell anyone I was early.
```

### m3.02 Past the Last Line

Fallowgate's people cannot go past the last inked line of their country; Wayfarers can, and the land sketches itself
in under their feet (the reference's "the land sketches itself in under your feet as you walk"). The quest makes this
a scene: a whole village watching.

```yaml
- id: m3.02.fallowgate
  kind: main
  giver: npc.fallowgate_reeve
  requires: quest_state(m3.01.field_term, done)
  stages:
    - id: town
      objectives: [Reach area.lea.fallowgate !, Talk npc.fallowgate_reeve]
      on_complete: [unlock_waystone(ws.fallowgate)]
    - id: past
      objectives: [Reach area.lea.last_line !, Discover site.land ×1]
      on_complete: [play_cue(cue.land_draws_in)]
    - id: back
      objectives: [Talk npc.fallowgate_reeve]
  rewards: { xp: 0.20L, glint: 80, items: [rolled(any, magic, class)] }
  dialogue: d.m3.02
```

```text
d.m3.02 (Reeve Wendle of Fallowgate, by a windmill)
  start   WENDLE     Atelier students! Field Term, is it? There's a line past the barley where the drawing stops.
                     We don't go past it. Can't. Feet won't. Would you?
  back    HOLLIS     (the whole village is on the wall, watching) It drew in. Under you. Like frost on a window. (He laughs,
                     a bit wildly.) My granddad said Wayfarers did that. I thought he was being poetic. He was never
                     poetic in his life.
```

**As built (`content/quests/main_act2.json`):** `giver` is `auto` on `m3_01_field_term` done so players leaving Hearthmere get a map pin to Fallowgate without double-talking to Wendle; `unlock_waystone` unlocks Larkmeadow's existing `larkmeadow_waystone`; `Discover site.land ×1` is replaced by `Interact stone` at `lea_last_line` (followed by `cue.land_draws_in` and flag `crossed_last_line`); Reeve Wendle delivers the return line in `back`.

### m3.03 The Child Waved

The Lea's standing stones in a ring. Their Memories (`cue.memory_lea_banner`) show the First Draft's Larkmeadow: the
same hills, different people, a queen's banner. A child in the Memory waves at the player. Children in Memories should
not be able to see you. (She can because she is the player's under-figure's younger sister when the seed's country is
Umberlea; otherwise a stranger. A small seeded touch: `{under_sibling}` in one line, or none.)

```yaml
- id: m3.03.the_child_waved
  kind: main
  giver: auto(quest_state(m3.02.fallowgate, done))
  stages:
    - id: stones
      objectives: [Discover site.standing_stone ×3 @area.lea.stone_ring !]
      on_complete: [play_cue(cue.memory_lea_banner)]
    - id: guardians
      on_enter: [spawn(grp.stone_ring_craglings, area.lea.stone_ring, personal)]
      objectives: [Kill grp.stone_ring_craglings ×6]
    - id: linnet
      objectives: [Talk npc.linnet_field]
  rewards: { xp: 0.20L, glint: 70 }
  dialogue: d.m3.03
```

```text
d.m3.03 (Linnet, sitting on a stone)
  start   LINNET     She waved at you. In the Memory. Did you see?
    c1 "I saw." → saw
    c2 "Memories can't see us." → cant
  saw     LINNET     She didn't wave at me. (A pause.) I'm putting that down as thing one. "A child in a memory waved
                     at somebody else."
  cant    LINNET     That's what I said. Then she did. Thing one.
```

**As built (`content/quests/main_act2.json`):** `Discover site.standing_stone ×3` is replaced by `Interact stone ×3` at `lea_stone_ring` (which triggers `cue.memory_lea_banner`); the seeded `{under_sibling}` text slot does not exist and is omitted; `linnet_field` is spawned personally at `lea_stone_ring` in stage `linnet`; reward adds `tonic_minor ×3`.

### m3.04 The Barrow Spill

The first **open** Spill a player meets (the Kitefield barrows): a co-op quest, `Party { min: 1 }` with a solo path.
Closing it from the edge: settle the blots around its mouth (Defend waves), then the pour (a mini-boss). With 3 or more
players nearby, the Spill's final wave is larger and pays more (the Spill's own scaling, not the quest).

```yaml
- id: m3.04.kitefield_spill
  kind: coop
  giver: npc.kitefield_shepherd
  requires: quest_state(m3.03.the_child_waved, done) & level_ge(12)
  group: Party { min: 1, max: 5, shared_credit: true }
  stages:
    - id: reach
      objectives: [Reach area.kitefield.barrow_spill !]
    - id: close
      objectives: [ClearRift tag.spill_barrow ×1]
      on_complete: [play_cue(cue.spill_closes), set_flag(f.closed_first_spill)]
    - id: back
      objectives: [Talk npc.kitefield_shepherd]
  rewards: { xp: 0.30L, glint: 100, materials: [mat.fibre ×3] }
  dialogue: d.m3.04
```

`tag.spill_barrow` is an overworld Spill at depth 0 (a story Spill; real Spill depths start at tier III, spec §14.3).
It uses the rift machinery with no key, as an open-world event site.

```text
d.m3.04 (Old Wenna, a shepherd, with a crook and no sheep)
  start   WENNA      It opened in the barrow on midsummer night. Black as the inside of a boot. My sheep went in.
                     Not one came out. They don't come out, do they.
    c1 "I'll close it." → close
    c2 "What's in the barrow?" → barrow
  barrow  WENNA      Old dead. Older than the town. My gran said they were "the first lot". She wouldn't say first lot of
                     what.
          → close
  back    WENNA      It's gone? (She walks to the stain it left and stands in it.) It's warm. Like somebody was sitting
                     here. Go on. I'll stay a minute.
```

**As built (`content/quests/main_act2.json`):** `kind` is `main` (with `group: party { min: 1, max: 5, shared_credit: true }`); `ClearRift tag.spill_barrow ×1` (depth-0 overworld rift does not exist) is replaced by `Defend` with three waves (`barrow_spill_wave_1`, `barrow_spill_wave_2`, and elite pour `barrow_spill_pour`) at `kitefield_barrow_spill`; `xp_pct` is `0.25` (doubled ≤20) and `mat.fibre ×3` uses existing `thread ×3`.

### m3.05 Pressed for Luck

Petalwood: a wood of pressed flowers, flat and bright, where two pages press together. Marrowby presses flowers for
luck. A story quest that is mostly a tour: gathering, a small escort of a flower-girl (Hen) to the Pressing's edge.

```yaml
- id: m3.05.marrowby
  kind: main
  giver: npc.marrowby_hen
  requires: quest_state(m3.04.kitefield_spill, done) & level_ge(13)
  stages:
    - id: town
      objectives: [Reach area.verge.marrowby !]
      on_complete: [unlock_waystone(ws.marrowby)]
    - id: flowers
      objectives:
        [Collect mat.pressed_bellflower ×6 @area.verge.bellflowers !, Kill fam.puffcap ×10 @area.verge.bellflowers]
    - id: walk_hen
      objectives: [Escort npc.marrowby_hen → area.pressing.edge !]
  rewards: { xp: 0.20L, glint: 90 }
  dialogue: d.m3.05
```

```text
d.m3.05 (Hen, nine, with a flower press under her arm)
  start   HEN        You press a flower on midsummer and keep it in your shoe and you never get the pox. It works. My
                     brother didn't and he got the pox. So.
  edge    HEN        That's the Pressing. That's where the pages squash. Mam says don't go where the pages squash. I'm
                     not going. You're going. Bring me a flower from in there? A proper squashed one?
```

**As built (`content/quests/main_act2.json`):** `unlock_waystone` (`verge_waystone`) runs on entering stage `flowers` (since Hen is in Marrowby, no redundant `Reach marrowby` stage); `Collect mat.pressed_bellflower ×6` is replaced by `Interact dig ×6` alongside `Kill puffcap ×8` at `verge_bellflowers`; a `return_hen` stage brings the player back to Marrowby before the escort starts; `Escort` walks `hen_to_pressing` inside `petalwood_verge` to `verge_pressing_edge` (paths stay in one zone), followed by talking to `marrowby_hen_edge`; reward adds `oak_gall ×2`.

### m3.06 The Order of Flowers

The Pressing's puzzle. A standing stone's Memory (`cue.memory_pressing_order`) shows a First-Draft woman pressing
flowers into a book in a particular order; the player presses them in the same order on six great presses.

```yaml
- id: m3.06.the_pressing
  kind: puzzle
  giver: area(area.pressing.great_presses)
  requires: quest_state(m3.05.marrowby, done)
  stages:
    - id: memory
      objectives: [Discover site.standing_stone ×1 @area.pressing.great_presses]
      on_complete: [play_cue(cue.memory_pressing_order)]
    - id: press
      objectives: [Puzzle pz.order_of_flowers]
  rewards: { xp: 0.25L, glint: 90, items: [it.never_brown_rose_cosmetic] }
```

`pz.order_of_flowers`: `PuzzleDef { kind: Order, elements: 6 presses, solution: an order of 6 picked by the player's
seed }`. The Memory shows the player's order; a wrong press resets the row with a puff of dried petals (no damage).

**As built (`content/quests/main_act2.json`):** `giver` is `auto` on `m3_05_marrowby` done and `level_ge(14)` so players get a map pin into the Pressing; stage `memory` is `Reach pressing_great_presses` (which plays `cue.memory_pressing_order`, avoiding a redundant stone interaction); `order_of_flowers` (`content/puzzles/act2_part2.json`) uses 6 `plate` elements with `reset_on_fail: false` (like `odettes_words`) so the seeded order is discoverable without a visual hint; reward gives `never_brown_rose`.

### m3.07 Not Him

Grey figures in the Pressing: the Scrapers, first seen. Until Term 5 they are **Mother Rasp's own band**, lifting
outlines for a sleeping queen's court; when Ysolde wakes (`m5.11`) they become hers. They have Pip Marrow pinned to a tree. A personal-phase fight;
Linnet freezes (scripted: her NPC stops fighting for 20 s); the player holds three Scrapers off alone (they are tuned
to be survivable, not killable: `Survive 30`, then they leave on their own).

```yaml
- id: m3.07.not_him
  kind: main
  giver: auto(quest_state(m3.06.the_pressing, done))
  stages:
    - id: find
      on_enter:
        [
          spawn(grp.scrapers_pip,
          area.pressing.pip_tree,
          personal),
          spawn(grp.linnet_frozen,
          area.pressing.pip_tree,
          personal),
        ]
      objectives: [Reach area.pressing.pip_tree !]
    - id: hold
      objectives: [Survive 30 @area.pressing.pip_tree]
      on_complete: [play_cue(cue.not_him_pip), despawn(grp.scrapers_pip), set_flag(f.saw_not_him)]
    - id: pip
      objectives: [Talk npc.pip_marrow]
  rewards: { xp: 0.30L, glint: 110, items: [rolled(any, rare, class)] }
  dialogue: d.m3.07
```

`cue.not_him_pip`: a Scraper lifts a corner of Pip's outline like the corner of a page. Underneath: a First-Draft man,
bewildered, drawn in umber. The Scrapers look. One says, in a voice like a blade on slate, _"Not him."_ The outline
falls back. They leave, walking without hurry.

```text
d.m3.07 (Pip Marrow, sitting against the tree, holding his shoulder; a grey patch there)
  start   PIP        Is it colouring back in? It's not, is it. (It isn't.) They lifted me. Like a — like a lid. There was
                     somebody under me. He looked at me. He looked so surprised.
    c1 "Who were they?" → who
    c2 "Can you walk?" → walk
  who     PIP        I don't know! They said "not him". Not who? Who did they want? (He looks at you.) Have you got
                     somebody under you? Have we all?
  walk    PIP        I can walk. I'm a Strider, walking's all I'm good for. Can I walk with you a bit? Just to Marrowby.
```

**As built (`content/quests/main_act2.json`):** `scrapers_pip` (3× `scraper` at `level: -3`) spawns personally on entering stage `hold` (`Survive 30` at `pressing_pip_tree`), then despawns on completion with `cue.not_him_pip` and `saw_not_him`; scripted frozen-Linnet NPC behaviour does not exist and is covered in the next scene (`m3_08_marrowby_inn`); `pip_marrow` spawns personally in stage `pip`; reward `xp_pct: 0.25`.

### m3.08 The Best in Our Year

That night at the Marrowby inn. Linnet tells the player why she froze. The friendship begins here (it is the first
time she uses the player's name).

```yaml
- id: m3.08.marrowby_inn
  kind: main
  giver: auto(quest_state(m3.07.not_him, done))
  stages:
    - id: inn
      objectives: [Reach area.verge.marrowby_inn, Talk npc.linnet_inn]
      mode: InOrder
      on_complete: [set_flag(f.linnet_trust_1)]
  rewards: { xp: 0.05L }
  dialogue: d.m3.08
```

```text
d.m3.08 (Linnet, by the fire, not drinking her cider)
  start   LINNET     I froze. You saw. Everyone in Marrowby saw.
    c1 "It happens." → happens
    c2 "Why?" → why
  happens LINNET     Not to me. I'm the best in our year. I'm not allowed to be frightened.
          → why
  why     LINNET     When they lifted him, I saw underneath, and for a second I thought it was me. Under him. Like a
                     mirror. (She drinks, finally.) That's stupid. Isn't it?
    c1 "It's not stupid." → not
    c2 "It's a bit stupid." → bit
  not     LINNET     Don't tell anyone. {player_name}. Don't tell anyone.
  bit     LINNET     (She laughs, surprised.) It is, isn't it. Don't tell anyone. {player_name}. I mean it.
```

**As built (`content/quests/main_act2.json`):** `linnet_inn` spawns personally at `verge_marrowby_inn` (`petalwood_verge`), keeping `{player_name}` in both English and Vietnamese dialogue; sets `linnet_trust_1`; reward `xp_pct: 0.1` and 40 gold.

### m3.09 Bindweed

The term boss, in the Flower Press dungeon (15–20; [dungeons-and-raids.md](dungeons-and-raids.md#the-flower-press)).
The story run is the dungeon's first clear; party 1–5 (spec §5.2), with Linnet and Pip as NPC fillers for a solo player.

```yaml
- id: m3.09.the_flower_press
  kind: main
  giver: npc.marrowby_hen
  requires: quest_state(m3.08.marrowby_inn, done) & level_ge(16)
  group: Party { min: 1, max: 5, shared_credit: true }
  stages:
    - id: clear
      objectives: [ClearDungeon dn.flower_press ×1]
    - id: hen
      objectives: [Deliver it.pressed_rose_from_the_press → npc.marrowby_hen]
  rewards: { xp: 0.60L, glint: 200, items: [rolled(any, rare, class)] }
```

**Bindweed, the Pressing's Heart** (level 17): a blot woven of a hundred pressed flowers and the people who pressed
them. Phase 1, vines from the walls; phase 2 (50 %), it presses: the floor and ceiling close in slices, players stand
in the gaps; phase 3 (20 %), it sheds petals that heal it unless stepped on. Unique: **Pressed Rose** (amulet, rare
unique): "Never browns. Hen will want it back. She won't get it." (The quest gives a copy to Hen; the player keeps
theirs.)

**As built (`content/quests/main_act2.json`):** The Flower Press dungeon (`dn.flower_press`) does not exist yet (gap Q2), so Bindweed (`content/monsters/act2_part2.json`, reusing the `cellar_heart` archetype with floral colours, poison cloud, and 50 % `bindweed_sprouts` phase) spawns as a `party`-visibility boss at `pressing_flower_press`; defeating it gives `pressed_rose_from_the_press` (delivered to `marrowby_hen` and consumed on turn-in); reward is `xp_pct: 0.4`, 200 gold, and a rolled rare `amulet`.

### m3.10 A Road You Never Walked

The Term 3 cliffhanger. Field Term maps are pinned up in Grisaille's classroom. On the player's, beside the roads they
walked, someone has drawn a road they never walked, straight west from Hearthmere across Saltreach into the sea, in old
red chalk, and along it, in the disguised hand from the page: _"Aldo's road. Low tide only."_

```yaml
- id: m3.10.aldos_road
  kind: main
  giver: auto(quest_state(m3.09.the_flower_press, done))
  stages:
    - id: hand_in
      objectives: [Deliver it.field_term_map → npc.grisaille]
    - id: wall
      objectives: [Interact obj.field_term_wall]
      on_complete: [play_cue(cue.aldos_road_on_map), mark_map(area.strand.aldos_road), set_flag(f.saw_aldos_road)]
  rewards: { xp: 0.05L, glint: 60 }
  dialogue: d.m3.10
```

```text
d.m3.10 (Grisaille, who has seen the map before you have; he is standing very still)
  start   GRISAILLE  Somebody's been at your map.
    c1 "Who's Aldo?" → aldo
    c2 "Did you draw this?" → you
  aldo    GRISAILLE  (He takes a long time.) A name. Old. It turns up. Children's rhymes. "Aldo walked the low road / and
                     never came back up." You'll hear it in Reedmarsh.
          → you
  you     GRISAILLE  I don't draw. Everybody knows I don't draw. Ask anyone. (He pins it back on the wall, straighter.)
                     Low tide only. Well. If you go, go at low tide. That much is good advice, whoever gave it.
```

**As built (`content/quests/main_act2.json`):** `Deliver field_term_map → grisaille` in stage `hand_in`, then `Interact board` at `atelier` in stage `wall` (plays `cue.aldos_road_on_map`, runs `mark_map(strand_aldos_road)`, and sets character flag `saw_aldos_road`); reward `xp_pct: 0.1` and 60 gold. Part 3 (`m4.01`) can require `m3_10_aldos_road` done (and/or `saw_aldos_road`).

---

## Term 4: The Drowned Lesson (17–25)

| #   | Id                         | Name                       | Lvl   | Where                    | Type                              | xp    |
| --- | -------------------------- | -------------------------- | ----- | ------------------------ | --------------------------------- | ----- |
| 1   | `m4.01.field_trial`        | The Field Trial            | 17    | the Atelier              | talk; Studio branch               | 0.10L |
| 2   | `m4.02.sallow_ferry`       | The Ferryman Won't Go West | 17–18 | Sallow Ferry             | explore, kill                     | 0.20L |
| 3   | `m4.03.grandmother_blot`   | The Lullaby in the Reeds   | 18–19 | the Shallows             | personal story boss               | 0.30L |
| 4   | `m4.04.the_withy_fens`     | Studio Colours             | 20    | the Withy Fens           | PK intro (optional fight)         | 0.20L |
| 5   | `m4.05.ghost_roads`        | Ghost Roads                | 21    | the Strand               | low tide, explore                 | 0.25L |
| 6   | `m4.06.brinewick`          | Brinewick                  | 22    | the Tidestones           | low tide, story instance          | 0.30L |
| 7   | `m4.07.linnets_lines`      | Linnet's Lines             | 22–23 | Brinewick                | talk, heat-reading                | 0.15L |
| 8   | `m4.08.hold_a_stone`       | Hold a Stone for One Tide  | 23    | the Tidestones           | Studio event, war-policy optional | 0.25L |
| 9   | `m4.09.tamsins_lessons`    | Plus Seven Sulks           | 23–24 | Gullhaven / Hearthmere   | craft (Re-ink, Inlay), market     | 0.15L |
| 10  | `m4.10.sir_brannoc`        | The Door That Isn't There  | 24–25 | Brinewick Deep (dungeon) | dungeon boss                      | 0.80L |
| 11  | `m4.11.odette_on_the_step` | Odette on the Step         | 25    | Hearthmere               | talk; sets `chapter_2`            | 0.05L |

Sum: 2.75 L.

### m4.01 The Field Trial

The Studios' first contest: reach the drowned town that surfaces at the lowest tide and bring back what is written on
its walls. One quest, three Studio briefs (the entry node is picked by `faction_is`); the trial is a race only in
flavour: Studio points go to every Studio member who finishes `m4.06`, more for the first 100 on the server each
season per Studio (a scoreboard line, not a gate).

```text
d.m4.01.sepia (Master Gall, in the Scriptorium)
  start   GALL       There's a town under the sea at Saltreach. Walls covered in writing. The other Studios want to read
                     it. We want it recorded, sealed, and left alone. Bring me a rubbing. Don't bring me opinions.
d.m4.01.graphite (Master Plumb, in the Tracing Loft, packing a bag for you)
  start   PLUMB      Brinewick! Brinewick, Brinewick. Copy everything. Every wall. Every scratch. I've packed you three
                     hundred sheets. Is that enough? Take more.
d.m4.01.chalk (Master Whiting, in the Slate Yard)
  start   WHITING    Get there first. That's the brief. Whatever's on those walls, I want to know before Plumb has made
                     a nice copy of it, and before Gall has buried it in a ledger.
```

**As built (`content/quests/main_act2.json`):** `m4_01_field_trial` is `auto` on `m3_10_aldos_road` done with one `mode: any` stage (`Talk gall` / `Talk plumb` / `Talk whiting`) so every Studio (and characters without a house yet) gets their brief without being blocked; reward `xp_pct: 0.1` and 80 gold.

### m4.02 The Ferryman Won't Go West

Reedmarsh: reed beds, eel weirs, a ferry town on stilts. The ferryman, Old Saul, will not go west at low tide "not
since my gran's gran's day", and teaches the rhyme: _"Aldo walked the low road / and never came back up. / Leave the
door, leave the cup, / Aldo's never coming up."_

```yaml
- id: m4.02.sallow_ferry
  kind: main
  giver: npc.saul_ferryman
  requires: flag(f.saw_aldos_road) & quest_state(m4.01.field_trial, done)
  stages:
    - id: town
      objectives: [Reach area.shallows.sallow_ferry !, Talk npc.saul_ferryman]
      on_complete: [unlock_waystone(ws.sallow_ferry)]
    - id: weirs
      objectives: [Kill fam.shellsnap ×12 @area.shallows.weirs !, Interact obj.eel_weir ×3]
    - id: back
      objectives: [Talk npc.saul_ferryman]
  rewards: { xp: 0.20L, glint: 120 }
  dialogue: d.m4.02
```

**As built (`content/quests/main_act2.json`):** `giver` is `auto` on `m4_01_field_trial` done so players get a map pin into `shallows`; `unlock_waystone(shallows_waystone)` runs after talking to Old Saul; stage `weirs` uses `Kill shellsnap ×10` and `Interact lever ×3` at `shallows_weirs` (setting `saul_weirs_done`); reward `xp_pct: 0.25`, 120 gold, `snap_claw ×3`.

### m4.03 The Lullaby in the Reeds

Grandmother Blot, met first as a story fight in a personal phase. Later she is Reedmarsh's scheduled world boss
([events.md](events.md#5-world-bosses)). A vast, slow blot that hums lullabies. In the story version she does not fight
back until the third phase; the player can choose to let her finish the lullaby (a 20 s wait) before striking. Doing
so changes one line and gives a cosmetic, nothing else. The boss script tracks it: no damage dealt in her first 20 s
sets `f.let_blot_finish` and plays `d.m4.03.let`; the cosmetic is the _Reed Lullaby_ emote (`flag` reward in the
quest's `rewards`, given only with the flag).

```yaml
- id: m4.03.grandmother_blot
  kind: main
  giver: npc.saul_ferryman
  requires: quest_state(m4.02.sallow_ferry, done)
  stages:
    - id: reeds
      on_enter: [spawn(boss.grandmother_blot_story, area.shallows.deep_reeds, personal)]
      objectives: [Kill boss.grandmother_blot_story ×1]
  rewards: { xp: 0.30L, glint: 150, items: [rolled(any, rare, class)] }
```

```text
d.m4.03 (cue, as she settles; the hum stops)
  BLOT       (a hundred grandmothers' voices) — and the moon will come and sit on the end of your bed, and you'll be —
  BLOT       (one voice) Who's that? Who's in my reeds? Is that you, love? You've grown.

d.m4.03.let (only if the player waited: f.let_blot_finish)
  BLOT       — and you'll be asleep before it gets up again. (The hum ends on its own, on a proper last note.)
  BLOT       (one voice) There. Thank you, love. Nobody lets me get to the end. (She settles lower.) Go on, then.
```

**As built (`content/quests/main_act2.json`):** `grandmother_blot_story` (`content/monsters/act2_part3.json`, reusing the `blot_grandmother` archetype with solo-story stats while keeping world boss `grandmother_blot` untouched; spawned at normal rank with a big life pool, because a `boss` rank rolls random elite affixes and a Vampiric one cannot be out-damaged by a solo hero with poor gear) spawns personally at `shallows_deep_reeds`; reaching the reeds plays `cue.grandmother_lullaby` and defeating her plays `cue.grandmother_settles` and sets `let_blot_finish` (the 20 s no-damage boss script tracker does not exist); reward `xp_pct: 0.35`, 150 gold, rolled rare.

### m4.04 Studio Colours

Level 20 opens PK modes (spec §15.2). The quest teaches them in story terms without forcing a fight: the Withy Fens
are a territory; Studio colours (Faction mode) let you fight the other Studios there. The quest's PK step is optional
(`mode: Any`: a lawful kill of an enemy Studio member _or_ an hour's equivalent of patrol in the territory).

```yaml
- id: m4.04.the_withy_fens
  kind: main
  giver: npc.studio_master_by_faction
  requires: quest_state(m4.03.grandmother_blot, done) & level_ge(20)
  stages:
    - id: brief
      objectives: [Talk npc.studio_master_by_faction]
      on_complete: [play_cue(hint.pk_modes)]
    - id: fens
      objectives: [Reach area.withy.studio_flag !]
    - id: colours
      objectives: [KillPlayer tag.enemy_studio ×1 @area.withy, Kill tag.blot ×20 @area.withy]
      mode: Any
  rewards: { xp: 0.20L, glint: 120, faction_rep: +100 }
  dialogue: d.m4.04
```

```text
d.m4.04 (Proctor Hask, at the Fens' edge, to every Studio's students at once; one shared line before the Studio brief)
  start   HASK       You're twenty. Congratulations. You can now be hurt by your classmates on purpose. The rules are on
                     the wall. In training, nobody touches you outside a war zone. In Studio colours, you can fight the
                     other Studios. Uncapped, you can fight anyone in colours, and I will be watching you. Kill someone
                     who didn't want a fight, and you get a correction. Get three, and the Atelier won't serve you. Get
                     five, and you'll be copying lines in my Copy Room until your hand falls off.
    c1 "And if they're in colours too?" → fair
    c2 "Understood." → End
  fair    HASK       Then it's a disagreement. Disagreements are allowed. Murder isn't. That's the whole rulebook.
```

**As built (`content/quests/main_act2.json`):** `giver` is `auto` on `m4_03_grandmother_blot` done and `level_ge(20)`; Proctor Hask (`hask_fens`) stands at `withy_fens_edge` and `hint_pk_modes` plays after the talk; the Studio master as giver and the studio flag are dropped; the PK mode names are the game's (Training, House, Massacre); a last stage `road` walks the player to `strand_aldos_road`, where m4.05 begins; stage `colours` reuses `wall_withy_fens` with `mode: any` (`KillPlayer enemy_house ×1` or `Kill tag: inkbound ×12`); reward `xp_pct: 0.25`, 120 gold, `faction_rep: 100`.

### m4.05 Ghost Roads

The player follows Aldo's road out across the Strand at low tide. Ghost-lines show a road under the water: footprints,
a boy's, walking out to sea. The tide window (two per world day, about 15 real minutes each, the saga's tide rule) is
the quest's `requires`; the stage is a `Reach` race against the tide (`timer_s`).

```yaml
- id: m4.05.ghost_roads
  kind: explore
  giver: area(area.strand.aldos_road_start)
  requires: quest_state(m4.04.the_withy_fens, done) & (world_hour_in(tide_low_1) | world_hour_in(tide_low_2))
  timer_s: 840
  stages:
    - id: walk_out
      objectives: [Reach area.strand.aldos_road_mid !, Reach area.strand.aldos_road_end !]
      mode: InOrder
      on_enter: [play_cue(cue.tide_out)]
    - id: see
      objectives: [Discover site.ghost_footprint ×5 @area.strand.aldos_road]
      on_complete: [play_cue(cue.footprints_into_sea), set_flag(f.walked_aldos_road), unlock_waystone(ws.gullhaven)]
  rewards: { xp: 0.25L, glint: 140 }
```

`tide_low_1` and `tide_low_2` are named hour ranges in `content/world_clock.json` (proposal: named ranges, so tide
times are content). A failure (the tide comes in) teleports the player to the dunes, damp; the quest is offered again
at the next low tide. Striders see one more set of footprints ([class-threads.md](class-threads.md#strider)).

**As built (`content/quests/main_act2.json`):** Id is `m4_05_ghost_roads` (distinct from existing Larkmeadow side quest `ghost_roads`); `giver` is `area(strand_aldos_road)` (so the 840 s clock starts on the road, not zones away; a quest the tide fails is given again at the head of the road, with no teleport) without a `world_hour_in` tide lock so players never stall waiting for a clock window; keeps `timer_s: 840` across the script’s two `Reach` checkpoints (`strand_aldos_road_mid`, `strand_aldos_road_end`); `Discover site.ghost_footprint ×5` is replaced by `Interact dig ×3` at `strand_aldos_road_end` (`cue.footprints_into_sea`, `walked_aldos_road`, `unlock_waystone(strand_waystone)`); reward `xp_pct: 0.3`, 140 gold, `inkstone ×2`.

### m4.06 Brinewick

At the lowest tide the drowned town surfaces, dripping, drawn in red chalk gone pink with salt. A story instance
(`dn.brinewick_story`, opens only in the low-tide window, stays open 30 minutes once entered). Its walls tell the
history in pictures. Four walls, `Interact` each; the last is the lie.

```yaml
- id: m4.06.brinewick
  kind: main
  giver: auto(quest_state(m4.05.ghost_roads, done))
  requires: world_hour_in(tide_low_1) | world_hour_in(tide_low_2)
  group: Party { min: 1, max: 5, shared_credit: true }
  stages:
    - id: enter
      on_enter: [teleport(dn.brinewick_story)]
      objectives: [Reach area.brinewick.square !]
    - id: walls
      objectives: [Interact obj.bw_wall_queen, Interact obj.bw_wall_boy, Interact obj.bw_wall_court, Interact obj.bw_wall_hand]
      mode: InOrder
      on_complete: [set_flag(f.read_brinewick_walls), give_item(it.brinewick_rubbing)]
    - id: drowned
      objectives: [Kill tag.drowned_blot ×15]
  rewards: { xp: 0.30L, glint: 160, items: [rolled(any, rare, class)] }
```

The walls (each a client view, `cue.bw_wall_*`):

1. **The queen.** A girl crowned with flowers, fast loving lines, her hands two scribbles held out in front of her.
2. **The boy.** A boy in long boots walking off the edge of every picture; in each one he is a little further out of it.
3. **The court.** A herald with a staff (Corvin, recognisably), knights, a woman with a basket of herbs (Odette,
   recognisably, though the player may not notice yet), and a stout man in a Warden's tabard (Sir Brannoc).
4. **The hand.** On the last wall, a great hand, a man's, holding a stone, scraping. Beneath it, scratched in by
   someone who was there: _"The Hand scraped us."_

The second-draft students read it as proof. It is a true picture of a lie: the people of Brinewick saw a hand holding
a stone and assumed. The hand on the wall is drawn too large and too clean to be the scribbled hand that really held
it (a visible clue on second viewing: the stone is held by fingers that are drawn **by someone else**, a little
smudged, as if added later; the scratch is Ysolde's people's, after the fact).

**As built (`content/quests/main_act2.json`):** `m4_06_brinewick` is `auto` on `m4_05_ghost_roads` done with no level gate and no `world_hour_in` tide lock; the story instance and its teleport do not exist, so Brinewick is a set of story areas in `tidestones` (party quest, 1–5); a first stage `surface` walks to the square, plays `cue.brinewick_rises` and unlocks `tidestones_waystone`; each wall is its own stage (`Interact painting`) with its own cue, the last setting `read_brinewick_walls` and giving the `brinewick_rubbing`; the drowned are `Kill inkblot ×10` from a party spawn; reward `xp_pct: 0.5`, 160 gold, rolled rare.

### m4.07 Linnet's Lines

In a tide-pool in Brinewick, in the low light, ghost-lines under Linnet's outline: a girl in an umber apron, laughing.
Linnet sees them too. Heat-writing on her own arm says a name: **Isel**.

```yaml
- id: m4.07.linnets_lines
  kind: main
  giver: auto(quest_state(m4.06.brinewick, done))
  stages:
    - id: pool
      on_enter: [spawn(grp.linnet_tidepool, area.brinewick.tidepool, personal)]
      objectives: [Talk npc.linnet_tidepool]
    - id: warm
      objectives: [Interact obj.linnet_arm_heat] # brazier, torch, or an Emberwright skill
      on_complete: [play_cue(cue.isel_name), set_flag(f.knows_isel)]
    - id: after
      objectives: [Talk npc.linnet_tidepool]
  rewards: { xp: 0.15L, glint: 60 }
  dialogue: d.m4.07
```

```text
d.m4.07 (Linnet, kneeling by a tide-pool, looking at her reflection; under it, another face, laughing)
  start   LINNET     Don't look. (You've already looked.) There's someone under me. There's a girl under me. She's
                     laughing. Why is she laughing?
    c1 "Let me see your arm." → arm
    c2 "Do you want to know who she is?" → know
  know    LINNET     No. Yes. I don't know. (She holds out her arm.)
          → arm
  arm     (after the heat) LINNET  "Isel." (She says it twice.) That's a goose girl's name. That's a farm name. I'm
                     standing on a goose girl.
    c1 "You didn't choose it." → choose
    c2 "She looks happy." → happy
  choose  LINNET     Nobody chose it. That's worse. That's so much worse. (Quiet.) Don't tell anyone. Again. I keep asking
                     you that.
  happy   LINNET     She's laughing at me. I'd laugh at me. (Quiet.) Don't tell anyone. Again. I keep asking you that.
          {set_flag(f.linnet_trust_2)}
```

Linnet is no longer frightened, the saga says; she is ashamed. Her chain continues in
[npc-chains.md](npc-chains.md#linnet-and-isel).

**As built (`content/quests/main_act2.json`):** `linnet_tidepool` is spawned personally (again on every stage, so a relog keeps her); the arm is warmed with `Interact lamp` (no skill alternative), which plays `cue.isel_name` and sets `knows_isel`; the last stage waits on a `signal` run by the last line of her answer (so the talk is not cut off by the quest ending), and either answer sets `linnet_trust_2`; reward `xp_pct: 0.3`, 60 gold.

### m4.08 Hold a Stone for One Tide

The Tidestones are the first war site (a territory, the weekly Hanging from level 20, [pk-and-war.md](pk-and-war.md#2-the-hanging)).
Outside the Hanging the zone is `normal` policy: Peace players are untouchable (owner answer 4), so the quest works for
everyone. The quest asks the player to hold a stone for one tide for their Studio: `Survive` in the area while a
small `Defend` runs against blots. Players in Studio colours can also fight rival students for bonus Studio points
(spec §15.7 house points).

```yaml
- id: m4.08.hold_a_stone
  kind: main
  giver: npc.studio_master_by_faction
  requires: quest_state(m4.07.linnets_lines, done)
  stages:
    - id: hold
      objectives: [Survive 600 @area.tidestones.studio_stone_mine, Defend area.tidestones.studio_stone_mine ×4]
      mode: All
  rewards: { xp: 0.25L, glint: 150, faction_rep: +150 }
  dialogue: d.m4.08
```

```text
d.m4.08.sepia    GALL     Seal it. Stand on it. If the tide comes over your knees, stand taller.
d.m4.08.graphite PLUMB    Read it while you hold it! Both at once. You can do two things at once, can't you?
d.m4.08.chalk    WHITING  Hold it till we've worked out how to break it open. There's ink in those stones. Good ink.
```

**As built (`content/quests/main_act2.json`):** `giver` is `auto`; a stage `brief` takes any of the three Studio masters' lines (`mode: any`, as m4.01), since a Studio-master-by-faction giver does not exist; `hold` is `Defend` (four waves of Ink Blots) and `Survive 120` (not 600) at `tidestones_studio_stone`; there is no bonus for fighting rival students beyond the zone's own war rules; reward `xp_pct: 0.5`, 150 gold, `faction_rep: 150`.

### m4.09 Plus Seven Sulks

Spec ch2 unlocks: crafting tier 1, sockets and gems, the market. Tamsin teaches Re-inking and Inlays; Gullhaven's
branch of the Exhibition opens. A short tutorial with real rewards.

```yaml
- id: m4.09.tamsins_lessons
  kind: main
  giver: npc.tamsin
  requires: quest_state(m4.06.brinewick, done) & level_ge(22)
  stages:
    - id: reink
      objectives: [Craft tag.reink ×1, Craft tag.reink_level_ge_3 ×1] # Re-ink any item to +3
    - id: inlay
      objectives: [Craft tag.inlay_socketed ×1] # socket any Inlay
    - id: exhibition
      objectives: [Talk npc.exhibition_clerk_gullhaven, Interact obj.exhibition_board]
      mode: InOrder
  rewards: { xp: 0.15L, glint: 100, materials: [mat.soot ×10, it.inlay_vermilion_grain ×2, it.fixative ×1] }
  dialogue: d.m4.09
```

```text
d.m4.09 (Tamsin, at the forge, to a sword on the anvil, then to you)
  start   TAMSIN     (to the sword) Easy. Easy, girl. (To you.) Re-inking. You go over a line again, it gets stronger.
                     Soot for the first four. Up to plus four it never fails. Then it gets choosy.
    c1 "What happens if it fails?" → fail
  fail    TAMSIN     Up to six, you lose the soot and nothing else. Past seven, the line slips: it drops back one. It
                     won't break. Nothing breaks in my forge. It'll just sulk. Plus seven's where it starts arguing back.
    c1 "Can I stop it slipping?" → fix
  fix     TAMSIN     Fixative. Odette makes it. Spray it on before you start, and if it slips, it holds. Costs, mind.
                     Everything that's worth anything costs.
```

The numbers are spec §13.6: success 100 % to +4, then 80/65/50/40/30/20 %; a failure at +7 or above drops one level
and never destroys (owner answer 9); a ward scroll (Fixative) stops the drop.

**As built (`content/quests/main_act2.json`):** `m4_09_tamsins_lessons` is `auto` on `m4_06_brinewick` done with no level gate. The quest engine declares a `craft` objective but nothing ever sends it (`Ev::Crafted` has no sender), so no stage waits on a Re-ink or an Inlay: Tamsin, Vesper and Market Clerk Rowan are `Talk` stages whose lines are cues (they have no dialogue, so their counters open as before), Tamsin's stage hands over 10 soot, 20 scrap and a burin point to try it with, and the Exhibition is `Talk rowan` then `Interact board` on Market Row (no separate Gullhaven clerk). Tamsin's script claim that a failed re-ink up to +6 loses only soot is kept as "the makings". Reward `xp_pct: 0.3`, 100 gold, soot ×10, Fixative ×1 (gems cannot be a quest reward, so no Vermilion Grain).

### m4.10 The Door That Isn't There

The Act II boss, in Brinewick Deep (22–27, [dungeons-and-raids.md](dungeons-and-raids.md#brinewick-deep)). Under
Brinewick, in the drowned keep, Sir Brannoc in barnacled armour guards a door that is no longer there.

```yaml
- id: m4.10.sir_brannoc
  kind: main
  giver: auto(quest_state(m4.08.hold_a_stone, done) & quest_state(m4.09.tamsins_lessons, done))
  requires: level_ge(24)
  group: Party { min: 1, max: 5, shared_credit: true }
  stages:
    - id: deep
      objectives: [ClearDungeon dn.brinewick_deep ×1]
      on_complete: [set_flag(f.brannoc_asked)]
  rewards: { xp: 0.80L, glint: 300, items: [rolled(any, rare, class), it.brannocs_door_ward] }
  dialogue: d.m4.10
```

**Sir Brannoc of Brinewick** (level 25): a First-Draft Warden. He does not want to fight. Phase 1: he blocks, and only
blocks; his shield must be broken (a damage check on his guard bar). Phase 2: the sea comes in through the keep; he
fights in the rising water, which slows everyone. Phase 3: he drops his shield and fights with both hands on the
sword, fast and sorry. Unique: **Brannoc's Door-Ward** (shield, Warden-leaning, story-bound): "It is rusted to the
shape of a door that isn't there."

```text
d.m4.10 (Sir Brannoc, in the water, at the end)
  start   BRANNOC    (on one knee) Is the queen safe?
    c1 "Yes." → yes
    c2 "I don't know." → dontknow
    c3 [if class_is(warden)] "I keep the door." → warden
  yes     BRANNOC    Good. Good. Then I can sit down. (He sits down in the sea.)
  dontknow BRANNOC   Then somebody has to keep the door. Will it be you? (He doesn't wait for an answer.)
  warden  BRANNOC    (He looks at you a long time.) Hers. The oath is "I keep the door. Hers." They've shortened it.
                     They always shorten things. (He gives you his ward.)
```

**As built (`content/quests/main_act2.json`):** `m4_10_sir_brannoc` is `auto` on m4.08 and m4.09 done with no level gate; the Brinewick Deep dungeon does not exist, so Sir Brannoc stands in the story area `brinewick_deep` (party quest). `sir_brannoc_story` reuses the `plumb_knight` archetype at normal rank (a `boss` rank rolls random elite affixes): he guards, the sea (frost hazard) comes in below 66 %, and below 33 % he fights fast; there is no guard bar and no shield break. A second stage spawns the kneeling knight and ends on the `signal` of his answer (the Warden's line shows to Wardens), sets `brannoc_asked` and points to Odette. The unique Door-Ward shield is a keepsake `brannocs_door_ward` beside a rolled rare; reward `xp_pct: 0.6`, 300 gold. `m4_11_odette_on_the_step` is unchanged (it asks for `first_term_done` and level 24; Odette gives it).

### m4.11 Odette on the Step

The Act II cliffhanger and the chapter flag.

```yaml
- id: m4.11.odette_on_the_step
  kind: main
  giver: auto(quest_state(m4.10.sir_brannoc, done))
  stages:
    - id: home
      on_enter: [spawn(grp.odette_on_step, area.hearthmere.odettes_shop_step, personal)]
      objectives: [Talk npc.odette_on_step]
      on_complete:
        [
          set_flag(chapter_2),
          set_flag(f.odette_confessed),
          unlock_waystone(ws.hobs_halt),
          mark_map(ow:-1:-2),
          play_cue(cue.act2_world_change),
        ]
  rewards: { xp: 0.05L, glint: 100 }
  dialogue: d.m4.11
```

```text
d.m4.11 (Odette, on her shop step, her hands in her lap; her outline fading at the edges like a drawing left in the sun)
  start   ODETTE     Sit down. No, here. Look at my hands. Go on.
    c1 "Odette, you're fading." → fading
  fading  ODETTE     I am. I've been fading a long time. Slower than this. I'm Erased, love. I was Ysolde's apothecary.
                     I was there. In Brinewick, in Lowmere, in all of it.
    c1 "Then how are you here?" → how
    c2 "You knew. All this time." → knew
  knew    ODETTE     All this time.
          → how
  how     ODETTE     Somebody drew me back so I could keep an eye on her. Somebody kind. (She stops.) I promised not to
                     say who. I keep my promises. I'm not Sepia, but I keep them.
    c1 "Why are you fading now?" → now
  now     ODETTE     It's the Spills. Every Spill that stays open pulls a little of me down. (She laughs, shakily.) Close
                     them, would you? I'd like to see how this ends.
```

**Act II world change** (`cue.act2_world_change`, then shared state): Odette's outline becomes a **server clock**
([events.md](events.md#odettes-clock)): her fading tracks the number of open Spills on the server, shared by everyone.
Spills now open in every ring. Ring 2 opens (Deepfir first). Spec ch2 unlocks are live: crafting tier 1, sockets and
Inlays, the Exhibition, PK modes from 20.
