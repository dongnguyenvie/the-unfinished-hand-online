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
- **Build:** every class skill learned at rank 1, no passives (except the Tamer's `full_page`, the third
  companion), no mastery, no boon, all stat points on the class's primary attribute.
- **Branches:** a class with branches has a row for each (the Warden and the Strider: three). The hero has that main branch, no
  second, and every skill the choice opens at rank 1; with an ultimate on the bar, no other ultimate. The points it needs to
  open the skill groups are in the skills the plan does not cast (and, for the Wind-Bow, in Light on Your Feet, which deals no
  damage).
- **Rotation:** a fixed priority list per class or branch (`PLANS` in `tests/class_plans/mod.rs`). Each tick the first skill that is off cooldown, affordable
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

Roll 0 is the single-roll table's gear; on that one roll the same ratios reach 0.70x to 1.62x (Strider and Warden packs
at 60). Judge a class on the 32-roll mean, not on one cell of the single-roll table.

## Today's table (2026-12-04, the Warden's and the Strider's branches, #403)

Machine-independent (the sim is deterministic). 30 s window, standard rare gear, no aspects. A plan casts no ultimate (a
6 m burst such as Nightfall empties the pack by itself), and the Wind-Bow circles its foe at 6.5 paces, since its Breath
comes from running. Points in skills a plan does not cast open its tree's groups.

| level | class, branch | DPS single | boss dead in | DPS pack | time to kill the pack | damage taken (single / pack) |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 30 | warden: wall | 1781 | 4.1 s | 2705 | 3.8 s | 422 / 0 |
| 30 | warden: debt_ledger | 2227 | 4.2 s | 2259 | 4.5 s | 782 / 0 |
| 30 | warden: cinder_oath | 1544 | 4.5 s | 2816 | 3.6 s | 555 / 109 |
| 30 | emberwright | 2292 | 3.9 s | 2419 | 4.2 s | 1268 / 199 |
| 30 | strider: needle | 2476 | 3.3 s | 2741 | 3.8 s | 1684 / 0 |
| 30 | strider: wind_bow | 2427 | 2.6 s | 3024 | 3.4 s | 0 / 0 |
| 30 | strider: bramble | 2186 | 3.5 s | 3024 | 3.4 s | 968 / 58 |
| 30 | cyborg | 3171 | 1.5 s | 8224 | 1.2 s | 1322 / 0 |
| 30 | tamer | 1949 | 3.2 s | 3738 | 2.8 s | 3722 / 69 |
| 30 | glossator | 2332 | 2.9 s | 3316 | 3.1 s | 630 / 54 |
| 60 | warden: wall | 6542 | 1.6 s | 11694 | 1.7 s | 629 / 0 |
| 60 | warden: debt_ledger | 6954 | 1.8 s | 5934 | 3.4 s | 1177 / 0 |
| 60 | warden: cinder_oath | 7046 | 2.2 s | 6975 | 2.9 s | 655 / 0 |
| 60 | emberwright | 7224 | 1.8 s | 6024 | 3.3 s | 1260 / 219 |
| 60 | strider: needle | 6577 | 1.8 s | 5847 | 3.4 s | 3335 / 0 |
| 60 | strider: wind_bow | 6396 | 2.1 s | 6627 | 3.0 s | 0 / 0 |
| 60 | strider: bramble | 6627 | 2.4 s | 7646 | 2.6 s | 1621 / 228 |
| 60 | cyborg | 7999 | 1.2 s | 15904 | 1.2 s | 2261 / 0 |
| 60 | tamer | 6767 | 2.1 s | 7363 | 2.7 s | 10648 / 0 |
| 60 | glossator | 7460 | 2.1 s | 6117 | 3.2 s | 945 / 252 |
| 99 | warden: wall | 13916 | 2.0 s | 17492 | 1.9 s | 687 / 0 |
| 99 | warden: debt_ledger | 16080 | 1.8 s | 12446 | 2.6 s | 2061 / 0 |
| 99 | warden: cinder_oath | 16652 | 1.4 s | 11985 | 2.7 s | 1399 / 0 |
| 99 | emberwright | 17278 | 1.1 s | 15785 | 2.0 s | 1088 / 0 |
| 99 | strider: needle | 15182 | 1.4 s | 10273 | 3.1 s | 3224 / 0 |
| 99 | strider: wind_bow | 12568 | 1.4 s | 11354 | 2.9 s | 0 / 0 |
| 99 | strider: bramble | 15099 | 1.9 s | 14709 | 2.2 s | 1045 / 0 |
| 99 | cyborg | 26578 | 1.2 s | 25888 | 1.2 s | 414 / 0 |
| 99 | tamer | 13146 | 1.5 s | 17978 | 1.8 s | 18262 / 0 |
| 99 | glossator | 18405 | 1.8 s | 12944 | 2.5 s | 1010 / 165 |

### The band over 32 gear rolls

| level | class, branch | DPS single | DPS pack | boss dead in | fastest first kill |
| ---: | --- | ---: | ---: | ---: | ---: |
| 30 | warden: wall | 0.90x | 1.12x | 1.13x | 2.25 s |
| 30 | warden: debt_ledger | 1.08x | 0.81x | 1.15x | 1.80 s |
| 30 | warden: cinder_oath | 0.93x | 1.16x | 1.13x | 2.95 s |
| 30 | emberwright | 1.09x | 0.81x | 1.06x | 3.00 s |
| 30 | strider: needle | 1.02x | 0.97x | 0.93x | 2.35 s |
| 30 | strider: wind_bow | 0.84x | 1.19x | 1.07x | 2.60 s |
| 30 | strider: bramble | 0.97x | 0.96x | 1.05x | 2.85 s |
| 30 | tamer | 0.84x | 0.93x | 0.99x | 2.75 s |
| 30 | glossator | 1.10x | 1.17x | 0.89x | 2.75 s |
| 60 | warden: wall | 0.89x | 1.10x | 1.08x | 1.00 s |
| 60 | warden: debt_ledger | 1.03x | 0.93x | 0.96x | 1.75 s |
| 60 | warden: cinder_oath | 0.93x | 1.04x | 1.21x | 1.65 s |
| 60 | emberwright | 1.08x | 0.90x | 0.92x | 1.20 s |
| 60 | strider: needle | 1.05x | 0.93x | 0.83x | 1.15 s |
| 60 | strider: wind_bow | 0.97x | 1.01x | 0.92x | 1.00 s |
| 60 | strider: bramble | 1.02x | 1.12x | 1.06x | 1.70 s |
| 60 | tamer | 0.89x | 1.13x | 0.99x | 1.50 s |
| 60 | glossator | 1.09x | 1.05x | 1.07x | 1.80 s |
| 99 | warden: wall | 0.87x | 1.18x | 0.87x | 0.90 s |
| 99 | warden: debt_ledger | 0.93x | 0.86x | 1.15x | 1.20 s |
| 99 | warden: cinder_oath | 0.93x | 0.92x | 1.11x | 0.85 s |
| 99 | emberwright | 1.12x | 1.01x | 0.86x | 0.95 s |
| 99 | strider: needle | 0.97x | 0.84x | 0.88x | 0.80 s |
| 99 | strider: wind_bow | 1.25x | 0.89x | 0.88x | 0.95 s |
| 99 | strider: bramble | 1.03x | 1.01x | 1.25x | 0.80 s |
| 99 | tamer | 0.81x | 1.16x | 1.07x | 0.75 s |
| 99 | glossator | 1.04x | 1.07x | 1.10x | 0.75 s |

No miss.

- **The Wall** stays near the old Warden. Its brace is cast in packs only with three foes or more beside it: for one weak
  monster it costs more time than it returns.
- **The Debt Ledger** is the best of the three Wardens on one foe and the weakest in a pack at 30: most of its Debt is on
  one debtor when the pack dies.
- **The Cinder Oath** lives on foes that cross its lines, so its pack number is what Gather the Line drags over them.
- **The Needle** casts Shadow Fang on an Opening (in a pack whenever it can) and Thread Through into a swing.
- **The Wind-Bow** is the one that grows most with gear (0.84x to 1.25x on one foe from 30 to 99), at the top of the band
  at 99. Without a cooldown on Folded Arrow, one roll with Breath on kill ran away to six times the median, so it has 1.5 s.
- **The Bramble** is slowest to its first kill at 99 (1.25x): doses and snares need a moment.

## Fights between players (2026-12-04)

`tests/class_pvp.rs`: two heroes of the same level with the gear and the rotations above walk at each other from 8 m (the
Wind-Bow circles), in PvP both ways. Each fight is played with 8 gear rolls, once each way: the one that kills has its
life topped up, so the time is what it needs through everything the other does. "Biggest blow on A / B" is the largest
blow each took, as a share of its full life (over 100 %: more than it had); "longest held" is how long each was Stunned
at most. The two classes without branches that the others are measured against are the Emberwright and the Glossator.

| level | A | B | A kills B in | B kills A in | biggest blow on (A / B) | longest held (A / B) |
| ---: | --- | --- | ---: | ---: | ---: | ---: |
| 60 | warden: wall | warden: wall | 2.7 s | 2.7 s | 40 % / 40 % | 0.2 s / 0.2 s |
| 60 | warden: wall | emberwright | 2.6 s | 2.2 s | 62 % / 40 % | 0.0 s / 0.2 s |
| 60 | warden: wall | glossator | 2.9 s | 2.4 s | 118 % / 40 % | 0.0 s / 0.5 s |
| 60 | warden: debt_ledger | warden: debt_ledger | 2.7 s | 2.7 s | 35 % / 35 % | 0.0 s / 0.0 s |
| 60 | warden: debt_ledger | emberwright | 1.9 s | 2.3 s | 186 % / 40 % | 0.0 s / 0.0 s |
| 60 | warden: debt_ledger | glossator | 1.2 s | 5.2 s | 72 % / 40 % | 0.0 s / 0.0 s |
| 60 | warden: cinder_oath | warden: cinder_oath | 2.0 s | 2.0 s | 40 % / 40 % | 0.0 s / 0.0 s |
| 60 | warden: cinder_oath | emberwright | 3.6 s | 1.3 s | 125 % / 40 % | 0.0 s / 0.0 s |
| 60 | warden: cinder_oath | glossator | 3.8 s | 2.2 s | 80 % / 40 % | 0.0 s / 0.0 s |
| 60 | strider: needle | strider: needle | 1.0 s | 1.0 s | 40 % / 40 % | 0.0 s / 0.0 s |
| 60 | strider: needle | emberwright | 2.1 s | 2.1 s | 241 % / 40 % | 0.0 s / 0.4 s |
| 60 | strider: needle | glossator | 2.7 s | 2.8 s | 227 % / 40 % | 0.0 s / 0.0 s |
| 60 | strider: wind_bow | strider: wind_bow | > 60.0 s | > 60.0 s | 40 % / 40 % | 0.0 s / 0.0 s |
| 60 | strider: wind_bow | emberwright | 4.5 s | > 8.4 s | 184 % / 40 % | 0.0 s / 0.0 s |
| 60 | strider: wind_bow | glossator | 3.6 s | 5.4 s | 167 % / 40 % | 0.0 s / 0.0 s |
| 60 | strider: bramble | strider: bramble | 1.7 s | 1.7 s | 40 % / 40 % | 0.0 s / 0.0 s |
| 60 | strider: bramble | emberwright | 5.2 s | 0.9 s | 239 % / 40 % | 0.0 s / 0.0 s |
| 60 | strider: bramble | glossator | 3.1 s | 1.5 s | 124 % / 40 % | 0.0 s / 0.0 s |
| 60 | emberwright | glossator | 1.4 s | 4.7 s | 77 % / 133 % | 0.0 s / 0.0 s |
| 99 | warden: wall | warden: wall | 2.4 s | 2.4 s | 40 % / 40 % | 0.2 s / 0.2 s |
| 99 | warden: wall | emberwright | 2.0 s | 1.7 s | 122 % / 40 % | 0.0 s / 0.0 s |
| 99 | warden: wall | glossator | 3.0 s | 2.0 s | 168 % / 40 % | 0.0 s / 0.6 s |
| 99 | warden: debt_ledger | warden: debt_ledger | 2.2 s | 2.2 s | 40 % / 40 % | 0.0 s / 0.0 s |
| 99 | warden: debt_ledger | emberwright | 2.8 s | 1.8 s | 289 % / 40 % | 0.0 s / 0.0 s |
| 99 | warden: debt_ledger | glossator | 1.0 s | 5.0 s | 264 % / 40 % | 0.0 s / 0.0 s |
| 99 | warden: cinder_oath | warden: cinder_oath | 2.1 s | 2.1 s | 40 % / 40 % | 0.0 s / 0.0 s |
| 99 | warden: cinder_oath | emberwright | 4.4 s | 1.3 s | 320 % / 40 % | 0.0 s / 0.0 s |
| 99 | warden: cinder_oath | glossator | 3.4 s | 1.7 s | 145 % / 40 % | 0.0 s / 0.0 s |
| 99 | strider: needle | strider: needle | 1.4 s | 1.4 s | 40 % / 40 % | 0.4 s / 0.4 s |
| 99 | strider: needle | emberwright | 2.7 s | 2.2 s | 364 % / 40 % | 0.0 s / 0.0 s |
| 99 | strider: needle | glossator | 1.5 s | 2.3 s | 162 % / 40 % | 0.0 s / 0.0 s |
| 99 | strider: wind_bow | strider: wind_bow | > 41.0 s | > 41.0 s | 40 % / 40 % | 0.0 s / 0.0 s |
| 99 | strider: wind_bow | emberwright | 4.5 s | > 8.4 s | 338 % / 40 % | 0.0 s / 0.0 s |
| 99 | strider: wind_bow | glossator | 4.1 s | 7.9 s | 205 % / 40 % | 0.0 s / 0.0 s |
| 99 | strider: bramble | strider: bramble | 1.5 s | 1.5 s | 40 % / 40 % | 0.0 s / 0.0 s |
| 99 | strider: bramble | emberwright | 5.5 s | 0.9 s | 253 % / 40 % | 0.0 s / 0.0 s |
| 99 | strider: bramble | glossator | 3.4 s | 1.3 s | 170 % / 40 % | 0.0 s / 0.0 s |
| 99 | emberwright | glossator | 2.6 s | 3.5 s | 190 % / 226 % | 0.0 s / 0.0 s |

- **The test fails** when one blow of a class with branches takes more than 40 % of a life, or when it holds somebody for
  over 2.5 s at once or for half of a fight. Neither happens.
- **Only the branches' blows are capped.** An Emberwright's or Glossator's biggest blow can still kill a Warden or a
  Strider at once, as before. The cap comes to them with their own branches (`players` on their skills).
- **Two Wind-Bows never finish** (no kill in 40 to 60 s): both circle, and a missile aims where its foe stood when the
  cast began. Watch this in play; a slow, a shorter cast or leading a moving player would change it.
- **Fights are short** otherwise: nobody heals, dodges or runs, and no defensive skill is cast but the Wall's.
  `halve_healing` (`content/pvp.json`) is off, and it would change nothing here.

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
