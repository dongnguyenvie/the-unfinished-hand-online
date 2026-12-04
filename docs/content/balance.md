# Class balance gate

A headless DPS sim per class, `apps/rust-api/crates/sim/world/tests/class_dps.rs` (issue #206). It is the number
every later balance change (skill upgrades, aspects, passives, monster hp) is measured against. A balance PR runs
it, pastes the new table here and says which rows moved on purpose.

## Run it

```sh
pnpm generate    # once, and after content changes: the test reads content/gen/content.bin
cd apps/rust-api
cargo test -p rb_sim_world --test class_dps -- --nocapture
cargo test -p rb_sim_world --test class_pvp -- --nocapture   # fights between players
```

It takes about a second in a debug build, is deterministic (fixed seeds, no clock) and prints the table below. The
[target band](#target-band-the-number-pass-266) is a second, ignored test.

## What it measures

- Six classes at levels **30, 60 and 99**. The Cyborg normally starts at 99 with legendary gear; here it is rebuilt
  like the others, so it has a 30 and a 60 row too.
- **Gear:** one rare of the level per slot (a two-handed weapon leaves the offhand empty), no aspects. The base is the
  highest-dropping plain base of the class's first weapon and offhand type (a class's own special base counts: the
  Cyborg's arm cannon is its only weapon; before #201 the Cyborg fought unarmed here); affixes are rolled from a fixed
  seed per level (and per roll, for the target band).
- **Build:** every class skill learned at rank 1, no passives (except the Pack's `full_page`, the third
  companion), no mastery, no boon, all stat points on the class's primary attribute.
- **Branches:** a class with branches has a row for each (every class but the Cyborg: three
  each). The hero has that main branch, no second, and every skill the choice opens at rank 1. Points it needs to open the
  skill groups are in the trunk skills that are not on its bar (and, for the Wind-Bow, in Light on Your Feet, which deals no
  damage). The Wind-Bow circles its foe at 6.5 paces, since its Breath comes from running.
- **Rotation:** a fixed priority list per class or branch (`PLANS` in `tests/class_plans/mod.rs`). Each tick the first skill that is off cooldown, affordable
  and (a summon) has room is cast at the nearest foe; the basic attack is the fallback. The bars are the
  starting skills plus the core skills the class leans on (the Cyborg's bar is its starting bar). No defensive or
  mobility skills, no ultimates (the Cyborg's `scalinglaw` is part of its starting bar). A channel (a `drain`
  skill: Whirl) is cast only with the resource for its whole length, and not while one runs. A Tamer comes to the
  fight with its companions out: before the clock starts it casts its Sketch button until the plan's roster stands (the
  Rapport is refilled for it); the companions' damage counts. Sketch soldiers are drawn in the fight, never before it. The
  Glossator's and the Tamer's branches follow a few conditions a player keeps in mind (`pick` in `tests/class_plans/mod.rs`).
- **Single target:** a `cragling` of the hero's level at **boss rank**, 30 s. When it dies a new one steps up, so the
  number is sustained DPS and "boss dead in" is the first kill.
- **Pack:** eight normal `cragling` of the hero's level in a ring of radius 5. "DPS pack" is the pack's hp over the
  time to kill it (walking to it included); the run ends when all eight are dead.
- **Damage taken:** what the monsters did to the hero. The hero's hp is topped up every tick, so a run never ends in
  a death. It includes damage over time and ignores what a barrier would have absorbed.
- Damage dealt is the hero's own, its companions' and damage over time; overkill is cut off.

## The gate

The default test asserts only loose bounds: every class deals damage, and at each level no class is below **0.25x** or
above **4x** the median of its level (all six classes), for single target and for the pack. They are bounds against
breakage. A change that moves a class out of them on purpose edits `LOW` / `HIGH` (or the plan) in the same PR and
says why.

## Target band (the number pass, #266)

Every **creatable** class (all but the Cyborg) stays within **0.80x to 1.25x** of the creatable classes' median, at
levels 30, 60 and 99, on three numbers: single-target sustained DPS, pack DPS and the **time to the first boss kill**
(the two ends are the same factor, either way). And no creatable class kills the first boss in under **0.7 s**.

One gear roll is too noisy for a band this tight (a class moves by tens of percent between two rolls of rares), so the
band is the **mean over 32 gear rolls** of each roll's ratio. It is a second test, ignored by default (about 30 s in a
debug build). Run it after any balance change; it prints the table below and fails on a miss:

```sh
cargo test -p rb_sim_world --test class_dps -- --ignored --nocapture
```

## Today's table (2026-12-04, the final balance of the fifteen branches, #403)

Machine-independent (the sim is deterministic). 30 s window, standard rare gear, no aspects.

| level | class, branch | DPS single | boss dead in | DPS pack | time to kill the pack | damage taken (single / pack) |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 30 | warden: wall | 1781 | 4.1 s | 2705 | 3.8 s | 422 / 0 |
| 30 | warden: debt_ledger | 2285 | 4.0 s | 2259 | 4.5 s | 953 / 0 |
| 30 | warden: cinder_oath | 1544 | 4.5 s | 2816 | 3.6 s | 555 / 109 |
| 30 | emberwright: kiln | 3101 | 3.0 s | 2670 | 3.9 s | 768 / 0 |
| 30 | emberwright: frost_ink | 1671 | 4.5 s | 3738 | 2.8 s | 1273 / 0 |
| 30 | emberwright: storm_nib | 2632 | 4.2 s | 2980 | 3.5 s | 1084 / 169 |
| 30 | strider: needle | 2401 | 3.1 s | 2980 | 3.5 s | 1751 / 0 |
| 30 | strider: wind_bow | 2260 | 2.6 s | 3024 | 3.4 s | 73 / 0 |
| 30 | strider: bramble | 2327 | 3.5 s | 3024 | 3.4 s | 724 / 58 |
| 30 | cyborg | 3171 | 1.5 s | 8224 | 1.2 s | 1322 / 0 |
| 30 | tamer: pack | 2462 | 3.3 s | 2570 | 4.0 s | 3125 / 0 |
| 30 | tamer: great_beast | 2268 | 3.3 s | 2448 | 4.2 s | 1431 / 134 |
| 30 | tamer: lead_lash | 2599 | 2.9 s | 2705 | 3.8 s | 1518 / 185 |
| 30 | glossator: sketch_guard | 2268 | 4.1 s | 3069 | 3.4 s | 1332 / 69 |
| 30 | glossator: red_pen | 2380 | 3.2 s | 2259 | 4.5 s | 1482 / 81 |
| 30 | glossator: blank_page | 1972 | 4.4 s | 2778 | 3.7 s | 1639 / 0 |
| 60 | warden: wall | 6542 | 1.6 s | 6739 | 3.0 s | 629 / 0 |
| 60 | warden: debt_ledger | 7701 | 1.8 s | 5934 | 3.4 s | 1425 / 0 |
| 60 | warden: cinder_oath | 7046 | 2.2 s | 6975 | 2.9 s | 655 / 0 |
| 60 | emberwright: kiln | 8005 | 1.9 s | 5600 | 3.5 s | 1292 / 0 |
| 60 | emberwright: frost_ink | 6330 | 2.5 s | 12048 | 1.6 s | 1262 / 0 |
| 60 | emberwright: storm_nib | 7893 | 2.5 s | 6518 | 3.0 s | 1070 / 339 |
| 60 | strider: needle | 6721 | 1.9 s | 5680 | 3.5 s | 3819 / 0 |
| 60 | strider: wind_bow | 6462 | 2.1 s | 7100 | 2.8 s | 0 / 0 |
| 60 | strider: bramble | 6583 | 2.4 s | 7646 | 2.6 s | 697 / 228 |
| 60 | cyborg | 7999 | 1.2 s | 15904 | 1.2 s | 2261 / 0 |
| 60 | tamer: pack | 8316 | 1.7 s | 5522 | 3.6 s | 5144 / 0 |
| 60 | tamer: great_beast | 6617 | 2.2 s | 7100 | 2.8 s | 3058 / 0 |
| 60 | tamer: lead_lash | 6461 | 2.5 s | 5934 | 3.4 s | 2456 / 281 |
| 60 | glossator: sketch_guard | 7720 | 2.2 s | 6855 | 2.9 s | 1752 / 128 |
| 60 | glossator: red_pen | 6783 | 1.8 s | 7363 | 2.7 s | 1331 / 0 |
| 60 | glossator: blank_page | 6592 | 1.8 s | 8836 | 2.2 s | 3514 / 128 |
| 99 | warden: wall | 13916 | 2.0 s | 17492 | 1.9 s | 687 / 0 |
| 99 | warden: debt_ledger | 16542 | 1.8 s | 12446 | 2.6 s | 3320 / 0 |
| 99 | warden: cinder_oath | 16652 | 1.4 s | 11985 | 2.7 s | 1399 / 0 |
| 99 | emberwright: kiln | 17529 | 1.2 s | 10787 | 3.0 s | 198 / 0 |
| 99 | emberwright: frost_ink | 18617 | 1.1 s | 19612 | 1.6 s | 1405 / 0 |
| 99 | emberwright: storm_nib | 15776 | 1.8 s | 12944 | 2.5 s | 1333 / 196 |
| 99 | strider: needle | 13951 | 1.4 s | 10112 | 3.2 s | 3506 / 0 |
| 99 | strider: wind_bow | 13221 | 1.4 s | 11354 | 2.9 s | 0 / 0 |
| 99 | strider: bramble | 15831 | 1.9 s | 14709 | 2.2 s | 380 / 0 |
| 99 | cyborg | 26578 | 1.2 s | 25888 | 1.2 s | 414 / 0 |
| 99 | tamer: pack | 14899 | 1.6 s | 10439 | 3.1 s | 7027 / 0 |
| 99 | tamer: great_beast | 12434 | 1.7 s | 11354 | 2.9 s | 4933 / 237 |
| 99 | tamer: lead_lash | 12260 | 1.7 s | 12944 | 2.5 s | 5877 / 0 |
| 99 | glossator: sketch_guard | 18272 | 1.6 s | 12211 | 2.6 s | 1203 / 180 |
| 99 | glossator: red_pen | 18163 | 1.3 s | 12944 | 2.5 s | 3334 / 0 |
| 99 | glossator: blank_page | 15741 | 1.2 s | 13208 | 2.5 s | 3532 / 0 |

### The band over 32 gear rolls

| level | class, branch | DPS single | DPS pack | boss dead in | fastest first kill |
| ---: | --- | ---: | ---: | ---: | ---: |
| 30 | warden: wall | 0.86x | 1.10x | 1.09x | 2.25 s |
| 30 | warden: debt_ledger | 1.08x | 0.81x | 1.05x | 1.75 s |
| 30 | warden: cinder_oath | 0.89x | 1.15x | 1.08x | 2.95 s |
| 30 | emberwright: kiln | 1.15x | 0.95x | 0.93x | 2.65 s |
| 30 | emberwright: frost_ink | 0.96x | 1.20x | 1.01x | 2.90 s |
| 30 | emberwright: storm_nib | 1.07x | 1.06x | 1.06x | 3.20 s |
| 30 | strider: needle | 0.96x | 0.93x | 1.01x | 2.90 s |
| 30 | strider: wind_bow | 0.82x | 1.18x | 0.97x | 2.60 s |
| 30 | strider: bramble | 0.93x | 0.94x | 1.02x | 2.95 s |
| 30 | tamer: pack | 1.08x | 0.92x | 0.89x | 2.55 s |
| 30 | tamer: great_beast | 0.95x | 0.86x | 1.04x | 2.85 s |
| 30 | tamer: lead_lash | 1.02x | 0.92x | 0.89x | 2.50 s |
| 30 | glossator: sketch_guard | 1.08x | 1.13x | 0.98x | 2.50 s |
| 30 | glossator: red_pen | 1.11x | 0.94x | 0.91x | 2.70 s |
| 30 | glossator: blank_page | 0.90x | 1.12x | 1.15x | 3.30 s |
| 60 | warden: wall | 0.88x | 1.12x | 1.05x | 1.00 s |
| 60 | warden: debt_ledger | 1.07x | 0.96x | 0.88x | 1.75 s |
| 60 | warden: cinder_oath | 0.92x | 1.08x | 1.16x | 1.65 s |
| 60 | emberwright: kiln | 1.15x | 0.89x | 0.88x | 1.25 s |
| 60 | emberwright: frost_ink | 1.00x | 0.84x | 1.00x | 1.15 s |
| 60 | emberwright: storm_nib | 1.02x | 1.03x | 1.13x | 1.55 s |
| 60 | strider: needle | 1.02x | 0.94x | 0.97x | 1.05 s |
| 60 | strider: wind_bow | 0.95x | 1.04x | 0.85x | 1.00 s |
| 60 | strider: bramble | 1.02x | 1.15x | 1.03x | 1.70 s |
| 60 | tamer: pack | 1.16x | 0.90x | 0.94x | 1.65 s |
| 60 | tamer: great_beast | 0.97x | 0.97x | 1.07x | 1.55 s |
| 60 | tamer: lead_lash | 0.94x | 0.97x | 1.00x | 1.50 s |
| 60 | glossator: sketch_guard | 1.14x | 1.03x | 1.10x | 1.60 s |
| 60 | glossator: red_pen | 1.06x | 1.02x | 0.83x | 1.30 s |
| 60 | glossator: blank_page | 0.93x | 1.20x | 1.00x | 1.20 s |
| 99 | warden: wall | 0.92x | 1.23x | 0.86x | 0.90 s |
| 99 | warden: debt_ledger | 1.04x | 0.92x | 1.07x | 1.10 s |
| 99 | warden: cinder_oath | 0.97x | 0.98x | 1.08x | 0.85 s |
| 99 | emberwright: kiln | 1.06x | 0.92x | 0.96x | 1.15 s |
| 99 | emberwright: frost_ink | 1.00x | 1.17x | 0.84x | 0.70 s |
| 99 | emberwright: storm_nib | 0.98x | 1.14x | 1.20x | 1.40 s |
| 99 | strider: needle | 1.00x | 0.87x | 1.00x | 1.05 s |
| 99 | strider: wind_bow | 1.18x | 0.94x | 0.86x | 0.95 s |
| 99 | strider: bramble | 1.07x | 1.07x | 1.25x | 1.10 s |
| 99 | tamer: pack | 1.09x | 0.90x | 1.17x | 1.20 s |
| 99 | tamer: great_beast | 0.91x | 1.07x | 1.16x | 1.05 s |
| 99 | tamer: lead_lash | 0.87x | 0.98x | 0.96x | 0.90 s |
| 99 | glossator: sketch_guard | 1.11x | 1.00x | 0.87x | 0.80 s |
| 99 | glossator: red_pen | 1.01x | 1.01x | 0.82x | 0.70 s |
| 99 | glossator: blank_page | 0.90x | 1.08x | 0.83x | 0.90 s |

**Every cell of every creatable branch is inside the band**, and no first boss dies in under 0.70 s. Several sit near an
end of it: the Debt Ledger's pack at 30 (0.81x), the Wind-Bow's single target at 30 (0.82x), the Red-Pen's first boss at
60 and 99 (0.83x, 0.82x), the Wall's pack at 99 (1.23x) and the Bramble's first boss at 99 (1.25x). The median moves with
every change, so a later change to any class can push one of these out again. On roll 0 alone (the first table) the
ratios run from 0.66x to 1.77x: judge a branch on the 32-roll mean. The Wall's pack at 60 on that one roll fell from
11694 to 6739 DPS with the smaller slam (one cast more to end the pack); over 32 rolls it went from 1.13x to 1.12x.

Each branch has a rotation in `tests/class_plans`, without its ultimate, as the Warden's have. The plans max the trunk skills
that are not on their bar, to open the tree's gates, and the tests fail if a skill of a plan is not on the bar after joining.

- **The Warden's Wall** casts its brace in packs only with three foes or more beside it. **The Debt Ledger** is the weakest in
  a pack at 30: most of its Debt is on one debtor when the pack dies. **The Cinder Oath** lives on foes that cross its
  lines; a boss is not dragged.
- **The Kiln** is the best of the three on one foe at 30 and 60. Its pack number moves in steps with whether one cast more
  kills the pack.
- **Frost-Ink** is the best of the three against packs at 30 and 99. Its fastest first boss kill at 99 is 0.70 s, on the floor
  of the band.
- **Storm-Nib** sits in the middle of the band; its rotation places two nibs and draws the beam through them.

- **Sketch-Guard** opens a boss fight with one Strikethrough and then keeps its ink for the army. In a pack it also erases a
  sound soldier, for the burst and the ink back. Form Up is on its bar and not cast.
- **Red-Pen** strikes through a full set, or two corrections in a pack.
- **Blank Page** reads three Words, two in a pack, and writes at a pack only where it has come together. It heals nobody
  here: a lone hero stands on few of its own Words.
- **The Pack** goes out with three companions on one Sketch button, fans them out and lets the Lash call them in at 40
  Rapport. Against a pack it spends on Pounce and Sic as it goes, which keeps them out. It is the best of the three on one
  foe at 60 and 99.
- **Great Beast** is the Mastiff alone: Ram, Bold Strokes at 60 Rapport or more, Sic, Redraw when it is hurt.
- **Lead-Lash** keeps The Lead on its foe, turns it (a lone boss takes the one Tandem blow), cracks the whip round it and
  reels in when it is far.
- **The Needle** casts Shadow Fang on an Opening (in a pack whenever it can) and Thread Through into a swing. Its pack
  number is the lowest of the three at 99.
- **The Wind-Bow** is the one that grows most with gear (0.82x to 1.18x on one foe from 30 to 99). Without a cooldown on
  Folded Arrow, one gear roll with Breath on a kill ran away to six times the median.
- **The Bramble** is the slowest of the three to its first kill at 99 (1.25x): doses and snares need a moment.

What the final balance moved against monsters (the six cells that were outside, by 0.09 at most):

| what | was | is | the cell it was for |
| --- | --- | --- | --- |
| Quick Shot (the Strider's trunk basic) coefficient | 1.15 | 1.29 | Wind-Bow, one foe at 30: 0.77x to 0.82x |
| Write It Down (Debt Ledger basic) coefficient | 0.85 | 0.92 | Debt Ledger, pack at 30: 0.80x to 0.81x |
| Shield Wall's slam coefficient | 1.4 | 1.22 | Wall, pack at 99: 1.25x to 1.23x |
| Frost Ward coefficient | 0.665 | 0.635 | Frost-Ink, pack at 99: 1.34x to 1.17x |
| Rubric / Circle It coefficient, Strikethrough on three corrections | 2.6 / 2.3 / ×2.6 | 2.35 / 2.15 / ×2.3 | Red-Pen, first boss at 60 and 99: 0.77x, 0.76x to 0.83x, 0.82x |


What was moved for the Tamer, from the first guesses:

| what | was | is |
| --- | --- | --- |
| Bound: coefficient / radius / cooldown | 0.8 / 2.6 / 10 s | 3.0 / 3.5 / 6 s |
| The Pack: attack speed, and the Rapport a Lash needs to call the pack in | none, any | 20 %, 40 |
| Great Beast: lone companion / Lash / beside the beast | the old key's 60 % | 80 % and a cleaving bite / +30 % / 25 % faster |
| Lead-Lash: its one companion / Lash / leashed foe / Tandem | none of it | 80 % and a cleaving bite / +65 % / +50 % more / 60 % of a weapon blow |

What was moved for the Emberwright, from the values its branches were first built with:

| skill | was | is |
| --- | --- | --- |
| Spark (trunk) coefficient | 1.0 | 1.22 |
| Ember Bolt (trunk) coefficient | 1.8 | 2.0 |
| Cinderling coefficient / spread / pierce | 0.5 / 0.3 / none | 0.42 / 0.42 / 1 (Single Coal: none) |
| Flame Wreath coefficient | 1.1 | 0.4 |
| Inkfall radius / delay / coefficient / scatter | 3 / 0.9 s / 1.6 / 1.2 | 3.2 / 0.85 s / 1.7 / 2.2 |
| Crackle Glaze burst coefficient | 2.0 | 1.5 |
| Ice Lance coefficient | 1.55 | 2.15 |
| Frost Ward radius / coefficient | 3.6 / 0.45 | 4.2 / 0.665 |
| Hammer-Tap coefficient / reach / arc / foes | 1.1 / 3.5 / narrow / 5 | 1.2 / 4.5 / wide sweep / 6 |
| Chain Lightning coefficient / falloff | 1.45 / 0.9 | 2.3 / 0.5 |
| Static Margin radius / coefficient | 3.5 / 0.35 | 2.8 / 0.17 |
| Ruled Bolt coefficient | 3.2 | 5.4 |

The Glossator, from the values before its branches or the first guesses of the new rows:

| skill | was | is |
| --- | --- | --- |
| Flick of the Nib (trunk) coefficient | 0.98 | 1.12 |
| Strikethrough (trunk) coefficient / half width | 1.9 / 0.6 | 1.8 / 0.8 |
| Blot coefficient / cooldown | 2.2 / 2.4 s | 4.0 / 1.8 s |
| Drafts: Wet Ink / cast time | 30 / 0.5 s | 24 / 0.28 s |
| Soldiers' weapon share (the Rough Sketch aspect's too) | 0.4 | 0.35 |
| Rub Out coefficient | 1.4 (guess) | 2.8 |
| Two Strokes coefficient / cast time | 0.55 / 0.45 s | 0.7 / 0.43 s |
| Rubric / Circle It / Redline coefficient | 1.5 / 1.1 / 1.6 (guesses) | 2.6 / 2.3 / 2.2 |
| Hand It Back coefficient | 1.2 (guess) | 1.0 |
| Write a Word damage / radius | 1.6 / 2.2 | 2.6 / 2.4 |
| Word of Mending damage | 1.4 (guess) | 2.4 |
| Read Aloud damage per point of Wet Ink | 1 % | 1.05 % |

The Strider, from the values its branches were first built with:

| skill | was | is |
| --- | --- | --- |
| Shadow Fang coefficient, a cut | 0.9 | 0.68 |
| Hook and Line coefficient / radius / time in the air | 1.0 / 2.2 / 0.35 s | 2.4 / 3.2 / 0.45 s |
| Piercing Shot coefficient / cost | 2.0 / 26 | 3.05 / 22 |
| Folded Arrow coefficient / cost / cooldown / half width | 1.6 / 24 / none / 0.5 | 2.95 / 16 / 1.8 s / 0.9 |
| Longdraw coefficient | 2.4 | 2.8 |
| Thorn Shot coefficient / Poison | 0.75 / 0.35 | 0.57 / 0.24 |
| Snare Trap coefficient | 0.8 | 2.2 |

## Fights between players (2026-12-04, the final balance)

`tests/class_pvp.rs`: two heroes of the same level with the gear and the rotations above walk at each other from 8 m (the
Wind-Bow circles), in PvP both ways. Each fight is played with 8 gear rolls, once each way: the one that kills has its
life topped up, so the time is what it needs through everything the other does. A branch **wins** a pairing when it kills
the other sooner than the other kills it (within 5 % is a draw).

```sh
cargo test -p rb_sim_world --test class_pvp -- --nocapture   # the small table, with blows and holds
cargo test --release -p rb_sim_world --test class_pvp -- --ignored --nocapture   # every branch against every branch
```

The second test fails when a mean kill takes under 1.5 s, a fight does not end in 60 s, or a branch beats all the others
or none of them. One exception is written into it: a Warden against a runner may miss a roll (below).

### The numbers that only count against players

Monsters never see these, so the band above did not move with them.

| branch | `pvp.dealt` | `pvp.taken` |
| --- | ---: | ---: |
| Wall, Wind-Bow, Great Beast, Lead-Lash | 1 | 1 |
| Debt Ledger | 0.3 | 1 |
| Cinder Oath | 1 | 0.95 |
| Kiln | 0.8 | 1 |
| Frost-Ink | 0.55 | 0.75 |
| Storm-Nib | 1.4 | 0.7 |
| Needle | 0.65 | 1 |
| Bramble | 0.7 | 0.8 |
| The Pack | 0.85 | 1 |
| Sketch-Guard | 0.35 | 0.8 |
| Red-Pen | 0.4 | 1 |
| Blank Page | 0.4 | 0.85 |

- `dealt` (`content/branches.json`) scales every blow, tick, payout and companion hit the branch lands on a player,
  before the 40 % cap on a blow. `taken` scales what it takes, after the cap.
- `reach: 2` (`content/pvp.json`): a player's missile also hits a player it passes within 2 paces, beyond its own size.
- The small shares (0.3 to 0.4) are of branches that killed in 1.0 to 1.4 s. Their blows were far over the cap or came
  five a second, so a mild share changed nothing.
- The **Storm-Nib** lost every pairing. Its Chain Lightning meets monsters only (the table's bot no longer casts it at a
  player), its beam and bolt need a second to leave and its blows already reach the cap. Dealing more alone could not
  shorten its fights, so it also takes less.

### Wins, every branch against the 14 others

| branch | 60: won / drawn / lost | 99: won / drawn / lost | kills in, median (60 / 99) | is killed in, median (60 / 99) | its fastest kill, mean (one roll) 60 / 99 |
| --- | ---: | ---: | ---: | ---: | ---: |
| warden: wall | 8 / 1 / 5 | 6 / 1 / 7 | 2.7 s / 2.8 s | 2.9 s / 2.6 s | 2.35 s (1.85 s) / 2.15 s (1.75 s) |
| warden: debt_ledger | 4 / 1 / 9 | 9 / 1 / 4 | 3.5 s / 2.4 s | 2.9 s / 2.8 s | 2.36 s (1.40 s) / 1.69 s (1.00 s) |
| warden: cinder_oath | 6 / 2 / 6 | 5 / 2 / 7 | 2.6 s / 2.5 s | 2.5 s / 2.3 s | 1.93 s (0.95 s) / 1.73 s (1.20 s) |
| emberwright: kiln | 5 / 1 / 8 | 3 / 1 / 10 | 2.4 s / 2.5 s | 2.5 s / 2.1 s | 1.58 s (1.20 s) / 1.59 s (1.20 s) |
| emberwright: frost_ink | 3 / 2 / 9 | 3 / 1 / 10 | 3.2 s / 2.6 s | 2.8 s / 2.4 s | 2.11 s (1.30 s) / 1.83 s (1.15 s) |
| emberwright: storm_nib | 6 / 1 / 7 | 3 / 0 / 11 | 2.9 s / 2.9 s | 2.6 s / 2.5 s | 2.38 s (1.80 s) / 2.37 s (1.80 s) |
| strider: needle | 8 / 1 / 5 | 8 / 4 / 2 | 2.4 s / 2.3 s | 2.9 s / 2.9 s | 1.93 s (1.40 s) / 1.82 s (1.45 s) |
| strider: wind_bow | 10 / 1 / 3 | 9 / 1 / 4 | 2.4 s / 2.3 s | 5.4 s / 4.0 s | 1.94 s (1.65 s) / 2.01 s (1.65 s) |
| strider: bramble | 4 / 3 / 7 | 6 / 1 / 7 | 2.7 s / 2.3 s | 2.4 s / 2.2 s | 1.84 s (1.20 s) / 1.58 s (1.20 s) |
| tamer: pack | 10 / 1 / 3 | 8 / 2 / 4 | 2.9 s / 2.8 s | 3.5 s / 3.0 s | 2.16 s (1.30 s) / 1.59 s (1.20 s) |
| tamer: great_beast | 11 / 1 / 2 | 10 / 1 / 3 | 2.9 s / 2.5 s | 3.3 s / 2.9 s | 2.15 s (1.65 s) / 2.13 s (1.45 s) |
| tamer: lead_lash | 9 / 3 / 2 | 10 / 2 / 2 | 2.6 s / 2.4 s | 4.0 s / 3.0 s | 1.88 s (1.40 s) / 1.80 s (1.40 s) |
| glossator: sketch_guard | 2 / 3 / 9 | 3 / 2 / 9 | 3.4 s / 2.9 s | 3.0 s / 2.5 s | 2.24 s (1.15 s) / 1.94 s (0.80 s) |
| glossator: red_pen | 3 / 1 / 10 | 7 / 1 / 6 | 3.3 s / 2.4 s | 2.7 s / 2.3 s | 2.63 s (1.10 s) / 1.86 s (1.20 s) |
| glossator: blank_page | 3 / 3 / 8 | 5 / 0 / 9 | 3.5 s / 3.3 s | 3.1 s / 2.5 s | 1.78 s (1.20 s) / 1.85 s (1.20 s) |

No branch beats all the others or none. At 60 the range is 2 wins (Sketch-Guard) to 11 (Great Beast); at 99, 3 (Kiln,
Frost-Ink, Storm-Nib, Sketch-Guard) to 10 (Great Beast, Lead-Lash). The weak end is the Glossator at 60 and the Emberwright
and the Storm-Nib at 99; the strong end the Tamer and the Wind-Bow.

### Kill times

Level 60, the row kills the column (s):

| kills in (s) | wall | debt_ledger | cinder_oath | kiln | frost_ink | storm_nib | needle | wind_bow | bramble | pack | great_beast | lead_lash | sketch_guard | red_pen | blank_page |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wall | 2.7 | 2.5 | 2.6 | 2.4 | 2.5 | 2.7 | 2.6 | 16.1 | 3.2 | 3.4 | 2.9 | 2.7 | 2.4 | 2.7 | 3.2 |
| debt_ledger | 3.8 | 5.0 | 2.8 | 2.4 | 2.9 | 2.4 | 3.8 | 5.6 | 2.4 | 5.5 | 6.4 | 5.0 | 3.5 | 2.7 | 3.5 |
| cinder_oath | 2.4 | 1.9 | 1.9 | 2.6 | 2.7 | 2.6 | 1.9 | 18.8 | 2.3 | 2.7 | 3.1 | 2.9 | 2.5 | 2.0 | 2.7 |
| kiln | 2.1 | 1.7 | 1.6 | 2.5 | 3.6 | 3.8 | 2.2 | 2.0 | 2.4 | 2.7 | 2.8 | 2.4 | 3.0 | 2.3 | 3.3 |
| frost_ink | 2.9 | 2.5 | 2.1 | 2.7 | 3.2 | 3.6 | 3.4 | 2.2 | 2.4 | 4.1 | 3.3 | 4.9 | 3.6 | 3.7 | 3.2 |
| storm_nib | 2.6 | 2.8 | 2.4 | 2.5 | 3.1 | 3.1 | 2.7 | 12.7 | 3.3 | 2.6 | 3.0 | 4.2 | 3.1 | 2.8 | 3.3 |
| needle | 2.4 | 2.7 | 2.3 | 2.6 | 2.4 | 2.3 | 2.4 | 8.7 | 1.9 | 3.4 | 2.6 | 2.5 | 2.6 | 2.4 | 2.2 |
| wind_bow | 2.4 | 3.5 | 2.2 | 1.9 | 2.1 | 2.2 | 3.7 | 6.4 | 2.6 | 2.9 | 2.5 | 3.6 | 2.4 | 2.4 | 2.4 |
| bramble | 2.5 | 3.1 | 2.4 | 1.8 | 2.3 | 2.3 | 2.8 | 2.2 | 2.0 | 4.2 | 3.3 | 7.7 | 2.3 | 2.9 | 2.8 |
| pack | 4.1 | 3.5 | 3.9 | 2.4 | 2.6 | 2.4 | 2.9 | 2.7 | 2.2 | 4.8 | 3.8 | 3.7 | 3.0 | 2.9 | 2.8 |
| great_beast | 3.1 | 3.1 | 2.6 | 2.4 | 2.9 | 2.6 | 2.2 | 12.8 | 2.9 | 3.2 | 3.7 | 3.6 | 3.0 | 2.4 | 3.1 |
| lead_lash | 3.1 | 2.6 | 2.3 | 2.2 | 2.5 | 2.4 | 2.6 | 10.4 | 2.6 | 3.6 | 3.5 | 3.3 | 3.0 | 1.9 | 2.8 |
| sketch_guard | 3.0 | 4.8 | 2.6 | 2.5 | 3.2 | 3.3 | 4.9 | 3.4 | 2.2 | 9.4 | 3.5 | 4.6 | 3.3 | 7.0 | 3.4 |
| red_pen | 3.3 | 4.0 | 3.2 | 2.6 | 3.2 | 3.3 | 3.6 | 5.2 | 2.8 | 5.4 | 4.5 | 4.5 | 3.4 | 3.3 | 3.2 |
| blank_page | 3.4 | 3.6 | 3.6 | 2.7 | 3.1 | 3.7 | 2.9 | 2.0 | 1.8 | 5.7 | 3.8 | 4.6 | 3.5 | 6.0 | 3.8 |

Level 99:

| kills in (s) | wall | debt_ledger | cinder_oath | kiln | frost_ink | storm_nib | needle | wind_bow | bramble | pack | great_beast | lead_lash | sketch_guard | red_pen | blank_page |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wall | 2.4 | 2.8 | 2.5 | 2.7 | 2.8 | 3.0 | 2.8 | >32.5 | 3.0 | 3.1 | 2.5 | 2.2 | 2.7 | 2.9 | 3.1 |
| debt_ledger | 2.7 | 3.4 | 2.0 | 1.7 | 1.9 | 2.5 | 3.2 | 2.3 | 2.2 | 3.3 | 2.9 | 2.7 | 2.3 | 2.2 | 2.4 |
| cinder_oath | 2.3 | 1.7 | 2.1 | 2.3 | 2.6 | 2.6 | 2.3 | >27.2 | 2.6 | 2.7 | 2.9 | 2.8 | 2.4 | 1.9 | 2.5 |
| kiln | 2.1 | 2.1 | 1.6 | 2.8 | 3.4 | 2.9 | 2.3 | 4.5 | 2.7 | 2.6 | 2.9 | 2.4 | 2.8 | 2.0 | 2.4 |
| frost_ink | 3.0 | 2.3 | 2.2 | 1.8 | 2.4 | 2.6 | 3.1 | 2.3 | 2.3 | 3.6 | 2.8 | 4.5 | 3.1 | 2.6 | 2.5 |
| storm_nib | 2.6 | 2.8 | 2.4 | 2.5 | 3.3 | 3.0 | 2.7 | 11.2 | 3.6 | 2.8 | 3.1 | 4.2 | 3.3 | 2.8 | 3.0 |
| needle | 2.0 | 2.6 | 2.3 | 2.6 | 2.4 | 2.2 | 2.1 | 4.5 | 1.8 | 3.0 | 2.1 | 2.3 | 2.3 | 2.3 | 1.9 |
| wind_bow | 2.2 | 3.5 | 2.3 | 2.0 | 2.2 | 2.3 | 3.6 | 5.9 | 2.2 | 2.9 | 2.4 | 2.7 | 2.5 | 2.4 | 2.1 |
| bramble | 2.4 | 3.2 | 2.2 | 1.6 | 1.9 | 1.9 | 2.5 | 1.8 | 1.7 | 3.7 | 2.8 | 6.4 | 2.0 | 2.3 | 2.4 |
| pack | 3.3 | 3.6 | 3.2 | 2.3 | 2.8 | 2.3 | 3.0 | 1.6 | 1.9 | 4.2 | 3.0 | 2.9 | 2.6 | 2.5 | 2.8 |
| great_beast | 3.0 | 2.3 | 2.4 | 2.2 | 2.5 | 2.4 | 2.2 | 10.4 | 2.6 | 2.8 | 3.1 | 3.2 | 2.5 | 2.1 | 2.7 |
| lead_lash | 2.8 | 2.2 | 1.9 | 2.1 | 2.3 | 2.3 | 2.2 | 10.2 | 2.5 | 2.9 | 2.9 | 2.6 | 2.8 | 1.8 | 2.8 |
| sketch_guard | 2.9 | 4.5 | 2.3 | 2.0 | 2.3 | 2.9 | 4.5 | 3.0 | 1.9 | 9.6 | 3.3 | 3.9 | 2.7 | 5.8 | 2.8 |
| red_pen | 2.5 | 3.3 | 2.3 | 2.1 | 2.5 | 2.2 | 3.2 | 2.1 | 1.9 | 3.9 | 2.8 | 3.0 | 2.4 | 2.6 | 2.3 |
| blank_page | 3.3 | 3.9 | 3.8 | 2.0 | 2.4 | 2.6 | 3.3 | 3.4 | 1.9 | 5.9 | 3.1 | 4.4 | 2.4 | 3.9 | 3.1 |

- **No mean kill takes under 1.5 s** (the quickest is 1.58 s). Of 225 pairings a level, 204 (60) and 198 (99) take 2 to
  6 s, 10 and 20 take 1.5 to 2 s, and 11 and 7 take longer. **One gear roll can still be quicker** than 1.5 s: 0.8 s at the
  worst (Sketch-Guard at 99), a run of crits against the weakest gear.
- **Longer than 6 s** are mostly fights **against the Wind-Bow** by a bot with no gap closer: Wall and Cinder Oath
  (16 to 19 s at 60, over 27 s at 99 with a roll that does not end), Storm-Nib, Great Beast, Lead-Lash and the Needle (9 to
  13 s). Two Wind-Bows take 6.4 s (60) and 5.9 s (99). The rest are the Sketch-Guard against the Pack or the Red-Pen (7 to
  10 s), the Debt Ledger against the Great Beast (6.4 s) and the Bramble against the Lead-Lash (6 to 8 s).
- **Two Wind-Bows never finished** (over 55 s), and not only the bots: the client sends a cast at a player as the point
  that player stands on (a player is never a server target; without a target, 4 paces ahead), the server aims once, and
  nobody can lead. Between the press and the arrow a runner covers about 3 paces. `reach` is the fix.

### The small table: blows and holds

Every branch against itself, the Storm-Nib and the Bramble.

| level | A | B | A kills B in | B kills A in | biggest blow on (A / B) | longest held (A / B) |
| ---: | --- | --- | ---: | ---: | ---: | ---: |
| 60 | warden: wall | warden: wall | 2.7 s | 2.7 s | 40 % / 40 % | 0.2 s / 0.2 s |
| 60 | warden: wall | emberwright: storm_nib | 2.7 s | 2.6 s | 40 % / 28 % | 0.0 s / 0.0 s |
| 60 | warden: wall | strider: bramble | 3.2 s | 2.5 s | 40 % / 32 % | 0.0 s / 0.3 s |
| 60 | warden: debt_ledger | warden: debt_ledger | 5.0 s | 5.0 s | 40 % / 40 % | 0.0 s / 0.0 s |
| 60 | warden: debt_ledger | emberwright: storm_nib | 2.4 s | 2.8 s | 40 % / 28 % | 0.0 s / 0.0 s |
| 60 | warden: debt_ledger | strider: bramble | 2.4 s | 3.1 s | 37 % / 32 % | 0.0 s / 0.0 s |
| 60 | warden: cinder_oath | warden: cinder_oath | 1.9 s | 1.9 s | 38 % / 38 % | 0.0 s / 0.0 s |
| 60 | warden: cinder_oath | emberwright: storm_nib | 2.6 s | 2.4 s | 38 % / 28 % | 0.0 s / 0.0 s |
| 60 | warden: cinder_oath | strider: bramble | 2.3 s | 2.4 s | 38 % / 32 % | 0.0 s / 0.0 s |
| 60 | emberwright: kiln | emberwright: kiln | 2.5 s | 2.5 s | 40 % / 40 % | 0.0 s / 0.0 s |
| 60 | emberwright: kiln | emberwright: storm_nib | 3.8 s | 2.5 s | 40 % / 28 % | 0.0 s / 0.0 s |
| 60 | emberwright: kiln | strider: bramble | 2.4 s | 1.8 s | 33 % / 32 % | 0.0 s / 0.0 s |
| 60 | emberwright: frost_ink | emberwright: frost_ink | 3.2 s | 3.2 s | 30 % / 30 % | 0.0 s / 0.0 s |
| 60 | emberwright: frost_ink | emberwright: storm_nib | 3.6 s | 3.1 s | 30 % / 28 % | 0.0 s / 0.0 s |
| 60 | emberwright: frost_ink | strider: bramble | 2.4 s | 2.3 s | 30 % / 32 % | 0.0 s / 0.0 s |
| 60 | emberwright: storm_nib | emberwright: storm_nib | 3.1 s | 3.1 s | 28 % / 28 % | 0.0 s / 0.0 s |
| 60 | emberwright: storm_nib | strider: bramble | 3.3 s | 2.3 s | 28 % / 32 % | 0.0 s / 0.0 s |
| 60 | strider: needle | strider: needle | 2.4 s | 2.4 s | 40 % / 40 % | 0.6 s / 0.6 s |
| 60 | strider: needle | emberwright: storm_nib | 2.3 s | 2.7 s | 40 % / 28 % | 0.0 s / 0.6 s |
| 60 | strider: needle | strider: bramble | 1.9 s | 2.8 s | 40 % / 32 % | 0.0 s / 0.0 s |
| 60 | strider: wind_bow | strider: wind_bow | 6.4 s | 6.4 s | 40 % / 40 % | 0.0 s / 0.0 s |
| 60 | strider: wind_bow | emberwright: storm_nib | 2.2 s | 12.7 s | 40 % / 28 % | 0.0 s / 0.0 s |
| 60 | strider: wind_bow | strider: bramble | 2.6 s | 2.2 s | 40 % / 32 % | 0.0 s / 0.0 s |
| 60 | strider: bramble | strider: bramble | 2.0 s | 2.0 s | 32 % / 32 % | 0.0 s / 0.0 s |
| 60 | strider: bramble | emberwright: storm_nib | 2.3 s | 3.3 s | 32 % / 28 % | 0.0 s / 0.0 s |
| 60 | tamer: pack | tamer: pack | 4.8 s | 4.8 s | 13 % / 13 % | 0.0 s / 0.0 s |
| 60 | tamer: pack | emberwright: storm_nib | 2.4 s | 2.6 s | 40 % / 28 % | 0.0 s / 0.0 s |
| 60 | tamer: pack | strider: bramble | 2.2 s | 4.2 s | 28 % / 32 % | 0.0 s / 0.0 s |
| 60 | tamer: great_beast | tamer: great_beast | 3.7 s | 3.7 s | 18 % / 18 % | 0.6 s / 0.6 s |
| 60 | tamer: great_beast | emberwright: storm_nib | 2.6 s | 3.0 s | 40 % / 28 % | 0.0 s / 0.6 s |
| 60 | tamer: great_beast | strider: bramble | 2.9 s | 3.3 s | 40 % / 32 % | 0.0 s / 0.6 s |
| 60 | tamer: lead_lash | tamer: lead_lash | 3.3 s | 3.3 s | 20 % / 20 % | 0.0 s / 0.0 s |
| 60 | tamer: lead_lash | emberwright: storm_nib | 2.4 s | 4.2 s | 40 % / 28 % | 0.0 s / 0.0 s |
| 60 | tamer: lead_lash | strider: bramble | 2.6 s | 7.7 s | 40 % / 32 % | 0.0 s / 0.0 s |
| 60 | glossator: sketch_guard | glossator: sketch_guard | 3.3 s | 3.3 s | 32 % / 32 % | 0.0 s / 0.0 s |
| 60 | glossator: sketch_guard | emberwright: storm_nib | 3.3 s | 3.1 s | 32 % / 28 % | 0.0 s / 0.0 s |
| 60 | glossator: sketch_guard | strider: bramble | 2.2 s | 2.3 s | 32 % / 32 % | 0.0 s / 0.0 s |
| 60 | glossator: red_pen | glossator: red_pen | 3.3 s | 3.3 s | 24 % / 24 % | 0.0 s / 0.0 s |
| 60 | glossator: red_pen | emberwright: storm_nib | 3.3 s | 2.8 s | 40 % / 17 % | 0.0 s / 0.0 s |
| 60 | glossator: red_pen | strider: bramble | 2.8 s | 2.9 s | 24 % / 32 % | 0.0 s / 0.0 s |
| 60 | glossator: blank_page | glossator: blank_page | 3.8 s | 3.8 s | 34 % / 34 % | 0.6 s / 0.6 s |
| 60 | glossator: blank_page | emberwright: storm_nib | 3.7 s | 3.3 s | 34 % / 28 % | 0.0 s / 0.6 s |
| 60 | glossator: blank_page | strider: bramble | 1.8 s | 2.8 s | 34 % / 32 % | 0.0 s / 0.6 s |
| 99 | warden: wall | warden: wall | 2.4 s | 2.4 s | 40 % / 40 % | 0.2 s / 0.2 s |
| 99 | warden: wall | emberwright: storm_nib | 3.0 s | 2.6 s | 40 % / 28 % | 0.0 s / 0.0 s |
| 99 | warden: wall | strider: bramble | 3.0 s | 2.4 s | 40 % / 32 % | 0.0 s / 0.0 s |
| 99 | warden: debt_ledger | warden: debt_ledger | 3.4 s | 3.4 s | 40 % / 40 % | 0.0 s / 0.0 s |
| 99 | warden: debt_ledger | emberwright: storm_nib | 2.5 s | 2.8 s | 40 % / 28 % | 0.0 s / 0.0 s |
| 99 | warden: debt_ledger | strider: bramble | 2.2 s | 3.2 s | 40 % / 32 % | 0.0 s / 0.0 s |
| 99 | warden: cinder_oath | warden: cinder_oath | 2.1 s | 2.1 s | 38 % / 38 % | 0.0 s / 0.0 s |
| 99 | warden: cinder_oath | emberwright: storm_nib | 2.6 s | 2.4 s | 38 % / 28 % | 0.0 s / 0.0 s |
| 99 | warden: cinder_oath | strider: bramble | 2.6 s | 2.2 s | 38 % / 32 % | 0.0 s / 0.0 s |
| 99 | emberwright: kiln | emberwright: kiln | 2.8 s | 2.8 s | 40 % / 40 % | 0.0 s / 0.0 s |
| 99 | emberwright: kiln | emberwright: storm_nib | 2.9 s | 2.5 s | 40 % / 28 % | 0.0 s / 0.0 s |
| 99 | emberwright: kiln | strider: bramble | 2.7 s | 1.6 s | 40 % / 32 % | 0.0 s / 0.0 s |
| 99 | emberwright: frost_ink | emberwright: frost_ink | 2.4 s | 2.4 s | 30 % / 30 % | 0.0 s / 0.0 s |
| 99 | emberwright: frost_ink | emberwright: storm_nib | 2.6 s | 3.3 s | 30 % / 28 % | 0.0 s / 0.0 s |
| 99 | emberwright: frost_ink | strider: bramble | 2.3 s | 1.9 s | 30 % / 32 % | 0.0 s / 0.0 s |
| 99 | emberwright: storm_nib | emberwright: storm_nib | 3.0 s | 3.0 s | 28 % / 28 % | 0.0 s / 0.0 s |
| 99 | emberwright: storm_nib | strider: bramble | 3.6 s | 1.9 s | 28 % / 32 % | 0.0 s / 0.0 s |
| 99 | strider: needle | strider: needle | 2.1 s | 2.1 s | 40 % / 40 % | 0.6 s / 0.6 s |
| 99 | strider: needle | emberwright: storm_nib | 2.2 s | 2.7 s | 40 % / 28 % | 0.0 s / 0.6 s |
| 99 | strider: needle | strider: bramble | 1.8 s | 2.5 s | 40 % / 32 % | 0.0 s / 0.6 s |
| 99 | strider: wind_bow | strider: wind_bow | 5.9 s | 5.9 s | 40 % / 40 % | 0.0 s / 0.0 s |
| 99 | strider: wind_bow | emberwright: storm_nib | 2.3 s | 11.2 s | 40 % / 28 % | 0.0 s / 0.0 s |
| 99 | strider: wind_bow | strider: bramble | 2.2 s | 1.8 s | 40 % / 32 % | 0.0 s / 0.0 s |
| 99 | strider: bramble | strider: bramble | 1.7 s | 1.7 s | 32 % / 32 % | 0.0 s / 0.0 s |
| 99 | strider: bramble | emberwright: storm_nib | 1.9 s | 3.6 s | 32 % / 28 % | 0.0 s / 0.0 s |
| 99 | tamer: pack | tamer: pack | 4.2 s | 4.2 s | 19 % / 19 % | 0.0 s / 0.0 s |
| 99 | tamer: pack | emberwright: storm_nib | 2.3 s | 2.8 s | 40 % / 28 % | 0.0 s / 0.0 s |
| 99 | tamer: pack | strider: bramble | 1.9 s | 3.7 s | 40 % / 32 % | 0.0 s / 0.0 s |
| 99 | tamer: great_beast | tamer: great_beast | 3.1 s | 3.1 s | 32 % / 32 % | 0.6 s / 0.6 s |
| 99 | tamer: great_beast | emberwright: storm_nib | 2.4 s | 3.1 s | 40 % / 28 % | 0.0 s / 0.6 s |
| 99 | tamer: great_beast | strider: bramble | 2.6 s | 2.8 s | 40 % / 32 % | 0.0 s / 0.6 s |
| 99 | tamer: lead_lash | tamer: lead_lash | 2.6 s | 2.6 s | 35 % / 35 % | 0.0 s / 0.0 s |
| 99 | tamer: lead_lash | emberwright: storm_nib | 2.3 s | 4.2 s | 40 % / 28 % | 0.0 s / 0.0 s |
| 99 | tamer: lead_lash | strider: bramble | 2.5 s | 6.4 s | 40 % / 32 % | 0.0 s / 0.0 s |
| 99 | glossator: sketch_guard | glossator: sketch_guard | 2.7 s | 2.7 s | 32 % / 32 % | 0.0 s / 0.0 s |
| 99 | glossator: sketch_guard | emberwright: storm_nib | 2.9 s | 3.3 s | 32 % / 28 % | 0.0 s / 0.0 s |
| 99 | glossator: sketch_guard | strider: bramble | 1.9 s | 2.0 s | 32 % / 32 % | 0.0 s / 0.0 s |
| 99 | glossator: red_pen | glossator: red_pen | 2.6 s | 2.6 s | 40 % / 40 % | 0.0 s / 0.0 s |
| 99 | glossator: red_pen | emberwright: storm_nib | 2.2 s | 2.8 s | 40 % / 28 % | 0.0 s / 0.0 s |
| 99 | glossator: red_pen | strider: bramble | 1.9 s | 2.3 s | 40 % / 32 % | 0.0 s / 0.0 s |
| 99 | glossator: blank_page | glossator: blank_page | 3.1 s | 3.1 s | 34 % / 34 % | 0.6 s / 0.6 s |
| 99 | glossator: blank_page | emberwright: storm_nib | 2.6 s | 3.0 s | 34 % / 28 % | 0.0 s / 0.6 s |
| 99 | glossator: blank_page | strider: bramble | 1.9 s | 2.4 s | 34 % / 32 % | 0.0 s / 0.6 s |

- **The test fails** when one blow of a branch takes more than 40 % of a life, or when a branch holds somebody for over 2.5 s
  at once or for half of a fight. No branch does.
- The cuts a focused Shadow Fang puts on one player count as one blow: counted one by one, one cast took 120 % of a life.
- **A Tamer lasts longer** than most: the companions stand in the way of arrows. A companion's blow on a player is capped
  at 40 % of a life, as a branch's own is.
- A Blank Page's holds are its Iron Words' Stun and Footnote's Root, at the 0.6 s cap.
- Nobody heals, dodges or runs away. `halve_healing` (`content/pvp.json`) is off.
- A bow's missile starts ahead of its archer, and its first step looks back to the archer's own spot, so a foe on it is
  not missed (Hand It Back could leave two heroes so).


## Beginners, before a branch (2026-12-04)

`tests/class_beginners.rs`: a hero of level 5, 10 or 14 against one normal `cragling` of its level, and against five,
mean of 32 gear rolls (one rare of the level per slot). Damage taken is a share of the hero's life. The file uses only
what `main` has, so it was copied into a snapshot of `main` (2c7c22a1) and run there too.

```sh
cargo test --release -p rb_sim_world --test class_beginners -- --ignored --nocapture
```

### The starting two skills

**No class is slower than on `main`** with what every beginner has (the basic and the first core skill).

| level | class | one monster: killed in, main → now | damage taken | five: killed in, main → now | damage taken |
| ---: | --- | ---: | ---: | ---: | ---: |
| 5 | warden | 1.40 s → 1.40 s (1.00x) | 0 % → 0 % | 5.13 s → 5.13 s (1.00x) | 3 % → 3 % |
| 5 | emberwright | 1.29 s → 1.10 s (0.85x) | 0 % → 0 % | 7.54 s → 6.60 s (0.88x) | 25 % → 20 % |
| 5 | strider | 1.11 s → 1.11 s (1.00x) | 0 % → 0 % | 6.25 s → 6.19 s (0.99x) | 15 % → 15 % |
| 5 | tamer | 1.26 s → 1.26 s (1.00x) | 0 % → 0 % | 7.54 s → 7.56 s (1.00x) | 13 % → 13 % |
| 5 | glossator | 1.41 s → 1.25 s (0.89x) | 0 % → 0 % | 6.38 s → 6.15 s (0.96x) | 16 % → 15 % |
| 10 | warden | 1.30 s → 1.30 s (1.00x) | 0 % → 0 % | 4.34 s → 4.35 s (1.00x) | 2 % → 2 % |
| 10 | emberwright | 1.03 s → 0.91 s (0.88x) | 0 % → 0 % | 6.52 s → 5.91 s (0.91x) | 18 % → 14 % |
| 10 | strider | 0.95 s → 0.95 s (1.00x) | 0 % → 0 % | 5.45 s → 5.44 s (1.00x) | 11 % → 11 % |
| 10 | tamer | 1.05 s → 1.05 s (1.00x) | 0 % → 0 % | 6.86 s → 6.87 s (1.00x) | 12 % → 12 % |
| 10 | glossator | 1.13 s → 1.06 s (0.94x) | 0 % → 0 % | 5.60 s → 5.38 s (0.96x) | 14 % → 13 % |
| 14 | warden | 1.21 s → 1.21 s (1.00x) | 0 % → 0 % | 4.02 s → 4.02 s (1.00x) | 1 % → 1 % |
| 14 | emberwright | 0.95 s → 0.79 s (0.83x) | 0 % → 0 % | 6.20 s → 5.53 s (0.89x) | 15 % → 14 % |
| 14 | strider | 0.85 s → 0.85 s (1.00x) | 0 % → 0 % | 4.82 s → 4.82 s (1.00x) | 8 % → 8 % |
| 14 | tamer | 0.87 s → 0.87 s (1.00x) | 0 % → 0 % | 6.00 s → 6.00 s (1.00x) | 10 % → 10 % |
| 14 | glossator | 1.04 s → 1.00 s (0.96x) | 0 % → 0 % | 5.14 s → 5.00 s (0.97x) | 12 % → 12 % |

### What a branch lends before the choice

A branch's basic and first skill, beside the starting core, and every open damage skill on one bar. Each cell is the time
to kill now over the time on `main` with the same skill ids; **bold** is more than 15 % slower. "new": `main` lacks a
skill of the kit.

| class | kit (basic, skills) | one monster, now / main at 5, 10, 14 | five monsters, now / main at 5, 10, 14 |
| --- | --- | --- | --- |
| warden | Wall's basic | 0.75x, 0.77x, 0.77x | 0.73x, 0.78x, 0.79x |
| warden | Debt Ledger's | 0.95 s (new), 0.95 s (new), 0.94 s (new) | 4.47 s (new), 3.75 s (new), 3.45 s (new) |
| warden | Cinder Oath's | 0.86x, 0.89x, 0.83x | 0.85x, 0.84x, 0.87x |
| warden | every open skill | 0.96x, 0.92x, 0.92x | **1.30x**, **1.21x**, **1.23x** |
| emberwright | Kiln's basic | **1.43x**, **1.37x**, **1.23x** | 0.93x, 0.93x, 0.94x |
| emberwright | Frost-Ink's | 0.74x, 0.90x, 1.00x | 0.95x, 0.98x, 1.00x |
| emberwright | Storm-Nib's | 0.72x, 0.80x, 0.94x | 1.00x, 1.02x, 1.04x |
| emberwright | Frost-Ink's basic | 0.93x, 0.97x, 0.93x | 0.98x, 0.98x, 1.00x |
| emberwright | every open skill | 0.79x, 0.80x, 0.94x | 0.88x, 0.97x, 1.02x |
| strider | Needle's | **2.27x**, **2.20x**, **1.98x** | **1.75x**, **1.69x**, **1.59x** |
| strider | Wind-Bow's | 0.68x, 0.73x, 0.81x | 0.75x, 0.78x, 0.83x |
| strider | Bramble's | 1.07x, 1.04x, 1.00x | **1.27x**, **1.21x**, 1.15x |
| strider | Bramble's basic | 1.00x, 1.00x, 1.00x | 1.04x, 1.02x, 1.00x |
| strider | every open skill | **2.59x**, **2.33x**, **2.06x** | **1.37x**, **1.32x**, **1.33x** |
| tamer | Pack's | 1.00x, 1.00x, 1.00x | 1.00x, 1.00x, 1.00x |
| tamer | Great Beast's | 1.23 s (new), 0.95 s (new), 0.70 s (new) | 7.40 s (new), 6.36 s (new), 5.42 s (new) |
| tamer | Lead-Lash's | 1.51 s (new), 1.10 s (new), 0.87 s (new) | 7.68 s (new), 6.98 s (new), 5.87 s (new) |
| tamer | with Sic | 1.00x, 1.00x, 1.00x | 1.00x, 1.00x, 1.00x |
| tamer | every open skill | 1.00x, 1.00x, 1.00x | 1.00x, 1.00x, 1.00x |
| glossator | Sketch-Guard's | 1.13x, **1.28x**, **1.21x** | 1.08x, 1.07x, 0.99x |
| glossator | Red-Pen's | 0.54x, 0.60x, 0.59x | 0.43x, 0.45x, 0.45x |
| glossator | Blank Page's | 0.98x, 0.96x, 0.98x | 0.96x, 0.97x, 0.95x |
| glossator | every open skill | 0.88x, 1.00x, 1.06x | 0.68x, 0.71x, 0.68x |

Those that are slower use branch skills the branches rebuilt (#408, #424 to #426), none of which this pass made worse:

- **Needle, and any Strider bar with Shadow Fang:** on `main` Shadow Fang was three cuts of 0.9 on each of up to three
  foes. Now it is one cut of 0.68 on a foe unless there is an Opening, which only the Needle makes. A beginner who takes
  it kills one monster in about twice the time. The fastest Strider bar without it is 22 % (level 5), 12 % (10) and 6 %
  (14) behind `main`'s Shadow Fang bar on one monster; on five, the fastest Strider bar of all is 59 to 75 % behind.
- **Kiln's basic** (Cinderling): three embers in a spread instead of one; on one foe only the middle one lands. Packs are
  quicker.
- **Every open skill on a Warden's bar** (Reaping and Pyre Line rebuilt), on five: 21 to 30 % slower. The Warden's best
  kit is not slower.
- **Bramble** on five foes (Venom Burst pops doses and no longer leaves a pool) and **Sketch-Guard** on one (the cheaper
  swordsman takes the ink of Strikethrough): up to 28 % slower.

A number cannot undo these without moving the same skill for the branch from level 15, where it is in the band, and for a
hero that borrows it as a second branch.

## The table after #266 (2026-12-01)

The numbers before the branches. Machine-independent, 30 s window, standard rare gear, no aspects.

| level | class | DPS single | boss dead in | DPS pack | time to kill the pack | damage taken (single / pack) |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 30 | warden | 1798 | 3.9 s | 2778 | 3.7 s | 441 / 0 |
| 30 | emberwright | 2292 | 3.9 s | 2419 | 4.2 s | 1268 / 199 |
| 30 | strider | 2226 | 2.1 s | 4283 | 2.4 s | 2454 / 0 |
| 30 | cyborg | 3171 | 1.5 s | 8224 | 1.2 s | 1322 / 0 |
| 30 | tamer | 1934 | 3.2 s | 3738 | 2.8 s | 4361 / 69 |
| 30 | glossator | 2332 | 2.9 s | 3316 | 3.1 s | 630 / 54 |
| 60 | warden | 6573 | 2.1 s | 9940 | 2.0 s | 486 / 0 |
| 60 | emberwright | 7224 | 1.8 s | 6024 | 3.3 s | 1260 / 219 |
| 60 | strider | 5835 | 1.7 s | 4275 | 4.7 s | 3772 / 158 |
| 60 | cyborg | 7999 | 1.2 s | 15904 | 1.2 s | 2261 / 0 |
| 60 | tamer | 6461 | 2.1 s | 7363 | 2.7 s | 10347 / 0 |
| 60 | glossator | 7460 | 2.1 s | 6117 | 3.2 s | 945 / 252 |
| 99 | warden | 15774 | 1.6 s | 17032 | 1.9 s | 493 / 0 |
| 99 | emberwright | 17278 | 1.1 s | 15785 | 2.0 s | 1088 / 0 |
| 99 | strider | 12703 | 1.5 s | 13208 | 2.5 s | 2517 / 0 |
| 99 | cyborg | 26578 | 1.2 s | 25888 | 1.2 s | 414 / 0 |
| 99 | tamer | 12308 | 1.5 s | 17978 | 1.8 s | 18748 / 0 |
| 99 | glossator | 18405 | 1.8 s | 12944 | 2.5 s | 1010 / 165 |

### The band over 32 gear rolls, before and after

Each cell is `before -> after`. "Fastest kill" is the quickest first boss kill of the 32 rolls.

| level | class | DPS single | DPS pack | boss dead in | fastest kill |
| ---: | --- | ---: | ---: | ---: | ---: |
| 30 | warden | 0.87x -> 0.94x | 1.19x -> 1.23x | **1.42x** -> 1.23x | 2.75 -> 2.40 s |
| 30 | emberwright | **1.39x** -> 1.13x | 0.86x -> 0.85x | 1.04x -> 1.09x | 2.10 -> 3.00 s |
| 30 | strider | **0.77x** -> 0.84x | **0.72x** -> 0.84x | 0.96x -> 0.84x | 2.30 -> 2.10 s |
| 30 | tamer | 0.95x -> 0.88x | 1.00x -> 0.96x | 0.92x -> 1.02x | 1.90 -> 2.75 s |
| 30 | glossator | 1.23x -> 1.15x | 1.16x -> 1.22x | 0.96x -> 0.92x | 2.75 -> 2.75 s |
| 60 | warden | 0.86x -> 0.93x | 1.18x -> 1.18x | **1.45x** -> 1.22x | 1.90 -> 1.75 s |
| 60 | emberwright | **1.37x** -> 1.13x | 0.98x -> 0.89x | **0.78x** -> 0.91x | 1.05 -> 1.20 s |
| 60 | strider | 0.82x -> 0.95x | **0.78x** -> 0.82x | 1.01x -> 0.89x | 1.50 -> 1.25 s |
| 60 | tamer | 0.98x -> 0.94x | 1.04x -> 1.12x | **0.69x** -> 0.98x | **0.40** -> 1.50 s |
| 60 | glossator | 1.18x -> 1.15x | 1.05x -> 1.03x | 1.15x -> 1.07x | 1.80 -> 1.80 s |
| 99 | warden | 0.81x -> 0.88x | 1.11x -> 1.06x | **1.36x** -> 1.16x | 1.00 -> 1.00 s |
| 99 | emberwright | **1.48x** -> 1.18x | 0.99x -> 0.93x | 0.87x -> 0.86x | 0.80 -> 0.95 s |
| 99 | strider | 0.94x -> 1.09x | 0.85x -> 0.87x | 1.03x -> 0.92x | 0.95 -> 0.85 s |
| 99 | tamer | 0.90x -> 0.84x | 0.96x -> 1.07x | **0.29x** -> 1.07x | **0.15** -> 0.75 s |
| 99 | glossator | 1.12x -> 1.09x | 1.05x -> 0.99x | 1.19x -> 1.11x | 0.75 -> 0.75 s |

Bold: outside the band (the old numbers had 14 misses, the new ones none).

## What the number pass showed (#266)

- **What #266 changed** (numbers only; the list with old and new values is in
  [decisions.md](../decisions.md)): the Tamer's opener (Pounce and Whipcrack's companion blow) is cut and its sustained
  damage moved into Lash, Whipcrack's own hit and Sic; the Emberwright's single target is down (Ember Bolt, Ice Lance,
  Chain Lightning, Inkfall) with Ember Bolt's burst wider and stronger for packs; the Warden's Strike is up and Cleave a
  little down; the Strider's Quick Shot, Piercing Shot, Arrow Fan and Rain of Arrows are up. The Glossator and the
  Cyborg have no number change and their rows are the old ones.
- **The first boss.** The Tamer comes to the fight with full Rapport and its companions beside it, so its opener lands
  in one half second. With the old numbers one Pounce took 61 % of a level-99 boss and the fastest roll killed it in
  0.15 s. Now the single-roll table's kill takes 1.5 s and the fastest of 32 rolls 0.75 s, the same as the Glossator's.
- **The Cyborg** is locked and stays overpowered on purpose ([decisions.md](../decisions.md), #201): on roll 0 it is at
  1.42× / 1.22× / 1.68× the creatable median single target and 2.48× / 2.60× / 1.64× in packs at 30 / 60 / 99, inside
  the gate's 4× bound. Its coefficients follow #201 (written like every other class's, no cannon factor) and did not
  change here. Its four mastery skills cost 80 Compute (#265); the rotation casts Scaling Law only among them.
- **Spread between gear rolls** is large and is not something a skill number fixes: for one class and level, single
  rolls run from about 0.4× to 2× of the median (the Strider at 99 is the widest, in both scenarios).
- **Damage taken** is not balanced here. The Tamer takes by far the most (the hero stands in lash reach of the boss).
  The dummy boss dies in 1 to 4 s, so it is a weak measure of defence.

### Rotations the table does not play

One-off runs on the #266 numbers (the plan edited by hand, not committed), roll 0, level 30 / 60 / 99:

| Rotation                                    | DPS single            | DPS pack               |
| ------------------------------------------- | --------------------- | ---------------------- |
| Warden, the table's (Cleave before Whirl)   | 1798 / 6573 / 15774   | 2778 / 9940 / 17032    |
| Warden, Whirl before Cleave                 | 1285 / 4307 / 12946   | 3671 / 10463 / 17032   |
| Warden, Whirl and no Cleave                 | 797 / 2759 / 7011     | 2507 / 5847 / 11159    |
| Strider, the table's                        | 2226 / 5835 / 12703   | 4283 / 4275 / 13208    |
| Strider, Longdraw right after the Mark      | 1889 / 6431 / 11993   | 3069 / 9698 / 11159    |
| Strider, Longdraw after the other spenders  | 2227 / 5727 / 10517   | 2705 / 4142 / 13208    |
| Strider, Mark, Rain, Longdraw, Quick Shot   | 3211 / 7808 / 16652   | 2896 / 8114 / 12211    |
| Strider, the table's, Hawk's Eye first      | 2731 / 6742 / 16309   | 4470 / 4467 / 13208    |
| Emberwright, the table's                    | 2292 / 7224 / 17278   | 2419 / 6024 / 15785    |
| Emberwright, no Ice Lance                   | 2227 / 6602 / 15776   | 2336 / 6739 / 15785    |
| Emberwright, the table's, Call the Storm first | 2268 / 7443 / 18837 | 6425 / 13253 / 23970   |
| Emberwright, the table's, Firestorm first   | 2482 / 8414 / 18635   | 8224 / 26507 / 46229   |

- Whirl, whose numbers were first values (#260), is a pack tool: casting it first trades single target for at most
  +32 % in the level-30 pack. It was left as it is.
- The band holds for the table's fixed rotations. The Strider's best single-target list (Mark, Rain of Arrows,
  Longdraw, Quick Shot) is 31 % to 44 % above its table row: 1.44× / 1.19× / 1.06× the creatable median on roll 0, so
  at 30 it is above the band.
- The ultimates that are not in a rotation were not retuned. Firestorm leading the list is far outside the pack numbers
  of any rotation without one (one cast in the 30 s window, on a 65 s cooldown).
- No run takes a fork, key passive, aspect or mastery, so those are not measured.

## Limits

- One rotation per class (and one gear roll per level in the single-roll table): it shows where a class stands, not
  its ceiling. Skill
  upgrades, key passives and aspects are not in it yet (issue #206 part 2 adds them to the sim so they can be
  compared against this table).
- Monsters are `cragling` only, and the hero stands still once in reach: no kiting, no dodging, no boss mechanics.
