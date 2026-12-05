# Game content

Everything the MMO-lite authors without code: classes, skills, items, monsters, the world's zones and NPCs, quests,
dialogue, world events, bounties, puzzles and daily pools ([mmo.md](../docs/specs/mmo.md) M4, §12). The JSON here is
the source. `pnpm generate:content` (part of `pnpm generate`) and `pnpm check` compile it with `rb_bin_content_gen`:

| Output                                       | What                                                                                      |
| -------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `content/gen/content.bin`                    | every table, for the sim, the zone server and (later) the client                          |
| `content/gen/text/<lang>.json`               | a client text bundle per language (`en`, `vi`), keys sorted                               |
| `packages/contract/src/gen/content-story.ts` | The quest, dialogue, NPC, area, puzzle and skill tree rows the MMO panels read (no prose) |
| `packages/contract/src/gen/content-ids.ts`   | `CONTENT_HASH`, and per table `<TABLE>_KEYS`, a key type and a key → id map               |

All three are gitignored and written only when their bytes change. A broken reference, a missing text key, an
unreachable stage and the other checks below fail `pnpm check` with one `check-content:` line per problem.

The Rust types in `apps/rust-api/crates/sim/content/src` are the schema: every struct denies unknown fields, so the
compiler names a typo where it is written. This file is the summary. The sample rows are a vertical slice: one class
(the Warden) and the first chapter, with at least one quest of every kind. Their numbers and names are ported from
[procedural-rpg](https://github.com/kevintngo/procedural-rpg) (MIT, [notices](../THIRD_PARTY_NOTICES.md)).

## Files

- A table `<name>` is `content/<name>.json`, every `content/<name>/*.json` in file name order, or both. Each file is a
  JSON array of rows. A table with no file is empty. Quests live in `quests/<kind>.json`, dialogue in
  `dialogue/<npc>.json`.
- Fifteen files are one object (or list) each, not rows, and must exist: `clusters.json`, `item_rules.json`,
  `monster_rules.json`, `progression.json`, `board.json`, `vendors.json`, `xp_scale.json`, `spot_rules.json`,
  `rifts.json`, `nemesis.json`, `ink_flood.json`, `golden_hour.json`, `pvp.json`, `scraper_rules.json`, `register.json`.
- `text/<lang>.json` is a flat map of text key to prose, for each language: `en` (the source) and `vi`.
  [Languages](#languages) has the rules.
- `wanderers/` holds the pools of the wanderers service (`rb_bin_wanderers`, [mmo.md §11.7](../docs/specs/mmo.md)):
  `names.json` (`{"names": [...]}`, names the character API accepts, no real famous people) and one file per language
  (`vi.json`, `en.json`) with the line kinds `say`, `world`, `greet`, `reply`, `decline` and `bye`. The lines are
  player chat, not game text: casual, Vietnamese without diacritics, with typos and slang, at most 200 characters,
  at least 150 Vietnamese lines. They are not in `text/` and never reach the web client; the compiler checks them and
  writes `gen/wanderers.json`.
- `scrapers/` is the same for the hostile faction ([mmo.md §11.9](../docs/specs/mmo.md)), with its own line kinds; it
  becomes `gen/scrapers.json`. Names follow the character rules: ASCII letters, 3 to 16.
- File and folder names are snake_case (`ls-lint`); files are Prettier-formatted (`pnpm format`).

## Ids, keys and text

- Every row has an `id`: a key matching `[A-Za-z][A-Za-z0-9_]*`, unique in its table. Content ids are snake_case;
  stat and parameter ids keep the reference's camelCase (`lifePct`). Rows point at each other by key, in any order and
  across files.
- In `content.bin` a reference is a dense id: the row's index in the table, in file order. **Ids change when rows
  move**: saves and the journal keep keys (mmo.md M5), the sim keeps ids, and both sides must load the same
  `CONTENT_HASH`.
- Stage ids (inside a quest) and node ids (inside a dialogue) are local to their row.
- No prose goes in the tables. Each row's names come from derived keys `<kind>.<id>.<field>`, which must exist:

  | Table                                                                                                                              | Keys                                                                 |
  | ---------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------- |
  | `class`                                                                                                                            | `name`, `tagline`, `about`, `resource`                               |
  | `skill`                                                                                                                            | `name`, `desc`, `enhance`, `upgrade.0.name` / `.desc`, `upgrade.1.*` |
  | `passive`, `key_passive`, `status`, `boon`, `aspect`, `material`, `gem`, `elite_affix`                                             | `name`, `desc`                                                       |
  | `stat`, `item_base`, `recipe`, `monster`, `tag`, `look`, `site_kind`, `zone`, `area`, `npc`, `chapter`, `title`, `event`, `puzzle` | `name`                                                               |
  | `affix`                                                                                                                            | `text`, `adj`                                                        |
  | `unique`                                                                                                                           | `name`, `flavor`, `power`                                            |
  | `house`                                                                                                                            | `name`, `motto`                                                      |
  | `mastery_board`, `mastery_node`, `spot`                                                                                            | `name`                                                               |
  | `quest`                                                                                                                            | `title`, `summary`                                                   |
  | `bounty`                                                                                                                           | `title`, `track` (slots `{n}`, `{name}`, `{place}`)                  |
  | `item_set`                                                                                                                         | `name`, and `bonus.<n>` per bonus                                    |
  | `world_tier`, `key_affix`                                                                                                          | `name`, `desc`                                                       |
  | `boss`                                                                                                                             | `name`, and `warn` for a world boss                                  |
  | `season`                                                                                                                           | `name`, `theme`, and `goal.<goal>` per journey goal                  |

  Also `cluster.<c>.name`, `tier.<n>.name` per item tier, `rare.first.<n>` and `rare.<slot>.<n>` (rare item names),
  `nemesis.first.<n>` and `nemesis.second.<n>` (the two halves of a nemesis's name, `nemesis.json` `names_first` and
  `names_second` of each).
  A quest may also have `hint.<stage>` per stage (optional, `quest.<quest>.hint.<stage>`): one or two sentences under
  the stage's objective lines in the tracker and the journal, saying where to go and how (which monster drops it,
  which way from town, which key). Chapter 1 has one for every stage.
  Dialogue names its text keys explicitly (`dlg.<npc>.<line>`). A `TextId` is the key's index in the sorted bundle.

## Languages

**Every new key needs an `en` line; add the `vi` line in the same change** (mmo.md §18.4).

- `text/en.json` holds every key. A derived or dialogue key it lacks is an error.
- `text/vi.json` translates the same keys. A key it lacks falls back to English in `gen/text/vi.json`; the compiler
  prints how many (`check-content: warning: …`) and succeeds. So every bundle has the same keys, and a `TextId` holds
  in all of them.
- Errors in a translation: a key `en.json` does not have, an empty line, and `{slots}` other than the English line's.
  The order of the slots is free. A file in `text/` for no language in `LANGS` (`bins/content_gen/src/text.rs`) is an
  error too.
- Follow the [Vietnamese glossary](../docs/i18n-glossary.md): which proper names stay as designed, the one word for
  each game term (Choáng for Stun, Sơ Hở for Vulnerable, lá chắn for barrier), the voice and the spelling. Add a new
  term there in the same change.
- `affix.*.adj` and `rare.*` are parts of item names. The client that joins them takes their order from the language.

## How values are written

- Closed sets are snake_case strings: `"physical"`, `"elite"`, `"in_order"`.
- A tagged choice is a one-key object, `{"<case>": value}`, or a plain string when the case has no value:
  `{"kill": {"monster": "sproutling"}}`, `{"level_ge": 5}`, `"reach"`, `"always"`, `"done"`.
- `self` means the caster (`"to": "self"`, `"targeting": "self"`).
- A status's `cc` is `"stop"` (cannot act), `"slow"` or `"taunt"` (a monster attacks the status's source; only
  `taunted` carries it, and the sim applies it from the `taunt` skill param, to monsters only).
- A number that scales (`Num`) is a plain number, or `{"x": m, "add": a, "min": lo, "max": hi, "round": true}`
  (`m·x + a`, `x` the roll or the status potency), or `{"stacks": m}`.
- `params` is a map of parameter key (from `params.json`) to number.
- An optional field may be left out; a list defaults to empty, `requires` to `"always"`, `count` to 1.

## Tables

| Group      | Tables                                                                                                                                                                                                 |
| ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Combat     | `stats`, `params`, `classes`, `skills`, `passives`, `key_passives`, `branches`, `statuses`, `boons`, `clusters`, `pvp`                                                                                 |
| Items      | `item_bases`, `affixes`, `aspects`, `uniques`, `item_sets`, `materials`, `item_rules` (rarities with affix and socket ranges, tiers, rare names, `crafting`)                                           |
| Monsters   | `monsters`, `tags`, `elite_affixes`, `monster_rules` (rank and difficulty scaling, per-level growth), `looks`                                                                                          |
| World      | `site_kinds`, `zones`, `areas`, `spots`, `spot_rules`, `npcs`, `spawn_groups`, `paths`, `houses`, `chapters`, `flags`, `counters`, `titles`, `notebooks`, `cues`, `progression`, `xp_scale`, `vendors` |
| Story      | `quests`, `dialogue`                                                                                                                                                                                   |
| Repeatable | `events`, `bounties`, `board`, `puzzles`, `daily_pools`                                                                                                                                                |
| Endgame    | `mastery_boards`, `mastery_nodes`, `tiers`, `keys`, `bosses`, `rifts`, `nemesis`, `ink_flood`, `golden_hour`, `scraper_rules`                                                                          |

A `stat` effect and a trigger may name a `when`: `resource_high`, `resource_low`, `healthy`, `injured`, `barrier`,
`pets_gone`, `beside_beast` (within 4 m of the great beast) or `resource_full` (format 33: the resource at its max, which a fill with `overflow` holds while it overflows).
`element { skill, element }` (format 33) makes a skill deal another element: its hits, marks and element tag.

### Class branches

`branches.json` (format 41, [the design](../docs/content/class-branches.md)) gives a class three branches. A class without
rows there works without any of this; every class but the Cyborg has them.

```json
{
  "id": "cinder",
  "class": "warden",
  "basic": "cinderstroke",
  "first": "pyreline",
  "resource_rules": [{ "on_hurt": { "per_pct": 0.6 } }]
}
```

- `basic`: the branch's basic attack, free with the main branch; a skill of the branch or of the trunk.
- `first`: the branch's skill that is open with its basic before the choice.
- `resource_rules` (optional): the whole rule list of the class's resource while this is the main branch, in the form of
  `classes.json` `resource.rules`. Without it the class's own rules hold.
- `"branch": "<id>"` on a row of `skills`, `passives` or `key_passives` puts it in a branch. Without it the row is trunk.
- `effects` (optional, format 46): effects that hold for a character of this main branch, as a key passive's do.
- `pvp` (optional, format 47): `{ dealt, taken }`, how the branch is tuned against players without touching monsters.
  `dealt` (0.25 to 2, default 1) scales what its heroes land on a player, before the cap on one blow; `taken` (0.5 to 1,
  default 1) what they take from a player, after it.
- Text: `branch.<id>.name`, `branch.<id>.line` (the choice screen), and `branch.<id>.rule` when it has `resource_rules`.
- `progression.json` `branches`: `choose_level`, `ultimate_level`, `key_level` and `second_slots`.
- Raise the class's own number in `tree_version` (`crates/game/ticket/src/mmo.rs`) in the same change, so its characters get
  their points back once.

Effects (skills, passives, aspects, uniques, boons) are `stat`, `param`, `ranks`, `on_hit`, `element` or `trigger` (on `cast`,
`hit`, `crit`, `kill`, `hurt`, `evade`, with `status`, `resource`, `heal`, `refund`, `explode`, `cooldowns`, `barrier`,
`sketch` and `cast` actions). `sketch` (#189) is `{ pet, count, cap, power, duration, near? }`: it calls `count` sketch
soldiers of `pet` at `power` (a `Num`, share of a full soldier's life and damage) for `duration` seconds, at most `cap`
of them out from triggers; `1 <= count <= cap <= 2`. With `near` (format 34, only `on: kill`) it draws only for a foe
that fell within that many metres of one of the owner's soldiers, where it fell, on the next tick. `cast { skill }`
(format 34, only `on: cast`) casts `skill` free, aimed where the triggering cast aimed: no cost, cooldown or cast
triggers, and never a skill whose own status casts for free. A status may carry `effects` (format 34): they hold while
the status does, gathered into the build like a passive's, a `Num` reading the status's potency. A skill's behaviour is
one of 22 coded behaviours (`melee` … `beam`, the tamer's `summon`, `command`, `rally`, `swap`, `inscribe`, `brace`, `place` and `tether`) with data
parameters. A `swap` skill trades places with a partner
within `range`: `with` 0 takes only a companion of the caster, 1 a sketch soldier too, 2 a monster too; around where the
partner arrives (`radius`) foes get `knock` and `coef`, a creature then Taunts them (`taunt`), and a swapped monster is
Stunned (`stun`). Any skill with `charges` holds that many uses, each coming back after `cooldown`, one after another. A
`status` with `cast_bonus: { pierce }` makes the next `projectile` cast go through that many more foes.

A class **resource** (`classes.json` `resource`, #205, [classes.md §2.1](../docs/content/classes.md#21-resources-205))
is `{ max, kind: pool | fill, start_full, rules: [...], color }`. A `pool` is spent with a skill's `cost`; a `fill`
starts at 0, casts add to it and some skills empty it. `rules` is a closed list, each one object with its data
parameters: `regen { per_s }`, `on_hurt { per_pct }` (per % of life a hit takes), `decay { after, per_s, idle: calm |
cast }` (`calm`, the default: seconds without damage, a cast caps them at 2; `cast`: seconds since the last cast),
`unhurt { after, mul }` (regen × `mul` after `after` s unhurt), `basic_run { share }` (the basic attacks are cast keeping
`share` of the run speed and give no resource), `hurt_loss { amount }` (per hit taken, not per DoT
tick), `on_soak { per_pct }` (format 42: per % of max life a Barrier soaks of a blow), `run { per_m, max_per_s }` and
`on_opening { amount }` (format 45, [openings](#footwork-and-openings)), `on_pet_hit { amount, icd }`, `on_spend { barrier, duration }` (Barrier per point spent, a share of max life),
`overflow { status, seconds, burn }` (at the max: the status for `seconds`, nothing gained or decaying, each cast
burns `burn` of max life, then the fill is 0; a vent or consume ends it early), `throttle { below, slow }` (casts
take `1 + slow` longer under `below` of the max), `point_crit { element, per_point }` (a cast of that element gets
crit chance for each point held when it starts) and `steady { above, crit, pierce, status }` (at `above` of the max,
or while `status` holds, a cast gets `crit`, and a core projectile goes through `pierce` more foes). Skills read it
through **spend parameters** (`params.json`): `cost`
and `generate` (pools), `fill` (adds on cast), `vent` and `consume` (take up to N, `999` all; `consume` counts as
spent for `on_spend`), `perUnit` (more damage per point vented or consumed; on a `heal`, also that much of max life
per point), `bank` (a vent leaves this much), `barrierPerUnit` and `freezePerUnit` (barrier, as a share of max life,
and seconds of freeze per point) and `minUnit` (cannot cast under N). Against an overflow: `noBurn` (seconds in which
no cast burns), `overheat` 1 (overflow for the skill's `duration`, without the burn) and `overEcho` (a `blast` cast
while overflowing falls again at this share). For Breath: `refill` (given back by a `nova`, or by a `leap` when it
lands), and on a `dash`, `steady` and `nock` (seconds of Steady and of the piercing next shot). A dash's `trail` also
reads `trailLength` (in dashes; the part beyond one lies behind the start, up to a wall) and `trailHaste`.

More parameters from the Emberwright kit (#261). A `projectile` with `rime` fires no missile: it is a beam of
`length`, `width` and `ticks` every `gap` that vents its `vent` evenly over the ticks (down to `bank`), each tick
`perUnit` harder for the Heat taken so far. `explodeBurning` and `explodeChilled` (1) let a missile's `explode` burst
only on a foe that was Burning, or Chilled or Frozen, when struck. A `chain` has `lastStun` (the jump it ends on Stuns
this long). A `nova` has `column` (a line that long toward the aim in place of the ring, `width` to each side),
`barrierPerFoe` (Barrier, a share of max life, for each foe it leaves Frozen, at most 5) and, on its own barrier,
`reflect` with `reflectChill` (what comes back is the skill's element and Chills). A `zone` has `eye` and `eyeMore`
(what is within `eye` of its centre takes that much more). A `blast` with `onFoes` 1 spreads its circles over the foes
within `scatter`, nearest first (at most 16); each follows its foe until it lands and takes the nearest other when that
one fell. `strikeVent` vents that much as each circle lands. Any skill: `unitsPerCount` (one more `count` for each
that much resource held at the cast), `splitAt` and `split` (venting or consuming that much raises `count` and `heads`
to `split`), and `freezeAt` and `freezeFor` (consuming that much, a **frost** cast Freezes that long). A trigger's
`resource` action with a negative amount is a **vent** (it ends an overflow). The stats `overflowSeconds` and
`overflowBurnLess` lengthen an overflow and cut its burn, `overflowNova` starts one with a fire nova of that weapon
share (4 m), `ventAtFull` replaces the overflow by venting that much as a nova of `ventNova` weapon share,
`ventFreeze` Freezes for that long what a cast hits that vented or consumed `ventFreezeAt` or more, `pointCrit` adds to
the `point_crit` rule per point, and `dmgVsFrozen` is damage against Frozen foes.

More parameters from the Warden kit (#260). A `zone` with `drain` is a **channel**: each tick takes that much resource
(spent for `on_spend`, whose Barrier reads the channel's total), the zone ends when none is left, the caster makes no
basic attack while it runs, casting it again replaces it, and `perUnit` makes it harder per point drained. A `consume`
beside a `cost` counts both in `perUnit`. Any hit: `consumeDot` (what is left of the foe's Bleed and Poison lands
first), `spendBarrier` (the cast breaks the caster's Barrier, this much more per 10% of max life broken) with
`keepBarrier` (once in that many seconds it is kept). A `melee`: `explode` and `explodeCoef` (a foe that was Burning
bursts), `genPerTaunted` (resource per foe near that the caster holds Taunted, at most 5). A `blast`: `line` (the
circles fall that far apart toward the aim, not scattered). A `beam`: `zoneDur` (its line stays as fire, hitting with
`zoneCoef`). A `leap`: `pull` (foes within it are dragged to the landing). A `buff`: `allies` (party within it gets
it too), `allyHeal`, `drum` (attack speed of the `wardrum` status in place of the skill's status), `undying` 1 (life
stops at 1 for its `duration`) with `undyingHeal` (the share of what that held off, healed at the end), `ward` (on
the Hearthfire Brand: a Barrier on each Burning kill while it burns). A `barrier`: `reflectRadius` (the reflection
also strikes every monster that near). The trigger action `spread {status, count, radius}` (only `on: kill`) copies
the dead foe's `status` to the foes nearest it. The stats `holdDecay` (the resource does not decay) and `tauntedLess`
(Taunted monsters deal that much less to the avatar) are the Warden's Unbroken.

**Written Words** (the Glossator, #264, [classes.md §8](../docs/content/classes.md#8-glossator--chú-giải-sư); format
34). An `inscribe` skill writes `count` glyphs, one at the aim (under the caster for a `self` skill), the rest on a ring
of `scatter`. `word` names the ink (1 Night, 2 Fire, 3 Iron, 4 Binding); without it a glyph takes the ink of the
caster's last basic attack, by its element, and each further one the next ink. A `barrier` with `coefWord` writes one
Word under the person it shields, with the same `word`. A writer keeps `glyphs` of them (at most
8; past that the oldest goes) for `glyphLife` s; with `step` 1 a foe walking in sets one off once `arm` s have passed.
A Word that goes off hits for `coefWord` in its element within `radius`, with its ink's numbers: Night `nightSlow`
(`slowDur`) and `nightVuln`, Fire `fireBurn` (`burnDur`), Iron `ironStun`; Binding keeps the row's `root` and `vuln`.
`speak` 1 sets off every glyph of the caster in the order written (on an `inscribe`, those just written too): `delay`
and `stagger` pace them, `runOn` (each this much stronger than the one before), `reads` (times each is read), `linger`
(they stay for one more reading), `extraWord` (copies of the last one), `wordFreeze` (seconds), `coefRead` (the
reading's multiplier, which skill ranks raise) and `markedInk` (the share by which spent ink counts more on a foe the
reader Marked). A `nova` with `speak` and no `coef` only reads, and is not cast with nothing written. `annotate` 1 on a
`mark` leaves Annotated too: a Word on that foe goes off twice. A `dash` with `dogEar` 1 writes a Word of Night halfway
along. A `chain`'s `jumpInk` writes that much resource a jump. A finisher (a drafting `summon`, a `beam` or a `speak`)
cast with `blotAt` or more of the resource leaves a Blot (`coefBlot`, `blotRadius`, a slow pool for `blotDur` s); one with `dittoAt` or more is struck twice
(`beam`); `leaveInk` is how much of the resource a `consume` leaves. A `buff` with `extraJumps` or `killRefill` adds
them to what its status does while it holds (The Red Pen).

More parameters from the Strider kit (#262). A `mark` with `markJump` is the caster's one quarry: casting it lifts the
marks the caster laid, and from then on any mark of that caster jumps, when its holder dies, to the nearest unmarked
foe within `markJump`. `critRefill` gives that much resource for a crit on a foe the caster Marked. A `trap` with
`snare` 1 catches only the nearest foe that sprang it, and Marks it at `mark` strength for `markDur` s; `count` traps lie
`line` apart across the aim. A `zone` with `atFeet` 1 is dropped where the caster stands. A `dash` with `markMove` moves
the caster's mark to the foe it faces within that range, and with `quickAt` (the nearest foe within it) or `quickAll`
(every foe within it, 16 at most) looses a free Quick Shot as it ends. A `leap` with `reel` 1 drags the hooked foe to
the caster instead, when it can be moved. A `projectile` with `explodePoisoned` 1 bursts only on a Poisoned foe, with
`steadyCrit` 1 is a sure crit when cast Steady, and with `markRefund` 1 gets back what it consumed when its hit kills a
foe the caster Marked. `consumeMarkedPoison` 1 is `consumeDot` for the Poison of a Marked foe only. A `buff` with
`alwaysSteady` 1 holds the class Steady for its `duration`. The stats `steadyAt` and `steadyLess` lower the `steady`
rule's line (to that share; by that share, 0.2 at most), `steadyCritMore` makes the crits of a cast made Steady hit
harder, and `poisonStacks` raises how high the avatar's Poison stacks. A `spread` copies a status's stacks too, and a
foe that has the status keeps the stronger of the two.

**On players** (format 40, [mmo.md §15.13](../docs/specs/mmo.md)): a skill is damage only on another player, until its
row says `players: true`. Then its `slow`, `chill`, `stun`, `root`, `vuln`, `burn`, `bleed`, `poison`, `mark`, patches and
`consumeDot` work on players it may hurt, capped, and a `dash`, `trap` or `mark` finds them. `knock`, `pull`, `carry`,
`taunt` and `freeze` never do. One blow or payout of such a skill takes at most 40 % of a player's life. It is refused on behaviours that reach no player (`chain`, buffs, companions but for a ram); a `beam` reaches one only with `lineDur`, and a `barrier` only with its burst (`coefBreak`).
`pvp.json` is `{ dot, payout, halve_healing, pet, reach }`: the share of damage over time and of payouts a player takes (above
0, at most 1), whether healing is halved in a fight with players, the share of a companion's hit a player takes, and (format 47)
how many paces wider than usual a player's missile finds another player (0 to 4). A branch's own shares are `pvp` of
`branches.json`.

**Class branch mechanics** (format 43, [mmo.md §15.14](../docs/specs/mmo.md)). The Warden's rows use them. A share is 0 to 1,
times are seconds, and every `coef…` is raised by ranks. Any of them may be changed by a `param` effect of a fork, passive or key.

| Mechanic                                                      | Parameter                                     | Meaning                                                                                                                                                                  |
| ------------------------------------------------------------- | --------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Tally, on a skill that writes                                 | `tally`                                       | points a blow writes on its foe                                                                                                                                          |
|                                                               | `tallyMax`, `tallyLife`                       | **needed on each writer**: the cap of an entry (1 to 127), the time it lasts without a blow of the writer                                                                |
|                                                               | `tallyGrow`                                   | +1 each time this long passes with a blow in it; 0 or absent: never                                                                                                      |
|                                                               | `tallyKind`                                   | 1 to 3: sets that kind bit, with or without points                                                                                                                       |
|                                                               | `tallyEvery`                                  | on a `zone`: only every that many ticks writes                                                                                                                           |
|                                                               | `tallyNew`                                    | points on a foe that had nothing                                                                                                                                         |
|                                                               | `tallySpill`                                  | the last cut of a `melee` writes its `tally` on the nearest other foe within this too                                                                                    |
|                                                               | `tallyBack`                                   | points written after collecting, on a foe that lived                                                                                                                     |
|                                                               | `tallyCopy`, `tallyRange`                     | a `melee` copies what it wrote on the first foe it struck to that many foes near                                                                                         |
|                                                               | `writeMul`, `writeDur`                        | after a `melee`: what the caster writes counts this many times, for that long                                                                                            |
| Tally, on a skill that collects                               | `cash`                                        | the share it takes of the entry of each foe it hits, rounded up (a `dash` too)                                                                                           |
|                                                               | `coefCash`, `cashMul`                         | weapon damage a point, and what multiplies the payout                                                                                                                    |
|                                                               | `cashGen`, `cashGenMax`                       | resource a point, the most a cast gives                                                                                                                                  |
|                                                               | `cashBack`, `cashBackShare`, `cashBackEvery`  | collecting that many from one foe gives this share (1) of the skill's `cooldown` back, once in that long a foe                                                           |
|                                                               | `cashHaste`, `cashHasteDur`                   | the `haste` status for collecting                                                                                                                                        |
| Corrections: kind bits (`tally`)                              | `kindGen`, `kindGenMax`                       | resource for each kind new on a foe, the most a cast gives                                                                                                               |
|                                                               | `kindMissing`                                 | 1: writes the first kind the foe lacks (needs `tallyMax`, `tallyLife`)                                                                                                   |
|                                                               | `kindClear`, `kindAt`, `kindMul1`…`3`         | 1: a finisher, on a foe with `kindAt` kinds (1) or more: times the blow by how many, then they are spent                                                                 |
|                                                               | `kindTwice`, `kindKeep`                       | 1: a full set is struck twice; the kind written last stays                                                                                                               |
|                                                               | `kindStay`, `kindStays`                       | on a writer, seconds its kind outlasts one wipe; 1 on a finisher that honours it                                                                                         |
|                                                               | `tallyCopy`, `tallyPull`, `tallyShed`         | also on a `blast` with `targets` 1: copy to that many, draw from that many onto the foe, take its own                                                                    |
|                                                               | `pullNone`                                    | more damage when there was nothing to draw                                                                                                                               |
|                                                               | `kindReady`, `kindTrim`                       | seconds a foe between a full set giving the cooldown back; taken off the other writers on a foe with two                                                                 |
|                                                               | `setHaste`, `setHasteDur`                     | haste for completing a set                                                                                                                                               |
|                                                               | `kindFirstLess`, `strokeJump`                 | less damage on a foe without kinds; metres the second cut of a `melee` jumps to a foe without its kind                                                                   |
|                                                               | `finals`, `finalReach`, `coefFinal`           | on a `melee`: after the sweep that many marked foes within reach are each struck as a finisher                                                                           |
|                                                               | `finalOne`, `finalHeal`                       | 1: all the last strikes on the most marked foe; share of max life healed a foe struck                                                                                    |
| Other                                                         | `targets`, `selfRing`                         | on a `dash` the most it strikes, on a `blast` 1 strikes one foe; 1: a `blast` rings the caster too                                                                       |
|                                                               | `lineStand`                                   | 1 on a mark: who stands on it as it is laid is burst too. A `melee` with `lineDur` lays a point mark                                                                     |
| Marks, on a `beam` (one for each of its `heads`) or a `place` | `lineDur`                                     | the time it lies; needed on a `place`                                                                                                                                    |
|                                                               | `lineMax`                                     | how many the caster has down (1 to 4); the oldest goes                                                                                                                   |
|                                                               | `lineWidth`                                   | **half** its width (0.5), in metres                                                                                                                                      |
|                                                               | `coefCross`, `crossEvery`                     | weapon damage for a foe that steps in or passes, once in that long (1) a foe and mark; it leaves the skill's statuses                                                    |
|                                                               | `crossGen`, `crossGenMax`                     | resource a burst, the most in any second from all marks                                                                                                                  |
|                                                               | `lineHold`                                    | it does not burn down while the caster is this near                                                                                                                      |
|                                                               | `length`, `across`                            | of a `place`: its length (none: a point; 16 at most), 1 lays it across the aim at the aim's point                                                                        |
| On other skills                                               | `pickUp`                                      | 1 on a `dash`: the caster's marks within its `width` go out, and each loads a wave                                                                                       |
|                                                               | `onLines`                                     | 1 on a `blast`: its circles fall along the caster's marks, if there are any                                                                                              |
|                                                               | `haul`                                        | on a `blast`: what it hits is dragged this far toward the caster at once; every mark on the way counts                                                                   |
|                                                               | `column`                                      | on a `blast`: a lane that long from the caster in place of the circle (`width` to each side)                                                                             |
| Waves, on the `melee` that throws them                        | `wave`, `waveWidth`, `coefWave`               | length, half width, weapon damage; only while armed                                                                                                                      |
|                                                               | `waveReach`, `waveStun`                       | of a loaded wave: metres more, and a Stun on Burning foes                                                                                                                |
|                                                               | `waveVsBurning`                               | more damage to Burning foes                                                                                                                                              |
| Waves, on what arms them                                      | `waveOn`                                      | 1 on a `buff`: each swing throws one for its `duration`                                                                                                                  |
|                                                               | `waveSize`, `waveKeep`                        | with `pickUp`: a loaded wave is this many times as long and wide (2), and is kept this long (10)                                                                         |
| Brace (`targeting: direction`)                                | `duration`, `less`                            | needed: how long, and the share a blow from the front loses                                                                                                              |
|                                                               | `arc`                                         | the cosine of the half angle that is "front" (0: the front half)                                                                                                         |
|                                                               | `drain`                                       | resource a **second** (a `zone`'s is a tick)                                                                                                                             |
|                                                               | `free`, `freeGen`, `heavyAt`                  | a heavy blow in the first `free` s gives back what the brace cost, and this much; a monster's telegraphed blow is heavy, and so is any blow of `heavyAt` of max life     |
|                                                               | `radius`, `coef`, `knock`, `stun`…            | its shove in front, with the skill's statuses                                                                                                                            |
|                                                               | `soakBack`, `soakMax`                         | the share of what was soaked the shove adds on monsters, at most that share of max life                                                                                  |
|                                                               | `guardHeal`                                   | heals this share of max life for a blow it took, once a second                                                                                                           |
|                                                               | `shelter` 1, `allies`                         | allies behind within `allies` have `sheltered` while it holds                                                                                                            |
| Any attack                                                    | `soakMore`, `soakWindow`, `soakMax`           | this much more for each tenth of max life soaked in that time (3), counting at most `soakMax` of it                                                                      |
|                                                               | `barrierLeft`                                 | beside `spendBarrier`: the share of the Barrier that stays                                                                                                               |
|                                                               | `slowEvery`                                   | only every that many casts slow                                                                                                                                          |
|                                                               | `zoneDur`, `zoneSlow`                         | now also on a `melee`: the ground it reached slows                                                                                                                       |
| Resource switches (P9, format 43)                             | `laid`                                        | 1 on a `zone`: counts as a laid trap for `reserve_trap`                                                                                                                  |
|                                                               | `perHotCast`, `hotCastMax`, `hotCastMin`      | damage share gained per cast made while Overheated (at most `hotCastMax`; 0 below `hotCastMin`)                                                                          |
|                                                               | `openHot`, `openLeft`                         | `openHot` 1 opens Overheat without `vent` or `consume`; `openLeft` leaves that much resource after opening                                                               |
|                                                               | `noBeat`, `sameElementLess`, `altCd`          | `noBeat` 1 skips alternating-element; `sameElementLess` reduces damage after the same element; `altCd` takes seconds off the previous element's non-ultimate bar skills  |
| Ally effects (P10, format 43)                                 | `wordMend`, `wordStrike`                      | on an `inscribe`: mends party members on the Word when read (`coefWord * wordMend`, at most 2 Words per reading per person), and strikes foes at `wordStrike` (1)        |
|                                                               | `wordCycle`                                   | `1` on an `inscribe` without a fixed `word`: writes Night, Fire and Iron in turn                                                                                         |
|                                                               | `leastLife`                                   | metres on a `self` `barrier`, `heal`, `buff` or `inscribe`: targets the living party member within this reach with the least life share, or the caster if alone          |
|                                                               | `deepenReach`, `deepenMore`, `deepenMax`      | writing within `deepenReach` of an own Word deepens it by `deepenMore` (up to `deepenMax` times) and resets its life instead of adding one                               |
|                                                               | `warmRead`                                    | on an `inscribe`: immediately reads each newly written Word once at this share, leaving it on the page                                                                   |
|                                                               | `mendPerFoe`, `mendPerFoeMax`, `mendReach`    | heals the caster this share of max life per foe struck by a read Word (capped at `mendPerFoeMax` per reading) while within `mendReach`                                   |
|                                                               | `echoReach`, `echoShare`                      | on a `barrier` or `heal`: immediately fires own Words within `echoReach` at `echoShare` (1), leaving them on the page                                                    |
|                                                               | `noWrite`, `readReach`, `readStep`            | `noWrite` 1 skips writing (`only_reads` requires a Word in reach); `readReach` caps reading reach; `readStep` scales each pass (`1 + readStep * pass`)                   |
|                                                               | `wordCleanse`                                 | `1` on a read Word: removes 1 harmful effect (slow, chill, root, burn, bleed, poison) per Word from each party member on it, up to 2 per reading                         |
| Soldier formations (`command`, P8)                            | `formation`                                   | 1: toggles between Wall (melee soldiers stand in a line between caster and target) and Volley (ranged soldiers fire together)                                            |
|                                                               | `wallTough`, `wallAnchor`, `wallBreak`        | extra life share (0.3) for melee soldiers in Wall; 1 keeps the Wall on the ground where formed; distance in metres at which an anchored Wall breaks up (14)              |
|                                                               | `wallTaunt`, `wallTauntDur`, `wallTauntEvery` | radius (3), duration (1.5) and cooldown (8) of the Taunt when a Wall forms                                                                                               |
|                                                               | `volleyEvery`, `volleyFocus`                  | seconds (2) between Volley shots; 1 aims all shots at the foe the caster struck last                                                                                     |
|                                                               | `volleyCost`, `volleyMin`                     | share of max life each Volley shot costs an archer (0.08), never below `volleyMin` (0.1)                                                                                 |
|                                                               | `erase`, `eraseGen`, `eraseHeal`              | 1: erases the weakest soldier, grants `eraseGen` resource scaled by its remaining life, bursts (`radius`, `coef`), or with `eraseHeal` shares its life within that reach |
|                                                               | `eraseSketch`, `eraseSketchCap`               | max soldiers drafted per cast from burst kills (1), at most `eraseSketchCap` (2) at once, yielding no ink if erased                                                      |
|                                                               | `formationHaste`                              | soldiers walk this share faster to their place in the Wall                                                                                                               |

The stat `openLonger` keeps timed openings open that many seconds longer to its holder. The stats `barrierAdds` (Barriers add up to this share of max life and do not time out), `barrierPvp` (that cap in a fight with
players), `healLess` (life regeneration, life on hit and healing tonics heal this share less), `tallyHold` (entries on foes this near
do not lapse), `tallyMove` (the entry of a foe that dies moves to the nearest within this), `fullWords` (every Word mends and strikes at
full value), `readReach` (reading Words reaches only within this many metres), `wordCycle` (`inscribe` Words cycle Night, Fire and
Iron), `drySoak` (drying ink grows the oldest Word that share faster), `soldiersHold` (sketch soldiers do not fade with time while above 0), `neverOverheat`, `alternateWindow`, `alternateTarget`, `alternateFreeze` and `alternateIcd` are for passives
and keys. The resource rule `dry_soak` (`{ per_point, max }`) soaks drying ink into the oldest Word up to `max`; branch `rules` also
accept `reserve_trap`, `reserve_soldier`, `overheat_hold`, `never_overheat` and `vent_boost`.

**The Emberwright's hooks** (issue #403, [mmo.md §15.15](../docs/specs/mmo.md)).

| On                    | Parameter                                      | Meaning                                                                                                                      |
| --------------------- | ---------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| any hit               | `consumeChill`, `consumeFreeze`                | it takes the Chill and Freeze off its foe, and is that much harder on a Chilled, or Frozen, one                              |
|                       | `moreVsSlowed`                                 | damage more on a Slowed or Chilled foe, read before anything is eaten                                                        |
|                       | `healPerEat`, `thawReady`                      | share of max life healed for a foe eaten; on a Freeze eaten the fire core skills on the bar are ready, once in `thawReady` s |
| a missile             | `frozenSplit`                                  | 1: passing through a Frozen foe it sends two more to the sides                                                               |
| a `blast`             | `atFeet`, `hotAround`                          | 1: under the caster; while Overheated the circles stand this far around the caster                                           |
|                       | `onAim`, `repeatMult`                          | with `onFoes`: the foes nearest the aim, within `scatter` of it; a circle past their number is this share                    |
| a `barrier`           | `barrierPerHeld`, `barrierAt`, `barrierAtMore` | more share for each point of resource held; holding `barrierAt`, that much more                                              |
| a bursting Barrier    | `breakExpire`, `breakRefundAt`, `breakRefund`  | 1: it bursts when it runs out too; a burst that finds that many foes gives that share of the cooldown back                   |
| beside `spendBarrier` | `spendBarrierMax`                              | the most it adds                                                                                                             |
| a rod's `place`       | `rodCrit`, `rodCritReach`                      | crit chance while the caster stands that near the rod                                                                        |
| any cast              | `heatAt`, `heatMore`                           | damage more for a cast made holding that much resource                                                                       |
| a cooldown            | `hotTick`                                      | while Overheated it runs that many ticks more a tick                                                                         |

The stat `decayWait` makes a `decay` rule wait longer. A beam of a `players` row strikes players (a `beam` that only lays
lines reaches them by its lines). A dash with fire across an own Frost line (`ownCross`) counts as one change of element.

**Casting while running** (format 43): `cast_run`, a field of the row and not a parameter. A cast slows the stick walk to 20 % until
just after its hit point; with `cast_run` the hero keeps that share of its run speed instead (above 0.2, at most 1, whole percents),
and faces its aim. On a skill it is a number: `"cast_run": 0.85`. On a status it is `"cast_run": { "share": 1, "tag": "ranged" }`: whoever
holds it casts every skill with `tag` (any skill without one) at that share. The highest share counts, read when the cast starts.

A status may also pay by the metre (format 43): `"stride": { "every": 8, "max": 4, "cast": "quickshot" }` looses a free shot of that
`projectile` skill at the nearest foe within its range each 8 m the holder runs, 4 times at most (a stretch with no foe in range is
not counted); `"stride": { "every": 5, "max": 5, "gives": { "status": "…", "duration": 10 } }` gives a stack of that status. Dashes
and riding are no metres, and the status applied again starts a new count. A `cast_bonus` may be for one `skill`, and with `"stacks": true` its
`more` is for each stack and the cast that consumes takes them all. A fork gives such a status with a `trigger` `on: cast` of its skill.

**Tethers** (format 45, [mmo.md §15.14](../docs/specs/mmo.md)): the `tether` behaviour ties a line from the caster, and other
skills use the foe it holds. A line has `tetherBreak` (needed: it snaps when stretched past this), and `duration` or `drain`
(resource a **second**), or both. Shares are 0 to 1, times seconds. The Tamer's rows use them.

| On                               | Parameter                                               | Meaning                                                                                                                                                                                                      |
| -------------------------------- | ------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| A `tether` skill                 | `tether`                                                | 1 share (`targeting: self`: to the caster's nearest roster companion), 2 drag a foe the caster or party fights (with `players` also a player, slowed), 3 slow (players only)                                 |
|                                  | `tetherCount`, `tetherReach`                            | foes held at once (1, at most 5); metres more than the row's `range` it hooks                                                                                                                                |
| Drag                             | `tetherSlack`, `tetherPull`                             | the line is as long as the foe was away, this at least (3); the speed it is pulled at (8, at most 16; 0 drags nothing; elites at half)                                                                       |
|                                  | `tetherLess`                                            | a held boss or Stonehide foe, which is never moved, deals this much less to the holder                                                                                                                       |
| Slow                             | `tetherPvpBreak`, `tetherSlow`                          | the stretch that frees a player (`tetherBreak`); the slow (0.3, the cap)                                                                                                                                     |
| Share                            | `tetherNear`, `tetherShare`, `tetherOneWay`             | every blow on either end within this (4) gives this share (0.5) to the other; 1: only blows on the caster do                                                                                                 |
| A `tether` without `tether`      | `setOn`, `setOnEvery`, `setOnBlow`                      | needs a held monster: it attacks its neighbour this long (`miraged`), once in this (10) a foe; a boss with nobody within 6 m takes one Tandem blow of this share of the weapon, or the `tandem` stat if more |
|                                  | `setOnPack`, `setOnPackRange`                           | the other way round: this many fought foes within this (5) of the held one attack it                                                                                                                         |
|                                  | `setOnSnap`, `setOnBlowMul`                             | 1: the line snaps when the turn ends; the lone boss's blow counts this many times                                                                                                                            |
| A `leap`                         | `tetherLeap`                                            | 1: it goes along a line to the held foe, and is not cast without one                                                                                                                                         |
|                                  | `tetherOver`, `tetherPass`                              | it lands this far behind the foe; on landing the line passes to another fought monster within this, elites first                                                                                             |
| `melee`, `nova`, `blast`, `zone` | `onTether`                                              | 1: aimed at and centred on the held foe, if any (a `melee` strikes all round it, within `radius` or `reach`; a `blast` or `zone` needs `targeting` other than `self`)                                        |
| Any cast                         | `tetherGather`, `tetherGatherMax`                       | before it lands, the monsters within this of the held foe are pulled to it (5 at most)                                                                                                                       |
| A `melee`                        | `tetherKeepTurn`                                        | a monster the caster turned is not hurt, and its turn lasts this much longer, once                                                                                                                           |
| Set on the line's skill          | `tetherAlly`                                            | 1: the held foe's blows count as a companion's for Tandem                                                                                                                                                    |
|                                  | `tetherSplash`, `tetherSplashRange`, `tetherSplashFoes` | this share of the caster's blows on a held monster also strikes this many (4) others within this (3)                                                                                                         |
|                                  | `tetherHit`, `tetherHitMax`                             | weapon damage for a foe the dragged one is pulled into, once a second each, this many (5) a second                                                                                                           |
|                                  | `tetherTangle`                                          | when its `duration` ends the held monsters are thrown together and each foe takes this, times the number held                                                                                                |
|                                  | `tetherTurn`                                            | the held monsters fight each other this long from the start, which counts as their `setOn` (a lone boss: `setOnBlow`)                                                                                        |

The resource rule `on_tether_hit` (`{ amount, icd }`) gives resource for a blow of the basic attack on a held monster, and
that skill's `tetherGen` adds to it. `heldMore` on any skill: that share more damage on a held monster. No rule
here moves or turns a player.

**Rods, cords, laid again, waiting doses, the bursting Barrier** (format 44, [mmo.md §15.15](../docs/specs/mmo.md)). No shipped
row uses them, and their names are not in `params.json` yet: declare each there with the first row that uses it. A skill holds 32
parameters at most. A value in brackets is the one without the parameter.

| On                            | Parameter                                                                    | Meaning                                                                                                                                                      |
| ----------------------------- | ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| the `place` of a rod          | `rod`                                                                        | 1 on a point (no `length`): the mark is a rod. `charges`, `lineDur`, `lineMax` as for any skill and mark                                                     |
|                               | `atTarget`, `atFeet`                                                         | it goes down on the foe aimed at, within the skill's range, else at the feet; `atFeet` 1: always at the feet                                                 |
|                               | `coefTriangle`, `triangleWidth` (0.8)                                        | when the caster's resource fills up: once along the triangle of the caster and its two newest rods, to all on a side (half width)                            |
|                               | `rodLink`, `coefLink`                                                        | set within that of the other rod: once along the line between them                                                                                           |
| a `chain`                     | `rodJump`                                                                    | 1: it jumps through each own rod once a cast, and a rod renews its falloff                                                                                   |
|                               | `rodUses` (1), `rodRestrike`, `bareJumps`                                    | times through each rod; 1: through a rod it may strike a foe a second time; its jumps while it has gone through none                                         |
|                               | `rodBounce`, `bounceMult` (0.8), `bounceMax` (3)                             | it leaps on to nobody: back and forth between the target and the rods within that of it, `bounceMax` hits in all                                             |
| a `dash`                      | `toRod`, `distance`                                                          | 1: it flies to the farther rod within `distance`, which is pulled up; without one it is not cast                                                             |
|                               | `rodSwap`                                                                    | with `toRod`: the rod is set where the dash started, with the time it had left                                                                               |
|                               | `rodBring`                                                                   | 1 (no `toRod`): it goes `distance` away from the aim, and the farther rod is moved to where it lands                                                         |
| a `zone`                      | `rodSnap`                                                                    | cast within that of a rod, it stays on the rod                                                                                                               |
|                               | `eachRod` or `eachLaid`, `eachRadius`, `eachMax` (4)                         | in its place, one of `eachRadius` on each rod, or own trap and cord, within that; with none it goes down as ever                                             |
|                               | `asTrap`                                                                     | 1: it does not tick; it lies as a trap of its whole circle for `duration` and goes off once with `coef` and its statuses; one of the skill at a time         |
|                               | `laid`                                                                       | 1: stepping into it lands the caster's waiting doses                                                                                                         |
| a `blast`                     | `rodStrikes`                                                                 | that many of its circles fall on the rods                                                                                                                    |
|                               | `springs`                                                                    | it springs at once up to that many own traps and cords it touches                                                                                            |
|                               | `springHeld`                                                                 | with `springs`: what it springs gives back only what it held, not what a sprung trap gives                                                                   |
|                               | `splash`, `splashAt` (3), `splashTo` (2), `splashRange` (4), `splashMax` (6) | a foe it popped `splashAt` or more from passes `splash` points to `splashTo` foes within range that its circle does not reach; needs `tallyMax`, `tallyLife` |
| a `beam`                      | `rodFork`, `forkMult` (0.8)                                                  | touching a rod, each tick forks once from it to the other rod within that                                                                                    |
| a `projectile`                | `asBeam`                                                                     | 1: it is a beam (`length`, `width`), and with `lineDur` leaves a line                                                                                        |
| a `melee`                     | `strikeLines`, `strikeReach` (1.5), `targets`                                | with an own line within `strikeLines`, it strikes up to `targets` foes within `strikeReach` of a line wherever they are, and those lines go out              |
| a line (`place`)              | `ownCross`                                                                   | 1: its caster dashing across is noted (the hook `rods::own_crossed`, for the Kiln and Frost-Ink rules)                                                       |
|                               | `crossbar`                                                                   | with `length`: two crossed in an X, which count and go out as one; they take two of the 4 slots                                                              |
|                               | `snapFreeze`, `snapRadius` (2)                                               | it does nothing until a foe crosses it or its caster dashes across (`ownCross`): all within that Freeze this long (players: a capped stun), and it is gone   |
| a cord (`place`)              | `cord`                                                                       | 1: from the foe or point aimed at to the caster's feet                                                                                                       |
|                               | `crossMax`                                                                   | it is spent after that many foes, each of which it bursts once                                                                                               |
|                               | `crossStay`                                                                  | 1: after `crossMax` it stays and bursts nobody more                                                                                                          |
|                               | `crossBack`                                                                  | with `crossStay`: at its first crossing the cord gives back what it held, as one that sprang (`reserve_trap`)                                                |
|                               | `snagPull`                                                                   | monsters within that of who it caught are pulled to them, springing armed own traps on the way; players are never moved                                      |
| a `buff`                      | `layAgain`, `layAgainMax` (6)                                                | for that long, a trap that springs and a cord that is spent are laid again, that many times in all                                                           |
|                               | `layUnder`                                                                   | under the nearest monster within that which it did not catch, armed after 0.6 s                                                                              |
|                               | `layDoses`, `layDoseRange` (3)                                               | each thing that springs in that time writes that many points on every foe within range; needs `tallyMax`, `tallyLife`                                        |
| a skill that writes           | `coefStep`                                                                   | its points do not tick: all on a foe land, this much weapon damage each, when it steps into a trap, mark or `laid` zone of the writer                        |
|                               | `tallyHeld`                                                                  | 1: it writes only on a foe its caster has written on                                                                                                         |
|                               | `tallySplit`, `tallySplitMax` (2)                                            | the points go to that many of the nearest other foes within that, and to the one hit only with none                                                          |
|                               | `heldCut`                                                                    | a hit on a Slowed, Rooted or Stunned foe takes that many seconds off the cooldowns of the traps, `place` skills and `laid` zones on the bar                  |
| a skill that raises a Barrier | `coefBreak`, `breakRadius` (`radius`, 3)                                     | broken by damage (not spent, not run out), the Barrier bursts                                                                                                |

The tally holds 6 foes a writer, so `crossStay` and `splash` write on no seventh. Effects on players need `players` in the row.

Example rows (`behavior`, `targeting`: `params`):

```jsonc
// Set the Nib (place, enemy)
{ "rod": 1, "atTarget": 1, "lineDur": 14, "lineMax": 2, "charges": 2, "cooldown": 8, "castTime": 0.3 }
// Back to the Nib (dash, direction)
{ "toRod": 1, "distance": 14, "speed": 30 }
// Frost Rule (place, ground)
{ "length": 8, "across": 1, "lineDur": 8, "lineMax": 2, "chill": 0.22, "slow": 0.3, "ownCross": 1 }
// Trip Cord (place, enemy)
{ "cord": 1, "lineDur": 12, "crossMax": 4, "stun": 0.5, "tally": 1, "tallyMax": 10, "tallyLife": 30, "tallyKind": 1 }
// Dead End (buff, self)
{ "layAgain": 8, "layAgainMax": 6 }
// Added to other rows: a writer of doses; a zone that lands them; a rain that adds to the dosed; a burst that pops them
{ "tally": 1, "tallyMax": 10, "tallyLife": 30, "coefStep": 0.5 }
{ "laid": 1 }
{ "tally": 1, "tallyMax": 10, "tallyLife": 30, "tallyHeld": 1 }
{ "cash": 1, "coefCash": 0.3 }
// Added to a chain, a zone, a blast; a Barrier that bursts
{ "rodJump": 1 }
{ "rodSnap": 3 }
{ "rodStrikes": 2 }
{ "barrierPct": 0.2, "barrierDur": 5, "coefBreak": 2, "breakRadius": 4 }
```

<a id="footwork-and-openings"></a>**Footwork and openings** (format 45, [mmo.md §15.16](../docs/specs/mmo.md)). No shipped
row uses them; a name is added to `params.json` with the first row that does. The resource rule `run` gives `per_m` for each
metre walked (not dashed, leapt or ridden), at most `max_per_s` a second; `on_opening` gives `amount` for each opening taken.

| Mechanic          | Parameter                                     | Meaning                                                                                                                                      |
| ----------------- | --------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| Standing          | `stillFor`, `stillMore`, `stillLess`          | a cast after that long without moving deals `stillMore` more, any other `stillLess` less                                                     |
|                   | `stillRod`                                    | with `stillFor`: within that of an own rod the cast counts as standing still                                                                 |
| Loaded shot       | `loadRun`                                     | metres walked without being hit that load a shot; it waits until a skill with the param fires it, Steady. Steady's resource line is then off |
| Returning missile | `returnAfter`                                 | a `projectile` goes through all, waits at its far end, and that long after it left flies to where the caster is                              |
|                   | `returns`                                     | it does so that many times, `returnAfter` apart                                                                                              |
|                   | `returnStill`, `returnPerS`, `returnMax`      | it also comes once the caster stood that long, with that much more a second it waited, at most `returnMax`                                   |
| Reading openings  | `openGen`                                     | resource for an opening taken                                                                                                                |
|                   | `openOnly`, `openCritDamage`                  | 1: crits in an opening and never outside one; that share of the crit chance becomes crit damage                                              |
|                   | `coefOpen`                                    | weapon damage in `coef`'s place on an opening (ranks raise it)                                                                               |
|                   | `openMore`                                    | this share more damage on a blow struck in an opening                                                                                        |
|                   | `openFocus`                                   | 1 on a `melee`: all cuts of a swing go to a foe open to it                                                                                   |
|                   | `focusCuts`, `focusNext`                      | beside it: that many cuts there, the rest on the nearest other foe within `focusNext`                                                        |
| Making openings   | `veilDur`                                     | ground of `radius` for that long that holds foes in it open                                                                                  |
|                   | `openNext`                                    | for that long, the next opening needs nothing from the foe                                                                                   |
|                   | `openLeave`                                   | 1: the cast takes no opening; it leaves them to the next                                                                                     |
| The way in        | `through`                                     | a `dash` or `leap` at a monster in range ends that many metres past it                                                                       |
|                   | `slip`                                        | seconds untouchable; the target's swing on the way misses, and a foe whose blow misses then is open                                          |
|                   | `slipFoes`                                    | swings of up to that many on the way miss, and a `dash` strikes no more                                                                      |
|                   | `slipReady`, `slipOpen`                       | a missed slip is ready at once, once a foe in `slipReady` s; that opening lasts `slipOpen`                                                   |
|                   | `slipIdle`                                    | a slip nothing missed adds that to its cooldown                                                                                              |
| After a `leap`    | `openReady`, `openReadyEvery`, `openReadyMax` | an opening within that of landing readies it: once a foe in `openReadyEvery`, `openReadyMax` in a row                                        |
|                   | `openBack`, `openBackSafe`                    | the first opening within that of landing pulls the caster back to the start, untouchable for `openBackSafe`                                  |

A monster is **open** for 1.3 s after an attack or special of it ends, while stunned, frozen or winded, and to an attacker
within 60° of its back; a player for 1.3 s after an evade. Only a cast that reads openings (`openGen`, `openFocus`,
`openOnly`, `coefOpen`, or the `on_opening` rule) uses one; its blows on that foe share it, and the attacker's next on that
foe is 1.5 s away (16 foes at once). On players only for skills with `players`.

**Companion orders** (P8, format 46, [mmo.md §15.17](../docs/specs/mmo.md)). The Tamer's rows use them. Names are in
`params.json` and `stats.json`; `order`, `radius`, `taunt`, `drain`, `length`, `width`, `speed`, `petStrike` and `stun`
are the old ones.

| On                                                                                          | Parameter                                      | Meaning                                                                                                                                            |
| ------------------------------------------------------------------------------------------- | ---------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| a `command`, `order` 4 (fan out / close in; the skill stays on the bar)                     | `radius` (13), `taunt`                         | fanned out, each companion takes a different foe this near the caster and Taunts it that long                                                      |
|                                                                                             | `closeMore`, `drain`                           | closed in, all go on the Pointed foe, hit this much harder and the resource drains this much a second; casts, hits and companions generate nothing |
|                                                                                             | `fanFoes`, `fanRadius`, `fanLess`              | taking a foe Taunts that many in all, those within that of it; fanned out they hit this share less                                                 |
|                                                                                             | `chaseRadius`, `chaseFree`                     | the death of the foe they closed in on Points the nearest other within that, and nothing drains that long                                          |
| a `melee` with `point`                                                                      | `callIn`                                       | its Point closes a fanned-out pack in once this much is held                                                                                       |
| a `command`, `order` 3 (ram; `targeting: enemy`, or `direction` to charge without a target) | `length` (10), `width` (1, half), `speed` (20) | the first companion charges this lane from where it stands                                                                                         |
|                                                                                             | `petStrike` (1), `stun`                        | each foe in it takes that share of its hit once and is knocked down this long, if it can be knocked back                                           |
|                                                                                             | `stopFirst`                                    | 1: it stops at the first foe, the caster leaps to its side, and the hit is a Tandem blow                                                           |
|                                                                                             | `readySwap`                                    | 1: if it hit anything the caster's `swap` skills are ready, once a ram                                                                             |
| a `summon` of a `pet` kind                                                                  | `sketchButton`                                 | 1: the skill shares the one Sketch slot of the bar, and its cast draws the chosen roster (none chosen: its own kind)                               |
|                                                                                             | `greatSize`                                    | the kind may be a great beast, and is this share wider as one                                                                                      |

The stats: `sharedLife` (above 0 the roster shares one life bar, and at zero all fall for that many seconds), `greatBeast`
(above 0 the roster is one companion, of a kind with `greatSize`) and `beastInstead` (a blow that would kill the avatar
fells the first companion instead, gone that many seconds) and `petMost` (above 0 the roster holds at most that many; the
rest wait on the bench). A stat's `when` may be `pets_gone` (the pack is down, or the
beast fell that way). A resource rule `on_tandem { amount }` gives `amount` a Tandem blow, and with it casts, hits and
companions generate nothing else. A branch row may carry `effects`, held by its main-branch characters. `pvp.json` `pet`
(0.17) is the share of a companion's or soldier's hit a player takes.

One row of each:

```jsonc
// skills.json: the toggle (forks: fanFoes 3 + fanRadius 2.5 + fanLess 0.3 · chaseRadius 10 + chaseFree 3 + drain set 8)
"behavior": "command", "targeting": "self", "params": { "order": 4, "castTime": 0.3, "cooldown": 1, "radius": 10, "taunt": 2, "closeMore": 0.25, "drain": 6 }
// skills.json: the ram (forks: stopFirst 1 · stun set 0 + readySwap 1)
"behavior": "command", "targeting": "enemy", "range": 13, "params": { "order": 3, "cooldown": 8, "castTime": 0.35, "length": 10, "width": 1, "petStrike": 1.5, "stun": 1.5 }
// skills.json: sketch_mastiff (the other three take `sketchButton` alone)
"params": { "cooldown": 2, "castTime": 0.6, "count": 1, "pounceStun": 1, "sketchButton": 1, "greatSize": 0.5 }
// branches.json: the Great Beast, and the Pack's Lash
{ "id": "great_beast", "resource_rules": [{ "on_tandem": { "amount": 30 } }], "effects": [{ "stat": { "stat": "greatBeast", "value": 1 } }] }
{ "id": "pack", "effects": [{ "param": { "skill": "lash", "key": "callIn", "op": "set", "value": 40 } }] }
// key_passives.json
{ "id": "pack_leader", "effects": [{ "stat": { "stat": "petSlots", "value": 1 } }, { "stat": { "stat": "sharedLife", "value": 12 } }] }
{ "id": "great_beast", "effects": [{ "stat": { "stat": "beastInstead", "value": 45 } }, { "stat": { "stat": "dmgBasic", "value": 0.6, "more": true, "when": "pets_gone" } }] }
```

A **companion** (`pets.json`, the Tamer, [variety.md](../docs/content/variety.md)) is `{ id, attack: melee | ranged |
mend, element, life: [base, per level], damage: [base, per level], armor: [base, per level], speed, range, radius,
attack_time, cooldown, taunt, resummon, cap, pencils, scale, perk?, pool?, fade?, weapon_share? }` (text
`pet.<id>.name`, `.desc`; at most 8 rows). `perk` is `cleave` (melee only), `pierce` (ranged only), `burst` or `shield`
(mend only): the Tamer aspect it reads (#203). `pool` (format 32, #189) is `pet` (the default: a roster companion, with a
positive `resummon` and no `fade`) or `sketch` (a **sketch soldier**: a positive `fade` in seconds, no `resummon`, no
`perk`, not `mend`; its `cap` counts apart from the roster). `weapon_share` (default 1) is the share its hits take of the
minion weapon share.

A `summon` skill names its `pet` (and only a `summon` skill, or a `command` with `eraseSketch`, has one: the soldier
it draws over a kill); `count` sketches that many. A summon of a `sketch`
pet may also name an `escort` (a second `sketch` pet; `escorts` is how many) and read `duration` (instead of the kind's
`fade`), `outside` (outside the caps), `toughness` (more life), `threat`, `petRange` (reach multiplier), `slow` and
`slowDur` (its hits slow) and `inkBurst` (it bursts as it fades or falls, for this share of its damage). A `command`
skill reads `order` (0 attack its target, 1 heel, 2 pounce), `potency` and `duration` (companion attack speed), `pct`
(mend) and `barrierPct`/`barrierDur`; a `rally` skill reads `more`, `potency`, `duration`, `pct`, `revive` (sketch the
fallen now), `solo` (the first companion only) and the barrier pair. The stats `petDamage`, `petLife`, `petSlots` (each
point opens a roster entry, at most 3), `petHaste`, `petSolo` (with one companion out) and `petCrit` scale them, and
`petCleave`, `petPierce`, `petBurst`, `petShield` are the perk values; the skill tag `minion` marks companion skills.

More parameters from the Tamer kit (#263). A `melee` with `point` leaves the first foe it strikes Pointed (status
`pointed`) for that many seconds: the caster's companions go for it and hit it harder, one foe a caster. `petStrike`
has the companions within reach of that foe each strike it at once for that share of their hit, and `genPerPet` is
resource for each that did. A `command` with `order` 2 pounces: every companion leaps at the target (`petStrike`, and
`pileOn` more for each that leapt before it); `petFollow` 1 leaps the caster too. `perOut` adds attack speed for each
companion out, beside `potency`; `slow` and `slowDur` make their hits slow meanwhile. A `leap` reads `petFollow` 1
(the companions land beside the caster) and `trail`. A `rally` with `consume` and `perUnit` boosts companion damage by
the resource it spends, `share` gives the caster that part of the boost as the `boldstrokes` status, and `escorts` of
its `escort` come as **guests** for the `duration`: soldiers outside the roster's cap. A rally's `escort` is a
companion that is not a sketch. The params `petMore` (more of what the kind does), `toughness`, `pounceStun`, `blind`
(a mend kind: the share of basic attacks that Blinded monsters miss) and `taunt` on a roster kind's `summon` skill hold
for every companion of that kind. The stats `commandThrift` takes that share off resource costs for each roster
companion out (90% at most), with `soloPoint` a lone companion's hits leave their foe Pointed, and `tandem` is the
weapon share of the blow struck when the avatar and a companion hit one foe within 0.6 s.

A **story companion role** (`companions.json`, [mmo.md §13.10](../docs/specs/mmo.md); format 31) is
`{ id, body, nodes }`: exactly 3 rows (`guard`, `archer`, `mender`; text `companion.<id>.name` and `.desc`, and
`companion.corvin.name`). `body` has a pet's fields without `perk` (its `cap` and `pencils` are not used). `nodes`
(3..=5) are `{ id, effect: life | damage | armor | haste | taunt | mend | cleave | pierce | shield, value, requires? }`
(text `companion.<role>.node.<id>.name` and `.desc`): `value` is a fraction, `requires` lists indices of earlier
nodes, any one of which opens it. `cleave` needs a melee body, `pierce` a ranged one, `mend` and `shield` a mending
one. Saves name roles and nodes by id. The flag `companion_corvin` unlocks the companion.

A **notebook** (`notebooks.json`, issue #195) is `{ id, pages: [page keys], title, elite, chest }`: 3–8 torn pages
in reading order (text `notebook.<id>.name`, `.place` and `.page.<page>`), the `titles` row a character earns when it
holds them all (one title per notebook), and the chance of a page per earning avatar on an elite or boss kill
(`elite`) and on a dungeon or rift clear (`chest`). At most 32 notebooks. Saves name a page `<id>.<page>`, so pages
may be added at the end but never renamed.

An **achievement** (`achievements.json`, mmo.md §12.8) is `{ id, goal: { kind, target }, title?, gold? }`: at most 64
rows, each with a `target` above 0 and a title, a small gold reward (up to 50,000) or both. No two share a title. Text:
`achievement.<id>.name` and `.desc`. Saves name achievements by id, so a row may move but not change its id.

`progression.json` gives `xp_to_next(l) = round(xp_base · l^xp_exp)`; the compiler writes the table so the sim never
calls `powf`. Its blocks `mastery` (`cap`, `growth`; the compiler also writes the mastery xp table
`xp_to_next(cap) · growth^m`), `rested`, `respec` and `meditation` tune mmo.md §13.1–§13.3. `waystone` is
`{fare_per_zone, cast_s}`: a jump from away from a waystone costs `fare_per_zone × zone distance × level` gold after
a channel of `cast_s` seconds (§13.8). The compiler writes both numbers to `content-story.ts`, so the map shows the
same price. `repeat_xp` is the quest xp by the character's level (mmo.md §12.6b): `bands` (`[{levels: [first, last],
mul, once?}]`, every level once, both in 0–2) multiplies the xp of bounties, quests with a `repeat` and event tiers by
`mul`, and that of one-time quests by `once` (1 if left out), never gold or items, and `board` (`{per_day, counter}`) is how many finished bounties a day pay xp and the
daily character counter that holds them. The compiler writes the bands to `content-ids.ts` for the reward previews.
`cup` is
`{quest, event, rift, war_kill}`, the house cup points a character earns (§11.4), and `arena` is
`{ilvl, wait_s, countdown_s, fight_s}` (§15.8).

There are three `houses`: `{id, color, min_level, holding, holding_repair_off?, holding_ghost_stock?}`, where
`holding` is the status a member carries in a territory the house holds (§15.7). There a member also pays
`holding_repair_off` percent less for repairs (0 to 100), and with `holding_ghost_stock` the first row of a smith's
or alchemist's stock is a legendary (the First-Draft ghost-shop). A **territory** is a placed zone with `territory: {window: [min, max], hooks:
[[x, z]]}`: the levels that join its war and 1–3 capture points, from the zone's centre.

`xp_scale.json` is a list of `{levels: [lo, hi], scale: [at_lo, at_hi]}` rows covering `1..=level_cap` in order: the
multiplier on a monster's kill xp by its level, linear inside a row. It is the knob for the grind's pace
([grind.md](../docs/story/quests/grind.md) §1); `crates/sim/world/tests/pace.rs` checks the result.

A training spot is `{ id, zone, level: [lo, hi], at: [x, z], r, pack: [{monster, rank?, weight}], pack_size:
[min, max], packs, respawn_s, night? }` (mmo.md §13.2). `at` is in world coordinates, like areas; the circle lies in
its zone's square, the levels in the zone band, `respawn_s` is 20–40, and every placed zone has 4–8 spots that cover
its band without the `night` ones. Pack members are `normal` or `elite` (not `boss`), a pack has at most 8 monsters,
and `packs × spot_rules.party_max` is at most 24.

`spot_rules.json` is how the sim fills every spot (mmo.md §13.2): `{ active_radius, despawn_radius, party_margin,
party_step, party_max, channel_cap, elite_chance, elite_night_bonus, champion_chance, champion_size, elite_min_level,
pack_spread, spawn_clearance, ambient_margin, treasure_chance?, treasure? }`. A spot is filled while an avatar is within `active_radius` of its
centre and idle packs are removed past `despawn_radius`. With `n` parties within `party_margin` of the circle it keeps
`packs × min(1 + party_step·(n−1), party_max)` packs; all spots of one zone instance hold at most `channel_cap`
monsters. A new pack of level `elite_min_level` or more is a champion pack with `champion_chance` (`champion_size`
elites of one kind and the same affixes), else has an elite leader with `elite_chance + elite_night_bonus·night`. A
change to the elite or champion chances moves the numbers of `pace.rs`. A pack that is neither also brings the
`treasure` monster along (one more member at the pack's level) when the same roll falls in its top `treasure_chance`
(at most 0.05); the treasure monster has a `flee` special and a `spill`.

A **look** is `{ id, kind (tunic | hair | face | hair_style | cloak), rgb?, shape?, house? }`: `rgb` is the pencil of
a tunic, hair colour or cloak, `shape` the renderer's variant (a face, a hair style or a cloak cut) and `house` marks a
cloak that members of that house wear in place of the one they picked. A **mastery board** is `{ id, class? }`: with a
`class`, only that class may spend points on it. The boards hold at most 128 nodes together.

`vendors.json` is `{ buy_markup, smith: {size, slots}, alchemist: {size, slots}, tiers: [{tier, max_ilvl, rarity:
[common, magic, rare], bases}], gamble: {base, per_level}, tonic_seconds_per_gold, refill_per_charge,
potion_tiers: [{gold, needs: [{material, count}]}], studio_stock?: [{min_rep, rarity}] }` (mmo.md §13.5).
`studio_stock` tiers rise by `min_rep` (no more tiers than a stock has rows): each tier a sorted character's house
reputation reaches pins one stock row, from the end, to its rarity. A zone's `vendor_tier` picks the tier; stock is
rolled at the buyer's level up to `max_ilvl`. A stock has at most 8 rows and, from bases without `zones`, something
for every class at every tier; a regional base in a tier's list is stocked only in its own zones, so one of them has
that `vendor_tier`. `refill_per_charge` and `potion_tiers` have 5 rows.

`monster_rules.delves` is `[{theme, trash, boss}]`, one row per dungeon theme (0 crypt, 1 cave): the monsters of a
keyed dungeon and of a boss lair of that theme.

A mastery board is `{ id, class? }`: with `class`, only that class spends points on it and its ranks count for that
class only. A mastery node is `{ id, board, kind: small | rare, max, requires_points?, effects }`: one point per rank, only
unconditional `stat` effects, `requires_points` counts points on other nodes of the same board, at most 64 nodes in
all. Saves name nodes by key.

## Endgame

`tiers.json`, `keys.json` and `bosses.json` hold the numbers of [mmo.md](../docs/specs/mmo.md) §14. What a tier
number does to loot and XP is code, not content (`rb_sim_world::rpg::items::WorldTier`): item quality, rarity
weights, greater affixes and the XP multiplier.

- **World tiers** (`tiers.json`, exactly 4 rows with `tier` 1–4 in order): `{id, tier, level?, flags?, monster_hp?,
monster_atk?, level_floor?, elite_chance?, elite_affix_mul?, boss_phase?, drops?}`. `level` and every one of `flags`
  unlock the tier at the town statue, and tiers open in order. `boss_phase` is a boss phase (below) every boss of the
  tier gets besides its own. `drops` is `{key_elite, key_boss, scrap_elite, scrap_boss}`: chances per elite or boss
  kill of a dungeon key, and of one `study_scrap` material.
- **Key affixes** (`keys.json`, at most 16 rows): `{id, loot_bonus, effect}`. A saved key names its affixes by key;
  in the sim, row `i` is bit `i`, and the `loot_bonus` of a key's affixes add up. `effect` is one of
  `{"overdraw": {hp_mul, affixes}}`, `{"death_patch": {on (elite | any), r, life_s, mult, element}}`,
  `{"grudge": {r, atk_mul, speed_mul}}`, `{"floor_bursts": {every_s, warn_s, count, r, mult, element}}` or
  `{"erasure": {heal_cut}}`.
- **Bosses** (`bosses.json`): `{id, monster, level, rule}`, at most one row per monster. `rule` is
  `{"world": {event, contribution, hp_per_player, max_players, warn_min, level_below, level_above}}` (at most 8 rows;
  `contribution` is the share of its max HP a player deals to get loot, once a day per boss) or
  `{"lair": {tier_min, material, count, unique_chance, theme}}` (`level` is the character level that may summon it).
  A boss's phases are on its monster row. `mount` (format 36) names the boss's own mount, a `special` mount base:
  each avatar that earns the boss's loot rolls it at `item_rules.mount.own_chance`.
- **Rifts** (`rifts.json`, one object, mmo.md §14.3): `unlock_tier` (the world tier a character must have unlocked)
  and `tier` (the tier every rift runs on); `time_limit_s`, `max_s` (the instance closes this long after the run
  began) and `close_s` (and this long after the guardian fell); `level_factor` (monster HP and attack per keystone
  level); `hall_pack`, `elite_chance`, `elite_points` and `need_share` (the progress bar); `gain` (`[{left_s,
levels}]`, ascending from `left_s` 0: the keystone levels a clear in time gives); `key_material` (what opens a
  normal rift), `key_elite` and `key_boss` (its drop chances on `unlock_tier` and above); and `rewards` `{gold,
gold_per_level, gems, gem_upgrades, upgrade_chance, legendary_chance, legendary_per_level}`; `affix_levels`
  (ascending keystone levels, at most 3: a keystone rift of at least the n-th one runs n `keys.json` affixes, picked
  from its key); `weekly` (#198) `{level, affixes, gold, gems, counter, top, title}`: the weekly rift's fixed level
  and key affix count, the chest of its first clear in a week (gold, first-grade gems; `counter` is a character
  counter with a weekly reset that marks it paid), and the top `top` of a week's overall board who get the title
  `title` by mail. A rift's guardian is
  the boss of its theme's delve roster. World tiers II and III also need the flags `chapter_3` and `chapter_5`
  (`tiers.json`), which the capstone quests `m6_09_not_him` and `m8_02_the_gutter` set.
- **Nemeses** (`nemesis.json`, one object, mmo.md §14.10): `max_active` (1 to 3 per character; 0 turns them off),
  `levels` (added when it is made and each time it kills its owner again, at most 10) and `extra_affixes` (elite
  affixes added to the killer's own, at most 2); `days` (it gives up after this long); `respawn_s` (the wait before
  it comes back after it was slain by another player or lost its owner); `near` and `far` (metres from its owner it
  appears at, `far` at most 80); `names_first` and `names_second` (how many name halves the text has); `counter` (a
  character counter that counts nemeses slain) and `title`, granted at `title_at`; the reward: an item of
  `reward_rarity` (`rare` or `legendary`), legendary instead with `legendary_chance`, and `gold`.
- **Scrapers** (`scraper_rules.json`, one object, mmo.md §11.9; content format 50): the hostile faction's numbers, in
  metres and seconds. `levels` (first and last level of one that may hunt); `monster` (the row a slain one pays as, at
  its own level, as an elite; the row never spawns). A hunt: `hunt_range`, `target_life` (the player has more than this
  share of their life), `warn_s` (the warning), `rest_s` (the player is left alone after one), `hunters` (Scrapers on
  one player, 0: no hunts), `join_range` (a calm one this near a player who provoked another may join). Its end:
  `escape_range` for `escape_s`, `retreat_range` (the player ran this far from where it began, or from where they last
  hurt it), `outmatched_range` (a provoked one of a higher level stops there), `quiet_s` (no blow
  for this long). Blows, both ways: `dealt` and `taken` (the shares a player takes of its blows, and it of a
  player's); `blow_cap_player` and `blow_cap_scraper` (the most one blow takes of that one's full life, blows soon
  after it less and less); `pace_player` and `pace_scraper` (the share of that full life blows can take a second);
  `per_level` (what each level the player is above it adds to the two of the Scraper).
  `cargo test -p rb_sim_world --test scrapers -- --nocapture` prints how long fights last.
- **Ink flood** (`ink_flood.json`, one object, mmo.md §14.11; content format 30): `floods`, one per level band:
  `{schedule, zones}`, where `schedule` is `{"every": {minutes, offset}}` and each occurrence floods the next zone of
  the list (no `floods`: off). Every flood has the same `minutes`, which divides a day, and the offsets are at least
  `duration_s` apart, so two floods never run at once (the saved ink is keyed by the flood's start minute). A zone is
  in one list only, is not `safe` and has training spots (its chests stand around them). `duration_s` (at least 60);
  `warn_min` (the announcement, below `minutes`). `density`: `ambient_cap_mul` (1 to 2), `ambient_pack_add`,
  `spot_pack_add`, `spot_extra_packs` (each at most 4) and `elite_chance` (added, at most 0.5). `ink`: what a kill
  pays by rank (`normal` ≤ `elite` ≤ `boss`). `chests`: `count` (1 to 6), `cost` (ink), `range` (1 to 8 m), `gap`
  (metres between two chests), `legendary_chance` and `rare_chance` (the rest is magic). After a change to the zones,
  the spots or the chest rules, check that every zone still places all its chests:
  `cargo test --release -p rb_sim_world --test ink_flood -- --ignored`.
- **Golden hour** (`golden_hour.json`, one object, mmo.md §14.12; content format 52): daily peak hour with boosted kill
  XP and scheduled world-boss appearances. `schedule` (`{"daily": {at}}`, `at` in `0..1440` UTC minutes), `duration_s`
  (60..86399; `0` with empty `bosses` turns it off), `warn_min` (1..60, minutes before start), `xp_mul` (in `(1.0, 5.0]`,
  multiplies kill XP only), and `bosses` (`[{event, schedule}]`, each a `daily` schedule strictly inside the golden
  hour window naming an open normal-PK event in a zone with `min_level <= 10`).

## Seasons

`seasons.json` (mmo.md §14.5, P26): one row per season, `{id, number, starts, ends, journey, ladder, cup_title}`.
`number` is the realm of its characters: 1, 2, … in row order. `starts` and `ends` are UTC times written
`YYYY-MM-DDTHH:MM:SSZ`; seasons follow each other without overlap. The sim does not read this table: the API's
`rb_mod_characters::domain::season` mirrors it (a test keeps the two in step) and the job `season.merge` copies the
rows into Postgres.

- `journey` (at most 16 goals): `{id, goal, gold, title}`. `goal` is `{"level": n}`, `{"world_tier": n}`,
  `{"mastery": n}` or `{"keystone": n}` (a rift of that level cleared). A seasonal character that reached a goal
  claims its reward once, by mail: `gold`, a `title`, or both (one is needed).
- `ladder`: `{board, top, title, item?}`, one per board (`level_race`, `rift_solo` (its top `top` per class),
  `rift_party`, `mastery`), `top` 1–100. The ladders of a season freeze when it ends and the title goes out by mail.
  `item` (format 25) names a mount base as the board's reward; its delivery is not built yet (docs/decisions.md).
- `cup_title`: the title every member of the house that won the season's house cup gets by mail.

## Items

The design is in [docs/content/variety.md](../docs/content/variety.md).

- **Bases** (`item_bases.json`): besides the reference's fields, `form` is the silhouette family the client draws
  (mesh and icon; a closed set, each for one slot and weapon type), `tint` its pencil, `levels` `[min, max]` the
  item levels it drops at (`[1, 99]` when left out) and `zones` the only zones it drops in (anywhere when left out).
- **Uniques** (`uniques.json`): `min_ilvl` and `max_ilvl` (99) bound them; `zones` and `monsters` are their sources
  (drop in those zones or from those monsters; both empty: anywhere); `mark` and `tint` are the ornament added to the
  base's silhouette; `set` names the set the piece belongs to.
- **Sets** (`item_sets.json`, at most 16): `{id, house?, color, bonuses: [{pieces, effects}]}`. The pieces are the
  uniques that name the set (2–6, wearable together). A bonus is active with `pieces` or more distinct pieces worn;
  a number `x` in its effects is 1. Text: `item_set.<id>.name` and `item_set.<id>.bonus.<n>` (`n` from 0).

- **The forge** (format 55, mmo.md §13.6): `item_rules.crafting` is `{ upgrade_chance: [percent per target level,
from +1; 1 to 15 of them, their number is the maximum upgrade], upgrade_drop_at, upgrade_gate_at,
upgrade_gate_chapter, upgrade_stat_pct, ward_material, socket_material, gem_combine_count }`. `upgrade_stat_pct`
  (format 56) is the share of its base numbers (damage, armor, implicits) an item gains per upgrade level. From `upgrade_drop_at` a failed upgrade
  drops a level unless a `ward_material` is spent; upgrading to `upgrade_gate_at` and above waits for the done flag of
  the chapter before `upgrade_gate_chapter`; a new socket takes one `socket_material`. The sim and the web forge read
  the same rows.
- **Mounts** (format 25, mmo.md §13.3): a base with `kind` and `slot` `mount` and a form `steed`, `stag` or
  `quillbird`. It has no `dmg`, `armor`, `speed`, `hands`, `type` or `implicit`, and no unique sits on one; `special`
  keeps a mount out of drops and stock (the ladder's). `item_rules.mount` is `{ speed: [5 bonuses, common to unique,
rising, in (0, 1]], elite_chance, boss_chance, own_chance, drop_rarity: [[magic | rare | legendary, weight]],
boss_pity? }`: the chance an elite or a world boss drops a mount, a boss its own mount (`own_chance`, format 36,
  `bosses.json` `mount`), and the rarity of a dropped one. A mount base may have a `trim` (format 36), its second
  pencil (saddle cloth, mane, antlers or feathers); only a mount has one. `boss_pity` (format 35) is
  `{ counter, step }`: each world boss kill without a mount adds `step` to that character's next chance, counted on a
  character counter that never resets and cleared by a mount. `vendors.mounts` (format 35, was the single `mount`) is
  a list of `{ base, price, level, zones }`: the smith of those zones sells each non-special mount, common and bound,
  from `level`, after its rolled stock. A quest that gives a mount base gives it bound.

The compiler checks that a form fits its base's slot and type, that bands are ordered, that every source zone is
placed and its level band meets the item's, that sets can be worn and their bonuses rise, and that item and unique
rows (512) and looks (255, so a look id and a cloak's `id + 1` fit a byte) fit an avatar's appearance.

## Quests

```text
quest   { id, kind, level, chapter?, giver, turn_in?, requires?, repeat?, group?, timer_s?, stages, rewards?, fail_if?, bounty? }
stage   { id, objectives (1–4), mode? (all | any | in_order), requires?, on_enter?, on_complete?, next }
objective { kind, count?, area?, show_on_map? }
next    = {"stage": id} | {"by_choice": [{choice, stage}]} | "done"
```

- `kind`: `main`, `side`, `chain`, `explore`, `bounty`, `escort`, `puzzle`, `coop`, `raid`, `event`, `daily`, `weekly`,
  `pk`, `faction`, `world_boss`, `cargo`, `treasure`.
- `giver`: `{"npc"}`, `{"board": site kind}`, `{"auto": condition}`, `{"area"}`, `{"item": item}`, `{"event"}`.
- `repeat`: `"once"`, `"daily"`, `"weekly"`, `{"cooldown": seconds}`. `group`: `"solo"`,
  `{"party": {min, max, shared_credit}}`, `{"raid": {min}}`.
- Objectives: `kill` (monster, tag or rank), `kill_player`, `collect`, `deliver`, `talk`, `signal`, `reach`,
  `discover`, `interact`, `puzzle`, `escort`, `defend`, `survive`, `clear_dungeon`, `clear_rift`, `craft`,
  `reach_level`, `use_skill`, `contribute`, `reputation`, `hold`, `carry` (`fragile`: an evade breaks it), `bounty`,
  `quests_done` (`kind?`: turn in `count` quests while the stage is active). A `kill` with an `area` counts a monster
  that dies there or was spawned there. An `escort` may set `alone_s` (60 by
  default). A stage's `requires` holds it open until the condition holds (its objectives count either way).
- Objects (`interact`, puzzle elements): `lever`, `rune`, `altar`, `door`, `plate`, `mirror`, `lamp`, `stone`, `dig`,
  `chest`, `banner`, `board`, `book`, `bell`, `easel`, `painting`, `rope`, `bed`, `grave`.
- Conditions: `always`, `all`, `any`, `not`, `level_ge`, `class_is`, `house_is`, `realm_is`, `world_tier_ge`,
  `chapter_ge`, `quest_state`, `flag`, `item_count_ge`, `party_size_ge`, `in_area`, `world_hour_in`, `pk_points_le`,
  `guild_rank_ge`, `event_phase`, `rep_ge` (a level is 100 points), `escort_lost`, `counter_ge` / `counter_lt`
  (`{counter, n}`).
- Actions (stage enter and complete, dialogue): `spawn` (`at` an area, `"owner"` or a path start; `visibility`
  `instance`, `party` or `personal`), `despawn`, `give_item`, `take_item`, `give_gold`, `xp`, `set_flag`,
  `clear_flag`, `start_dialogue`, `start_event`, `teleport`, `open_door`, `mark_map`, `unlock_waystone`, `grant_boon`,
  `play_cue`, `pk_points`, `faction_rep`, `offer_quest`, `signal` (completes a `signal` objective), `choose` (picks a
  `by_choice` branch), `counter_add` (`{counter, n}`, clamped to `0..=max`), `fail_quest`.
- Rewards: `xp`, `xp_pct` (of the level), `gold`, `item`, `roll` (rarity, slot, count), `flag`, `title`,
  `faction_rep`, `pk_points`, `boon`, `choose` (the player picks one), `chance` (`{pct, reward}`, 1–100 %),
  `per_counter` (`{counter, pct, reward}`: the amount of an `xp`, `xp_pct`, `gold` or `item` reward times
  `1 + pct / 100 × counter`).

The client's copy of the quests (`content-story.ts`, not `content.bin`) also carries what the compiler works out for
the words and the marks: a stage's `id`, an objective's `foes` (the monsters a kill counts or a collected material
drops from, nearest the objective's area or the stage's spawns first, then by drop chance), `enemyHouse` (a
`kill_player` that counts only another house) and `near` (for a kill or
collect with no `area`, the first area the stage spawns one of its foes in), and an area's `dir` (which of eight
compass points it lies from its zone's town, `""` inside it).

**NPCs** (`npcs.json`) stand at the centre of their `area`; `at: [dx, dz]` moves one off that centre so the NPCs of
one area (the market's smith, alchemist, jeweller and clerk) do not share a point.

An NPC with `ally: {damage, reach, every_s}` is a quest companion (mmo.md §12.4): it stands only where a spawn group
puts it, follows the avatar it was spawned for, and strikes monsters within `reach` for `damage` × that avatar's level
every `every_s` seconds. The blow counts as the avatar's. It takes no damage.

**Cues** (`cues.json`): `{id, kind: hint | cutscene | sound | music | camera, beats?}`. A cutscene's `beats` (at most 8)
are `{text, speaker?, focus?, secs?}`: an explicit text key (like a dialogue line, `{under_name}` and the other hero
slots included), the NPC who says it (none: narration), where the camera looks (`"hero"` by default, `{"npc"}` or
`{"area"}`; the client keeps to the hero when that is far off) and the seconds before the next (1–12, 5 by default).

**Counters** (`counters.json`): `{id, scope (character | account | world), reset (never | daily | weekly | season), max}`.
A character counter lives in the character's quest log (account counters too, for now), a world counter in the zone.
Daily and weekly counters read 0 in a new day or week (00:00 UTC, Monday).

**Zones** may give `at: [zx, zz]`, the overworld coordinates of their `ow:<zx>:<zz>` instances: a zone room runs the
areas, NPCs and events of the content zone placed there. All 49 launch zones are placed
([saga](../docs/story/saga.md#the-map-7--7-zones-and-level-bands)).
`jail: true` marks the jail (mmo.md §15.6): the `jail` zone key runs that zone as a dungeon room, at most one zone sets
it. An area shape may be `{"entrance": {r}}`, a circle around the start room of a dungeon terrain (the jail's desk).

An area's `pvp` (`safe | normal | war | pve | arena | duel`) overrides its zone's where it lies (mmo.md §15.4). A
**duel ground** is an area of kind `duel` with `pvp: "duel"` (format 19, §15.12): only accepted duels between two
players standing in it hurt, and no monster spawns in it. It is a placed circle of radius 6–24 that overlaps no other
placed area or spot of its zone. Every zone whose own `pvp` is `safe` (Hearthmere) needs one; `duel` is never a
zone's or an event's policy. Give it an `area.<id>.name` like any area: the zone map shows it.

Items are `{"base"}`, `{"material"}` or `{"unique"}`.

## Dialogue

```text
dialogue { id, entries: [{if?, node}], nodes: [{id, speaker, text, actions?, choices?}] }
choice   { text, show_if?, actions?, goto: {"node": id} | "end" }
```

Talking to an NPC opens the first entry whose `if` holds; the last entry has no `if`. The server holds the graph and
the text keys, never the text.

## Repeatable content

- **Events** (world events, world bosses, house wars): `{id, zone, area, zones?, zone_pick?, instance?, gate_s?, schedule, duration_s, quest, requires?,
scoring, tiers, pvp?, success_flag?, memory?}`. `zones` adds extra `{zone, area}` places (run at once when `zone_pick`
  is `"all"`, or rotating hourly when `"by_hour"`). `instance: {theme, max_players}` runs the event inside dedicated
  `ev:<zx>:<zz>:…` event instances, with `gate_s` opening the entry gate before start. `schedule` is
  `{"every": {minutes, offset}}`, `{"daily": {at}}`, `{"weekly": {day, at}}`, `{"world_hour": {from, to}}`,
  `{"counter": {counter, at}}` (a world counter reached `at`; the start resets it) or `"trigger"` (times in minutes
  after 00:00 UTC). The event's quest (giver `{"event"}`) holds its phases as stages, shared by everyone who joined
  (alive in the area while it runs); `scoring` turns `damage`, `kill`, `heal`, `defend`, `capture`, `deliver`,
  `player_kill` or `objective` into points, a `contribute` objective counts everyone's points, and at the end the best
  tier each member reached pays (`rank_le`: only the best n scores of the run; `time_left_mul`: scales rewards by
  `1 + time_left_mul · remaining_fraction` on early completion). Success sets `success_flag` (a world flag).
  An instanced event needs an `every`, `daily` or `weekly` schedule, `gate_s` 1..=1800, `max_players` 1..=20, no
  extra `zones` and no `success_flag`; give its quest's areas a `site` or `"zone"` shape (circles are overworld
  coordinates). `heal` scores nothing yet. At most 64 world flags and 16 world counters.
- **House wars**: an event with `war: {radius, capture_s, retake_s, cooldown_s, victim_s, capture_pts, hold_pts,
kill_pts, full_pts, cup_points}` (mmo.md §15.7, §15.11). Every place is a territory, the schedule is `daily` or
  `weekly`, `pvp` is `"war"`, there is no `instance`, and a territory has one war. Its quest's one phase never
  completes by itself (a `contribute` objective): a war ends at its time.
- **Boss phases** (`monsters` `phases?`): up to 4 phases descending by `hp_pct`, each `{hp_pct, special?, speed_mul?,
atk_mul?, summon?, summon_count?, hazard_r?, hazard_s?, hazard_element?, enrage_s?, barrier_pct?, bursts?, burst_every?,
burst_r?, burst_warn?, burst_mult?, burst_element?}`. `barrier_pct` is a barrier (share of max HP) put up on entering
  the phase. `bursts` circles of radius `burst_r` land on the floor round the boss (the first under its target) on
  entering the phase and every `burst_every` seconds (0: once), each drawn `burst_warn` seconds ahead and then hitting
  for `burst_mult` of the boss's attack. When absent, bosses use the default half-health enrage and summon. A world
  tier's `boss_phase` takes the same shape and the same checks.
- **Monster variety** ([docs/content/bosses.md](../docs/content/bosses.md)): a monster's `special.kind` is one of
  `leap`, `charge`, `cloud`, `shot`, `slam`, `guard` and the newer `volley` (params `count`, `spread`, `speed`, `r`,
  `life`), `summon` (special `group`, param `cap`), `burrow` (`r`), `frenzy` (`r`, `hold`, `haste`) and `bulwark` (`r`,
  `hold`, `block`), and `flee` (params `life`, `r`, `speed`), a whole behaviour rather than a move: the monster never
  attacks, runs from the nearest avatar within `r` at `speed` × its speed once it notices one or is hit, and vanishes
  `life` seconds later (its `every`, `min`, `max`, `windup` and `mult` are unused). `archetype` names the pencil silhouette (28 more were added, see `variety-archetypes.js`; the
  compiler writes `MONSTER_LOOK` for the client from it). `near_special` (format 38, optional) is a second move of the same shape, used when
  the target is outside the first one's `min`..`max` and inside its own (the Bristlehog's burst); the two share one
  timer, each setting its own `every`. It needs `min` < `max`, is not a `flee` or a `bulwark`, and a `flee` monster has
  none. A `slam` may name `arc`, the degrees it opens ahead of the monster (none: all round), and `stun`, the seconds it stuns
  whom it hurts. A `cloud` may name `burst`: it lands with a blow of `burst` × the attack in its circle, and the cloud stays (its ticks use `mult`). `still: true` (format 39, optional) is a monster that stands where it spawned until it notices someone (the Lock-Box). `drop_unique: {unique, chance}` is a boss's own unique: each
  eligible player rolls it on the kill. Text key `monster.<id>.lore` is the boss's one-line lore. `spill: {chance,
drips, gold: [lo, hi], mat, chests, gems: [lo, hi]}` is a treasure creature's loot and goes with a `flee` special: a
  hit from a player spills one drop for that player with `chance` (one of the row's `mats` with `mat`, else gold that
  scales like the normal gold roll), at most `drips` while it lives; each player who earns the kill gets the normal
  roll, `chests` chest rolls at its level and `gems` first-grade gems into the gem pouch.
- **Bounties**: templates `cull`, `gather`, `elder`, `scout`, `delve` with a target pool or site pick, a need formula
  (`need`), `xp_pct` (the share of the level it pays, at most `quest_xp_k`, times the `repeat_xp` band) and a gold
  formula (the reference `bounties.ts`). `board.json` lists the board's slots; a `bounty` quest with
  a `"bounty"` objective takes its target and rewards from its template.
- **Puzzles**: `{id, kind (order | toggle | plates | match | quiz), area, elements: [{object, at}] (≤ 32), solution,
reset_on_fail?, bell_s?}`; `solution` is `{"fixed": [indices]}` or `{"seeded": {len}}` (drawn per owner). `order`:
  use the elements in the answer's order; `toggle`: the lit set is the answer; `plates`: the owners stand on exactly
  the answer's elements; `match`: each element cycles through `elements.len()` states to the answer's (a fixed
  answer names one state per element); `quiz`: every `bell_s` seconds the element an owner stands on answers the
  next question (text `puzzle.<id>.q.<n>` in `en.json` and `vi.json`), and the `puzzle` objective's `count` is the right answers needed. Never
  sent to the client.
- **Daily pools**: `{id, quests, pick, period (daily | weekly), requires?}`: each character gets `pick` of `quests` per
  period, by hash.

## What the compiler checks

- Every key resolves, every id is unique, every derived text key exists and no text is empty; translations pass the
  checks under [Languages](#languages). A file or folder no
  table reads (`quest.json` for `quests`) is an error; `gen/` and `*.md` are allowed.
- Classes: start and bar skills belong to the class. Passives: `max` ≥ 1.
- Branches: a class has none or exactly three, and is not a class with a `start_level`; `basic` is a basic skill of the branch
  or the trunk; `first` is the branch's own, neither basic nor ultimate; start and bar skills are trunk; every ultimate and
  key passive of such a class names a branch; a row's branch is of its own class.
- Quests: a `quest.<quest>.hint.<stage>` key names an existing quest and one of its stages; 1–16 stages of 1–4 objectives; every stage is reachable from the first and can reach `done`; `by_choice`
  choices are distinct; `reach`, `survive`, `hold` and `carry` name an area; an escort has a `fail_if`; a `signal`
  objective has a `signal` action somewhere; a `contribute` objective names its own event; no prerequisite cycles
  (through `quest_state`); xp rewards and actions stay within `quest_xp_k · xp_to_next(level)` (`xp_pct` within
  `quest_xp_k`); `daily` and `weekly` kinds repeat that way; `bounty` kind ⇔ a bounty template; event givers match.
- Dialogue: 1–255 nodes, every node reachable, the last entry unconditional, and every choice that grants something
  (items, gold, xp, boons, PK points, reputation) has a `show_if` the server can check. A `quest_giver` NPC has a
  dialogue. No chain of `start_dialogue` actions on nodes leads back to a node that is already opening: node actions
  run while the node opens, so the sim would recurse until the game process dies. This holds whatever the conditions
  say. `start_dialogue` on a choice is free to loop, because the player drives it.
- Cues and allies: only a `cutscene` or `camera` cue has beats, at most 8 of 1–12 seconds; an ally has positive
  `damage` and `reach`, `every_s` ≥ 0.2, and a spawn group that brings it on.
- Duel grounds: kind `duel` ⇔ `pvp` `duel`; a placed circle of radius 6–24 clear of the zone's other areas and spots;
  one in every `safe` zone; no zone or event with `pvp` `duel`.
- Houses and wars: exactly three houses; a territory is a placed zone with a `window` within the level cap and 1–3
  `hooks` inside the zone; the war rules above; `arena` has positive `ilvl`, `wait_s` and `fight_s`.
- Events: one per quest, area inside the zone, tiers by `min`, at most 16 per zone, a `counter` schedule names a
  world counter. Bounties, puzzles (a quiz has `bell_s`, a fixed answer and its question texts), pools and item
  rules: ranges and sizes. `chance` is 1–100 and `per_counter` scales an amount (counted at the counter's `max` in
  the xp budget). At most 4 096 quests and flags, 64 counters and 256 titles (the sim's bitsets); zones' `at` are
  unique. An `escort`'s `alone_s` is at least 1.
- Endgame: the tier rows are 1–4 in order and tier 1 has no unlock; multipliers and chances are in range
  (`elite_affix_mul` ≥ 1, `level` and `level_floor` ≤ 99); scrap drops need the `study_scrap` material; at most 16
  key affixes with effect values in range (`loot_bonus` 0–2); a boss's `level` is 1–99, no two bosses share a
  monster, at most 8 world bosses (`warn_min` 1–1439), a lair has `count` ≥ 1; every dungeon theme has exactly one
  delve roster with some trash.
- Seasons: `number` is the row's position plus one; `starts` and `ends` are valid times, `starts` before `ends`, no
  overlap with the season before; journey goals have unique keys and a reward; one ladder reward per board.
