# Class balance gate

A headless DPS sim per class, `apps/rust-api/crates/sim/world/tests/class_dps.rs` (issue #206). It is the number
every later balance change (skill upgrades, aspects, passives, monster hp) is measured against. A balance PR runs
it, pastes the new table here and says which rows moved on purpose.

## Run it

```sh
pnpm generate    # once, and after content changes: the test reads content/gen/content.bin
cd apps/rust-api
cargo test -p rb_sim_world --test class_dps -- --nocapture
```

It takes about a second in a debug build, is deterministic (fixed seeds, no clock) and prints the table below.

## What it measures

- Six classes at levels **30, 60 and 99**. The Cyborg normally starts at 99 with legendary gear; here it is rebuilt
  like the others, so it has a 30 and a 60 row too.
  the offhand empty), no aspects. The base is the highest-dropping plain base of the class's first weapon and
  offhand type (a class's own special base counts: the Cyborg's arm cannon is its only weapon; before #201 the
  Cyborg fought unarmed here); affixes are rolled from a fixed seed per level.
- **Build:** every class skill learned at rank 1, no passives (except the Tamer's `full_page`, the third
  companion), no mastery, no boon, all stat points on the class's primary attribute.
- **Rotation:** a fixed priority list per class (`PLANS`). Each tick the first skill that is off cooldown, affordable
  and (a summon) has room is cast at the nearest foe; the basic attack is the fallback. The bars are the
  starting skills plus the core skills the class leans on (the Cyborg's bar is its starting bar). No defensive or
  mobility skills, no ultimates (the Cyborg's `scalinglaw` is part of its starting bar). A channel (a `drain`
  skill: Whirl) is cast only with the resource for its whole length, and not while one runs. The Tamer comes to the
  fight with its companions out: before the clock starts it sketches a mastiff and two finches (a summon has room
  while a slot is free and its kind is under its cap; the Rapport is refilled for it), then orders them with `pounce`,
  `whipcrack` and `sic` and lashes; the companions' damage counts. The Glossator writes Words and casts `read_aloud` only with three of
  them down.
- **Single target:** a `cragling` of the hero's level at **boss rank**, 30 s. When it dies a new one steps up, so the
  number is sustained DPS and "boss dead in" is the first kill.
- **Pack:** eight normal `cragling` of the hero's level in a ring of radius 5. "DPS pack" is the pack's hp over the
  time to kill it (walking to it included); the run ends when all eight are dead.
- **Damage taken:** what the monsters did to the hero. The hero's hp is topped up every tick, so a run never ends in
  a death. It includes damage over time and ignores what a barrier would have absorbed.
- Damage dealt is the hero's own, its companions' and damage over time; overkill is cut off.

## The gate

The test asserts only loose bounds: every class deals damage, and at each level no class is below **0.25x** or
above **4x** the median of its level, for single target and for the pack. They are bounds against breakage, not
a balance target. A change that moves a class out of them on purpose edits `LOW` / `HIGH` (or the plan) in the
same PR and says why.

## Today's table (2026-12-01)

Machine-independent (the sim is deterministic). 30 s window, standard rare gear, no aspects.

| level | class | DPS single | boss dead in | DPS pack | time to kill the pack | damage taken (single / pack) |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 30 | warden | 1600 | 4.5 s | 2937 | 3.5 s | 480 / 0 |
| 30 | emberwright | 2535 | 3.5 s | 2419 | 4.2 s | 1324 / 142 |
| 30 | strider | 2227 | 2.3 s | 4283 | 2.4 s | 1053 / 50 |
| 30 | cyborg | 3171 | 1.5 s | 8224 | 1.2 s | 1322 / 0 |
| 30 | tamer | 1671 | 3.0 s | 2448 | 4.2 s | 4031 / 112 |
| 30 | glossator | 2332 | 2.9 s | 3316 | 3.1 s | 630 / 54 |
| 60 | warden | 6228 | 2.2 s | 10195 | 1.9 s | 1047 / 0 |
| 60 | emberwright | 8076 | 1.4 s | 6627 | 3.0 s | 1438 / 136 |
| 60 | strider | 4729 | 1.8 s | 3976 | 5.0 s | 5921 / 439 |
| 60 | cyborg | 7999 | 1.2 s | 15904 | 1.2 s | 2261 / 0 |
| 60 | tamer | 6217 | 1.7 s | 6739 | 3.0 s | 9666 / 108 |
| 60 | glossator | 7460 | 2.1 s | 6117 | 3.2 s | 945 / 252 |
| 99 | warden | 14051 | 1.6 s | 15051 | 2.1 s | 711 / 0 |
| 99 | emberwright | 20399 | 1.1 s | 15785 | 2.0 s | 1041 / 0 |
| 99 | strider | 12762 | 1.8 s | 12690 | 2.5 s | 1864 / 290 |
| 99 | cyborg | 26578 | 1.2 s | 25888 | 1.2 s | 414 / 0 |
| 99 | tamer | 13146 | 0.5 s | 13483 | 2.4 s | 17599 / 0 |
| 99 | glossator | 18405 | 1.8 s | 12944 | 2.5 s | 1010 / 165 |

## What it shows today

- The Cyborg kit (#265) moves **no row**: the table is the base's, byte for byte, with the four mastery skills now at
  80 Compute. The rotation takes no fork, key passive, aspect or defensive skill.
- The Tamer kit (#263) moves only the Tamer rows. The plan changed with it: Heel and Redraw were on the bar and never
  cast, so Whipcrack and Pounce took their slots, and the rotation is now the summons, Pounce, Whipcrack, Sic, Lash.
  Single target goes from 1586 / 5513 / 10552 to 1671 / 6217 / 13146 at 30 / 60 / 99 (+5 % / +13 % / +25 %), packs
  from 2507 / 6212 / 11985 to 2448 / 6739 / 13483 (−2 % / +8 % / +13 %). The Tamer is now at 0.73× / 0.91× / 0.81×
  the median single target and 0.78× / 1.01× / 0.95× the median pack. The first boss at 99 dies in 0.5 s: one Pounce
  (a blow from each of three companions) takes 61 % of its health and the next volley the rest. One one-off run (the
  old rotation on the new kit, not committed) separates the two: single target 1610 / 5570 / 10517 (+2 % / +1 % /
  0 %), packs 2187 / 6739 / 11159 (−13 % / +8 % / −7 %). So the single-target gain is the two new spenders; with the
  old list the kit moves packs both ways (Lash now turns the whole pack on one foe, and Sic no longer leaves it
  Vulnerable). The Tamer's rise moves the level-60 pack median from 6420 to 6683, so the ratios quoted below for that
  level, written before this kit, are about 4 % high. The rotation takes no fork, key passive, aspect or ultimate.
- The Strider kit (#262) moves only the Strider rows, and all of it is the Mark's jump: with `markJump` set to 0 the
  rows are the base's again, byte for byte. Single target is +5 % / 0 % / +21 % at 30 / 60 / 99 (when the boss falls, the
  Mark is already on the next one). Packs are +10 % / −14 % / 0 %: the jump changes which foe takes more, so the kill
  order changes, and at 60 the last cragling lives 0.7 s longer. The Strider is now at 0.98× / 0.69× / 0.79× the median
  single target and 1.37× / 0.62× / 0.91× the median pack. The priority list takes no fork, key passive, aspect or
  ultimate, and never casts Longdraw (it is not on the bar). Four one-off runs (the plan edited by hand, not committed):

  | Strider rotation (level 30 / 60 / 99)       | DPS single           | DPS pack            |
  | ------------------------------------------- | -------------------- | ------------------- |
  | Longdraw right after the Mark               | 1483 / 4820 / 11473  | 2741 / 6024 / 8746  |
  | Longdraw after the other spenders           | 1764 / 4404 / 11414  | 1728 / 3976 / 12690 |
  | Mark, Rain of Arrows, Longdraw, Quick Shot  | 2885 / 6494 / 13292  | 2391 / 7363 / 11159 |
  | the table's list, Hawk's Eye first          | 2227 / 6309 / 12583  | 4031 / 4467 / 12690 |

  Longdraw takes all the Breath, so beside Arrow Fan and Piercing Shot it starves them; with only Rain of Arrows beside
  it, it is the best single target at every level (+30 % / +37 % / +4 % over the table) and weaker in packs at 30
  and 99.
- The Glossator kit (#264) moves only the Glossator rows. Single target goes from 2456 / 7000 / 15532 to
  2332 / 7460 / 18405 at 30 / 60 / 99 (−5 % / +7 % / +18 %). Packs fall from 5272 / 15904 / 34063 to
  3316 / 6117 / 12944 (−37 % / −62 % / −62 %): Whiteout, the wide nova the old bar used, is cut, and a Word waits to
  be read. The class is now at 1.05× / 1.09× / 1.13× the median single target and 1.06× / 0.95× / 0.92× the
  median pack; before, it killed the pack at 99 faster than the Cyborg. The rotation takes no fork, key passive,
  aspect or ultimate, so Palimpsest, The Red Pen and The First Draft are not in the table.
- The Emberwright kit (#261) moves **no row**: the table is the base's, byte for byte. The priority list casts Spark,
  Ember Bolt, Ice Lance, Chain Lightning and Inkfall, whose base numbers did not change, and takes no fork, key passive,
  aspect, defensive or ultimate. Bar slot 5 holds Vent where Blizzard was; neither is in the list. Four one-off runs
  (the plan edited by hand, not committed) put numbers on what the table does not see:

  | Emberwright rotation (level 30 / 60 / 99)             | DPS single            | DPS pack               |
  | ----------------------------------------------------- | --------------------- | ---------------------- |
  | no Ice Lance                                          | 2296 / 7258 / 16652   | 2670 / 7502 / 15785    |
  | no Ice Lance, Vent first from 80 Heat                 | 2275 / 7108 / 16652   | 2670 / 7502 / 15785    |
  | the table's list, Call the Storm first                | 2751 / 8615 / 21841   | 6425 / 12826 / 23970   |
  | the table's list, Firestorm first                     | 3063 / 9953 / 20764   | 8224 / 26507 / 46229   |

  With the lance in the list Heat never reaches 80, so Vent from 80 is never cast and the row equals the table.
  Without it, Vent does not raise sustained DPS (−2 % to 0 %): it trades the Overheat window for one burst. Call the
  Storm now lands every bolt on a foe, at coefficient 0.8 (it was 1.8, scattered at random), and stays under
  Firestorm in packs. Deep Freeze (numbers unchanged here) wipes the pack in one cast and breaks the 4× pack bound
  at 60 when it leads the list.
- The Warden kit (#260) moves only the Warden rows, and little: level 30 is the same, single target is +2% at 60
  and +4% at 99 (Earthsplitter now spends the Barrier that Hold the Line built), packs are unchanged. Damage taken
  moves both ways (Rallying Cry no longer cuts it; it gives Resolve and damage). The priority list spends Resolve on
  Cleave before Whirl, so the table does not measure the new spin, and it takes no fork, key passive or ultimate. A
  channel is started only with Resolve for its whole length and is not restarted while it runs.
- The Strider (single target at 30) and Tamer rows also differ from the table before this one. That is not #260:
  the base without it prints the same values for them.
- Class resources (#205) moved the table: Heat and Wet Ink are fills (their skills lost `cost`, the heavy ones got
  cooldowns), the Strider loses Breath to hits, the Cyborg's Throttle slows casts under 25 % Compute (single-target
  −12 % / −27 % / −24 %), and the Warden's Hold the Line Barrier cuts the damage it takes by about 60 %. The Tamer
  does not move: with companion hits filling Rapport it never runs short in this rotation.

- Damage taken in the single-target run is only the boss's hits on the hero; with ~2 s boss lifetimes at level 60
  and up, the boss of the test dies before it can do much. Monster hp is low next to a geared hero's damage.
- The Cyborg (#201: coefficients brought in line with the cannon, which now hits like the heaviest two-handed
  weapon) is at 1.82× / 1.75× / 2.48× the median single-target DPS at 30 / 60 / 99 and kills the pack in the
  1.2 s floor (2.93× / 1.92× / 1.99×). With its cannon and the old numbers it was at 73.8× / 48.6× / 36.3×;
  unarmed, as the table showed before, 0.65× / 0.35× / 0.30×. It is the locked end-game class, so above the
  median is intended; whether it should be closer to 1× is the owner's call (#207).
- The Tamer (#199, #200, #202: companions hit with the owner's build and a share of its weapon, three of them out)
  is at 1.13× / 0.80× / 0.96× the Warden's single-target DPS at 30 / 60 / 99 and 0.91× / 0.60× / 0.73× its pack DPS
  (each companion hits one target). It was at 0.41× / 0.33× / 0.38× and 0.36× / 0.24× / 0.40×. It still takes the
  most damage, more than before (the hero stands in lash reach of the boss; its own defence is not part of this
  change).
- The Tamer's pet affixes (#203: `petDamage`, `petLife`, `petCrit`, `petHaste`, Tamer-only) joined the rare pool, so
  its gear in this table rolled differently: 0.98× / 0.91× / 0.75× the Warden single target and 0.85× / 0.61× / 0.80×
  in packs (it was 1.13× / 0.80× / 0.96×). The other classes did not move. One roll per level is noisy: over four gear
  seeds, measured before the #201 retune (the test's seed + 0, 1, 5, 6 × 7919; seeds 2, 3, 4 and 7 tripped the
  gate's own Cyborg bound at 99 then, unrelated),
  the mean Tamer/Warden single-target ratio is 1.00 / 0.86 / 0.94 before and 0.99 / 0.89 / 0.92 after, every seed
  between 0.74× and 1.18× either way. The level-99 dip of this seed is its rares rolling almost no damage affix. The
  table has no aspects, so the four Tamer aspects (cleave, pierce, burst, shield) are not in it.
- Emberwright is second to the Cyborg in single target at 99 and falls to the middle in packs at 60; behind the
  Cyborg, the Strider (30), Warden (60) and Emberwright (99) lead the packs.

## Limits

- One gear roll per level and one rotation per class: it shows where a class stands, not its ceiling. Skill
  upgrades, key passives and aspects are not in it yet (issue #206 part 2 adds them to the sim so they can be
  compared against this table).
- Monsters are `cragling` only, and the hero stands still once in reach: no kiting, no dodging, no boss mechanics.
