# Class kits

Design for issue #207, the skill kit redesign. **Not built yet:** the owner reviews this page before any of it is
implemented. It groups the class audit (#199–#206), sketch soldiers (#189), skill UI (#208) and skill effects (#209).
The next step, a trunk and three branches per class, is [class-branches.md](class-branches.md).
[mmo.md §13.3](../specs/mmo.md#133-points-and-builds) points here. Today's kits are in [variety.md](variety.md).

Content as of `origin/main` 47bbb544: 102 skills (Warden, Emberwright, Strider, Cyborg and Glossator have 18 each,
the Tamer has 12), 70 passives, 21 key passives, 25 aspects and 17 behaviours (`crates/sim/content/src/combat.rs`).

## 1. What is wrong today

| Problem                                                                      | Issue     | Fix on this page                                                         |
| ---------------------------------------------------------------------------- | --------- | ------------------------------------------------------------------------ |
| Five of six resources are plain regenerating mana                            | #205      | One resource rule per class (§2.1)                                       |
| Mobility is the same dash or leap with other numbers; defensives are shields | #204      | One class rule per mobility and defensive skill (§2.3, class tables)     |
| Upgrades come from a shared pool (Vulnerable, cooldown, refund)              | #206      | Each upgrade fork changes how the skill plays (§2.4)                     |
| Cloned skills: barriers, heals, novas, traps, frost novas, fire zones        | #201      | Each class keeps a different version or loses the clone                  |
| Skills of one class overlap (three frost lances, two multi-hit knives)       | #207      | Cut or merged (marked in the tables)                                     |
| The Tamer has 12 skills and no rotation                                      | #199–#203 | 3 new skills, Rapport from companion hits, commands as spenders          |
| Solo players have no army                                                    | #189      | Sketch soldiers on the Glossator, and a legendary aspect for every class |
| Many skills share their behaviour's default effect and icon                  | #208/#209 | A recipe and a UI line per skill (§9, §10)                               |

## 2. Shared rules

### 2.1 Resources (#205)

Two kinds. A **pool** starts full and casts spend it (the mana of today). A **fill** starts at 0, casts add to it and
some skills empty it. `ResourceDef` gains a `kind` and a list of `rules` (closed enum, data parameters):

| Rule ★       | Parameters                | What it does                                         | Used by            |
| ------------ | ------------------------- | ---------------------------------------------------- | ------------------ |
| `regen`      | per second                | today's regen (pool)                                 | all pools          |
| `on_hurt`    | per % life lost           | today's `on_hurt`                                    | Warden             |
| `decay`      | after s, per s            | today's `decay`                                      | Warden, fill kinds |
| `unhurt`     | after s, regen multiplier | regen is multiplied after N s without damage taken   | Strider            |
| `hurt_loss`  | amount                    | each hit taken removes resource                      | Strider            |
| `on_pet_hit` | amount, icd               | a companion or soldier hit gives resource            | Tamer              |
| `on_spend`   | trigger actions per unit  | each point spent runs actions (barrier per point)    | Warden             |
| `overflow`   | status, seconds           | reaching max applies a status, then the fill empties | Emberwright        |
| `throttle`   | below fraction, cast slow | casts are slower under a fraction of the pool        | Cyborg             |

Skills read the resource through **spend parameters** ★ (data, any damage behaviour): `fill` (adds on cast), `vent`
(removes up to N on cast), `consume` (spends up to N, `999` = all), `perUnit` (more damage per point vented or
consumed), `minUnit` (cannot cast under N). `cost` and `generate` stay for pools.

**Built** (#205): the rules and spend parameters above, `systems/resource.rs`, the format in
[content/README.md](../../content/README.md). **Built** (#204): the Steady signature (rule `steady`), storm crit per
Heat (rule `point_crit`) and `perUnit` on heals (a Barrier from vented points is `barrierPerUnit`). Not built from
this section yet: the Blot signature (**Built** later by #264, as are Rapport starting at 50 and Pointed by #263). Where the
build differs (cooldowns on the fill classes' heavy skills, `minUnit` on frost spenders), see
[decisions.md](../decisions.md).

### 2.2 New behaviours and parameters

The closed `Behavior` enum grows from 17 to **19**. Everything else is a parameter that an existing behaviour reads.
★ marks what is new. "Format" means a change to a `crates/sim/content` table shape, so a `CONTENT_FORMAT_VERSION`
bump; a new param id alone is data (`content/params.json`).

| New                      | Kind              | Parameters ★                                                                          | Users                              | Format      |
| ------------------------ | ----------------- | ------------------------------------------------------------------------------------- | ---------------------------------- | ----------- |
| `swap`                   | behaviour 18      | `with` (0 companion, 1 soldier, 2 foe), `range`, `coef`, `radius`                     | Tamer Scamper, Glossator Transpose | yes         |
| `inscribe`               | behaviour 19      | `glyphs` (cap), `glyphLife`, `word` (from the last basic's element), `arm`, `radius`  | Glossator Write, Footnote          | yes         |
| movement trail           | dash, leap params | `trail`, `trailCoef`, `trailSlow`, `trailDur`                                         | Gale Step, Turn the Page, Bound    | no          |
| taunt                    | any hit param     | `taunt` (s): monsters hit target the caster                                           | Bash, Charge, Shield Wall          | `Cc::Taunt` |
| reflect                  | barrier param     | `reflect` (share of absorbed damage)                                                  | Iron Hide                          | no          |
| rewind                   | barrier, heal     | `rewind` (s): restore the life lost in the last N s                                   | Stet                               | no          |
| barrier as power         | any hit param     | `spendBarrier` (more per 10 % barrier broken)                                         | Earthsplitter                      | no          |
| cannot fall              | buff param        | `undying`, `undyingHeal`                                                              | Last Stand                         | no          |
| line placement           | blast param       | `line` (circles fall along a line, not a scatter)                                     | Avalanche                          | no          |
| channel cost             | zone param        | `drain` (resource per tick, ends at 0)                                                | Whirl                              | no          |
| consume damage over time | any hit param     | `consumeDot` (deals the rest of bleed or poison at once)                              | Reaping, Venom Burst               | no          |
| party reach              | buff, barrier     | `allies` (radius): status also on party members                                       | Rallying Cry, Shield Wall          | no          |
| carry                    | dash param        | `carry`: foes hit move with the dash                                                  | Charge                             | no          |
| recall                   | command param     | `recall`: companions jump to the owner                                                | Heel                               | no          |
| companion strike         | melee param       | `petStrike` (coef): companions in reach strike the same foe                           | Whipcrack, Pounce                  | no          |
| companion follow         | leap param        | `petFollow`: companions land with the owner                                           | Bound                              | no          |
| new command              | command param     | `order = 2` (pounce)                                                                  | Pounce                             | no          |
| drop threat              | nova param        | `dropThreat`: monsters forget the caster                                              | Smoke Pouch                        | no          |
| mark jumps               | mark param        | `markJump`: a kill moves the Mark to the nearest foe                                  | Hunter's Mark                      | no          |
| soldiers                 | `PetDef` fields   | `pool` (`pet` or `sketch`), `fade` (s)                                                | Glossator drafts, #189 aspect      | yes         |
| next shot pierces        | `CastBonus` field | `pierce`                                                                              | Strider Steady, Tumble             | yes         |
| status that triggers     | `StatusDef` field | `effects`: triggers while the status holds                                            | The Red Pen, Steady                | yes         |
| element change           | `Effect` variant  | `Element { skill, element }`                                                          | upgrade forks that convert         | yes         |
| triggers                 | enums             | `TriggerOn::{PetHit, Spend}`, `When::{ResourceFull, Unhurt}`, `TriggerAction::Spread` | several                            | yes         |

Rules for all of them: no allocation in the tick (glyphs, trails and the rewind ring are fixed arrays sized in
`ZoneWorld::new`); deterministic; `taunt`, `swap` with a foe and `dropThreat` act on monsters only, never on players
(PvP keeps `pvp::can_damage` and gets no forced targeting).

### 2.3 Mobility and defensive skills (#204)

Each class's mobility and defensive skills have one rule that only that class has. The upgrade pool they share today
(`invuln+`, `distance+`, cast-time statuses) goes; the forks in the class tables replace it.

| Class       | Mobility rule                                                                       | Defensive rule                                                       |
| ----------- | ----------------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| Warden      | Charge Taunts every foe it passes; Leap pulls the pack together                     | Iron Hide reflects; Shield Wall Taunts and covers the party          |
| Emberwright | Gale Step vents Heat into a fire line; Ember Step adds Heat                         | Frost Ward turns vented Heat into Barrier; Cauterize heals from Heat |
| Strider     | Tumble makes you Steady and the next shot pierce; Hook and Line refills Breath      | Smoke Pouch drops threat and refills Breath; traps Mark              |
| Cyborg      | Phase Shift and Checkpoint unchanged (overpowered by design)                        | Firewall and Fine-Tune unchanged                                     |
| Tamer       | Scamper swaps places with a companion; Bound brings the pack                        | Heel pulls every companion to you with a shield; Redraw revives      |
| Glossator   | Turn the Page leaves an ink trail that slows; Transpose swaps with a soldier or foe | Stet rewinds 2 s of damage; Footnote writes a Binding glyph          |

### 2.4 Upgrades and aspects (#206)

- A skill keeps its **enhance** (one node, numbers) and its **two upgrade forks**, which stay exclusive (one of two,
  `ExclusiveGroup::SkillUpgrade`). At least one fork per skill changes how it plays: a shape (line to cone, one to
  three, a zone left behind), an element, or a trigger (on kill, on crit, on Evade, on spend). Plain number forks
  move into the enhance.
- Class aspects: every class gets 2–3 new play-changing aspects for skills that have none (§3–§8). Aspects stay
  slot-based and drop for every class; `Effect::Param` names the skill.
- Each fork is written below as **A / B**. ★ = a new parameter from §2.2.

### 2.5 Ids, saves and text

- An id is never reused for another skill. A changed skill keeps its id; a merge keeps the surviving id; a new skill
  gets a new id. Cut skills leave `content/` (their text keys too).
- Ranks of an unknown skill key are dropped on load (`convert.rs` `tree_from`) and skill points are earned minus
  spent, so a cut refunds by itself. A skill that moves cluster can break the cluster gates of a saved tree, so the
  character state gets a `tree_version`: an older tree is refunded in full and free once (start skills kept, bar and
  loadouts re-checked by `prune_bar`). The field is serde-defaulted in the state JSON: no SQL migration.
- Names follow the pencil and book theme. Vietnamese per [i18n-glossary.md](../i18n-glossary.md); new terms
  (Heat, Taunt, glyph, soldier, Words) go into the glossary in the PR that adds them.

| New term         | Vietnamese  | New term       | Vietnamese     |
| ---------------- | ----------- | -------------- | -------------- |
| Heat (resource)  | Nhiệt Lượng | Taunt, Taunted | Khiêu Khích    |
| Overheat         | Quá Nhiệt   | Steady         | Vững Tay       |
| Word (a glyph)   | Chữ         | Sketch soldier | lính phác thảo |
| Pointed (status) | Bị Chỉ Điểm | Tandem         | Hợp Kích       |
| Drying (ink)     | Khô Mực     | Throttle       | Hạ Xung        |

## 3. Warden — Hộ Vệ

**Replaced** (#403): the Warden plays three branches now, [class-branches.md](class-branches.md#warden--hộ-vệ-resolve--ý-chí). This
section is the kit of #260 they grew from: the fantasy, the resource and the trunk (Strike, Cleave, Iron Hide, Charge) still
hold, the builds, forks and key passives below do not.

### Identity

| Item      | Design                                                                                                                                            |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| Fantasy   | The hearth's shield: a chalk line on the floor that monsters cannot cross, and that hits back.                                                    |
| Resource  | **Resolve — Ý Chí** (pool 0–100, starts empty): basics and taking hits build it, it decays out of combat (as today).                              |
| Signature | **Hold the Line — Giữ Tuyến**: every point of Resolve spent gives Barrier worth 0.1 % of max life (`on_spend` ★). A 30-cost Cleave = 3 % Barrier. |
| Primary   | Might. Sword, axe, mace, greatsword, greataxe; shield.                                                                                            |

### Core loop

| Step    | Skills                                          | What happens                                               |
| ------- | ----------------------------------------------- | ---------------------------------------------------------- |
| Builder | Strike, Shield Bash, Cinder Stroke; being hit   | +10–12 Resolve per swing; Bash Taunts so the pack hits you |
| Spender | Cleave, Whirl, Reaping, Pyre Line               | Resolve becomes damage and Barrier (Hold the Line)         |
| Payoff  | Earthsplitter, Iron Hide, Last Stand, Avalanche | Barrier is spent for damage (`spendBarrier`) or reflected  |

### Builds

| Build                         | Skills                                                       | Key passive | Plays like                                    |
| ----------------------------- | ------------------------------------------------------------ | ----------- | --------------------------------------------- |
| The Wall — Bức Tường          | Bash, Charge, Shield Wall, Iron Hide, Gather the Line, Whirl | Unbroken    | taunt the pack, stand in it, reflect and spin |
| Red Ledger — Sổ Đỏ            | Strike (Gash), Reaping, Whirl, Leap, Earthsplitter           | Bloodrage   | stack bleeds, cash them in, spread on kill    |
| Cinder Oath — Lời Thề Lửa Tàn | Cinder Stroke, Pyre Line, Hearthfire Brand, Avalanche        | Cinder Oath | burning ground and fire swings                |

### Skills

| Cluster | Skill — Vietnamese                 | Verdict              | Play                                                              | Behaviour, params                   | Forks A / B                                                                               |
| ------- | ---------------------------------- | -------------------- | ----------------------------------------------------------------- | ----------------------------------- | ----------------------------------------------------------------------------------------- |
| basic   | Strike — Đòn Đánh                  | change: takes Gash   | quick swing, +12 Resolve                                          | melee                               | Gash: bleeds 3 s / Sweep: 3 foes in a wide arc                                            |
| basic   | Shield Bash — Đập Khiên            | change               | shove with the shield, Taunts 2 s                                 | melee, `taunt` ★                    | Ring the Shield: hits all around, 50 % stun / Rebuke: +4 Resolve per foe Taunted          |
| basic   | Cinder Stroke — Nét Than Hồng      | keep                 | fire swing, Burning                                               | melee                               | Wide Ember: 4 foes / Flare: a Burning foe bursts on hit (`explode`)                       |
| basic   | Gash — Rạch Sâu                    | **merge** → Strike A | —                                                                 | —                                   | —                                                                                         |
| core    | Cleave — Chém Quét                 | keep                 | heavy arc that knocks back                                        | melee                               | Full Circle: arc −1 / Sundering: Vulnerable 3 s                                           |
| core    | Whirl — Xoáy Kiếm                  | change               | spin and walk for up to 2 s, drains Resolve each tick             | **nova → zone** `follow`, `drain` ★ | Undertow: pulls each tick / Long Spin: lasts until Resolve runs out                       |
| core    | Reaping — Gặt Đỏ                   | keep                 | wide bleeding cut                                                 | melee                               | Harvest: kills heal 3 % / Red Harvest: deals the rest of every bleed now (`consumeDot` ★) |
| core    | Pyre Line — Đường Giàn Lửa         | keep                 | fire runs along the ground ahead                                  | beam                                | Three Pyres: `heads` 3 / Firebreak: the line burns 3 s as a wall (`zoneDur`)              |
| def     | Rallying Cry — Tiếng Hô Hiệu Triệu | change               | +30 Resolve; party within 8 m deals 20 % more for 6 s             | buff, `allies` ★                    | Hearth Song: heals the party 10 % / War Drum: attack speed instead                        |
| def     | Iron Hide — Da Sắt                 | change (#201, #204)  | Barrier 25 % that reflects 40 % of what it absorbs                | barrier, `reflect` ★                | Spiked: reflected hits Taunt / Tempered: 50 % bigger, no reflect, Unstoppable             |
| def     | Shield Wall — Tường Khiên          | change (#204)        | slam: stun and Taunt foes within 3 m, Barrier per foe Taunted     | barrier, `taunt` ★, `allies` ★      | Bulwark Step: knock 5 / Hold Fast: party behind you takes 30 % less 4 s                   |
| mob     | Leap — Nhảy Vồ                     | change (#204)        | land and pull the pack to the landing point                       | leap, `pull`                        | Quake: stun 1.5 s / Hard Landing: Vulnerable 3 s                                          |
| mob     | Charge — Xông Phong                | change (#204)        | Unstoppable rush; Taunts everything it passes                     | dash, `taunt` ★                     | Overrun: +20 Resolve per foe / Battering Ram: carries foes (`carry` ★)                    |
| mastery | Earthsplitter — Xẻ Đất             | change               | breaks your Barrier: +50 % per 10 % Barrier broken                | blast, `spendBarrier` ★             | Fault Line: leaves a slowing crack / Aftershock: `echo` 0.6                               |
| mastery | Hearthfire Brand — Ấn Lửa Bếp Hồng | keep                 | your weapon burns for 8 s                                         | buff                                | Brand the Wound: +15 % vs Burning / Hearth Ward: Barrier on a Burning kill                |
| mastery | Gather the Line — Gom Chiến Tuyến  | keep                 | pulling zone; the setup for Whirl                                 | zone                                | Close Ranks: implodes at the end / Iron Ring: stun 0.3 s each tick                        |
| ult     | Last Stand — Tử Thủ                | change               | 10 s you cannot fall below 1 life, then heal half of what it held | buff, `undying` ★                   | Lasting: +5 s / Second Wind: also fills Resolve                                           |
| ult     | Avalanche — Lở Núi                 | change (#201)        | boulders fall in a line toward the target                         | blast, `line` ★                     | Rockslide: stun 2 s / Crushing: Vulnerable 4 s                                            |

17 skills: 1 merged, 0 new.

### Synergies

| Combo                                             | Why it works                                                            |
| ------------------------------------------------- | ----------------------------------------------------------------------- |
| Charge → Gather the Line → Whirl → Earthsplitter  | Taunt and pull the pack, spin it down, break the Barrier the spin built |
| Shield Wall (Taunt) + Iron Hide (reflect)         | Taunted foes hit you; the Barrier sends 40 % back                       |
| Strike (Gash) → Reaping (Red Harvest) + Bloodrage | stack bleeds, cash them in at once, kills spread the rest               |

### Key passives

| Key — Vietnamese                      | Today                              | Redesign                                                                         |
| ------------------------------------- | ---------------------------------- | -------------------------------------------------------------------------------- |
| Unbroken — Bất Khuất                  | −15 % damage taken at high Resolve | While you hold a Barrier, Resolve does not decay and Taunted foes deal 20 % less |
| Bloodrage — Cuồng Huyết               | a status on kill                   | A bleeding foe you kill spreads its bleed to 3 foes nearby (`Spread` ★)          |
| Hearth's Wrath — Cơn Thịnh Nộ Bếp Lửa | +Resolve on kill, 20 % more core   | Core skills spend all Resolve and deal 1 % more per point spent                  |
| Cinder Oath — Lời Thề Lửa Tàn         | melee may Burn                     | keep                                                                             |

### Aspects

| Aspect ★ — Vietnamese   | Effect                                          |
| ----------------------- | ----------------------------------------------- |
| Rebounding — Dội Lại    | Iron Hide's reflect hits every foe within 3 m   |
| Hearthstone — Đá Bếp    | Earthsplitter keeps your Barrier, once per 10 s |
| Unending Whirl (change) | was `echo` and cost; now halves Whirl's `drain` |

## 4. Emberwright — Hỏa Sư

**Replaced** (#403): the Emberwright plays three branches now,
[class-branches.md](class-branches.md#emberwright--hỏa-sư-heat--nhiệt-lượng). This section is the kit of #261 they grew
from: the fantasy, the resource and the trunk (Spark, Ember Bolt, Gale Step, Cauterize) still hold, the builds, forks and
key passives below do not. Where #261 differed from it, see [decisions.md](../decisions.md).

### Identity

| Item      | Design                                                                                                                                                                |
| --------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Fantasy   | Keeper of the old fires: draws flame, frost and storm on the page and keeps the heat from burning the paper.                                                          |
| Resource  | **Heat — Nhiệt Lượng** (fill 0–100, replaces Focus): fire casts add Heat, frost casts vent it, it falls 8/s after 2 s without a cast.                                 |
| Signature | **Overheat — Quá Nhiệt**: at 100 Heat you Overheat for 4 s: fire deals 30 % more, each cast burns you for 3 % life, no Heat is gained; then Heat is 0 (`overflow` ★). |
| Elements  | Fire builds Heat. Frost vents it: +1 % damage per point vented (`vent`, `perUnit` ★). Storm leaves it alone: +0.15 % crit per Heat.                                   |

### Core loop

| Step    | Skills                                                   | What happens                                |
| ------- | -------------------------------------------------------- | ------------------------------------------- |
| Builder | Cinderling, Ember Bolt, Ember Step, Flame Wreath         | +8 to +20 Heat a cast                       |
| Spender | Ice Lance, Frost Ward, Vent, Gale Step, Deep Freeze      | vent Heat for burst, Barrier or a fire line |
| Payoff  | Overheat window with Inkfall or Firestorm; or a 60+ vent | ride the top, or dump it all in one cast    |

### Builds

| Build                 | Skills                                                         | Key passive   | Plays like                                                 |
| --------------------- | -------------------------------------------------------------- | ------------- | ---------------------------------------------------------- |
| Pyre — Giàn Hỏa       | Cinderling, Ember Bolt, Flame Wreath, Inkfall, Vent, Firestorm | Conflagration | climb to 100, Overheat on purpose, Vent at the end         |
| Quench — Tôi Thép     | Ember Bolt, Ice Lance, Frost Ward, Gale Step, Deep Freeze      | Permafrost    | heat up with fire, dump it with frost: hot and cold        |
| Stormcaller — Gọi Bão | Spark, Chain Lightning, Static Margin, Call the Storm          | Living Storm  | stay hot for crits, storm crits vent so you never Overheat |

### Skills

| Cluster | Skill — Vietnamese             | Verdict                  | Play                                                                             | Behaviour, params               | Forks A / B                                                                           |
| ------- | ------------------------------ | ------------------------ | -------------------------------------------------------------------------------- | ------------------------------- | ------------------------------------------------------------------------------------- |
| basic   | Spark — Tia Lửa Điện           | keep                     | fast storm bolt, no Heat                                                         | projectile                      | Fork: 3 bolts / Arc: chains to 2                                                      |
| basic   | Frost Shard — Mảnh Băng        | change                   | chilling shard, vents 4 Heat                                                     | projectile, `vent` ★            | Shatter: explodes on a Chilled foe / Hoarfrost: converts to a 3-shard cone            |
| basic   | Cinderling — Đốm Tàn           | change                   | burning mote, +8 Heat                                                            | projectile, `fill` ★            | Twin Motes: 2 / Kindle: burning foes burst                                            |
| core    | Ember Bolt — Đạn Than Hồng     | change                   | exploding fire bolt, +15 Heat                                                    | projectile, `fill` ★            | Trefoil: 3 bolts in a fan / Slow Burn: burn ×2, lasts 5 s                             |
| core    | Ice Lance — Thương Băng        | change, takes Rime Lance | piercing lance, vents up to 30 Heat, +1.5 % per point                            | projectile, `vent`, `perUnit` ★ | Rime: a 9 m beam that vents over its ticks / Shatterpoint: freezes Chilled foes       |
| core    | Chain Lightning — Sét Chuỗi    | keep                     | bolt that jumps 4                                                                | chain                           | Gathering: each jump +15 % / Grounding: the last jump stuns                           |
| core    | Rime Lance — Thương Sương Giá  | **merge** → Ice Lance A  | —                                                                                | —                               | —                                                                                     |
| def     | Cauterize — Hàn Vết Thương     | change (#201), was Mend  | heal 1 % life per Heat, vents all                                                | heal, `vent`, `perUnit` ★, fire | Searing: also burns foes within 3 m / Banked: leaves 30 Heat                          |
| def     | Frost Ward — Vòng Sương Hộ Thể | change (#201)            | freeze nova; Barrier = 0.3 % life per Heat vented                                | nova, `vent` ★                  | Glaze: Barrier also reflects frost / Cold Snap: radius ×1.5, no Barrier               |
| def     | Flame Wreath — Vòng Hoa Lửa    | change (#201)            | fire ring knocks back, +20 Heat, no self-burn for 4 s                            | nova, `fill` ★                  | Wreath of Thorns: `echo` 0.7 / Updraft: haste while Overheated                        |
| mob     | Gale Step — Bước Gió           | change (#204)            | dash that vents 10 Heat into a fire line behind you                              | dash, `trail` ★, `vent` ★       | Wildfire: the line is twice as long / Tailwind: the line hastes you                   |
| mob     | Ember Step — Bước Tàn Than     | change                   | leap in, burning ground, +10 Heat                                                | leap, `fill` ★                  | Banked Coals: ground lasts 5 s / Flashpoint: lands with a 0.5 s stun                  |
| mastery | Inkfall — Mực Sa               | keep                     | slow heavy fire drop; while Overheated it falls twice                            | blast, `fill` ★                 | Downpour: 3 small drops / Ink Lake: ground burns 6 s                                  |
| mastery | Static Margin — Vòng Tĩnh Điện | keep                     | storm ring that walks with you                                                   | zone                            | Static: stun 0.2 s each tick / Pull of the Storm: pulls 2                             |
| mastery | **Vent — Xả Nhiệt** ★          | **new**                  | dump all Heat in a 4 m nova, +2 % per point; at 80+ it is a full Freeze if frost | nova, `consume` ★, `perUnit` ★  | Frost Vent: converts to frost (`Element` ★) / Chimney: a 6 m column instead of a nova |
| mastery | Blizzard — Bão Tuyết           | **cut**                  | frost zone overlaps Frost Ward, Static Margin and Deep Freeze                    | —                               | —                                                                                     |
| ult     | Firestorm — Bão Lửa            | change (#201)            | storm that follows you; you are Overheated for its length, no self-burn          | zone                            | Wide: radius ×1.3 / Eye of the Storm: +40 % at its centre                             |
| ult     | Deep Freeze — Băng Phong       | change (#201)            | vents all Heat; freeze time +1 s per 25 Heat                                     | nova, `vent`, `perUnit` ★       | Glacial Shell: Barrier per foe frozen / Brittle: Vulnerable 6 s                       |
| ult     | Call the Storm — Gọi Bão       | change (#201)            | strikes fall on foes, not at random; +1 strike per 20 Heat                       | blast, `count` per Heat         | Thunderhead: stun 1.5 s / Static Charge: each strike vents 4 Heat                     |

17 skills: 1 merged, 1 cut, 1 new.

### Synergies

| Combo                                          | Why it works                                                        |
| ---------------------------------------------- | ------------------------------------------------------------------- |
| Ember Bolt ×3 → Ice Lance                      | build 45 Heat with fire, vent 30 into one lance for +45 %           |
| Flame Wreath → Overheat → Inkfall twice → Vent | the wreath makes Overheat safe; Inkfall doubles in it; Vent ends it |
| Gale Step fire line + Static Margin            | dash through the pack: fire under it and the storm ring around you  |

### Key passives

| Key — Vietnamese            | Today                      | Redesign                                                                |
| --------------------------- | -------------------------- | ----------------------------------------------------------------------- |
| Conflagration — Đại Hỏa     | 20 % more vs Burning       | Overheat lasts 6 s, fire deals 25 % more in it, its self-burn is halved |
| Permafrost — Băng Vĩnh Cửu  | 25 % more vs crowd control | Venting 40+ Heat in one cast Freezes foes hit 1 s; 25 % more vs Frozen  |
| Living Storm — Cơn Bão Sống | 20 % more storm, +8 % crit | +0.2 % storm crit per Heat; each storm crit vents 3 Heat                |
| Overflow — Tràn Đầy         | core may cost nothing      | You never Overheat: at 100 you vent 50 Heat as a nova (2× weapon)       |

### Aspects

| Aspect ★ — Vietnamese    | Effect                                                            |
| ------------------------ | ----------------------------------------------------------------- |
| Kiln-Heart — Tim Lò Nung | Overheat starts with a fire nova (2× weapon, 4 m)                 |
| Quenching — Tôi Băng     | an Ice Lance that vents 30+ Heat splits into 3                    |
| Glacier's Heart (change) | was Ice Lance freeze; now Frost Ward's Barrier lasts until broken |

## 5. Strider — Du Hiệp

**Replaced** (#403): the Strider plays three branches now, [class-branches.md](class-branches.md#strider--du-hiệp-breath--hơi-sức).
This section is the kit of #262 they grew from: the fantasy, the resource of a Strider before level 15 and the trunk (Quick
Shot, Arrow Fan, Tumble, Hunter's Mark) still hold, the builds, forks and key passives below do not.

### Identity

| Item      | Design                                                                                                                                                  |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Fantasy   | Keeper of the roads: reads the quarry, never stands where it strikes.                                                                                   |
| Resource  | **Breath — Hơi Sức** (pool 0–100, kept; #205 called it Focus): regen ×2 after 2 s without being hit (`unhurt` ★), a hit taken costs 10 (`hurt_loss` ★). |
| Signature | **Steady — Vững Tay**: at 80+ Breath you are Steady: +15 % crit chance, and the next core projectile pierces (`CastBonus.pierce` ★).                    |
| Quarry    | Hunter's Mark is the one Marked foe; a kill moves the Mark to the nearest foe (`markJump` ★).                                                           |

### Core loop

| Step    | Skills                                             | What happens                                             |
| ------- | -------------------------------------------------- | -------------------------------------------------------- |
| Builder | Quick Shot, Thorn Shot, Twin Cut; not being hit    | Breath refills; dodging keeps you Steady                 |
| Spender | Arrow Fan, Piercing Shot, Venom Burst, Shadow Fang | Breath spent while Steady crits and pierces              |
| Payoff  | Longdraw on the Marked quarry; Hundred Arrows      | a Steady, Marked crit ends the target and the Mark jumps |

### Builds

| Build                              | Skills                                                         | Key passive  | Plays like                              |
| ---------------------------------- | -------------------------------------------------------------- | ------------ | --------------------------------------- |
| Longshot — Tầm Xa                  | Quick Shot, Piercing Shot, Hunter's Mark, Longdraw, Hawk's Eye | Precision    | kite, stay Steady, one big Marked shot  |
| Venom and Snares — Độc và Bẫy      | Thorn Shot, Venom Burst, Snare Trap, Caltrops, Rain of Arrows  | Venomous     | lay the field, poison stacks, pop them  |
| Knife in the Dark — Dao Trong Bóng | Twin Cut, Shadow Fang, Smoke Pouch, Tumble, Nightfall          | Night Walker | in, cut, smoke, out; Evades fuel Ambush |

### Skills

| Cluster | Skill — Vietnamese                | Verdict                   | Play                                                                    | Behaviour, params                    | Forks A / B                                                                                   |
| ------- | --------------------------------- | ------------------------- | ----------------------------------------------------------------------- | ------------------------------------ | --------------------------------------------------------------------------------------------- |
| basic   | Quick Shot — Bắn Nhanh            | keep                      | fast arrow                                                              | projectile                           | Split: 2 arrows / Ricochet: bounces to 1 more foe (`chain`)                                   |
| basic   | Twin Cut — Song Trảm              | keep                      | two quick cuts                                                          | melee                                | Viper Cuts: poison / Lunge: leap 5 m to the target                                            |
| basic   | Thorn Shot — Tên Gai              | keep                      | poison arrow                                                            | projectile                           | Thorn Spray: 3 arrows / Burst Pod: bursts on a poisoned foe                                   |
| core    | Arrow Fan — Quạt Tên              | keep                      | five-arrow fan                                                          | projectile                           | Hail: each arrow pierces 2 / Hobble: slows 30 %                                               |
| core    | Piercing Shot — Mũi Tên Xuyên Phá | keep                      | line arrow through everything                                           | projectile                           | Exposing: Vulnerable 3 s / Twin Draw: `echo` 0.6                                              |
| core    | Venom Burst — Bình Nọc Vỡ         | change                    | flask that bursts poison; deals the rest of poison on Marked            | blast, `consumeDot` ★                | Spatter: 3 flasks / Lingering: the cloud slows and lasts 6 s                                  |
| core    | Shadow Fang — Nanh Bóng Tối       | change, takes Flurry      | three shadow cuts on up to 3 foes                                       | melee                                | Flurry: 6 hits, half each, bleed / Fang of Night: +40 % vs crowd control                      |
| core    | Flurry — Loạn Đao                 | **merge** → Shadow Fang A | —                                                                       | —                                    | —                                                                                             |
| def     | Smoke Pouch — Túi Khói            | change (#204)             | stun around you, monsters forget you, Breath to 100                     | nova, `dropThreat` ★                 | Choking Smoke: foes inside are Vulnerable / Vanish: 1.5 s untouchable                         |
| def     | Snare Trap — Bẫy Thòng Lọng       | change (#201)             | roots the first foe 2 s and Marks it                                    | trap, `mark`                         | Noose Line: 3 traps in a line / Venom Snare: poisons the snared foe                           |
| def     | Caltrops — Chông Sắt              | keep                      | slowing patch; foes in it are Vulnerable                                | zone                                 | Barbed: bleeds / Scatter: thrown 8 m away                                                     |
| mob     | Tumble — Lộn Nhào                 | change (#204)             | roll: Steady for 2 s, next shot pierces, Mark moves to the foe you face | dash, `CastBonus.pierce` ★           | Doubleback: fires a Quick Shot at the nearest foe / Caltrop Roll: leaves caltrops (`trail` ★) |
| mob     | Hook and Line — Móc và Dây        | change (#204)             | hook to a foe or wall; arriving refills 25 Breath                       | leap                                 | Reel In: pulls the foe to you instead / Hooked: stun 1 s                                      |
| mastery | Rain of Arrows — Mưa Tên          | keep                      | arrows fall on an area                                                  | zone                                 | Wide: radius ×1.3 / Fire Arrows: converts to fire (`Element` ★)                               |
| mastery | Hunter's Mark — Dấu Thợ Săn       | change                    | Marks one quarry: +30 % damage taken; moves on a kill                   | mark, `markJump` ★                   | Pack Hunt: Marks all within 4 m for half / Deep Mark: +15 % and crits on it refill 5 Breath   |
| mastery | **Longdraw — Căng Dây** ★         | **new**                   | hold, then one shot: spends all Breath, +1 % per point, crits if Steady | projectile, `consume` ★, `perUnit` ★ | Through and Through: pierces all / Pinning: roots 2 s                                         |
| ult     | Hundred Arrows — Bách Tiễn        | keep                      | a storm of arrows that walks with you                                   | zone                                 | Heavy Shafts: coef ×1.3 / Quick Nock: cooldown −12 s                                          |
| ult     | Hawk's Eye — Mắt Ưng              | change                    | 8 s always Steady; every crit Marks                                     | buff, status `effects` ★             | Keen: +50 % crit damage / Second Breath: refills Breath on each kill                          |
| ult     | Nightfall — Màn Đêm Buông         | keep                      | darkness: stun, Vulnerable, untouchable and quick                       | nova                                 | Long Night: lasts 2 s longer / Dusk Echo: `echo` 0.6                                          |

18 skills: 1 merged, 1 new.

### Synergies

| Combo                                     | Why it works                                                |
| ----------------------------------------- | ----------------------------------------------------------- |
| Snare Trap (Mark) → Tumble → Longdraw     | the trap Marks, the roll makes you Steady, the shot ends it |
| Thorn Shot ×3 → Venom Burst on the Marked | poison stacks are paid out at once on the quarry            |
| Smoke Pouch → Shadow Fang → Tumble        | threat dropped and Breath full: cut while Steady, roll out  |

### Key passives

| Key — Vietnamese         | Today                                | Redesign                                                              |
| ------------------------ | ------------------------------------ | --------------------------------------------------------------------- |
| Precision — Chuẩn Xác    | 20 % more vs Vulnerable, +5 % crit   | Steady crits deal 40 % more; Steady starts at 70 Breath               |
| Venomous — Kịch Độc      | hits poison, Breath on kill          | Poison stacks to 10; a poisoned foe that dies spreads its stacks      |
| Night Walker — Kẻ Đi Đêm | 20 % more shadow; Evade gives Ambush | keep, and takes Ambusher: Tumble and Smoke Pouch give 3 Ambush stacks |
| Ambusher — Kẻ Phục Kích  | Ambush on Tumble and Smoke Pouch     | **merge** → Night Walker                                              |

### Aspects

| Aspect ★ — Vietnamese                   | Effect                                                |
| --------------------------------------- | ----------------------------------------------------- |
| Fletcher's Patience — Kiên Nhẫn Thợ Tên | Steady at 60 Breath                                   |
| Doubling Back — Quay Đầu                | Tumble fires a Quick Shot at every foe within 6 m     |
| Quarry's End — Cùng Đường               | a kill on the Marked quarry refunds Longdraw's Breath |

## 6. Cyborg

**Built** (#265): every row of this section. The mastery skills cost 80 Compute so that the free cast matters; where
else the build differs, see [decisions.md](../decisions.md).

Not creatable (unlocked by an account flag, starts at 99, fixed bar). It stays overpowered on purpose
([decisions.md](../decisions.md)); this pass only gives it a resource rule and play-changing forks. The size of its
coefficients (up to 80, #201) is decided in #201's number PR, not here.

| Item     | Design                                                                                                                                                                                |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Fantasy  | Trained on everything: lasers, drones, orbital strikes.                                                                                                                               |
| Resource | **Compute — Tính Lực** (pool 400). **Throttle — Hạ Xung** ★: under 25 % Compute casts are 30 % slower. At full Compute the next mastery skill costs nothing (`When::ResourceFull` ★). |
| Builds   | Beam (Attention Beam, Regularize), Swarm (Drone Swarm, Overclock), Collapse (Singularity, Gradient Descent), Brawler (Rocket Fist, Checkpoint).                                       |

Forks that are generic today (`oncast:status`, `oncast:resource`) become play-changing:

| Skill — Vietnamese          | Forks A / B                                                               |
| --------------------------- | ------------------------------------------------------------------------- |
| Firewall — Tường Lửa        | Packet Filter: reflects projectiles / Burn-In: the wall ring burns 4 s    |
| Hallucination — Ảo Giác     | Mirage: foes attack each other 2 s / Deep Dream: `echo` 1                 |
| Phase Shift — Dịch Pha      | Blink Chain: 2 charges / Pillar: coef ×1.5                                |
| Overclock — Ép Xung         | Turbo: resets cooldowns / Liquid Cooling: no Throttle while it lasts      |
| Backprop — Lan Truyền Ngược | Batch: 3 bolts / Gradient Clip: kills refund 30 Compute                   |
| Fine-Tune — Tinh Chỉnh      | Checkpoint Restore: `rewind` 2 s ★ / Early Stop: cooldowns −2 s           |
| Checkpoint — Điểm Lưu       | Rollback: dash back to where you were 3 s ago / Slow Zone: `zoneSlow` 0.6 |

## 7. Tamer — Thuần Thú Sư

**Replaced** (#403): the Tamer plays three branches now, [class-branches.md](class-branches.md#tamer--thuần-thú-sư-rapport--gắn-kết).
This section is the kit of #263 they grew from: the fantasy, Rapport, Call and Answer and the trunk (Lash, Blot Mastiff, Sic,
Heel) still hold, the builds, forks and key passives below do not.

Depends on #199 (companion growth), #200 (2 slots at level 1), #202 (companions use the owner's damage, crit,
weapon and Marked) and #203 (companion items). Without #202 no Tamer build here works.

### Identity

| Item      | Design                                                                                                                                                                    |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Fantasy   | Coaxes the doodles in the margins back to life and fights with them: a whip and a whistle.                                                                                |
| Resource  | **Rapport — Gắn Kết** (pool 0–100, starts at 50): +2 per companion hit (`on_pet_hit` ★, icd 0.2 s), +10 per Lash, regen 2/s. Spent by commands.                           |
| Signature | **Call and Answer — Hô Ứng**: Lash makes its target Pointed 3 s: every companion switches to it and hits it 20 % harder; their hits on a Pointed foe give 1 more Rapport. |
| Summons   | Sketches cost no Rapport; they have cooldowns and the `resummon` timer. Slots: 2 at level 1 (#200), 3 with Pack Leader.                                                   |

### Core loop

| Step    | Skills                               | What happens                                                |
| ------- | ------------------------------------ | ----------------------------------------------------------- |
| Builder | Lash, companion hits                 | Lash points the pack; their hits fill Rapport               |
| Spender | Sic, Pounce, Whipcrack, Bold Strokes | Rapport becomes empowered companions (or a shared strike)   |
| Payoff  | Crowded Margin or The Great Sketch   | the pack or the one beast at full power; bond xp from kills |

### Builds

| Build                    | Skills                                                              | Key passive | Plays like                                                            |
| ------------------------ | ------------------------------------------------------------------- | ----------- | --------------------------------------------------------------------- |
| Pack Master — Chủ Bầy    | Lash, Sic, Finch, Mastiff, Moth, Heel, Bold Strokes, Crowded Margin | Pack Leader | three companions; point, command, stay back                           |
| Beast-Bonded — Song Hành | Lash, Mastiff, Whipcrack, Pounce, Scamper, Bound, The Great Sketch  | Bonded Hand | one Mastiff; you fight beside it, Tandem strikes                      |
| Brood — Bầy Bọ           | Beetle, Moth, Sic, Redraw, Heel                                     | Great Beast | beetles poison and burst on death, the moth keeps them (#203 aspects) |

### Skills

| Cluster | Skill — Vietnamese                                | Verdict       | Play                                                                                  | Behaviour, params             | Forks A / B                                                                        |
| ------- | ------------------------------------------------- | ------------- | ------------------------------------------------------------------------------------- | ----------------------------- | ---------------------------------------------------------------------------------- |
| basic   | Lash — Quất Roi                                   | change        | long whip; target is Pointed                                                          | melee, status `pointed` ★     | Crack: 3 foes in a line / Sting: Vulnerable 2 s                                    |
| basic   | Sic — Xông Lên                                    | change        | spends 20 Rapport: companions rush the target, +20 % attack speed 4 s                 | command, `cost`               | Frenzy: +20 % more per companion out / Hamstring: their hits slow                  |
| core    | Sketch: Blot Mastiff — Phác Họa: Chó Ngao Vết Mực | keep          | the tank companion                                                                    | summon                        | Heavy Ink: life ×1.3, taunts / Mauler: bite cleaves (#203)                         |
| core    | Sketch: Quill Finch — Phác Họa: Sẻ Lông Bút       | keep          | ranged companions, two per cast                                                       | summon                        | Flock: count 2 / Barbed Quills: shots pierce (#203)                                |
| core    | **Whipcrack — Roi Vang** ★                        | **new**       | cone crack, 5 foes; companions in reach strike too                                    | melee, `petStrike` ★          | Flay: bleeds / Rally the Line: +5 Rapport per companion that strikes               |
| core    | **Pounce — Vồ Mồi** ★                             | **new**       | spends 25 Rapport: companions leap on the target for 1.5×; the Mastiff knocks it down | command `order` 2 ★           | Pile On: each extra companion +25 % / Leap With Them: you leap too (`petFollow` ★) |
| def     | Heel — Gọi Về                                     | change (#204) | every companion jumps to you; you and they get a shield                               | command, `recall` ★           | Circle the Wagons: they taunt 2 s on arrival / Lick Wounds: heals them 20 %        |
| def     | Sketch: Hatch Beetle — Phác Họa: Bọ Gạch Chéo     | keep          | poison companion                                                                      | summon                        | Hard Shell: life ×1.3 / Brood Burst: poison nova on death (#203)                   |
| def     | Redraw — Vẽ Lại                                   | keep          | heal companions, revive the fallen                                                    | rally                         | Fresh Lines: +20 % heal / Inked Hide: Barrier 25 %                                 |
| mob     | Scamper — Lủi Nhanh                               | change (#204) | swap places with a companion; foes near it are knocked                                | **dash → `swap`** ★           | Bait: the companion taunts after the swap / Twice Shy: 2 charges                   |
| mob     | **Bound — Phóng Cùng Bầy** ★                      | **new**       | leap; every companion lands with you                                                  | leap, `petFollow` ★           | Stampede: landing stuns 1 s / Scatter Ink: leaves a slowing blot (`trail` ★)       |
| mastery | Sketch: Smudge Moth — Phác Họa: Bướm Đêm Nhòe     | keep          | healing companion                                                                     | summon                        | Dust Wings: heal also shields (#203) / Night Moth: blinds, foes miss 20 %          |
| mastery | Bold Strokes — Nét Mạnh                           | change        | spends all Rapport: companions +1 % damage per point for 8 s                          | rally, `consume`, `perUnit` ★ | Heavy Line: +50 % duration / Shared Strokes: you get half of it                    |
| ult     | Crowded Margin — Lề Trang Chật Kín                | keep          | every companion: ×1.5 damage, revive and heal                                         | rally                         | Long Page: +4 s / Overflowing: sketches a free finch for its length                |
| ult     | The Great Sketch — Đại Phác Họa                   | keep          | the first companion grows: full heal, ×2 damage                                       | rally                         | Titan: +6 s / Ink Armour: Barrier 40 %                                             |

15 skills: 3 new. Today's passives stay; Full Page moves to core (#200).

### Synergies

| Combo                                      | Why it works                                                       |
| ------------------------------------------ | ------------------------------------------------------------------ |
| Lash (Pointed) → Sic → Bold Strokes        | point, rush; their hits on the Pointed foe pay for the frenzy      |
| Mastiff + Whipcrack + Bonded Hand (Tandem) | you and the hound hit the same foe: every crack is a Tandem strike |
| Scamper (swap) + Heel (Circle the Wagons)  | pull the pack in, swap out of danger, the Mastiff holds            |

### Key passives

| Key — Vietnamese             | Today                                | Redesign                                                                                                      |
| ---------------------------- | ------------------------------------ | ------------------------------------------------------------------------------------------------------------- |
| Pack Leader — Đầu Đàn        | +1 slot, 10 % more speed             | keep; commands cost 25 % less per companion out                                                               |
| Great Beast — Mãnh Thú       | lone companion +60 %, 30 % more life | keep; the lone companion's hits Point too                                                                     |
| Bonded Hand — Bàn Tay Gắn Bó | 25 % more own damage, life on hit    | **Tandem — Hợp Kích**: when you and a companion hit one foe within 0.6 s, a Tandem strike lands (0.5× weapon) |

### Aspects (#203)

| Aspect ★ — Vietnamese | Effect                               |
| --------------------- | ------------------------------------ |
| Mauling — Cắn Xé      | the Mastiff's bite cleaves           |
| Barbed — Gai Lông     | Finch shots pierce                   |
| Brood — Ổ Trứng       | a Beetle bursts poison when it falls |
| Dust Wings — Cánh Bụi | the Moth's heal also shields         |

## 8. Glossator — Chú Giải Sư

**Replaced** (#403): the Glossator plays three branches now, [class-branches.md](class-branches.md#glossator--chú-giải-sư-wet-ink--mực-ướt).
This section is the kit of #264 they grew from: the fantasy, the resource and the trunk (Flick of the Nib, Strikethrough, Stet,
Turn the Page) still hold, the builds, forks and key passives below do not.

### Identity

| Item      | Design                                                                                                                                                                                                               |
| --------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Fantasy   | Writes in the margins of the world, and what is written happens: notes, words, crossed-out lines and drafts.                                                                                                         |
| Resource  | **Wet Ink — Mực Ướt** (fill 0–100): every cast writes ink (basics +8, cores +12 to +15); after 2.5 s without a cast it dries at 10/s (**Drying — Khô Mực**).                                                         |
| Signature | **Finishers read the page**: Strikethrough, Read Aloud and the drafts spend Wet Ink (`consume`, `perUnit` ★). A finisher at 80+ ink leaves a Blot where it lands.                                                    |
| Words     | Write a Word puts a glyph on the ground in the ink of your last basic: Flick → Word of Night (slow, Vulnerable), Rubric → Word of Fire (burn), Two Strokes → Word of Iron (stun). Up to 3. Read Aloud sets them off. |

### Core loop

| Step    | Skills                                                     | What happens                                              |
| ------- | ---------------------------------------------------------- | --------------------------------------------------------- |
| Builder | Flick, Rubric, Two Strokes, Blot, Write a Word             | ink fills; the last basic picks the next Word's ink       |
| Spender | Strikethrough, Read Aloud, Draft: Swordsman, Draft: Archer | ink becomes a line, the glyphs going off, or soldiers     |
| Payoff  | Palimpsest, The Red Pen, The First Draft                   | everything written goes off again, or an army on the page |

### Builds

| Build                           | Skills                                                                                | Key passive | Plays like                                                        |
| ------------------------------- | ------------------------------------------------------------------------------------- | ----------- | ----------------------------------------------------------------- |
| Ink Summoner — Sổ Phác Thảo     | Flick, Blot, Draft: Swordsman, Draft: Archer, Transpose, The First Draft              | Pentimento  | write ink, spend it on sketch soldiers (#189), fight behind them  |
| Words of Power — Lời Quyền Năng | Flick, Rubric, Two Strokes, Write a Word, Footnote, Read Aloud, Circle It, Palimpsest | Scholiast   | mix the basics, write three Words, read them out on a Circled foe |
| Red Pen Duelist — Bút Đỏ        | Two Strokes, Rubric, Strikethrough, Redline, Stet, The Red Pen                        | Overwrite   | close range, fire, finisher lines                                 |

### Skills

| Cluster | Skill — Vietnamese                         | Verdict             | Play                                                                    | Behaviour, params                      | Forks A / B                                                                              |
| ------- | ------------------------------------------ | ------------------- | ----------------------------------------------------------------------- | -------------------------------------- | ---------------------------------------------------------------------------------------- |
| basic   | Flick of the Nib — Vẩy Ngòi Bút            | change              | ink drop, +8 ink; next Word is Night                                    | projectile, `fill` ★                   | Spatter: 3 drops / Wet Spot: slows                                                       |
| basic   | Two Strokes — Hai Nét Bút                  | change              | two quick nib cuts, +8 ink; next Word is Iron                           | melee, `fill` ★                        | Cross-Hatch: bleeds / Wide Hand: 5 foes                                                  |
| basic   | Rubric — Chữ Đỏ                            | change              | red-ink bolt, burns, +8 ink; next Word is Fire                          | projectile, `fill` ★                   | Rubricated: +40 % vs Vulnerable / Red Spill: bursts                                      |
| core    | Strikethrough — Gạch Ngang                 | change              | the line finisher: spends all ink, +1.2 % per point                     | beam, `consume`, `perUnit` ★           | Second Pass: strikes twice / Crossed Out: Vulnerable 3 s                                 |
| core    | Blot — Vết Nhòe                            | change              | heavy blot, slow pool, +15 ink                                          | blast, `fill` ★                        | Spilling: 3 blots / Soak: the pool deals damage, lasts 5 s                               |
| core    | **Write a Word — Viết Chữ** ★              | **new**             | writes a glyph at the target, +12 ink, 3 charges                        | `inscribe` ★                           | Bold Type: glyph radius ×1.5 / Living Word: a glyph also goes off when a foe steps on it |
| core    | **Draft: Swordsman — Bản Nháp: Kiếm Sĩ** ★ | **new** (#189)      | spends 30 ink: a pencil swordsman for 20 s, up to 3                     | summon `pool` sketch, `fade` ★         | Heavy Draft: +50 % life, taunts / Quick Draft: 2 at once, 10 s                           |
| def     | Stet — Giữ Nguyên                          | change (#201, #204) | "let it stand": restore the life lost in the last 2 s                   | barrier, `rewind` ★                    | Let It Stand: also Barrier 15 % / Undo: also clears crowd control                        |
| def     | Footnote — Cước Chú                        | change (#201)       | writes a Word of Binding under you: roots foes that step on it          | **trap → `inscribe`** ★                | Ibid.: 2 glyphs / Op. Cit.: rooted foes are Vulnerable                                   |
| def     | Correction — Đính Chính                    | **cut**             | heal clone of Mend; Stet's rewind is the class heal                     | —                                      | —                                                                                        |
| mob     | Turn the Page — Lật Trang                  | change (#204)       | dash; leaves an ink trail that slows, +10 ink                           | dash, `trail` ★, `fill` ★              | Dog-Ear: the trail is a Word of Night / Page Turner: 2 charges                           |
| mob     | **Transpose — Đảo Chữ** ★                  | **new**             | the proofreader's mark: swap places with a soldier or a foe             | `swap` ★                               | Misprint: the foe is stunned 1 s / Reorder: soldiers swap too, Taunt                     |
| mob     | Skip to the Margin — Nhảy Ra Lề            | **cut**             | a plain leap; Transpose replaces it                                     | —                                      | —                                                                                        |
| mastery | Circle It — Khoanh Lại                     | keep                | Marks foes in a ring: +25 % damage taken                                | mark                                   | Ring Twice: radius +1.5 / Annotated: Words on a Circled foe go off twice                 |
| mastery | Redline — Đường Sửa Đỏ                     | change, from core   | red line that jumps between foes                                        | chain                                  | Long Correction: +2 jumps / Margin Note: each jump writes 4 ink                          |
| mastery | **Read Aloud — Xướng Lời** ★               | **new**             | the Word finisher: spends all ink; every glyph goes off, +1 % per point | nova `speak` ★, `consume`, `perUnit` ★ | Run-on: each glyph +20 % on the last / Echoing Voice: glyphs stay for one more reading   |
| mastery | **Draft: Archer — Bản Nháp: Cung Thủ** ★   | **new** (#189)      | spends 30 ink: a pencil archer for 20 s, up to 2                        | summon `pool` sketch, `fade` ★         | Long Bow: range ×1.5 / Smudged Arrows: hits slow                                         |
| mastery | Underline — Gạch Chân                      | **cut**             | a plain +damage buff                                                    | —                                      | —                                                                                        |
| mastery | Ditto — Như Trên                           | **cut**             | its effect lives on in Overwrite                                        | —                                      | —                                                                                        |
| ult     | Palimpsest — Bản Viết Chồng                | change (#201)       | writes 3 Words around you and reads every glyph twice                   | `inscribe` ★ + `speak` ★               | Overwritten: glyphs Freeze / Deep Layers: 5 Words                                        |
| ult     | The Red Pen — Cây Bút Đỏ                   | change (#201)       | 8 s: every basic also casts a free Redline                              | **zone → buff**, status `effects` ★    | Red Ink Flood: Redline +2 jumps / Final Edit: kills refill 15 ink                        |
| ult     | **The First Draft — Bản Thảo Đầu Tiên** ★  | **new**             | sketches 4 swordsmen and 2 archers for 12 s, outside the cap            | summon `pool` sketch, `fade` ★         | Fair Copy: they last 20 s / Rough Edges: they explode in ink when they fade              |
| ult     | Blank Page — Trang Trắng                   | **cut**             | frost nova clone of Deep Freeze (#201)                                  | —                                      | —                                                                                        |

18 skills: 6 cut (Whiteout too, below), 6 new. Frost leaves the Glossator: it belongs to the Emberwright.

| Cut                  | Why                                                                              |
| -------------------- | -------------------------------------------------------------------------------- |
| Whiteout — Xóa Trắng | a frost nova core; frost is the Emberwright's; Footnote and Circle It do control |

### Sketch soldiers (#189)

| Soldier — Vietnamese           | Attack | Pool   | Cap | Fades after | Look (`variety-archetypes.js`)                    |
| ------------------------------ | ------ | ------ | --- | ----------- | ------------------------------------------------- |
| Draft Swordsman — Kiếm Sĩ Nháp | melee  | sketch | 3   | 20 s        | half-drawn swordsman, construction lines, smudges |
| Draft Archer — Cung Thủ Nháp   | ranged | sketch | 2   | 20 s        | half-drawn archer, unfinished bow line            |

- They reuse the companion system (`pets/`, `PetDef`) with `pool: sketch`: their own cap, not the Tamer's slots,
  not saved (they fade on a zone change), no bond levels. They take the owner's damage path from #202.
- Built in #189 (`docs/decisions.md`): the three skills, their forks and Rough Sketch. With #205's fill resource, each of the
  two drafts spends 30 Wet Ink (`consume` and `minUnit`; 24 enhanced); The First Draft has only its cooldown. Transpose (#204) swaps with a soldier too, with Reorder. Draftsmanship, the Smudged aspect and Pentimento came with the Glossator kit (#264).
- Any class can call weaker ones through the aspect below. Kinds: 4 companions + 2 soldiers = 6 of
  `MAX_PET_KINDS` 8.

### Synergies

| Combo                                                             | Why it works                                           |
| ----------------------------------------------------------------- | ------------------------------------------------------ |
| Rubric → Write → Flick → Write → Two Strokes → Write → Read Aloud | three Words in three inks, read out at 80+ ink         |
| Circle It → Read Aloud (Annotated)                                | Words on Circled foes go off twice                     |
| Draft: Swordsman → Transpose (Reorder)                            | put the soldier where you stood, they Taunt, you write |

### Key passives

| Key — Vietnamese         | Today                              | Redesign                                                               |
| ------------------------ | ---------------------------------- | ---------------------------------------------------------------------- |
| Scholiast — Nhà Bình Chú | 25 % more vs Marked                | Words read on a Marked foe count 50 % more ink                         |
| Overwrite — Viết Đè      | core may cost nothing, gives Ditto | Strikethrough at 100 ink is cast twice (Ditto); finishers leave 20 ink |
| Pentimento — Pentimento  | kills explode                      | A foe killed near a soldier shows through as a draft swordsman for 6 s |

Passives: Chalkcraft (frost) becomes **Draftsmanship — Tay Phác Thảo** (+8 % soldier damage per rank); Deep Inkwell
(+10 max ink) stays and raises the finisher ceiling.

### Aspects

| Aspect ★ — Vietnamese                         | Effect                                                                 |
| --------------------------------------------- | ---------------------------------------------------------------------- |
| Rough Sketch — Phác Họa Vội (any class, #189) | a kill may sketch a weak draft swordsman (40 % strength, 8 s, up to 2) |
| Smudged — Nét Nhòe                            | soldiers burst in ink when they fade                                   |
| Run-on Sentence — Câu Dài                     | Read Aloud reads one more glyph than you wrote (a copy of the last)    |

Existing aspects that change: Spilling, Second Pass and Long Correction stay; Indelible stays.

## 9. Skill effects (#209)

Every skill gets its own recipe in `SKILL_FX` (`skill-vfx/`, a file a class); the behaviour default is only a fallback. A fork that
changes shape or element changes the recipe (the recipe key is the skill plus its fork).

| Class       | Pencil look                                                                               | Signature effects                                                                   | Resource on screen                               |
| ----------- | ----------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------- | ------------------------------------------------ |
| Warden      | white and grey **chalk**, thick lines, crumbs                                             | ground cracks, a chalk circle for Barrier, a chalk "!" over Taunted foes            | Barrier drawn as a chalk outline around the hero |
| Emberwright | **flame scribbles** in orange crayon, blue hatching for frost, graphite zigzags for storm | Heat curls the paper edge near the hero; Overheat browns it                         | scorch marks grow under the hero with Heat       |
| Strider     | fine **graphite** lines, ruler-straight arrows                                            | a dotted aim line while Steady; the Mark is a sketched crosshair                    | a breath-mist puff at 80+                        |
| Cyborg      | cyan **technical pen**, grid paper                                                        | unchanged (has recipes)                                                             | —                                                |
| Tamer       | brown and ochre **charcoal**, loose fur strokes                                           | a whip crack line; Pointed foes get a charcoal arrow; Tandem = two strokes crossing | Rapport as pawprint dabs                         |
| Glossator   | indigo **ink**, splashes, blots, red-pen lines                                            | glyphs are handwritten letters on the ground; soldiers are unfinished figures       | drips from the quill grow with Wet Ink           |

Impact feedback (all classes): sparks by element and crit, a short hit-stop on heavy hits and kills of elites (with a
setting to turn it off), damage numbers styled by crit and element, an elite kill burst. Budget: pooled `PencilFx`
only, fewer strokes at Graphics Low, new glyph shapes warmed with the figures (#168), `pnpm perf:bench` field and boss
before and after.

## 10. Skill UI (#208)

| Where        | What it must show                                                                                                                                                                                               |
| ------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Resource bar | per class: Resolve with the Barrier overlaid; Heat with the Overheat zone and its timer; Breath with a tick at the Steady threshold; Rapport; Wet Ink with the Drying countdown; Compute with the Throttle line |
| Skill bar    | cooldown sweep and ready flash; cost or fill amount; "not enough" state; finisher ready glow (ink or Heat above the line); charges (Write a Word, Turn the Page)                                                |
| Hero plate   | glyphs written (0–3), soldiers out with fade timers, companion frames (exists), Steady and Overheated icons                                                                                                     |
| Tree         | the cluster path; per node a before/after line; build tags (the build names above); the two forks side by side with the play line; a loop or picture of the effect                                              |
| Tooltip      | play line, behaviour words ("line", "cone", "leaves a zone"), resource in or out, the fork chosen                                                                                                               |
| Phone        | bigger hit areas, quick swap of a bar slot, long press for the tooltip                                                                                                                                          |
| Respec       | the one-time free respec after a tree version change says why it happened                                                                                                                                       |

All text through `t()` and `content/text/<lang>.json`, en and vi; no per-frame allocation; resolved strings, no `t()`
with parameters in per-frame code.

## 11. Implementation plan

Order: #206's DPS sim test is merged ([balance.md](balance.md), #210) and measures every later change; next the Tamer
gap, then the plumbing, then one PR per class, then UI and effects. Each PR: `pnpm check`, builds, sim tests for its
rules, the `class_dps` table, text en and vi, a `docs/decisions.md` entry where it deviates. Content changes mean
deploy server and web at the same commit.

| #   | PR                                                                                                                                                                                                                                 | Size | Needs            | Format bump | Save / wire                                         |
| --- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---- | ---------------- | ----------- | --------------------------------------------------- |
| 1   | **Done** (#210): DPS sim test per class at 30/60/99 (#206), [balance.md](balance.md); each PR below pastes its new table                                                                                                           | —    | —                | no          | —                                                   |
| 2   | Companion growth and resistances (#199)                                                                                                                                                                                            | S    | 1                | no          | —                                                   |
| 3   | Two pet slots at level 1, Full Page to core (#200)                                                                                                                                                                                 | S    | —                | no          | tree gates move: covered by 6                       |
| 4   | Companions use the owner's damage, crit, weapon, Marked (#202)                                                                                                                                                                     | M    | 1                | no          | —                                                   |
| 5   | Content shapes: `ResourceDef.kind`/`rules`, `Cc::Taunt`, `CastBonus.pierce`, `StatusDef.effects`, `Effect::Element`, new `TriggerOn`/`When`/`TriggerAction`, `PetDef.pool`/`fade`, `Behavior::{Swap, Inscribe}` (parsed, not used) | M    | —                | **yes**     | —                                                   |
| 6   | **Done** (#260): `tree_version`, free respec                                                                                                                                                                                       | S    | —                | no          | **save**: state field, serde default                |
| 7   | Resource rules in the sim (fill, decay, unhurt, hurt loss, pet hit, on spend, overflow, throttle) and spend params (`fill`, `vent`, `consume`, `perUnit`, `minUnit`)                                                               | L    | 5                | no          | resource on the wire already; a fill loads at 0     |
| 8   | Shared params: `trail`, `taunt`, `reflect`, `rewind`, `spendBarrier`, `undying`, `line`, `drain`, `consumeDot`, `allies`, `carry`, `dropThreat`, `markJump`                                                                        | L    | 5                | no          | trail and taunt events: zone wire fingerprint       |
| 9   | **Done** (#267, #264): `swap` and `inscribe` behaviours, glyph pool, `speak`                                                                                                                                                                              | M    | 5                | no          | new events; own-hero prediction of `swap` (netcode) |
| 10  | Sketch soldiers: two kinds, `sketch` pool, fade, looks, figure warm-up, Rough Sketch aspect (#189)                                                                                                                                 | M    | 4, 5             | no          | soldiers not saved                                  |
| 11  | **Done** (#260): Warden kit                                                                                                                                                                                                        | M    | 6, 7, 8          | no          | Gash cut                                            |
| 12  | **Done** (#261): Emberwright kit and Heat                                                                                                                                                                                        | M    | 6, 7, 8          | **yes** (33) | Rime Lance, Blizzard cut                            |
| 13  | **Done** (#262): Strider kit                                                                                                                                                                                                       | M    | 6, 7, 8          | no          | Flurry cut, Ambusher merged (key refund)            |
| 14  | **Done** (#263): Tamer kit; the Tamer aspects and items came with #203                                                                                                                                                             | L    | 2, 3, 4, 7, 8, 9 | no          | —                                                   |
| 15  | **Done** (#264): Glossator kit                                                                                                                                                                                                                      | L    | 6, 7, 8, 9, 10   | no          | 6 skills cut                                        |
| 16  | **Done** (#265): Cyborg resource rule and forks; its numbers stay with #201                                                                                                                                                                                 | S    | 7                | no          | —                                                   |
| 17  | **Done** (#266): number pass for all classes against the DPS test (#201); where its numbers differ from the play lines above (Pounce, Sic, Last Stand), see [decisions.md](../decisions.md)                                      | M    | 11–16            | no          | —                                                   |
| 18  | Skill UI: resource widgets, bar, tree, phone (#208)                                                                                                                                                                                | L    | 7, 11–16         | no          | —                                                   |
| 19  | Skill effects: a recipe per skill, impact feedback, telegraphs (#209), split per class if large                                                                                                                                    | L    | 11–16            | no          | perf compare table                                  |

Notes:

- PRs 11–16 are content plus tests: `skills.json`, `passives.json`, `key_passives.json`, `aspects.json`, `params.json`,
  text, icons in `skill-icons.ts` for new skills and a fallback effect. They add no format bump because PR 5 holds all
  shape changes; if a class PR finds it needs another shape change it bumps `CONTENT_FORMAT_VERSION` and updates
  `content/README.md` itself.
- Every class PR raises its own class's number in `tree_version` (`rb_game_ticket::mmo`), so a player with ranks in a cut or moved skill gets the free respec once.
- A merged key passive (Ambusher) refunds like a cut skill: the key node is dropped on load.
- The glossary rows of §2.5 land with the PR that first shows the term in the game.
- Not in this plan: new companion kinds for the Tamer, set items (#203 may add one), and a seventh class.
