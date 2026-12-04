# Class branches

Each class except the Cyborg grows from a short trunk into three branches that play differently. A character chooses one
main branch at level 15 and may borrow from a second. This page is the design of all fifteen branches and the rules of the
choice ([mmo.md §13.3](../specs/mmo.md#133-points-and-builds)).

**State:** the branch layer is built (below, "The branch layer as built"), and every class but the Cyborg has its three
branches in the game: the **Warden**, the **Emberwright**, the **Strider**, the **Tamer** and the **Glossator** (each
class's "as built" section). Every number in the class sections is a first guess, until `class_dps` has a rotation for
each branch; the built classes' are in [balance.md](balance.md).

## The rules of the choice

- **Trunk and branches:** each of the five classes has a trunk of 4 skills and three branches. The Cyborg stays as it is.
- **Levels 1 to 14:** the trunk, and the basic attack and the first core skill of all three branches, so a new player can
  try each style in play.
- **Level 15:** the choice of the main branch. Points in the other two come back, free.
- **The main branch** gives its basic attack, its resource rule, all its skills with their forks, its ultimate (from level
  30) and one key passive (from level 40).
- **The second branch** lends at most 2 skills on the bar, with their ranks and enhancements: no forks, ultimate, key
  passive or resource rule. There is no other limit on the points spent in it. The third branch is closed.
- **Changing a branch** is free below level 20 and costs the normal respec after that.
- **The bar** is the attack and 5 skills, on a desktop and on a phone. No skill may need a dragged point, a held button or a
  tap on an ally.
- **Existing characters** get one free full refund per class when that class gets its branches, and are asked to choose from
  level 15. Skill ids stay, so saves and items that name them keep working.

## The branches

| Class | 1 | 2 | 3 |
| --- | --- | --- | --- |
| Warden / Hộ Vệ | Bức Tường / The Wall | Sổ Nợ / Debt Ledger | Lời Thề Lửa Tàn / Cinder Oath |
| Emberwright / Hỏa Sư | Lò Than / The Kiln | Mực Đóng Băng / Frost-Ink | Ngòi Sét / Storm-Nib |
| Strider / Du Hiệp | Mũi Kim / The Needle | Cung Gió / Wind-Bow | Bụi Gai / The Bramble |
| Tamer / Thuần Thú Sư | Bầy Đàn / The Pack | Khế Ước Lớn / Great Beast | Roi Chì / Lead-Lash |
| Glossator / Chú Giải Sư | Lính Phác Thảo / Sketch-Guard | Bút Đỏ / Red-Pen | Trang Trắng / Blank Page |

| Class | Branch | What the eyes watch | Kind of decision |
| --- | --- | --- | --- |
| Warden | Wall | the enemy's wind-up | timing a brace |
| | Debt Ledger | numbers growing on each debtor | cash now or wait |
| | Cinder Oath | lines on the ground | where the fight happens |
| Emberwright | Kiln | own life against Heat | greed |
| | Frost-Ink | which element came last | order and rhythm |
| | Storm-Nib | the shape between rods | geometry, at range |
| Strider | Needle | the gap after a blow | patience |
| | Wind-Bow | own path | run or stand |
| | Bramble | the route foes will take | preparation |
| Tamer | Pack | how many foes are held | spread or focus |
| | Great Beast | the distance to one partner | who takes the blow |
| | Lead-Lash | one hooked foe | whom to hold |
| Glossator | Sketch-Guard | formation and ink budget | keep or erase |
| | Red-Pen | which marks are missing | sequence |
| | Blank Page | where allies will stand | hurt or mend |

## Fights between players

Statuses on players are opted into per skill, so a class without branches plays as it did
([mmo.md §15.13](../specs/mmo.md), built). The caps:

- Root and stun last 0.6 s at most, then 8 s of immunity to both. Slow is 30 % at most. No forced movement.
- Damage over time and payouts (collected Debt, popped doses) have their own scale and are credited to their source, so the
  law on killing players applies.
- Each branch has its own share of damage dealt to players and taken from them, and a player's missile reaches a player
  2 paces wider ([balance.md](balance.md#fights-between-players-2026-12-04-the-final-balance)).
- Healing is halved in a fight between players.

## Order of work

1. The foundation: the six-slot bar, the branch layer with a tree version per class, and statuses on players.
2. The Warden. It is played on a test build before it goes live and before another class is started: if its three branches do
   not feel like three characters, this design changes first.
3. Then the Emberwright, the Glossator, the Strider and the Tamer.

## The branch layer as built

The content is the `branches` table and an optional `branch` on skills, passives and key passives
([content/README.md](../../content/README.md#class-branches)); the levels and the 2 slots are `branches` in
`content/progression.json`. The rules are `rpg/branch.rs` in `rb_sim_world`, checked by the server; the web copy
(`branch-rules.ts`) only explains them.

- **No branches, no change:** a class without rows in the table has no node with a branch, and none of this touches it.
- **Before the choice** the basic and the first skill of each branch take ranks and the enhancement, but no forks.
- **The first choice** can be made anywhere out of combat, from level 15, and is free. So is filling the empty second place.
  Replacing a chosen branch needs the Sage and costs the respec price (0 below level 20).
- **The basic attack** of the main branch has its first rank for free. It takes the attack slot if that holds a basic, or a
  free slot, and it cannot be refunded to 0. A branch may use a basic of the trunk.
- **What comes back:** the points in what the choice shuts, and in nodes that stood on them, trunk nodes included when their
  group's point gate is no longer met. A respec keeps the choice.
- **Loadouts** save the bar and the gear, not the branches. A loadout put on after a change leaves out skills that are no
  longer learned, and those of the second branch past its 2 slots.
- **Saves:** the choice is in the character's journey document. A save without one loads with none chosen: what is now shut
  comes back, and the skill panel asks from level 15.
- **The tree version is per class** (`tree_version` in `game/ticket/src/mmo.rs`): the release of one class raises its own
  number and refunds only that class.

In the class sections below, a skill is *kept*, *changed* or *new* against [classes.md](classes.md). `[P3]` names the mechanic
it needs, from the [last section](#mechanics-the-skills-need). Each skill has one enhancement and one of two forks; a fork is
named only where a build depends on it. The quoted lines are the ones on the choice screen.

## Warden — Hộ Vệ (Resolve / Ý Chí)

**Trunk:** `strike` Đòn Đánh / Strike, `cleave` Chém Quét / Cleave, `ironhide` Da Sắt / Iron Hide, `charge` Xông Phong / Charge (all kept; Strike loses its Gash fork to the Ledger and gets a new one).

### Bức Tường — The Wall

> The shield that never yields at the gate.
>
> Lá chắn không lùi bước trước cổng thành.

- **Fantasy:** the one who keeps the door, and lets the enemy break on it.
- **Second by second:** bash to hold the pack's eyes, watch for the big wind-up, brace into it, throw it back.
- **Resource:** blows soaked by a Barrier also give Resolve, at half the rate of life lost.
- **Skills**
  1. `bash` Đập Khiên / Shield Bash: changed. Branch basic; Taunts 2 s; the chalk stop for missiles moves to skill 5.
  2. `shieldwall` Tường Khiên / Shield Wall: kept.
  3. `rally` Tiếng Hô Hiệu Triệu / Rallying Cry: kept.
  4. `earthsplitter` Xẻ Đất / Earthsplitter: changed. The Aftershock fork becomes **Phản Chấn / Chalk Counter**: power also counts what the Barrier soaked in the last 3 s [P6].
  5. `keep_door` **Giữ Cửa / Keep the Door** new [P6]. One tap: brace for up to 2.5 s; frontal blows deal 70 % less, monster missiles stop, Resolve drains. A heavy blow in the first 0.9 s costs nothing and gives 20 Resolve. Ends in a shove with the soaked damage, capped at 60 % of max life.
  6. `laststand` Tử Thủ / Last Stand: kept, ultimate.
- **Key, Bất Khuất / Unbroken (changed):** Barriers add up and do not time out, to 40 % of life (20 % against players). In exchange, life regeneration, life on hit and tonics heal half.
- **Builds:** *Phản Đòn / Return Blow*: Door, Iron Hide, Earthsplitter, Charge, Last Stand. *Chốt Chặn / Post*: Shield Wall, Rally, Door, borrowed Gather the Line, Last Stand.
- **Decision:** which telegraph to eat. A brace spent on a small hit is missing for the slam.
- **Solo / party / PK:** kills with returned damage / holds the boss, covers allies / stops a push and protects a war flag. Nothing is returned to players, only the shove's fixed damage.
- **Weakness:** foes that will not attack, and ranged ones that circle behind.

### Sổ Nợ — Debt Ledger

> Write down every cut, then collect in full.
>
> Ghi lại từng vết chém, đòi đủ cả vốn lẫn lời.

- **Fantasy:** a collector who writes every wound down and comes back for all of it.
- **Second by second:** write Debt on one or several foes, keep touching them, pick the moment to collect.
- **Resource:** paid Debt gives 3 Resolve a point, at most 30 a cast.
- **Skills**
  1. `debt_cut` **Ghi Nợ / Write It Down** new, branch basic [P3]. Two cuts, 1 Debt each, at most 10 per foe and 6 debtors. Debt belongs to this Warden. It gains 1 every 2 s while you keep hitting the debtor, and is lost after 6 s untouched.
  2. `whirl` Xoáy Kiếm / Whirl: changed. Each turn touches debtors (keeps interest alive) and writes 1 Debt every second turn.
  3. `reaping` Gặt Đỏ / Reaping: changed. Collects all Debt in the arc by itself, no fork needed.
  4. `leap` Nhảy Vồ / Leap: kept.
  5. `call_in` **Thu Nợ / Call It In** new [P3]. Dash through a debtor and collect half. Comes back at once if it collected 5 or more; each debtor can do that once in 6 s.
  6. `page_ripper` **Xé Trang / Page-Ripper** new [P3], ultimate. A long cone that collects everything ×1.5 and for 6 s doubles what you write.
- **Key, Cuồng Huyết / Bloodrage (changed):** basics no longer give Resolve; collecting gives 6 a point instead of 3, at most 60 a cast. Debt does not lapse within 15 m, and when a debtor dies its Debt moves to one nearby foe.
- **Builds:** *Chủ Nợ / Creditor* (boss, duel): Call It In, Reaping, Iron Hide, Leap, Page-Ripper. *Quét Sổ / Clean Sweep* (packs): Whirl, Reaping, Leap, borrowed Gather the Line, Page-Ripper.
- **Decision:** collect now, or leave the money out one more second.
- **Solo / party / PK:** packs feed each other / steady boss damage that two Ledgers do not steal / a duelist with a visible threat: the victim sees the count and can run from it.
- **Weakness:** weak first 3 s; anyone who breaks contact cancels the debt.

### Lời Thề Lửa Tàn — Cinder Oath

> Draw the hearth’s border in living fire.
>
> Vẽ ranh giới bằng lửa bếp cổ.

- **Fantasy:** draws the hearth's border on the floor and drags the enemy back and forth over it.
- **Second by second:** draw a fire line, step to its far side, pull foes across, take the fire up, draw again.
- **Resource:** each foe crossing a line gives 6 Resolve (at most 24 a second). Being hit gives half of today's.
- **Skills**
  1. `cinderstroke` Nét Than Hồng / Cinder Stroke: changed. Branch basic, reach 2.6 m, refreshes Burn.
  2. `pyreline` Đường Giàn Lửa / Pyre Line: changed [P4]. Always leaves a line for 8 s, at most 3. A foe crossing takes a burst, once a second per line.
  3. `hauling` Gom Chiến Tuyến / Gather the Line: changed. One hard drag toward the Warden; every line passed counts.
  4. `brand` Ấn Lửa Bếp Hồng / Hearthfire Brand: changed. For 8 s Cinder Stroke throws a 5 m wave.
  5. `take_fire` **Nhặt Lửa / Take Up the Fire** new [P4]. Dash; each own line touched goes out and loads one wave of double size.
  6. `avalanche` Lở Núi / Avalanche: changed to fire. Boulders fall along your lines, and toward the target if there are none.
- **Key, Lời Thề Lửa Tàn / Cinder Oath (changed):** lines never burn out while you stand within 10 m, and one more may lie. Cinder Stroke gives no Resolve; only crossings do.
- **Builds:** *Giữ Bếp / Hearth-keeper*: Pyre Line, Gather, Iron Hide, Charge (carry fork), Avalanche. *Gươm Lửa / Firebrand*: Pyre Line, Take Up, Brand, Cleave, Avalanche.
- **Decision:** where the fight will stand, and whether fire serves better on the floor or on the blade.
- **Solo / party / PK:** a pack pulled over three lines / boss fights are fought on its ground / area denial at gates and flags, with no dragging of players.
- **Weakness:** bosses cannot be dragged, so the Warden must move *them* by moving itself; open fields with ranged foes.

**Skills:** 17 old, none cut, 5 new = 22. **Keys:** `wrath` (Hearth's Wrath) is cut.

### The Warden as built

The texts above are the design. `content/` and the skill panel have the numbers; this is what differs, and why.

- **First skills** (open before the choice): Shield Wall, Reaping and Pyre Line. Reaping, not Whirl, so that a Warden below 15
  can write Debt and collect it.
- **Reaping** has a cooldown of 4 s. Without one it would be cast whenever it is affordable, and there would be nothing to wait for.
- **Cinder Stroke** reaches 2.2 paces like the other basics, not 2.6. It walks less with the longer reach, and the branch is at the top of the band for packs without it.
- **Shield Bash** gives 10 Resolve and no longer stops missiles; Keep the Door does.
- **Fork figures:** Fault Line is a lane of 9 paces with 20 % more damage in place of the burst. Chalk Counter is 20 % more for each
  tenth of life soaked, up to 60 % of life. Three Pyres is three lines of 5 paces whose waves deal 30 % less. Close Ranks drags
  12 paces instead of 6. Undertow pulls everybody in the whirl, Wide Threshold shelters from all sides and Torn Margin is a circle.
- **Enhancements** use parameters that exist: Taunted foes deal 10 % less to the basher (Bash), cracked ground that slows
  (Earthsplitter), a shorter cooldown (Keep the Door), one more Debt on a new debtor (Write It Down), haste (Whirl, Call It In),
  life for each foe struck (Reaping), Resolve for a cast (Page-Ripper, Take Up the Fire), burning ground (Avalanche).
- **Passives:** two small new ones a branch. Wall: Fresh Mortar, Chalk Dust. Ledger: Long Memory, Swift Collector. Cinder: Long Hearth,
  Stoked Coals. Bloodletter is for core skills and the Debt they collect, Open Veins is now Slow Embers of the Cinder Oath.
- **Players:** 17 skills have `players: true`, Shield Wall has not: a `barrier` reaches no player, so its slam hits monsters only.
  One blow or payout of such a skill takes at most 40 % of a player's life ([mmo.md §15.13](../specs/mmo.md)).
- **Old saves:** the Warden's tree version is 7. Every skill point comes back once, the bar keeps what is still learned, and
  from level 15 the skill panel asks for the choice.

## Emberwright — Hỏa Sư (Heat / Nhiệt Lượng)

**Trunk:** `spark` Tia Lửa Điện / Spark, `emberbolt` Đạn Than Hồng / Ember Bolt, `galestep` Bước Gió / Gale Step, `mend` Hàn Vết Thương / Cauterize (kept). Ember Bolt must stay in the trunk: frost and storm build little or no Heat, and an elements-only split starves them.

### Lò Than — The Kiln (fire)

> Shut the kiln door and burn at arm’s reach.
>
> Đóng cửa lò, đốt cháy mọi thứ ở tầm gần.

- **Fantasy:** stands in the kiln with the door shut, to see what breaks first.
- **Second by second:** step in, climb to 100, then choose one more cast, and one more.
- **Resource:** Overheat no longer ends after 4 s. It holds until you open the door (Vent) or fall to 30 % life, when it ends with nothing gained. Healing on you is halved while it holds. Each cast burns 3 %, then 4 %, 5 %…
- **Skills**
  1. `cinderling` Đốm Tàn / Cinderling: changed. Branch basic, range 5 m, hits 3 foes.
  2. `flamewreath` Vòng Hoa Lửa / Flame Wreath: kept (no self-burn for 4 s: the safe window).
  3. `emberstep` Bước Tàn Than / Ember Step: kept.
  4. `inkfall` Mực Sa / Inkfall: changed. While Overheated both drops fall around you.
  5. `vent` Xả Nhiệt / Vent: changed. Opens the door: +10 % for each cast made while Overheated, at most +100 %.
  6. `crackle_glaze` **Men Rạn / Crackle Glaze** new [P6, P9]. Barrier from Heat; the self-burn eats it first; bursts when broken.
  7. `firestorm` Bão Lửa / Firestorm: kept, ultimate.
- **Key, Than Hồng / White-Hot (id `conflagration`, changed):** while Overheated, Kiln cooldowns run twice as fast. Healing is halved, not off.
- **Builds:** *Đóng Cửa Lò / Shut the Door*: Wreath, Glaze, Inkfall, Vent, Firestorm. *Ném Than / Coal-Thrower*: Ember Step, Ember Bolt, Vent, Gale Step, Firestorm, in short Overheats.
- **Decision:** one more cast, or open now.
- **Solo / party / PK:** fastest pack clear, highest risk / damage next to the tank; loves a shield / a suicidal dive that opponents can wait out.
- **Weakness:** anyone who backs off for 4 s; burst while healing is halved.

### Mực Đóng Băng — Frost-Ink

> Temper the page with alternating fire and frost.
>
> Tôi luyện chiến trường bằng nhịp nóng lạnh.

- **Fantasy:** tempers the world like steel: hot, cold, hot, cold.
- **Second by second:** one fire cast, one frost cast, a 3 s pendulum, shattering on the third change.
- **Resource:** Heat swings both ways. Frost gains from Heat vented (today's rule), and the next fire cast gains +1 % per point just vented, at most +40 %. Heat waits 5 s before it falls.
- **Skills**
  1. `frostshard` Mảnh Băng / Frost Shard: kept, branch basic. It never counts as a beat, so auto-attack cannot ruin the rhythm.
  2. `icelance` Thương Băng / Ice Lance: changed. Splits once when it passes through a Frozen foe.
  3. `frostward` Vòng Sương Hộ Thể / Frost Ward: kept.
  4. `frost_rule` **Vạch Sương / Frost Rule** new [P4]. A cold line; what crosses is Chilled and Slowed. At most 2. Crossing with fire on it (Gale Step) counts as a beat.
  5. `hammer_tap` **Gõ Vỡ / Hammer-Tap** new (small: `consumeChill`). Eats Chill or Freeze on up to 5 foes for damage by what it took.
  6. `deepfreeze` Băng Phong / Deep Freeze: kept, ultimate.
- **Key, Băng Vĩnh Cửu / Permafrost (id `shatter`, changed):** you never Overheat. Each change of element within 4 s adds a Temper. The third Freezes everything it hits (bosses at the usual 35 %), at most once in 6 s. The same element twice adds nothing and does not clear the count.
- **Builds:** *Tôi Thép / Temper*: Ember Bolt, Ice Lance, Gale Step, Hammer-Tap, Deep Freeze. *Kẻ Sương / Rime-Ruler*: Frost Rule, Frost Ward, Ember Bolt, Hammer-Tap, Deep Freeze.
- **Decision:** take the skill I need now, or the element the count needs.
- **Solo / party / PK:** safe and even / the control mage / slows and lines; Freeze on players is 0.6 s, never a lock.
- **Weakness:** interruptions; many scattered foes.

### Ngòi Sét — Storm-Nib

> Pin iron nibs to the page and let lightning arc.
>
> Cắm ngòi sắt xuống giấy, dẫn sét chạy qua.

- **Fantasy:** pins two iron nibs into the page and lets the lightning draw between them.
- **Second by second:** plant a rod at the foe, plant one by you, shoot so that the bolt passes both, shift one corner.
- **Resource:** Spark gives 5 Heat. Storm reads Heat as crit (today's rule). The comfort zone is 60 to 95.
- **Skills**
  1. Spark is the basic, with the Heat above (data only).
  2. `chainlightning` Sét Chuỗi / Chain Lightning: changed. May jump through each rod once per cast, and a rod renews its falloff.
  3. `stormring` Vòng Tĩnh Điện / Static Margin: changed. Cast within 3 m of a rod, it stays on the rod.
  4. `set_nib` **Cắm Ngòi / Set the Nib** new [P4]. A rod at the target, or at your feet without one. At most 2, 14 s, 2 charges.
  5. `ruled_bolt` **Nét Thẳng / Ruled Bolt** new [P5]. A 16 m storm beam, 1.1 s wind-up, +35 % when you stood still for a second.
  6. `back_to_nib` **Về Ngòi / Back to the Nib** new [P4]. Dash to the farther rod and pull it up.
  7. `stormcall` Gọi Bão / Call the Storm: kept, ultimate. Two strikes fall on rods first.
- **Key, Cơn Bão Sống / Living Storm (changed):** you never Overheat. At 100 Heat, lightning runs once along the triangle of you and your two rods, hits everything on it, and Heat falls to 50.
- **Builds:** *Mạch Kín / Closed Circuit*: both rod skills, Chain Lightning, Static Margin, Call the Storm. *Bút Sắt / Iron Pen*: Ruled Bolt, Set the Nib, Gale Step, Ember Bolt, Call the Storm.
- **Decision:** move the circuit to the fight, or pull the fight into the circuit.
- **Solo / party / PK:** kite around a rod / long-range damage for fights that stay put / strong at choke points, weak when surprised.
- **Weakness:** set-up time; a foe that gets off the line.

**Skills:** 17 old, none cut, 6 new = 23. **Keys:** `overflow` merges into Living Storm.

### The Emberwright as built

The texts above are the design. `content/` and the skill panel have the numbers; this is what differs, and why.

- **First skills** (open before the choice): Flame Wreath, Ice Lance and Chain Lightning.
- **Spark** is in the trunk and is the Storm-Nib's basic, so its 5 Heat is for the whole class, not that branch alone.
- **Beats:** Frost Shard and Gale Step never count as a beat for Permafrost. A fire Gale Step across an own Frost Rule counts
  one change of element, and stops one short of the Freeze.
- **Permafrost:** the third change Freezes what that cast hits for 2 s (bosses 0.7 s); players are not Frozen.
- **Vent:** the Frost-Ink's bonus for vented Heat goes to the next cast of another element.
- **Cinderling:** each ember passes through one foe. Wide Spark is six embers in a half circle; Single Coal does not pass
  through.
- **Hammer-Tap** is a wide sweep for up to 6 foes, not a narrow blow on 5: with a narrow arc the branch fell under the band
  against packs. Line-Break strikes beside Frost Rules up to 12 m away. A Frozen foe it eats (Clean Break) readies every fire
  core skill on the bar.
- **Quench** (Ice Lance) takes 1.5 s off every fire skill that is not an ultimate, and a lance after frost deals 30 % less.
  **Rime Beam** slows by 30 % along its cold line.
- **Frost Rule:** Snap Frost Stuns players for at most 0.6 s. **Rime Edge** (Frost Shard's passive line) counts a Slowed foe
  as well as a Chilled one.
- **Storm-Nib:** Living Storm took in the old key `overflow`. Anchor Pin makes Ruled Bolt count as standing still within
  3 m of a nib.
- **Players:** the skills of the branches and of the trunk reach players, beams and bursting barriers included, except Chain
  Lightning (a chain jumps between monsters only) and Cauterize. One blow of such a skill takes at most 40 % of a player's
  life ([mmo.md §15.13](../specs/mmo.md)).
- **Passives:** two small new ones a branch. Kiln: Kiln Draft, Thick Ash. Frost-Ink: Pendulum, Rime Edge. Storm-Nib: Rod
  Resonance, Grounded Nib.
- **Balance** moved several first guesses, Flame Wreath's coefficient most (1.1 to 0.4): see [balance.md](balance.md).
- **Old saves:** the Emberwright's tree version is 7, as the Warden's.
- **Drawn:** nibs, cold lines, the Kiln's door, icons and sounds are in [skill-effects.md §4.11](skill-effects.md).

## Strider — Du Hiệp (Breath / Hơi Sức)

**Trunk:** `quickshot` Bắn Nhanh / Quick Shot, `arrowfan` Quạt Tên / Arrow Fan, `tumble` Lộn Nhào / Tumble, `huntersmark` Dấu Thợ Săn / Hunter's Mark (kept).

### Mũi Kim — The Needle

> Wait for the seam to open, then stitch once.
>
> Chờ khoảnh khắc sơ hở, đâm một mũi chí mạng.

- **Fantasy:** waits, waits, puts one stitch exactly where the armour opens, and is gone.
- **Second by second:** stay near, let the foe swing, slip through, strike the mustard dot, leave.
- **Opening (Lộ Điểm Yếu)** [P5]: a foe is open for 1.3 s after its blow ends, while stunned or winded, or when you stand behind it. A player is open for 1.3 s after an evade. Each Needle can use one Opening on a given foe every 1.5 s.
- **Resource:** no quick regeneration from being unhurt; striking an Opening returns 20 Breath.
- **Skills**
  1. `twincut` Song Trảm / Twin Cut: kept, branch basic.
  2. `shadowfang` Nanh Bóng Tối / Shadow Fang: changed. On an Opening all its cuts go to one foe.
  3. `smokepouch` Túi Khói / Smoke Pouch: changed. Refills 40 Breath, not all of it. Foes that lose you are open.
  4. `grapple` Móc và Dây / Hook and Line: changed. Lands on the far side of the target.
  5. `thread_through` **Luồn Kim / Thread Through** new [P5]. Short dash through the target, untouchable for 0.3 s. If its blow was on the way, the blow misses and opens it.
  6. `nightfall` Màn Đêm Buông / Nightfall: kept, ultimate.
- **Key, Điểm Yếu / Weak Spot (id `nightwalker`, changed):** you always crit an Opening and never crit anything else. Each 1 % crit chance becomes 1 % crit damage.
- **Builds:** *Một Mũi / Single Stitch*: Thread, Shadow Fang, Mark, Smoke, Nightfall. *Khâu Liền / Running Stitch*, the dancer: Twin Cut with Lunge, Hook, Thread, Shadow Fang with Flurry, Nightfall, changing target with each Opening.
- **Decision:** strike the half-chance now, or wait for the real one.
- **Solo / party / PK:** elites and bosses one by one / behind the boss, limited by the 1.5 s rule / punishes a panicked evade.
- **Weakness:** swarms; foes that never commit to a swing.

### Cung Gió — Wind-Bow

> A quiver that fills only while you keep moving.
>
> Ống tên chỉ đầy khi đôi chân không ngừng chạy.

- **Fantasy:** an archer whose quiver fills only while running.
- **Second by second:** circle, shoot on the move, curve the path so the returning arrow cuts through the pack, stop for one breath and loose the long shot.
- **Resource:** Breath comes from metres actually moved (1.8 a metre, at most 14 a second), none when standing. Dashes do not count.
- **Skills**
  1. Quick Shot is the basic, fired at 85 % run speed [P5].
  2. `piercingshot` Mũi Tên Xuyên Phá / Piercing Shot: kept.
  3. `folded_arrow` **Tên Gấp / Folded Arrow** new [P5]. Flies out, then returns after 1.5 s to where you *now* are, hitting what lies between. You aim it with your legs, which suits a phone with auto-target.
  4. `run_wind` **Chạy Gió / Run the Wind** new [P5]. 4 s in which every shot is cast at full speed.
  5. `longdraw` Căng Dây / Longdraw: kept. The moment you stand.
  6. `hundredarrows` Bách Tiễn / Hundred Arrows: kept, ultimate A.
  7. `hawkseye` Mắt Ưng / Hawk's Eye: kept, ultimate B. Ultimates exclude each other already.
- **Key, Chuẩn Xác / Precision (changed):** Steady no longer reads Breath. 14 m run without being hit loads one Steady shot, and it waits until you fire it. Its crits deal 40 % more.
- **Builds:** *Vòng Gió / Circler*: Folded, Run, Arrow Fan, Piercing, Hundred Arrows. *Một Hơi / One Breath*: Mark, Tumble, Run, Longdraw, Hawk's Eye.
- **Decision:** keep running for more, or stop now and spend.
- **Solo / party / PK:** safest levelling in the open / free-moving damage for mechanics / the classic kiter. The 85 % speed applies to basics only, so a melee can close during a core shot.
- **Weakness:** corners, small rooms, roots.

### Bụi Gai — The Bramble

> Lay thorns and venom along the road they must walk.
>
> Rải bẫy và nọc độc trên con đường kẻ thù phải đi.

- **Fantasy:** the road-keeper who knows where you will step, because the road was made for it.
- **Second by second:** lay, show yourself, walk backwards through your own work, spring it.
- **Resource:** every trap laid reserves 12 Breath and returns 20 when it springs. At most 4 lie at once [P9].
- **Skills**
  1. `thornshot` Tên Gai / Thorn Shot: changed. Branch basic. Poison is owned doses [P3].
  2. `snaretrap` Bẫy Thòng Lọng / Snare Trap: kept.
  3. `caltrops` Chông Sắt / Caltrops: kept, counts as laid.
  4. `trip_cord` **Dây Vấp / Trip Cord** new [P4]. A cord from the target to your feet; the first 4 foes to cross stumble (0.5 s) and take a dose.
  5. `venomburst` Bình Nọc Vỡ / Venom Burst: changed. Pops doses on every foe hit, Marked or not.
  6. `rainofarrows` Mưa Tên / Rain of Arrows: changed. Adds doses only to foes already poisoned.
  7. `dead_end` **Đường Cụt / Dead End** new [P4], ultimate. For 8 s, whatever of yours springs is laid again, at most 6 times.
- **Key, Kịch Độc / Venomous (changed):** poison no longer ticks. It waits, and lands at 1.6× when the foe steps into something of yours or Venom Burst hits.
- **Builds:** *Thợ Bẫy / Trapper*: Snare, Trip Cord, Caltrops, Tumble, Dead End. *Thợ Nọc / Poisoner*: Venom Burst, Rain, Snare, Mark, Dead End.
- **Decision:** one more trap before the pull, or go while they are still coming.
- **Solo / party / PK:** best against packs one prepared / prepares the boss's path / defends a place. Traps show faintly to enemies and expire in 12 s, or graveyards fill with them.
- **Weakness:** being attacked first; bosses that do not walk.

**Skills:** 18 old, none cut, 5 new = 23. **Keys:** three old, three used.

### The Strider as built

The texts above are the design. `content/` and the skill panel have the numbers; this is what differs, and why.

- **First skills** (open before the choice): Shadow Fang, Piercing Shot and Venom Burst. The trunk skills all put their
  statuses on players now.
- **Shadow Fang** makes 3 cuts spread over up to 3 foes, one each; on an Opening all 3 land on that foe. So against one foe
  that is not open it is a single cut: the Needle waits.
- **Thread Through** leaves Openings for the next strike (`openLeave`). Its own blow used up the Opening its slip made, and
  the 1.5 s between two Openings on a foe outlasts the 1.3 s one stays: Thread then Shadow Fang could never work. It earns no
  Breath for itself.
- **Hook and Line** gets 2 s less cooldown as its enhancement, not 2 m more reach: a hook aimed at a foe takes its reach
  from the skill, which no parameter changes. Smoke Pouch's haste is now its enhancement alone.
- **Wind-Bow:** Quick Shot is cast at 85 % run speed and builds no Breath (the branch rule `basic_run`), or standing still
  would fill the quiver faster than running. A missile of a cast made on the run flies at what it was aimed at from where
  the archer then stands; along the first direction an archer circling its foe missed it every time. Without Precision a
  Wind-Bow is still Steady from 80 Breath. Precision loads Arrow Fan, Piercing Shot, Folded Arrow and Longdraw, not Quick
  Shot, which would fire every load at once.
- **Folded Arrow** has a cooldown of 1.8 s: without one, gear that gives Breath on a kill chained it without end. Its
  enhancement is a 20 % faster arrow, out and back. Held Fold waits 5 s at the far end.
- **Thorn Shot** still Poisons (a status that ticks) and writes a dose; **Venom Burst** no longer poisons or leaves a pool,
  it pops doses. **Venomous** takes the tick off Thorn Shot only (the Snare Trap fork Venom Snare still ticks): each dose then
  also waits for 32 % weapon damage when its foe steps into a trap, cord or caltrops, and Venom Burst pops at 1.6 times.
- **Rain of Arrows** adds a dose a second to a foe already dosed. Its enhancement stays 1 s longer (the rain has no
  cooldown to cut).
- **Laid things:** traps, cords and caltrops each hold 12 Breath; 4 at most lie. A trap that springs gives 20 back, a cord
  when it is spent. **Venom Wire** writes on 6 foes at most, not 8 (the tally holds 6), and gives its Breath back at its first
  crossing only (`crossBack`). **Trigger Flask** springs give back only the 12 held (`springHeld`). Dead End lays cords again
  too.
- **Passives:** Patient Eye is the stat `openLonger`, Clean Seam `openMore` on Twin Cut. Bitter Sap adds a quarter to each
  dose Venom Burst pops, with no cap (the design said 12 % a dose, 60 % at most). Quick Trap shortens Snare Trap's arming; a
  cord has none. Umbral is now the Needle's, Toxicology the Bramble's.
- **Balance figures** against the design's guesses: Shadow Fang 0.68 a cut, Hook and Line 2.4 within 3.2 paces, Piercing
  Shot 3.05, Folded Arrow 2.95 for 16 Breath, Longdraw 2.8, Thorn Shot 0.57 with 0.24 of Poison, Snare Trap 2.2.
- **Between players** the cuts a focused Shadow Fang puts on one player are one blow under the 40 % cap.
- **Bows:** a missile reaches a foe that stands on the archer's own spot (an old rule of every missile, fixed here).
- **Players:** every Strider skill but its buffs has `players: true`.
- **Old saves:** the Strider's tree version is 7. Every skill point comes back once, the bar keeps what is still learned, and
  from level 15 the skill panel asks for the choice.

#### Pictures, effects and sounds still to make

The new skills borrow icons and effects. What each should look and sound like:

| Skill | Look | Sound |
| --- | --- | --- |
| Thread Through | a needle-thin ink stroke through the foe with a mustard thread trailing behind the Strider | a short taut string pluck over a cloth rustle |
| Folded Arrow | an arrow creased like folded paper that hangs at the far end, then unfolds back along a dotted line | a paper snap on release, a rising whistle on the way back |
| Run the Wind | three pencil speed strokes curling off the boots and bow while it lasts | a rush of wind with quickening footfalls |
| Trip Cord | a taut hatched cord from the foe to the feet with a stake at each end, jerking when crossed | a twine creak when strung, a twang and stumble thud when crossed |
| Dead End | brambles inking themselves shut round each trap, a fresh trap drawn where one sprang | a dry thorn crackle on cast, a quick scratch of pen for each trap laid again |

## Tamer — Thuần Thú Sư (Rapport / Gắn Kết)

**One Sketch button.** `sketch_mastiff`, `sketch_finch`, `sketch_beetle` and `sketch_moth` stay skills with ranks and forks, but share **one** bar button, Phác Họa / Sketch, which draws the roster picked in the skill panel [P8]. At most 3 companions, as today, and no new companion kinds.

**Trunk:** `lash` Quất Roi / Lash, `sketch_mastiff` Chó Ngao Vết Mực / Blot Mastiff, `sic` Xông Lên / Sic, `heel` Gọi Về / Heel (kept).

### Bầy Đàn — The Pack

> Fan out to hold the pack, then close on one throat.
>
> Tản ra vây bắt, rồi đồng loạt lao vào một mục tiêu.

- **Fantasy:** three small animals with one mind; yours is the voice.
- **Second by second:** fan them out, each holding one foe, then call them onto a single throat.
- **Resource:** fanned out, hits *build* Rapport. Closed in, they hit 25 % harder, build none and drain 6 a second.
- **Skills**
  1. Lash is the basic; its Point also calls the pack in.
  2. `sketch_finch` Sẻ Lông Bút / Quill Finch: kept.
  3. `sketch_beetle` Bọ Gạch Chéo / Hatch Beetle: kept.
  4. `pounce` Vồ Mồi / Pounce: kept.
  5. `bound` Phóng Cùng Bầy / Bound: kept.
  6. `fan_out` **Tản Ra / Fan Out** new [P8]. Toggle. Out: each companion takes a different foe near you and Taunts it 2 s. In: all on the Pointed foe.
  7. `crowded_margin` Lề Trang Chật Kín / Crowded Margin: kept, ultimate.
- **Key, Đầu Đàn / Pack Leader (changed):** the third slot, and the pack shares **one life bar**. None falls alone; at zero all fall together for 12 s.
- **Builds:** *Săn Đuổi / The Hunt*: Sketch (Finches, Mastiff), Fan Out, Pounce, Sic, Crowded Margin. *Ổ Bọ / The Brood*: Sketch (Beetles), Fan Out, Bound, Heel, Crowded Margin.
- **Decision:** spread to hold and build, or close to kill.
- **Solo / party / PK:** steady, safe / holds adds without a tank / pressure on one player. It needs a tested companion scale; today's 17 % is too low to be the whole branch.
- **Weakness:** sweeping blows hit the shared bar three times.

### Khế Ước Lớn — Great Beast

> Two fighters shoulder to shoulder, sharing one life.
>
> Hai chiến binh kề vai, một mạng sống chung.

- **Fantasy:** not master and pet: two fighters, one of them very large.
- **Second by second:** stay within a step of it, hit what it hits, choose which of you meets the next blow.
- **Resource:** only Tandem blows (you and the beast on one foe within 0.6 s) give Rapport, three times as much.
- **Skills**
  1. Lash is the basic, shorter and faster beside the beast. The Mastiff is the only companion and grows to fill the three slots.
  2. `ram` **Húc / Ram** new [P8]. The beast charges a 10 m lane at your target; knocks down what can be knocked.
  3. `back_to_back` **Chung Lưng / Back to Back** new [P7]. 6 s: while within 4 m, every blow on either is split in half. Breaks at 6 m.
  4. `scamper` Lủi Nhanh / Scamper: kept. The swap is how you put the beast under a blow.
  5. `redraw` Vẽ Lại / Redraw: kept.
  6. `bold_strokes` Nét Mạnh / Bold Strokes: kept.
  7. `great_sketch` Đại Phác Họa / The Great Sketch: kept, ultimate.
- **Key, Một Mạng Chung / One Life Between Two (id `great_beast`, changed):** a blow that would kill you fells the beast instead, then it is gone for 45 s. While it is gone your Lash deals 60 % more. Losing it changes the fight instead of ending it.
- **Builds:** *Kề Vai / Shoulder to Shoulder*: Back to Back, Bold Strokes, Redraw, Sic, Great Sketch. *Đổi Chỗ / Trading Places*: Ram, Scamper, Heel, Back to Back, Great Sketch.
- **Decision:** who takes the next one.
- **Solo / party / PK:** tough boss soloer / an off-tank that brings its own healer / a bodyguard: kill the beast, or split the two.
- **Weakness:** being pulled more than 6 m apart.

### Roi Chì — Lead-Lash

> Hook a foe’s loose line and turn it on its own pack.
>
> Móc dây vào nét mực của kẻ thù và dùng chính nó.

- **Fantasy:** hooks a foe's loose line and turns its own strength on the pack. It is a line caught for a moment, not a creature enslaved.
- **Second by second:** hook one foe, drag it through its friends, turn it on them, let go when it breaks.
- **Resource:** holding a lead drains 5 Rapport a second. Lashing the leashed foe gives 12.
- **Skills**
  1. Lash is the basic. One companion only.
  2. `the_lead` **Dây Dắt / The Lead** new [P7]. Hook the loose line of one foe that you or your party already fight, up to 8 m; walking away drags it. Elites drag at half speed. Bosses are not moved but deal 10 % less to you. Players are Slowed until they leave 8 m.
  3. `set_them_on` **Cắn Nhau / Set Them On** new, small. The leashed foe attacks its neighbour for 3 s. The sim has this as `mirage` (the Cyborg's Hallucination). Once per foe in 10 s; never on players. A lone boss has nobody to turn on: the skill gives one normal Tandem blow instead, with the same 10 s limit and no armour-ignoring damage.
  4. `whipcrack` Roi Vang / Whipcrack: changed. Centred on the leashed foe if there is one.
  5. `reel_in` **Thu Dây / Reel In** new [P7]. Leap along the lead to the leashed foe.
  6. `sketch_moth` Bướm Đêm Nhòe / Smudge Moth: kept, behind the Sketch button.
  7. `the_string` **Vòng Dắt / The Whole String** new [P7], ultimate. Leads on up to 5 foes for 6 s; they all follow.
- **Key, Bàn Tay Gắn Bó / Bonded Hand (changed):** the leashed foe counts as a companion. Tandem works with it, and half of what you deal to it also strikes up to 4 foes within 3 m.
- **Builds:** *Kéo Cả Đám / Drag-Net*: Lead, Reel In, Whipcrack, Heel, String. *Gây Hấn / Set Upon*: Lead, Set Them On, Sketch (Moth), Sic, String.
- **Decision:** which foe is worth a hand: the dangerous one, or the useful one.
- **Solo / party / PK:** uses the biggest monster against the pack / takes one elite out of the fight / a nuisance who holds one runner.
- **Weakness:** a lone boss has nobody to be set on. Its boss damage comes from Tandem, with the one blow of Set Them On, and must be tested alone.

**Skills:** 15 old, none cut, 7 new = 22. **Keys:** three old, three used.

### The Tamer as built

The texts above are the design. `content/` and the skill panel have the numbers; this is what differs, and why.

- **First skills** (open before the choice): Quill Finch, Ram and The Lead. The Lash is the basic of all three; the trunk is
  Lash, Blot Mastiff, Sic and Heel.
- **A branch sets its companions.** Each has effects of its own, from level 15:
  - *The Pack:* attacks are 20 % faster. The Lash calls a fanned-out pack in only once **40 Rapport** is held. Without the
    threshold a pack that lashes closes in again at once and never builds anything.
  - *Great Beast:* the Mastiff is the only companion and grows (`greatBeast`): 80 % more damage and life alone, 30 % more
    life (×), a bite that cleaves, blows that Point. The Lash deals 30 % more, and within 4 paces of the beast every attack is
    25 % faster. "A Lash that is shorter beside the beast" is not built.
  - *Lead-Lash:* one companion (`petMost`), with 80 % more damage and life and the Mastiff's cleave. The Lash deals 65 % more
    and 50 % more again on a leashed foe. A **Tandem** blow of 60 % weapon damage is the branch's from level 15: the design
    puts its boss damage on Tandem, and the key that gave it comes at 40.
- **Bound** (Pack) is 3.0 weapon damage in 3.5 paces every 6 s (was 0.8, 2.6 and 10 s). Whipcrack left for the Lead-Lash, and
  the Pack had no other blow on several foes.
- **Ram** is aimed along a direction: it charges at the target if there is one, and so reaches players too.
- **Enhancements** that differ from the drafts: Fan Out's Taunts last 1 s longer (not faster companions), Back to Back lasts
  2 s longer (no mending), Whipcrack gives 5 Rapport at the cast. Reel In's haste on landing is built.
- **Bonded Hand** adds a Tandem blow of 50 % to the branch's. The held foe counts as a companion only while it strikes others
  (turned or set on); the splash is from your own blows on it.
- **Passives:** two small new ones a branch, as drafted. Full Page is the Pack's and One True Beast the Great Beast's; the
  other old ones are trunk. Pack Leader's third place is the one Full Page gives: they do not add up.
- **Players:** `lash`, `whipcrack`, `bound`, `ram`, `the_lead`, `reel_in` and `the_string` have `players: true`. A companion's
  blow on a player is capped at 40 % of their life too, for a class with branches: a great beast could take more.
  Companion damage on players stays at 17 % (`pvp.json` `pet`, which the Glossator's soldiers share).
- **Old saves:** the Tamer's tree version is 7. Every point comes back once, the bar keeps what is still learned, and the
  companions are the same animals with the same names, looks and bonds. One past the places the build has now (Full Page
  refunded, the Lead-Lash's one) **waits on the bench** and comes back with the place; before this it was deleted. Choosing
  the Great Beast does let the other animals go, as the one beast fills the roster.
- **Wanderers and bots** of the class start with the Lash and the Mastiff, both trunk, and need nothing new.

**Drawn and heard** as below ([skill-effects.md §4.12](skill-effects.md) has what is drawn for each, and what the client
guesses). The tether lines, the ram's lane, the stance badge and the pack's one life bar were drawn before.

| Skill | Look | Sound |
| --- | --- | --- |
| Fan Out | out: ink arrows fan from the whistle, one to each companion's foe; in: they fold into one point | two whistle notes, rising for out, falling for in |
| Ram | heavy hatched skid marks behind the beast, an ink splash under each foe knocked down | a drum roll that ends in a thud |
| Back to Back | a half-ring stroke on both ends each time a blow is split between them | a soft two-note chord, a muffled clap for each split |
| The Lead | a loop knot closing on the foe at the end of the rust cord | a whip crack, then a creak while the cord is taut |
| Set Them On | red scribbled eyes over the turned foe and a jagged stroke to the one it goes for | a reed snarl |
| Whipcrack (on a leashed foe) | a ring of whip strokes round the held foe | the crack, doubled |
| Reel In | the cord shortening under the leap, a dust arc where it lands | a rising zip and a landing snap |
| The Whole String | five cords fanned from one knot in the hand | five quick cracks over a drawn-bow hum |
| One Life Between Two (key) | the beast bursts into ink and a pale line runs back into the hero | two heartbeats and a page tearing |

## Glossator — Chú Giải Sư (Wet Ink / Mực Ướt)

**Trunk:** `inkflick` Vẩy Ngòi Bút / Flick of the Nib, `strikethrough` Gạch Ngang / Strikethrough, `stet` Giữ Nguyên / Stet, `turnpage` Lật Trang / Turn the Page (kept).

### Lính Phác Thảo — Sketch-Guard

> Draft a line of soldiers, and rub them out for fresh ink.
>
> Vẽ đội quân giữ tuyến, tẩy đi khi cần mực mới.

- **Fantasy:** a general whose army is a draft, crossed out and drawn again in mid-battle.
- **Second by second:** draw two, set the line, rub out the dying one for ink, draw it where it is needed.
- **Resource:** ink does not dry while a soldier stands. Each standing soldier lowers the maximum by 10 [P9].
- **Different from the Pack:** animals *chase prey*; soldiers *hold ground* and are spent.
- **Skills**
  1. Flick is the basic; soldiers shoot what it hits.
  2. `draft_sword` Bản Nháp: Kiếm Sĩ / Draft: Swordsman: kept.
  3. `draft_archer` Bản Nháp: Cung Thủ / Draft: Archer: kept.
  4. `blot` Vết Nhòe / Blot: kept.
  5. `transpose` Đảo Chữ / Transpose: kept.
  6. `form_up` **Vào Hàng / Form Up** new [P8]. Toggle. *Wall*: swordsmen in a line between you and the target, 30 % tougher. *Volley*: archers fire together every 2 s.
  7. `rub_out` **Tẩy Nháp / Rub Out** new, small. Erases the weakest soldier: ink by its remaining life, and a burst.
  8. `first_draft` Bản Thảo Đầu Tiên / The First Draft: kept, ultimate. One more than the other branches, because four are summon or erase buttons.
- **Key, Pentimento (changed):** soldiers no longer fade with time. They stand until killed or erased, so the army is paid for with a smaller inkwell. (The old effect, a foe that becomes a soldier, moves to Rub Out's fork.)
- **Builds:** *Giữ Hàng / Hold the Line*: Swordsman, Form Up, Transpose, Stet, First Draft. *Mực Cháy Tay / Fast Drafts*: Swordsman, Archer, Rub Out, Blot, First Draft.
- **Decision:** keep the wounded soldier, or erase it now for ink.
- **Solo / party / PK:** slow start, then very safe / a second front line / blocks shots and bodies. Soldier damage on players follows the companion scale.
- **Weakness:** big area blows; being forced to move away.

### Bút Đỏ — Red-Pen

> Three distinct marks earn one final strikethrough.
>
> Ba lỗi sai chồng chất sẽ nhận một nét gạch xóa.

- **Fantasy:** the examiner; three different corrections make a failing mark.
- **Second by second:** cut, red ink, ring, strike. Never the same correction twice.
- **Resource:** a correction the foe does *not* have yet gives 15 ink; a repeated one gives none.
- **Skills** (corrections are owned, one of each kind per foe, at most 6 foes [P3])
  1. `nibstroke` Hai Nét Bút / Two Strokes: changed. Branch basic; writes correction 1, *cut*.
  2. `rubric` Chữ Đỏ / Rubric: changed from basic to core, 3 s cooldown; correction 2, *red*.
  3. `circle` Khoanh Lại / Circle It: changed. Correction 3, *ring*, in an area.
  4. `redline` Đường Sửa Đỏ / Redline: changed. Copies the first foe's corrections to 3 more.
  5. `hand_back` **Trả Bài / Hand It Back** new [P3]. Dash past the target and write whichever correction is missing.
  6. Strikethrough (trunk) is the finisher: ×1, ×1.6 or ×2.3 for one, two or three corrections, then clears them.
  7. `redpen` Cây Bút Đỏ / The Red Pen: changed, ultimate. At its end it strikes up to 8 corrected foes within 12 m.
- **Key, Viết Đè / Overwrite (changed):** a full set is struck twice and leaves its last correction. A strike with one correction deals half.
- **Builds:** *Chấm Từng Bài / One Paper*: Rubric, Circle, Hand It Back, Strikethrough, Red Pen. *Chấm Cả Lớp / Whole Class*: Circle, Rubric, Redline, Strikethrough, Red Pen.
- **Decision:** which correction next, and on whom, when the cooldowns do not offer the perfect order.
- **Solo / party / PK:** elites and small groups / boss damage / an agile close duelist.
- **Weakness:** must finish the set; little defence beyond Stet.

### Trang Trắng — Blank Page

> Write on the floor: comfort for allies, a threat to foes.
>
> Viết lên mặt đất: bạn đọc thấy bình an, thù đọc thấy hiểm họa.

- **Fantasy:** a scribe who writes on the floor; friends read comfort, enemies read a threat.
- **Second by second:** write where people *will* stand, hurting or mending, then read everything aloud.
- **Resource:** drying ink is not lost. It soaks into your oldest Word, which grows by up to 50 %.
- **Skills**
  1. Flick is the basic. In this branch Words take Night, Fire and Iron in turn, because the branch has only one basic to set the ink.
  2. `write_word` Viết Chữ / Write a Word: changed as above.
  3. `word_mending` **Chữ Lành / Word of Mending** new [P10]. A Word that heals party members standing on it when read, and strikes foes on it at 60 %.
  4. `footnote` Cước Chú / Footnote: kept.
  5. `read_aloud` Xướng Lời / Read Aloud: kept. One person is mended by at most 2 Words a reading.
  6. `stet_other` **Giữ Hộ / Stand By You** new [P10]. Stet for the party member within 12 m with the least life; yourself if alone. No ally tap needed.
  7. `palimpsest` Bản Viết Chồng / Palimpsest: changed, ultimate. Its Words mend and strike; fork B cleanses.
- **Key, Nhà Bình Chú / Scholiast (changed):** every Word both mends and strikes at full value, whatever its ink, but Read Aloud reaches only Words within 10 m of you.
- **Builds:** *Trang Lành / Clean Page*: Mending, Stand By You, Read, Footnote, Palimpsest. *Lời Quyền Năng / Words of Power*: Write, Footnote, Read, borrowed Circle It, Palimpsest.
- **Decision:** the next Word: for them, or against them, and where everyone will be in three seconds.
- **Solo / party / PK:** today's Words rotation, which already sits in the balance band / the only real healer / zone control. Healing on anyone in a PvP fight is halved.
- **Weakness:** a party that scatters; a boss that moves constantly.

**Skills:** 18 old, none cut, 5 new = 23. **Keys:** three old, three used.

### The Glossator as built

The texts above are the design. `content/` and the skill panel have the numbers; this is what differs, and why.

- **First skills** (open before the choice): Draft: Swordsman, Rubric and Write a Word. Sketch-Guard and Blank Page take the
  trunk's Flick of the Nib as their basic, so its ranks stay through every change of branch.
- **Corrections** are kind bits of the owned tally, so they sit on at most **6** foes: The Red Pen strikes 6, not 8. They last
  8 s from the writer's last blow. A new one gives 15 ink, at most 36 a Two Strokes, 45 a Rubric, Circle It or Redline, 60 a
  Hand It Back; copies and pulls count as new on a foe that lacked them.
- **Strikethrough** (trunk) is the finisher for whoever holds corrections, a borrower included: ×1, ×1.6, ×2.3. It still needs
  20 Wet Ink. It now reaches players, as does every `beam` whose row says `players`.
- **Redline** is a strike on one foe (a `blast` with `targets` 1) in place of the chain, so that it can reach players.
- **Circle It** no longer Marks. The Proofreader adds to its damage, and Close Reading and the mastery node Circled Twice are
  for injured foes.
- **Hand It Back:** Final Grade is 2.4 times the dash's own damage (240 % weapon damage at rank 1). **Circle It's** ring is
  3.8 paces, Double Circle's two are 2.5.
- **Words** turn Night, Fire, Iron on their own ink: a basic attack does not turn them back. Write a Word's Gentle Ink mends at
  0.46 of its own damage, about half a Word of Mending.
- **Drawn Over's** swordsman and The First Draft's army stay temporary under Pentimento, and the army reserves no ink: else
  the ultimate would empty the inkwell. Form Up's enhancement is a new parameter, `formationHaste`.
- **Passives:** two small new ones a branch. Sketch-Guard: Heavy Binding, Clean Eraser. Red-Pen: Strict Grader, Red Inkwell.
  Blank Page: Absorbent Page, Quiet Margin. Draftsmanship moved to the Sketch-Guard, Red Ink to the Red-Pen.
- **Players:** Flick of the Nib, Strikethrough, Turn the Page, Blot, every Red-Pen skill and every Blank Page Word. Soldiers
  hit players by the companion scale; Transpose does not reach them.
- **Old saves:** the Glossator's tree version is 7. Every skill point comes back once, the bar keeps what is still learned and
  the starting skills take its free slots, and from level 15 the skill panel asks for the choice.
- **On screen:** corrections, formations, erasing and mending Words, with their icons and sounds:
  [skill-effects.md §4.10](skill-effects.md).

## Mechanics the skills need

P1 to P4 and P6 are built, and the Warden uses them ([mmo.md §15.14](../specs/mmo.md)); the relay of P4 and the burst on break
of P6 came after ([§15.15](../specs/mmo.md)). Of P5 the server has the run resource, standing still, the loaded shot, the
returning missile, openings and the dash through ([§15.16](../specs/mmo.md)) and casting on the run, and the client marks the
openings, signs the loaded shot and draws the missile's way back; the skills' own effects and icons are not in it. P7 is
built too, with its lines drawn. Of P8 the companion modes and the Sketch button are built ([§15.17](../specs/mmo.md)); the
Tamer uses both. The soldier formations came separately. The others come with the first class that uses them.

| # | Primitive | Used by | Size |
| --- | --- | --- | --- |
| **P1** | **Branch layer.** `branches` table; `branch` on skills, passives and keys; gates at 15, 30 and 40; resource-rule override per branch; 2-slot borrowing rule; skill tree UI (built) | all 15 | **Large**, mostly UI and content format |
| **P2** | **Player riders.** Allowed statuses on players with source and kill credit, caps, stun immunity, separate DoT and payout scale, dashes and traps that see players, halved healing in PvP | all 15 | **Large**, touches PK law |
| **P3** | **Owned tally.** Per attacker, 6 targets × (count, 3 kind bits, time). Ops: write, keep, cash, copy, move on death | Debt Ledger; Red-Pen; Bramble doses | Medium |
| **P4** | **Placed marks.** A point or segment with an owner, at most 4 each, own pool, checked 5 times a second with a per-foe cooldown. Ops: on cross, relay, pick up, re-lay. Never blocks walking | Pyre Line, Take Up; Frost Rule; Storm rods; Trip Cord, Dead End | Medium to large |
| **P5** | **Movement and openings.** Distance-fed resource; "still" and "moved" conditions; cast while moving (client prediction); returning missile; the *open* state of a foe, shown to its attacker | Wind-Bow, Needle, Ruled Bolt | Medium |
| **P6** | **Soak memory.** Damage a Barrier or brace took in the last 3 s, readable by skills; Resolve from soaked blows; burst on break; additive Barrier. A ring for life lost exists already (`rewind`) | Wall, Crackle Glaze | Small to medium |
| **P7** | **Tether.** Caster to one creature (5 for an ultimate), break distance, with one rule: share, drag or slow. Dragging reuses `drag` | Great Beast, Lead-Lash | Medium |
| **P8** | **Orders.** Companion modes (fan, close, ram lane) and soldier formations; the single Sketch button and roster | Pack, Great Beast, Sketch-Guard | Medium |
| **P9** | **Resource switches.** Reserve a part of the maximum; Overheat that holds until opened; gain by alternating element | Bramble, Sketch-Guard, Kiln, Frost-Ink | Small |
| **P10** | **Ally effects.** A Word that mends; "least life in reach" as an automatic target | Blank Page | Small to medium |

**Server cost.** Lingering areas share one pool of **128 a zone** and new ones are dropped silently when it is full (`push`, `MAX_AREAS`). Traps have the same limit. With up to 128 avatars, three fire lines each would empty it. P4 therefore needs its own pool (128 × 4) and spatial lookup, not a scan of 768 monsters per mark. Pet caps do not rise.

**Already there, no new mechanic:** `mirage`, Tandem, `spread`, exclusive ultimates, free casts, element conversion, `charges`, `drag`, `rewind`.

The class DPS test (`class_dps`) and the table of fights between players (`class_pvp`) play one rotation for each branch of the
Warden, the Emberwright, the Tamer and the Glossator, and one for each other class ([balance.md](balance.md)). A class that gets its branches adds its three to
`tests/class_plans/mod.rs`.
