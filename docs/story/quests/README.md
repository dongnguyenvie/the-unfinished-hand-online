# Quests: format and index

The quests, dialogue drafts and repeatable content of [the saga](../saga.md), written so that P16 and later content
phases (docs/specs/mmo.md §19) can turn each block into `content/quests/*.json`, `content/dialogue/*.json` and
`text/en.json` without inventing anything. Each block is a draft: ids, objectives, conditions and actions use only the
closed sets of mmo.md §12; numbers are first guesses that the content validator and play tests will move.

## Files

| File                                               | What                                                                                               | Levels |
| -------------------------------------------------- | -------------------------------------------------------------------------------------------------- | ------ |
| [main-act-1.md](main-act-1.md)                     | Main quest, Terms 1–2 (spec ch1), with the sorting quest                                           | 1–10   |
| [main-act-2.md](main-act-2.md)                     | Main quest, Terms 3–4 (spec ch2)                                                                   | 10–25  |
| [main-act-3.md](main-act-3.md)                     | Main quest, Terms 5–6 (spec ch3)                                                                   | 25–45  |
| [main-act-4.md](main-act-4.md)                     | Main quest, Term 7, Term 8 (the Gutter, the capstone) and Graduation (spec ch4–5)                  | 45–70  |
| [dog-ears.md](dog-ears.md)                         | The Dog-Ears arc and the Master's Piece (spec ch5 to the cap)                                      | 70–99  |
| [class-threads.md](class-threads.md)               | Class chapters: Warden, Emberwright, Strider (Cyborg later)                                        | 10–99  |
| [npc-chains.md](npc-chains.md)                     | NPC chains: Odette, Linnet and Isel, Corvin, Pell, the under-figure, the Empty Bunk, the Copy Room | 1–70   |
| [side-and-exploration.md](side-and-exploration.md) | Side quests per region, exploration, puzzles, escorts, bounty templates, treasure maps             | 1–99   |
| [dungeons-and-raids.md](dungeons-and-raids.md)     | Dungeons, raids, Sealed Studies (lairs), Folio Keys and Spills                                     | 10–99+ |
| [grind.md](grind.md)                               | Dailies, weeklies, random-target chains, xp hours, training rooms, attendance                      | 10–99+ |
| [events.md](events.md)                             | Scheduled events, Gilt (golden) monsters and invasions, world bosses, the calendar                 | 15–99+ |
| [pk-and-war.md](pk-and-war.md)                     | The Triptych, the Hanging, Rub-Out, Challenges, cargo runs, penance                                | 20–99+ |

## Ids

| Thing          | Pattern                                       | Example                         |
| -------------- | --------------------------------------------- | ------------------------------- |
| Main quest     | `m<term>.<nn>.<slug>`                         | `m1.03.pells_page`              |
| Graduation     | `mg.<nn>.<slug>`                              | `mg.02.the_one_under_you`       |
| Dog-Ears       | `md<part>.<nn>.<slug>`                        | `md4.06.the_masters_piece`      |
| Class chapter  | `c.<class>.<n>.<slug>`                        | `c.warden.2.sir_brannoc`        |
| NPC chain      | `n.<chain>.<nn>.<slug>`                       | `n.odette.03.fixative`          |
| Side quest     | `s.<zone slug>.<slug>`                        | `s.kitefield.lost_kite`         |
| Exploration    | `x.<slug>`                                    | `x.long_walk`                   |
| Daily / weekly | `r.d.<slug>` / `r.w.<slug>`                   | `r.d.errand_roll`               |
| Event          | `e.<slug>` (EventDef and its quest)           | `e.unfinished_gallery`          |
| PK             | `p.<slug>`                                    | `p.the_wash`                    |
| Flag           | `f.<slug>`; chapter flags as spec `chapter_n` | `f.met_corvin`, `chapter_1`     |
| NPC            | `npc.<slug>`                                  | `npc.grisaille`                 |
| Area           | `area.<zone slug>.<slug>`                     | `area.hearthmere.swept_step`    |
| Monster group  | `grp.<slug>`                                  | `grp.cellar_blots`              |
| Item           | `it.<slug>`, materials `mat.<slug>`           | `it.field_term_map`, `mat.soot` |

Zone slugs follow the [zone table](../saga.md#zone-table): `hearthmere`, `lea`, `kitefield`, `verge`, `pressing`,
`shallows`, `withy`, `strand`, `tidestones`, `firstsnow`, `hush`, `coldframe`, `winter_studio`, `rimeholt`, `rooting`,
`lantern`, `thaw`, `tollbridge`, `amber`, `leafmould`, `overdraw`, `kilnside`, `ashfall`, `cinder_wall`, `clinker`,
`queens_road`, `old_court`, `umber_orchards`, `redfield`, `muster`, `sanguine_keep`, `washes`, `studies`, `hatchwood`,
`scree`, `hands_stair`, `margin`, and the Dog-Ears `stubble`, `rick`, `gleaning`, `briar`, `hips`, `stillgarden`,
`gills`, `ring_hollow`, `spores`, `paperbark`, `last_fold`, `whitewood`.

## Text keys

The server holds the graph, the client holds the words (spec §12.2). The drafts give the English for each key; the
key is implied by its place in the block. In P1 they become (see [mapping](#mapping-to-content-p1)):
`quest.<id>.title` and `quest.<id>.summary` for a quest (derived, must exist), `event.<id>.name`, `npc.<id>.name`,
`area.<id>.name` and so on for other rows, and `dlg.<npc>.<line>` for every dialogue node and choice (named
explicitly). The objective tracker line is not a P1 key yet (gap Q9 below); the client builds it from the objective.

## The block format

A YAML shorthand that maps field by field to `QuestDef` (spec §12.1). Short forms:

- `giver: npc.bram` means `Npc(npc.bram)`; `giver: auto(<condition>)`, `board(warden)`, `area(<id>)`,
  `item(<id>)`, `event(<id>)` as in the spec.
- Objectives are written `Kind target ×count @area` with `!` for `show_on_map: true`. `Kill grp.cellar_blots ×6
@area.hearthmere.orchard !` is `{kind: Kill, target: grp.cellar_blots, count: 6, area: …, show_on_map: true}`.
- `mode` defaults to `All`; `next` defaults to the following stage, and the last stage to `Done`.
- Conditions are written as spec calls: `level_ge(5) & quest_state(m1.02, done)`; `|` is `Any`, `!` is `Not`.
- `xp` is written in **L**: a fraction of `xp_to_next` at the quest's level (`0.25L` is a quarter of a level). The
  content generator turns it into a fixed number from `progression.json` (or keeps it as `xp_pct`). Glint is a fixed number.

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
0.5–1.0 L. The validator's per-quest cap (spec §12.7, `xp ≤ k × xp_to_next`) is proposed at **k = 1.0 for main and raid
quests, 0.3 for weeklies and events, 0.1 for dailies and bounties** (below), with the capstone and the Master's Piece as the only quests at 1.0.

| Content                 | Typical xp per completion | Note                                                               |
| ----------------------- | ------------------------- | ------------------------------------------------------------------ |
| Main quest              | 0.05–0.4 L                | Term bosses 0.5–1.0 L                                              |
| Side quest              | 0.05–0.15 L               | About 30 % of a term's side content is optional and skippable      |
| NPC or class chain step | 0.1–0.3 L                 | Plus a title, cosmetic or unique at the end                        |
| Bounty                  | 0.04–0.1 L                | Bram's board, three slots a day ([grind.md](grind.md#brams-board)) |
| Daily                   | 0.03–0.3 L                | Repeatable xp per day falls with the band ([grind.md](grind.md))   |
| Scheduled event         | 0.05–0.3 L                | By score tier; inside the band's daily sum ([events.md](events.md)) |

Rewards also carry glint, items (rarity named, rolled at the band's item level), materials and Studio rep. Quest
rewards are bound (spec §13.3). Items named "rolled" are personal loot rolls at the quest's band.

## Who sees what

Everything that changes a shared place (Hearthmere's plaza, the Atelier, Brinewick) is a **personal phase**: a
`spawn(…, personal)` or a story instance, never a change to the shared town (the saga's rule: the hub is never taken
away). Story bosses in the open world are `personal` or `party` spawns (spec §12.4); dungeon bosses are in their
instance.

## Mapping to content (P1)

The drafts predate P1's format (`content/README.md`, schema `apps/rust-api/crates/sim/content/src`). They map onto it
mechanically; nothing below needs a design decision except the gaps at the end.

| Draft                                                                                                                              | P1                                                                                                                                                                                                                                                                                                                                                                               |
| ---------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `m1.02.swept_step`, `npc.grisaille`, `area.hearthmere.swept_step`, `grp.cellar_blots`, `it.chalk_stub`, `mat.soot`, `f.met_corvin` | Ids are `[A-Za-z][A-Za-z0-9_]*`, no dots: drop the type prefix (`npc.`, `area.`, `grp.`, `it.`, `mat.`, `f.`) and turn dots into underscores: `m1_02_swept_step`, `grisaille`, `hearthmere_swept_step`, `cellar_blots` (a spawn group), `chalk_stub` (`{"base"}` or `{"unique"}`), `soot` (`{"material"}`), `met_corvin`. Ids are unique per table, so the prefix is not needed. |
| `kind: main`, `giver: npc.bram`, `board(warden)`                                                                                   | the same names in snake_case: `"kind": "main"`, `{"npc": "bram"}`, `{"board": "warden_board"}` (a site kind)                                                                                                                                                                                                                                                                     |
| `repeat: Once`, `group: Solo`, `mode: InOrder`                                                                                     | `"once"`, `"solo"`, `"in_order"` (closed sets are snake_case)                                                                                                                                                                                                                                                                                                                    |
| `level`                                                                                                                            | every quest needs a `level` (the band's level); the drafts give it in the term header or table                                                                                                                                                                                                                                                                                   |
| `Kill grp.x ×6 @area !`                                                                                                            | `{"kind": {"kill": {"monster": "x"}}, "count": 6, "area": "…", "show_on_map": true}`; a family is `{"tag": …}`, a rank `{"rank": "elite"}`                                                                                                                                                                                                                                       |
| `Interact obj.swept_step`                                                                                                          | `{"interact": {"object": "stone", "site": …}}`: `object` is a P1 `ObjectKind` (lever, rune, altar, door, plate, mirror, lamp, stone, dig, chest, banner, board); the draft's object name becomes the `area` it stands in. Objects with no fitting kind are gap Q3.                                                                                                               |
| `Talk npc.x`, `Reach area !`, `Deliver it.x → npc.y`                                                                               | `{"talk": "x"}`; `"reach"` + `area`; `{"deliver": {…}}` as the schema names it                                                                                                                                                                                                                                                                                                   |
| `rewards: { xp: 0.15L, glint: 20, items: [...] }`                                                                                  | a list: `[{"xp": N}, {"gold": 20}, {"item": {...}}]`. **L → N** is `round(L · xp_to_next(level))` from `progression.json` at the quest's `level`; or keep L as `{"xp_pct": 0.15}`. Glint is P1's `gold`.                                                                                                                                                                         |
| "rolled rare", `rolled(rare, weapon)`                                                                                              | `{"roll": {"rarity": "rare", "slot": "weapon"}}`                                                                                                                                                                                                                                                                                                                                 |
| `title t.x`, `rep(sepia, 50)`, `boon(x)`                                                                                           | `{"title": "x"}`, `{"faction_rep": {...}}`, `{"boon": "x"}`                                                                                                                                                                                                                                                                                                                      |
| A ticket or key (`Gallery Pass`, `Sitting Slip`, Folio Key)                                                                        | a **material** (P1 keeps tickets as materials, like `critique_notice` and `torn_folio`; an item `base` needs a gear slot): `requires: {"all": [..., {"item_count_ge": {"item": {"material": "gallery_pass_iii"}, "count": 1}}]}` and the first stage's `on_enter: [{"take_item": ...}]`                                                                                                                                                                                                                         |
| Studio-branched quests ("three versions", e.g. `m7.10.red_chalk`)                                                                  | three rows `m7_10_red_chalk_sepia` / `_graphite` / `_chalk`, each with `requires … {"house_is": "sepia"}`; the next quest requires any of the three (`any` of `quest_state`)                                                                                                                                                                                                     |
| `by_choice` stages                                                                                                                 | `next: {"by_choice": [{"choice": "spare", "stage": "…"}]}`, the dialogue choice runs `{"choose": {"quest": "…", "choice": 0}}` (`choice` is the branch's index, a u8; the draft's name is a comment)                                                                                                                                                                                                                                                                       |
| Conditional dialogue lines `[if …]` at the start                                                                                   | dialogue `entries: [{"if": cond, "node": "…"}]`, the unconditional entry last                                                                                                                                                                                                                                                                                                    |
| Choices with rewards `{give_item …}`                                                                                               | the choice's `actions`, with a `show_if` the server can check (the compiler requires it: usually `not flag` of a flag the same actions set)                                                                                                                                                                                                                                      |
| `play_cue(cue.x)`, `spawn(grp.x, personal)`                                                                                        | `{"play_cue": "x"}`, `{"spawn": {"group": "x", "at": {...}, "visibility": "personal"}}`                                                                                                                                                                                                                                                                                          |
| Event blocks (`e.*`)                                                                                                               | an `EventDef` row in `events.json` plus its quest (`kind: event`, `giver: {"event": …}`), one per grade or ring (P1 has one zone per event); examples in [events.md](events.md)                                                                                                                                                                                                  |
| Daily and weekly pools                                                                                                             | `daily_pools.json` rows (`pick`, `period`), the quests `kind: daily` with `repeat: "daily"`                                                                                                                                                                                                                                                                                      |
| Bounty templates (Cull, Gather, Elder, Scout, Delve)                                                                               | `bounties.json` as is; Fetch, Ask, Find, Pay and Courier are gap Q4 ([grind.md](grind.md#8-format-gaps-p1--p15p23))                                                                                                                                                                                                                                                              |

Every flag, cue, title, chapter, spawn group, area and NPC a quest names also needs its row (`flags.json`, `cues.json`,
`titles.json`, …) and its `name` text key; the compiler names each missing one.

**Per-quest xp cap.** P1's `quest_xp_k` is one number, 0.6. Term bosses at 0.5–1.0 L, the Gutter (1.0 L) and the
Master's Piece need **1.0**, but raising the single `k` to 1.0 would also let any daily pay a whole level, and the
daily cap (G4) does not exist yet. So the proposal is **a cap per kind**: `quest_xp_k` stays the default and
`progression.json` gains `quest_xp_k_by_kind` (`main`, `raid`, `coop` story runs: 1.0; `weekly` and `event`: 0.3;
`daily` and `bounty`: 0.1). P1's sample `critique_week` (0.5) then drops to 0.3. Until then, split the big rewards (0.6 L of xp plus a `{"boon": "studied"}` rested-xp boon).

### One block converted

The draft:

```yaml
- id: m1.02.swept_step
  kind: main
  giver: npc.grisaille
  requires: quest_state(m1.01.wet_ink, done)
  stages:
    - id: walk
      objectives: [Reach area.hearthmere.swept_step !]
      on_complete: [play_cue(cue.swept_step_reveal)]
    - id: notice
      objectives: [Interact obj.swept_step, Talk npc.grisaille]
      mode: InOrder
  rewards: { xp: 0.15L, glint: 20, items: [it.chalk_stub] }
```

In `content/quests/main.json` (level 2: `xp_to_next(2) = round(36 · 2^1.55) = 105`, so 0.15 L = 16):

```json
{
  "id": "m1_02_swept_step",
  "kind": "main",
  "level": 2,
  "chapter": "first_term",
  "giver": { "npc": "grisaille" },
  "requires": { "quest_state": { "quest": "m1_01_wet_ink", "state": "done" } },
  "stages": [
    {
      "id": "walk",
      "objectives": [{ "kind": "reach", "area": "hearthmere_swept_step", "show_on_map": true }],
      "on_complete": [{ "play_cue": "swept_step_reveal" }],
      "next": { "stage": "notice" }
    },
    {
      "id": "notice",
      "mode": "in_order",
      "objectives": [
        { "kind": { "interact": { "object": "stone" } }, "area": "hearthmere_swept_step" },
        { "kind": { "talk": "grisaille" } }
      ],
      "next": "done"
    }
  ],
  "rewards": [{ "xp": 16 }, { "gold": 20 }, { "item": { "base": "chalk_stub" } }]
}
```

with `quest.m1_02_swept_step.title` and `.summary` in `text/en.json`.

### Gaps

**P15 closed Q3** (object kinds `book`, `bell`, `easel`, `painting`, `rope`, `bed`, `grave`). An escort's alone time
is data (`escort.alone_s`, 60 s by default; the story's escorts use 30).

Gaps P1 cannot express yet, with the workaround used in the drafts. Grind gaps G1–G8 are in
[grind.md](grind.md#8-format-gaps-p1--p15p23), event gaps E1–E8 in [events.md](events.md#6-format-gaps-p1--p23p24).

| #   | Gap                                                                         | Workaround                                                           |
| --- | --------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| Q1  | Per-quest xp cap 0.6 L (`quest_xp_k`) below the term bosses                 | a cap per kind (above); until then split the reward                  |
| Q2  | Story instances (a dungeon copy for one party, the Gutter's phases)         | a `teleport` into the dungeon and `clear_dungeon`; phases as stages  |
| Q3  | Object kinds the story needs: book, bell, easel, painting, rope, bed, grave | the nearest kind (`stone`, `lamp`, `chest`, `board`) at a named area |
| Q4  | Bounty templates fetch, ask, find, pay, courier                             | hand-written `daily` quests in a pool                                |
| Q5  | An hp floor in a duel (Linnet on the stair, 1 %) and phase-aware boss AI    | a coded boss behaviour; the quest only signals                       |
| Q6  | A carrier who counts as hostile to every combat-mode player (cargo)         | P1 `carry` already drops the cargo on death for anyone; the hostility is W2 |
| Q7  | Realm memory beyond a flag (the Long Wall's names, the Register's ink)      | `success_flag` and `memory: true`                                    |
| Q8  | Personal cosmetics as rewards (emotes, dyes, mount ribbons)                 | an `item` base of a cosmetic slot                                    |
| Q9  | Objective tracker text per stage                                            | the client derives it from the objective; a `stage.<id>` key later   |
