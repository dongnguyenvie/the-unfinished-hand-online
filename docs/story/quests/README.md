# Quests: format and index

The quests, dialogue drafts and repeatable content of [the saga](../saga.md), written so that P16 and later content
phases (docs/specs/mmo.md §19) can turn each block into `content/quests/*.json`, `content/dialogue/*.json` and
`text/en.json` without inventing anything. Each block is a draft: ids, objectives, conditions and actions use only the
closed sets of mmo.md §12; numbers are first guesses that the content validator and play tests will move.

## Files

| File                                                     | What                                                                                 | Levels |
| -------------------------------------------------------- | ------------------------------------------------------------------------------------ | ------ |
| [main-act-1.md](main-act-1.md)                           | Main quest, Terms 1–2 (spec ch1), with the sorting quest                              | 1–10   |
| [main-act-2.md](main-act-2.md)                           | Main quest, Terms 3–4 (spec ch2)                                                     | 10–25  |
| [main-act-3.md](main-act-3.md)                           | Main quest, Terms 5–6 (spec ch3)                                                     | 25–45  |
| [main-act-4.md](main-act-4.md)                           | Main quest, Term 7, Term 8 (the Gutter, the capstone) and Graduation (spec ch4–5)    | 45–70  |
| [dog-ears.md](dog-ears.md)                               | The Dog-Ears arc and the Master's Piece (spec ch5 to the cap)                        | 70–99  |
| [class-threads.md](class-threads.md)                     | Class chapters: Warden, Emberwright, Strider (Cyborg later)                          | 10–99  |
| [npc-chains.md](npc-chains.md)                           | NPC chains: Odette, Linnet and Isel, Corvin, Pell, the under-figure, the Empty Bunk, the Copy Room | 1–70 |
| [side-and-exploration.md](side-and-exploration.md)       | Side quests per region, exploration, puzzles, escorts, bounty templates, treasure maps | 1–99 |
| [dungeons-and-raids.md](dungeons-and-raids.md)           | Dungeons, raids, Sealed Studies (lairs), Folio Keys and Spills                       | 10–99+ |
| [grind.md](grind.md)                                     | Dailies, weeklies, random-target chains, xp hours, training rooms, attendance        | 10–99+ |
| [events.md](events.md)                                   | Scheduled events, Gilt (golden) monsters and invasions, world bosses, the calendar   | 15–99+ |
| [pk-and-war.md](pk-and-war.md)                           | The Triptych, the Hanging, Rub-Out, Challenges, cargo runs, penance                  | 20–99+ |

## Ids

| Thing          | Pattern                                    | Example                              |
| -------------- | ------------------------------------------ | ------------------------------------ |
| Main quest     | `m<term>.<nn>.<slug>`                       | `m1.03.pells_page`                   |
| Graduation     | `mg.<nn>.<slug>`                            | `mg.02.the_one_under_you`            |
| Dog-Ears       | `md<part>.<nn>.<slug>`                      | `md4.06.the_masters_piece`           |
| Class chapter  | `c.<class>.<n>.<slug>`                      | `c.warden.2.sir_brannoc`             |
| NPC chain      | `n.<chain>.<nn>.<slug>`                     | `n.odette.03.fixative`               |
| Side quest     | `s.<zone slug>.<slug>`                      | `s.kitefield.lost_kite`              |
| Exploration    | `x.<slug>`                                  | `x.long_walk`                        |
| Daily / weekly | `r.d.<slug>` / `r.w.<slug>`                 | `r.d.errand_roll`                    |
| Event          | `e.<slug>` (EventDef and its quest)         | `e.unfinished_gallery`               |
| PK             | `p.<slug>`                                  | `p.the_wash`                         |
| Flag           | `f.<slug>`; chapter flags as spec `chapter_n` | `f.met_corvin`, `chapter_1`        |
| NPC            | `npc.<slug>`                                | `npc.grisaille`                      |
| Area           | `area.<zone slug>.<slug>`                   | `area.hearthmere.swept_step`         |
| Monster group  | `grp.<slug>`                                | `grp.cellar_blots`                   |
| Item           | `it.<slug>`, materials `mat.<slug>`         | `it.field_term_map`, `mat.soot`      |

Zone slugs follow the [zone table](../saga.md#zone-table): `hearthmere`, `lea`, `kitefield`, `verge`, `pressing`,
`shallows`, `withy`, `strand`, `tidestones`, `firstsnow`, `hush`, `coldframe`, `winter_studio`, `rimeholt`, `rooting`,
`lantern`, `thaw`, `tollbridge`, `amber`, `leafmould`, `overdraw`, `kilnside`, `ashfall`, `cinder_wall`, `clinker`,
`queens_road`, `old_court`, `umber_orchards`, `redfield`, `muster`, `sanguine_keep`, `washes`, `studies`, `hatchwood`,
`scree`, `hands_stair`, `margin`, and the Dog-Ears `stubble`, `rick`, `gleaning`, `briar`, `hips`, `stillgarden`,
`gills`, `ring_hollow`, `spores`, `paperbark`, `last_fold`, `whitewood`.

## Text keys

The server holds the graph, the client holds the words (spec §12.2). Every dialogue node has the key
`q.<dialogue id>.<node>`, every choice `q.<dialogue id>.<node>.c<n>`, and every quest has `q.<quest id>.title`,
`q.<quest id>.log` (the journal line) and `q.<quest id>.s.<stage>` (the objective tracker line). The drafts below
give the English for each key; the key is implied by its place in the block.

## The block format

A YAML shorthand that maps field by field to `QuestDef` (spec §12.1). Short forms:

- `giver: npc.bram` means `Npc(npc.bram)`; `giver: auto(<condition>)`, `board(warden)`, `area(<id>)`,
  `item(<id>)`, `event(<id>)` as in the spec.
- Objectives are written `Kind target ×count @area` with `!` for `show_on_map: true`. `Kill grp.cellar_blots ×6
@area.hearthmere.orchard !` is `{kind: Kill, target: grp.cellar_blots, count: 6, area: …, show_on_map: true}`.
- `mode` defaults to `All`; `next` defaults to the following stage, and the last stage to `Done`.
- Conditions are written as spec calls: `level_ge(5) & quest_state(m1.02, done)`; `|` is `Any`, `!` is `Not`.
- `xp` is written in **L**: a fraction of `xp_to_next` at the quest's level (`0.25L` is a quarter of a level). The
  content generator turns it into a fixed number from `xp_scale.json`. Glint is a fixed number.

```yaml
- id: m1.02.swept_step
  kind: main
  giver: npc.grisaille
  requires: quest_state(m1.01.wet_ink, done)
  repeat: Once
  group: Solo
  stages:
    - id: walk
      objectives: [Reach area.hearthmere.swept_step !]
      on_complete: [play_cue(cue.swept_step_reveal)]
    - id: notice
      objectives: [Interact obj.swept_step, Talk npc.grisaille]
      mode: InOrder
  rewards: { xp: 0.15L, glint: 20, items: [it.chalk_stub] }
  dialogue: d.m1.02
```

Dialogue drafts are written as nodes with their speaker and English; choices are `→ goto`, with `[if …]` for
`show_if` and `{…}` for actions:

```text
d.m1.02 (Grisaille, at the swept step)
  start   GRISAILLE  Somebody keeps that swept. Nobody in Hearthmere will admit to it.
    c1 "Who?" → who
    c2 "Why does it matter?" → matter
  who     GRISAILLE  If I knew I'd have stopped asking. Your first lesson: notice things. {set_flag(f.swept_step)}
```

## Reward budget

The shared frame of [premises.md](../premises.md#progression-and-economy-the-shared-frame) and spec §13.1–13.2: training spots and repeatables
give most xp; **the main chain of a term gives about a third of the term's levels**. So, for a term from level a to b,
the term's main quests sum to about `(b − a) / 3` L, spread with small quests at 0.05–0.2 L and the term boss at
0.5–1.0 L. The validator's per-quest cap (spec §12.7, `xp ≤ k × xp_to_next`) is proposed at **k = 1.0**, with the
capstone and the Master's Piece as the only quests at the cap.

| Content                    | Typical xp per completion | Note                                                          |
| -------------------------- | ------------------------- | ------------------------------------------------------------- |
| Main quest                 | 0.05–0.4 L                | Term bosses 0.5–1.0 L                                         |
| Side quest                 | 0.05–0.15 L               | About 30 % of a term's side content is optional and skippable |
| NPC or class chain step    | 0.1–0.3 L                 | Plus a title, cosmetic or unique at the end                   |
| Bounty                     | 0.05–0.1 L                | Bram's board, five per day at full value                      |
| Daily                      | 0.1–0.3 L                 | See [grind.md](grind.md) for the daily total cap              |
| Scheduled event            | 0.3–1.0 L                 | By score tier; one reward per event per day                   |

Rewards also carry glint, items (rarity named, rolled at the band's item level), materials and Studio rep. Quest
rewards are bound (spec §13.3). Items named "rolled" are personal loot rolls at the quest's band.

## Who sees what

Everything that changes a shared place (Hearthmere's plaza, the Atelier, Brinewick) is a **personal phase**: a
`spawn(…, personal)` or a story instance, never a change to the shared town (the saga's rule: the hub is never taken
away). Story bosses in the open world are `personal` or `party` spawns (spec §12.4); dungeon bosses are in their
instance.
