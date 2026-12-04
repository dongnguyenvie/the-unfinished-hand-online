# Content variety

Design notes for the work that adds more heroes, skills, looks and people. Each worker owns one section.

## Items

Before this, a base carried a `shape` number nothing read: every sword looked like every other and the HUD showed
three letters. Now each base, tier and unique has its own pencil silhouette, its own icon, and shows on the figure
that wears it. [items-sheet.png](items-sheet.png) is every one of them.

### One part list, two drawings

`packages/renderer-three/src/pencil/gear` describes an item as a short list of parts (capsules, flat blades, balls,
rings, plates, boxes, arcs, domes, frustums) in the item's own space.

- **Mesh:** `mesh.ts` tessellates the list and `pass.ts` draws it, instanced, with the vendored pencil lighting and
  hatching and an inked hull for the outline. Worn pieces follow the humanoid skeleton in the vertex shader and test
  depth against the raymarched figure; the same pass draws an item alone (drops on the ground).
- **Icon:** `apps/web/src/features/world/icons.ts` draws the same list as SVG, front on.

So an icon cannot drift from its mesh, and a new family is one function in `forms.ts`. No model or bitmap is
imported, and every shape is original.

### How a look is chosen

| Source                          | Gives                                                                       |
| ------------------------------- | --------------------------------------------------------------------------- |
| `item_bases.json` `form`        | the silhouette family (60 of them, one `forms.ts` builder each)             |
| `item_bases.json` `tint`        | the base's own pencil (cloth, leather, glaze)                               |
| item level (`item_rules.tiers`) | tier 1–5, Rough to Inkbound: every tier adds to or changes the outline      |
| `uniques.json` `mark`, `tint`   | the ornament a unique or set piece adds (19 marks) and its pencil           |
| rarity                          | **accent pencil, line weight, hatching** (below). It never changes the form |

Mounts are the one exception to a silhouette per base: the boss mounts are colour variants of the three mount
figures (`tint` and `trim`), so they share an icon outline and differ in pencils (`gear-art.test.ts` checks that).

| Rarity    | Accent     | Outline | Hatching |
| --------- | ---------- | ------- | -------- |
| common    | tan        | 1×      | none     |
| magic     | slate blue | 1.2×    | none     |
| rare      | mustard    | 1.45×   | one way  |
| legendary | apricot    | 1.7×    | crossed  |
| unique    | rose brick | 1.9×    | crossed  |
| set piece | leaf green | 1.9×    | one way  |

The table gives the relative weights; meshes and icons spread them further apart so that they read at their size.

### New bases

35 bases, each made by one country, with a level band `[from, 99]`. A regional base drops only in its country's
zones (weight 1.5 against a base found anywhere). The top of the band is open because world tiers III and IV raise
every zone to level 75 and 99. The 22 reference bases still drop everywhere.

| Country (from level) | Bases                                                      |
| -------------------- | ---------------------------------------------------------- |
| Hearthmere (1)       | Studio Smock                                               |
| Larkmeadow (10)      | Kindling Hatchet, Lark Quill, Kite Board                   |
| Petalwood (13)       | Pressed-Leaf Blade, Palette Shield                         |
| Reedmarsh (17)       | Eel-Lantern Staff, Fisher's Cap, Weir Greaves              |
| Saltreach (21)       | Quill Sabre, Brine Inkpot, Tide Sandals                    |
| Deepfir (25)         | Fir Bough, Needle Mail                                     |
| Hoarwood (30)        | Loaded Brush, Hogshorn Recurve                             |
| Amberwood (35)       | Amber Crescent, Resin Signet                               |
| Cinderfell (40)      | Nib Sword, Engraver's Burin, Kiln Gauntlets                |
| Umberlea (45)        | Register Stamp, Umber Casque                               |
| Sanguine March (51)  | Scraper Axe, Gate Shutter                                  |
| Bistrewood (57)      | Straightedge                                               |
| Skyfell (63)         | Chalk Stick, Map Tube                                      |
| Strawmere (70)       | Straw Longbow, Straw Brim Hat                              |
| Roseheath (77)       | Briar Circlet                                              |
| Capwood (84)         | Gillskirt, Spore Charm                                     |
| Silverbirch (91)     | Birchbark Plate, Birch Locket                              |

Every one of the 49 zones has at least one regional base in its band, and every class finds a weapon in every zone
(`crates/sim/world/tests/item_variety.rs`).

### Named uniques

A unique with `zones` or `monsters` drops only there (weight 3 against a unique found anywhere), from `min_ilvl` to
`max_ilvl`. A quest reward that names a unique ignores its sources.

| Unique                 | For         | From | Drops in                      | Or from            |
| ---------------------- | ----------- | ---- | ----------------------------- | ------------------ |
| The Kept Promise       | Warden      | 14   | Petalwood, Reedmarsh          |                    |
| Gall's Unwashed Nib    | Warden      | 40   | Cinderfell                    |                    |
| The Redline            | Warden      | 52   | Sanguine March                | Ink-Horned Warden    |
| The Eel-Wife's Lantern | Emberwright | 18   | Reedmarsh                     | Grandmother Blot   |
| The Still-Wet Brush    | Emberwright | 25   | Deepfir                       | Study of a Grief  |
| The Unfinished Hand    | Emberwright | 64   | Skyfell                       | Study of the Pumice       |
| Kitebreaker            | Strider     | 30   | Hoarwood                      | Gilt Kite            |
| Corvin's Burin         | Strider     | 42   | Cinderfell, Umberlea          | Varnam's Shroud      |
| Longshadow             | Strider     | 72   | Strawmere                     |                    |
| The First-Day Smock    | anyone      | 8    | Hearthmere                    | Heart of the Cellar |
| Odette's Thimble       | anyone      | 36   | Amberwood                     |                    |
| Pell's Margin Note     | anyone      | 90   | Silverbirch                   | The Pumice           |

### Sets

A set is three uniques naming one `item_sets.json` row; the row holds the bonuses (any `Effect`) and the pieces each
needs. The sim counts distinct worn pieces that are not broken and adds every bonus reached. No save or wire change:
a piece is a unique, and `set_id` is filled when it is saved.

| Set              | Studio, class         | From | Drops in                       | 2 pieces         | 3 pieces                     |
| ---------------- | --------------------- | ---- | ------------------------------ | ---------------- | ---------------------------- |
| The Long Walk    | none, anyone          | 12   | Larkmeadow, Petalwood, Saltreach | +8 % move speed | Haste after an Evade         |
| The Sepia Oath   | Sepia, Warden         | 40   | Cinderfell, Sanguine March     | +20 % armor      | barrier when badly hurt      |
| Graphite Layers  | Graphite, Strider     | 32   | Hoarwood, Bistrewood           | +6 % crit chance | crits shorten cooldowns      |
| The Clean Slate  | Chalk, Emberwright    | 26   | Deepfir, Skyfell               | +20 % regen      | Haste after a kill           |

The story fit: Studio sets drop where the story puts each Studio (Sepia's wall in Cinderfell, Graphite's outpost in
Bistrewood), and wear its creed in their flavour lines. A Studio does not lock the set: no Studio is a required pick.

### Worn on the figure

Seven slots are drawn: weapon, offhand, helm, chest, gloves, legs, boots (amulets and rings are too small to see).
Gear replaces the class kit's weapon, shield and hood; a hero with nothing worn keeps the kit.

- The room sends each avatar's appearance in `EntityInfo`: one `u16` a piece (`row | unique | tier | rarity`,
  `rb_sim_netcode::zone::appearance`), and sends it again when it changes. The high half of `EntityInfo.look` is a
  digest of it, so a client sees the change in the frame (the render contract stays v2). After the pieces comes
  `GearUpgrades`, each drawn piece's upgrade level (4 bits a piece): from +5 the piece glows on the figure (client.md
  §10.3).
- The client sets one outfit row per avatar (seven mesh ids), only when it changes. A frame allocates nothing: the
  figure carries the row number and the pass copies its instance floats into arrays that only grow.
- The humanoid shader only puts away the class kit (and the hood under a helm); it draws no gear itself.
- The first version raymarched gear inside the humanoid: 40 geared players cost 4.5 to 5 times the frame. The numbers are
  in [performance.md](../performance.md#worn-gear-gpu).
- A dropped item is drawn as itself (a unique names its row in its `EntityInfo`).

### Where the regional bases come from

- **Drops** in their zones (monsters, caches, quest rolls) and the tinker's gamble there.
- **Vendor stock:** each town tier carries its countries' bases; a smith or alchemist stocks only those of the zone it
  stands in, from the base's level, in the same stock rows as the reference bases. No zone of Deepfir has a generated
  village, so Firstsnow has a smith of its own (`hobs_smith`, at Hob's Halt, a safe area), the town the saga puts
  there.
- **Recipes** (`recipes.json` `make_<base>`, 35): any smith, from creature materials of the base's country. Magic up
  to level 24, rare above; the item level is the base's level and up. From level 10 they wait on a chapter flag that
  content really sets: `first_term` for levels 10–24, `low_tide` for 25–44 (set by `m4_11_odette_on_the_step`),
  `overdrawn` for 45–69, `margin` from 70.

### Not done

- The character-select preview and the `?world` demo hero keep the class kit.
- A rank affix reads `+1 to {skill}`: the item block carries no skill (older than item variety).
- Gear cost is measured on one machine and one browser ([performance.md](../performance.md#worn-gear-gpu)).

### Checking

```sh
pnpm check                                          # content rules: forms, bands, sources, sets
cargo test -p rb_sim_world --test item_variety      # drop tables, set bonuses, stock and recipes (in apps/rust-api)
pnpm --filter web test:gear                         # every base and unique draws, tiers and rarities differ
node apps/web/tools/item-sheet.mjs                  # redraw docs/content/items-sheet.png (needs Chrome)
node apps/web/tools/gear-bench.mjs                  # GPU frame and compile cost of worn gear (needs Chrome)
```

## The Tamer (companions)

![A tamer with its Blot Mastiff, Quill Finch and Smudge Moth](tamer.png)

`docs/content/tamer.png`: the `?world&class=tamer` preview of the pencil demo, rendered headless (Chromium,
SwiftShader WebGL2): the tamer in its field hat, the Blot Mastiff mauling a sproutling, the finch and the moth at its
side. Everything is procedural, drawn by the same shader library as the vendored figures.

### Reserved ids

| What                        | Taken here                                                                          |
| --------------------------- | ----------------------------------------------------------------------------------- |
| Class id                    | `tamer` (the Tamer, who sketches creatures to life out of the page's margins)       |
| Pencil humanoid kit (`kit`) | `6` (kit 5 is the class-5 worker's)                                                 |
| Weapon type and item base   | `lash` / `rawhide_lash`                                                             |
| Off-hand type and item base | `whistle` / `bone_whistle`                                                          |
| Mastery board               | `bestiary` (`class: tamer`, the `MasteryBoardDef.class` field the class-5 work named) |
| Resource                    | Rapport (`Gắn Kết`)                                                                 |
| Content table               | `pets` (`PetDef`, `Kind::Pet`), `CONTENT_FORMAT_VERSION` 15                         |
| Stats                       | `petDamage`, `petLife`, `petSlots`, `petHaste`, `petSolo` (appended, `STAT_COUNT` 75); `petCrit`, `petCleave`, `petPierce`, `petBurst`, `petShield` (#203, `STAT_COUNT` 80) |
| Skill tag, behaviours       | `minion`; `summon`, `command`, `rally`                                              |
| Wire                        | `ZKind::Pet` 6, ids 2240..4032 since #189 (pets, sketch soldiers and story companions, mmo.md §13.10), `Kind::ZonePet` 12 (render contract 4), owner `PETS`, `Action::Pet`, events 42..=46 |
| Looks                       | `tunic_fern`, `hair_bramble` (creatable by every class)                             |

### Lore

The Pentimento keeps what was drawn over. A tamer is someone who learned to coax the doodles in its margins back out:
a hound made of one heavy blot, a finch of three quick strokes, a cross-hatched beetle, a moth rubbed out of a
thumbprint. Their own hand is weak (a short rawhide lash); their Rapport with what they draw does the fighting.

### The companions (`content/pets.json`)

Numbers at tamer level 1 / 30 / 60 / 99, before stats, bonds, the owner's primary attribute and the weapon share
(`life = base + per_level · (level − 1)`, same for damage and armor; dps = damage / (attack time + cooldown)).

| Companion     | Attack | Life (1 / 30 / 60 / 99) | Damage   | Dps        | Armor    | Taunt | Back after | Cap |
| ------------- | ------ | ----------------------- | -------- | ---------- | -------- | ----- | ---------- | --- |
| Blot Mastiff  | melee  | 120 / 990 / 1890 / 3060 | 8 / 66 / 126 / 204 | 4.7 / 38.8 / 74.1 / 120.0 | 10 / 74 / 140 / 226 | 2.5 | 12 s | 1 |
| Quill Finch   | ranged (7) | 34 / 272 / 518 / 838 | 4 / 37 / 72 / 117 | 2.7 / 24.9 / 47.9 / 77.8 | 2 / 16 / 32 / 51 | 0.4 | 6 s | 3 |
| Hatch Beetle  | melee, poison | 90 / 728 / 1388 / 2246 | 5 / 46 / 88 / 142 | 2.4 / 21.7 / 41.7 / 67.7 | 16 / 103 / 193 / 310 | 1.6 | 10 s | 2 |
| Smudge Moth   | mend (6) | 40 / 316 / 600 / 971 | 3 / 25 / 48 / 78 | 1.2 / 10.6 / 20.2 / 32.7 | 3 / 20 / 38 / 62 | 0.3 | 9 s | 1 |

Per-level growth before and after #199 (life, then base dps, at levels 30 / 60 / 99; the Blot Mastiff went from 1.3
to 2.0 damage and from 22 to 30 life per level, the others by the same factors):

| Companion    | Life before        | Life after         | Dps before         | Dps after           |
| ------------ | ------------------ | ------------------ | ------------------ | ------------------- |
| Blot Mastiff | 758 / 1418 / 2276  | 990 / 1890 / 3060  | 26.9 / 49.8 / 79.6 | 38.8 / 74.1 / 120.0 |
| Quill Finch  | 208 / 388 / 622    | 272 / 518 / 838    | 17.2 / 32.2 / 51.7 | 24.9 / 47.9 / 77.8  |
| Hatch Beetle | 554 / 1034 / 1658  | 728 / 1388 / 2246  | 14.8 / 27.7 / 44.4 | 21.7 / 41.7 / 67.7  |
| Smudge Moth  | 243 / 453 / 726    | 316 / 600 / 971    | 7.3 / 13.5 / 21.7  | 10.6 / 20.2 / 32.7  |

The base dps is the small part: a geared tamer's companions hit with its weapon and its build (below). What the class
does with them, from the class gate (`tests/class_dps.rs`, [balance](balance.md); before is #210's table, after is
this change, both with the tamer's companions out):

| Level | Tamer single, before → after | Warden single | Tamer pack, before → after | Warden pack |
| ----- | ---------------------------- | ------------- | -------------------------- | ----------- |
| 30    | 660 → 1829 (1.13×)           | 1619          | 1060 → 2670 (0.91×)        | 2937        |
| 60    | 1994 → 4846 (0.80×)          | 6086          | 2470 → 6117 (0.60×)        | 10195       |
| 99    | 5259 → 13409 (0.96×)         | 14023         | 5993 → 10969 (0.73×)       | 15051       |

What scales them (`pets::numbers`, and `zone::systems::minions` for each hit):

- **Level**: the owner's level, through the per-level columns.
- **Attributes**: damage × the owner's `main_mult` (1 + 1% per point of the primary attribute, Vigor for the
  Tamer); life × (1 + 0.4% per Vigor point).
- **The owner's weapon** (#202): each hit adds `minions::WEAPON_SHARE` = **2.5** × a roll of the owner's weapon ×
  `main_mult` to the companion's own damage. Tuned against the Warden in the class gate: 0.35 left the tamer at
  0.6× the Warden at level 30 and 0.4× at 60; companions hit about once every 1.5–2 s, the lash 2.9 times a second.
- **The owner's build** (#202): a companion's hit is resolved as the owner's (`minions::attacker`): its damage
  buckets (damage %, element, vs-elite, the circumstance stats, general aspects), its crit chance and crit damage,
  its level, and **Marked** applies as on the owner's own hits. On-hit rules and triggers do not fire on a
  companion's hit. The sketch soldiers of #189 and every later minion use the same two calls.
- **Resistances** (#199): a companion has 75% (`pets::RESIST_SHARE`) of each of its owner's elemental resistances.
- **Stats**: `petDamage`, `petLife`, `petHaste` (add and more); `petSolo` multiplies damage and life while exactly
  one companion is out; `petSlots` opens the 3rd roster entry (every tamer has 2, #200). A class with no `summon` skill has no roster
  (0 slots), so its HUD shows no pet frames.
- **Bond (pet levels)**: each kind levels by the kills it is out for (`2 + monster level / 4` bond xp per kill, `40 ·
  level²` to pass a level), up to bond 20, +3% damage and life per bond level. Bonds are saved per kind.
- **Boosts**: Sic (attack speed), Bold Strokes, Crowded Margin and The Great Sketch (damage and speed), timed.

A `mend` companion heals the most hurt of its owner and its kin in reach (below 90%) for `2.2 × damage × healing`
instead of attacking.

### Tamer items (#203)

**Affixes** (Tamer-only, `classes: ["tamer"]`, in the rare pool like any other affix):

| Affix       | Roll        | Slots                          | Feeds                                                |
| ----------- | ----------- | ------------------------------ | ---------------------------------------------------- |
| `petDamage` | +8–15%      | weapon, off-hand, amulet, ring | `pets::numbers` (companion damage)                   |
| `petLife`   | +8–15%      | off-hand, amulet, helm, chest  | `pets::numbers` (companion life)                     |
| `petCrit`   | +2–5%       | weapon, gloves, ring           | `minions::attacker` (added to the owner's crit chance, capped at 75%) |
| `petHaste`  | +3–7%       | weapon, gloves, amulet         | `pets::numbers` (companion attack speed)             |

**Aspects** change what one kind of companion does. Each kind names its `perk` in `pets.json`; the aspect's stat is
read only for the kind with that perk (`pets::perk`), so they stack with nothing else:

| Aspect       | Stat        | Roll       | Companion    | What it does                                                                    |
| ------------ | ----------- | ---------- | ------------ | ------------------------------------------------------------------------------- |
| Kennelbite   | `petCleave` | 40–70%     | Blot Mastiff | Its bite also hits up to 3 other foes within 2 m of the target for that share.  |
| Fletchwing   | `petPierce` | 50–80%     | Quill Finch  | Its quill flies on 5 m past the target and hits the 2 nearest foes in its lane for that share. |
| Broodburst   | `petBurst`  | 200–350%   | Hatch Beetle | When it falls it bursts: every foe within 3 m takes that much of its hit (poison). Monsters only. |
| Mothlight    | `petShield` | 40–80%     | Smudge Moth  | Each mend also gives a barrier of that share of the heal for 4 s (owner or companion). |

Every extra hit is the same minion hit (`minions::base` and `minions::attacker`): the owner's build, crit and Marked.
Cleave and pierce draw threat like the main hit; the burst draws none.

**Uniques**: *Kennelmaster's Lash* (rawhide lash, item level 14+, companion crit, and every Mastiff bite cleaves at
50%) and *Mothmother's Whistle* (bone whistle, item level 30+, more companion life, and every moth mend shields at
50%). A unique's power grants the perk stat directly, so the two work with or without the aspect.

### AI (server-authoritative, `zone/systems/pets.rs`)

- **Orders**: Attack (default: the owner's target, the owner's nearest attacker, monsters fighting the companion,
  anything that turns hostile within 7 units, a player who traded blows with the owner), Guard (only foes within 6 of
  the owner), Heel (break off, run back, then Guard). HUD buttons, the Sic skill (attack this) and the Heel skill.
- **Follow**: a fanned spot 1.8–2.8 units behind the owner; 1.35× speed when more than 6 units behind.
- **Return and leash**: farther than 15 units from the owner a companion drops the fight and runs back; farther than
  26 it is drawn again at the owner's side (a teleport, a waystone, a dash).
- **Tanking**: a companion's damage puts `damage × taunt` on the monster's pet threat; a monster attacks the companion
  while that beats the avatar's threat. The owner gets the kill credit, xp, loot and quest progress.
- **Falling and coming back**: a fallen companion leaves a corpse for 0.6 s and is sketched again `resummon` seconds
  later next to its owner. When the owner falls, its companions fall with it and come back on their timers after the
  respawn. Redraw and Crowded Margin sketch the fallen at once.
- **Zone transfer**: the roster (kind, life fraction, time left), the order and the bonds are the `PetSave` of the
  room record, written to `journey.pets` in every save; a join restores it and draws the companions at the entry.
- **Pool**: avatar slot `a` owns pet slots `3a..3a+3` (384 in a zone), sized in `ZoneWorld::new`; a slot's
  generation moves on at each sketch. No allocation in the tick (`tests/pets.rs` `companions_do_not_allocate`).
- **Collision**: terrain at the avatar's radius (a companion goes where its owner went), apart from its kin and off
  its owner's body.

### Skills (12), passives (10), key passives (3)

| Skill | Category | Behaviour | What it does |
| ----- | -------- | --------- | ------------ |
| Lash | basic | melee | weak whip (coef 0.7, reach 2.8), builds 10 Rapport |
| Sic | basic | command | companions attack the target, +20% attack speed 4 s, target Vulnerable 2 s |
| Sketch: Blot Mastiff | core | summon | the tank (cost 30) |
| Sketch: Quill Finch | core | summon | ranged swarm, up to 3 (cost 18) |
| Heel | defensive | command | call back and guard, 12% mend, 15% barrier |
| Sketch: Hatch Beetle | defensive | summon | armoured poison biter, up to 2 |
| Redraw | defensive | rally | 35% mend, the fallen come back at once |
| Scamper | mobility | dash | 5 paces, untouchable for a moment |
| Sketch: Smudge Moth | mastery | summon | the healer |
| Bold Strokes | mastery | rally | +30% damage, +15% speed for 8 s |
| Crowded Margin | ultimate | rally | revive all, +50% damage, +30% speed for 10 s |
| The Great Sketch | ultimate | rally | the first companion: full mend, ×2 damage, +20% speed for 12 s |

Passives: Kennel Lore, Thick Hide (companion life), Quick Lines (companion speed), Sharp Nibs (companion damage),
Loyal Ink (life), Shared Breath (Rapport regen), Wild Margins (move speed), **Full Page** (+1 companion, a core
passive since #200), **One True
Beast** (lone companion bonus), Menagerie (companion and own damage).

### Three builds

The three branches ([class-branches.md](class-branches.md#the-tamer-as-built), #403); the keys are theirs.

| Branch | Key | Bestiary (mastery) | How it plays |
| ------ | --- | ------------------ | ------------ |
| Great Beast | **One Life Between Two** (a blow that would kill fells the beast instead) + One True Beast | Heavy Inks, Big Bones, **Titan Sketch** | one Blot Mastiff drawn large; Ram, Back to Back, The Great Sketch |
| The Pack | **Pack Leader** (a third companion, one life bar for all) + Full Page | Flock Feed, Swarm Nibs, **Crowded Page** | three small animals; Fan Out, Pounce, Crowded Margin |
| Lead-Lash | **Bonded Hand** (a held foe counts for Tandem, half of a blow on it splashes) | Sure Hand, Kin Lines, **Bond of Ink** | one companion and a foe on a line; The Lead, Set Them On, The Whole String |

Slots: 2 + Full Page, Pack Leader or Crowded Page, at most 3 (#200: a tamer starts with two). The Great Beast fills the
roster with one animal, and the Lead-Lash keeps one (`petMost`); an animal past the places waits on the bench until
there is one again. The sketch skills share one bar button, which draws the roster picked in the skill panel. Without a
pick, a summon on a full roster replaces the oldest companion of another kind; a kind at its cap re-sketches its weakest.

### PvP

- A companion attacks a player only while `pvp::can_damage(owner, player)` holds: PK modes, the level-20 floor, safe
  areas, dungeons, duels, wars and arenas all apply unchanged, and only after the two traded blows (8 s memory).
- Its hits go through `pvp::pet_hit_avatar`: the owner takes the aggressor flag and the kill, a duel stops at 1 life.
- Players hurt an enemy companion only when they may hurt its owner (area skills and melee swings).
- A companion's hit on a player is the owner's hit like on a monster (build, crit, weapon share), scaled by
  `pet` in `content/pvp.json` = **0.17** (0.4 before #202, when it was the companion's own number alone and could not crit).

Measured (`tests/pets.rs` `a_starter_tamer_does_not_out_duel_a_starter_warden`, debug build, Apple M4): a
tamer with its hound and lash against a warden with strike, both with starter gear, walking at each other and
swinging; 4 seeds per level, the duel ends at 1 life.

| Level | Tamer wins | Ticks to end (20 Hz) | Damage dealt, tamer / warden |
| ----- | ---------- | -------------------- | ---------------------------- |
| 20 | 0 / 4 | 155–159 | 448–506 / 723–723 |
| 30 | 1 / 4 | 191–211 | 652–718 / 982–1028 |
| 40 | 3 / 4 | 211–255 | 840–925 / 1209–1327 |

At a `pet` scale of 0.17 the tamer wins 4 of 12 (the table: after the #266 number pass, with Lash at 1.0 and Strike at 1.25).
The scale was chosen on the numbers before it: 3 of 12 at 0.17, 5 of 12 at 0.2, 7 of 12 at 0.25 and 12 of 12 at 0.4 (the
old value). The tamer's bigger life pool (Vigor primary: 692 life
against 494 at level 20) is what keeps it in the fight; it deals less. The harness keeps both on starter gear, so the
warden's damage does not grow with level while the hound's does: that is why level 40 tips toward the tamer, and
real weapons move the warden up. The test fails if the tamer wins more than half.

### Client

- Pet frames under the hero plate (`pets-ui.tsx`): name, bond, life or the seconds until it comes back, and the
  Attack / Guard / Heel buttons. All text through `t()` (`pets.*`, en and vi) and `content/text` (`pet.*`).
- The four figures are `pet-archetypes.js` (`blotmastiff`, `quillfinch`, `hatchbeetle`, `smudgemoth`) with walk,
  attack and fall poses; colours come from `PET_LOOK` (generated from `pets.json`). The tamer is humanoid kit 6
  (field hat with a quill, satchel, lash).
- Clicking a companion walks there; companions are never a target.

### What hits a companion

- Monsters: the basic attack (when the companion has the monster's attention), and every special and hazard on its
  area or path: slam, leap and guard rings, a charge (it stops on the first companion in its lane), cloud ticks
  (quiet) and shots (a companion in the flight takes the shot for its owner). Not while its owner stands in a safe
  area, and a quest spawn only hits the companions of the avatars it may fight.
- Players: area skills, melee swings and missiles (a missile stops on, or pierces through, the first enemy companion in
  its path), only when the shooter may hurt the companion's owner (`pvp::can_damage`).

### Known gaps

- Pet gear is not built: bond levels are the upgrade path.

## Skills, the fifth class, looks and townsfolk

### Reserved ids (read before adding a class)

| What                          | Taken here                                                            |
| ----------------------------- | --------------------------------------------------------------------- |
| Class id                      | `glossator` (the Glossator, a margin-scribe who writes on the world)  |
| Pencil humanoid kit (`kit`)   | `5`. Kits `0`, `2`, `3`, `4` are the other classes, `1` is townsfolk  |
| Weapon type and item base     | `quill`                                                               |
| Off-hand type and item base   | `inkwell`                                                             |
| Mastery board                 | `colophon`, the Glossator's own board                                 |
| Resource                      | Wet Ink                                                               |

The `tamer` class and its companions are another worker’s ([The Tamer](#the-tamer-companions), above).

### Shared limits this work changes

- `CONTENT_FORMAT_VERSION` 17.
- `ZONE_WIRE_FINGERPRINT` ends in `000b`: `OwnerGear` carries 128 mastery ranks, and an avatar uses `rank` and
  `affix_mask` for its look ([Looks](#looks)).
- `MasteryBoardDef` gains an optional `class`: a board with it belongs to that class only. The Tamer's Bestiary uses
  the same field.
- `MAX_MASTERY_NODES` goes from 64 to 128. The four shared boards, the Bestiary and the four boards here use 73.
- The class creation screen is built from the class list, so that it holds six classes.

What this section added: 42 skills (6 each for the Warden, Emberwright, Strider and Cyborg, 18 for the new
Glossator), 20 passives, 6 key passives, 4 class mastery boards with 32 nodes, 4 aspects, 1 unique, 2 statuses, 35
looks, 10 named people and 3 side quests. Everything is data in `content/` on the existing 14 skill behaviours. The sim
gained no new behaviour.

![Classes, creation screen, looks, townsfolk, skill icons and skill effects](classes-sheet.png)

The sheet is fourteen captures from real Chrome of `PencilView`, the creation screen, the skill icons and the skill
effects: the line-up of the six classes, the creation screen, faces and hair styles, cloaks from behind, worn gear over
the new looks, the ten people, the 42 new icons and seven shots of skill effects (all 42 new skills).

### The Glossator

A glossator writes notes in the margins of someone else's text. The Pentimento's world is a picture with older
pictures showing through ([the story](../story/saga.md)), and the Glossator works on that picture with a quill: what
it writes happens. It blots, underlines, circles, strikes through and says "stet". Its resource is Wet Ink (100,
5 a second, starts full), its primary stat Mind. It fights with a quill or a wand and an inkwell or a focus, starts
with a quill and a robe, and knows Flick of the Nib and Strikethrough. Its figure is humanoid kit 5: a long coat, a
writer's cap, ink-stained cuffs and a quill carried like a blade.

### Builds

Each class has at least three builds that differ in element or in how they fight. A build is skills, passives, a key
passive and the class's own board. The shared boards are open to all.

| Class       | Build                 | Core of it                                                                    |
| ----------- | --------------------- | ----------------------------------------------------------------------------- |
| Warden      | Debt Ledger (branch)  | Write It Down, Reaping, Call It In; Bloodletter; key passive Bloodrage; The Red Oath |
| Warden      | Cinder Oath (branch)  | Cinder Stroke, Pyre Line, Take Up the Fire; Ember Oath; key passive Cinder Oath |
| Warden      | The Wall (branch)     | Shield Bash, Keep the Door, Earthsplitter; Shield Arm; key passive Unbroken; The Unbroken Vow |
| Emberwright | Fire                  | Cinderling, Flame Wreath, Ember Step; Ashfall; Scorch Mark                    |
| Emberwright | Frost                 | Ice Lance (Rime) with the older frost skills; Rime Reader; Rime Note, Frost Flower |
| Emberwright | Storm                 | Call the Storm, Static Margin; Live Wire; key passive Living Storm            |
| Strider     | Wind-Bow (branch)     | Folded Arrow, Run the Wind, Longdraw; Light Foot; key passive Precision       |
| Strider     | The Bramble (branch)  | Thorn Shot, Venom Burst, Trip Cord; Toxicology; key passive Venomous; Nettle Sap |
| Strider     | The Needle (branch)   | Shadow Fang, Thread Through, Nightfall; Umbral; key passive Weak Spot         |
| Glossator   | Sketch-Guard (branch) | Draft: Swordsman, Draft: Archer, Form Up, Rub Out; Draftsmanship; key passive Pentimento |
| Glossator   | Red-Pen (branch)      | Two Strokes, Rubric, Circle It, Strikethrough; Red Ink; key passive Overwrite |
| Glossator   | Blank Page (branch)   | Write a Word, Word of Mending, Read Aloud, Stand By You; key passive Scholiast |

The Cyborg stays overpowered on purpose and is not creatable by a new account. Its six skills give it a beam,
swarm, collapse or brawler loadout.

### Skill numbers

Coefficients are multiples of weapon damage and go through the existing damage formula unchanged. "Per cast" is the
upper bound against one target, before ranks, upgrades and stats: coefficient × pulses × (1 + burn + bleed +
poison). Pulses are strikes, beam waves, zone ticks, projectiles or scattered circles. A basic shows damage per
second of cast time; the others show their resource cost or cooldown in seconds.

#### Warden (6 new)

The numbers when they were added. Gash became Strike's first fork (#260) and went with the branches (#403), which changed all
five others: `content/skills.json` has today's ([class-branches.md](class-branches.md#the-warden-as-built)).

| Skill | Slot | Behaviour, element | Coef × pulses | DoT | Per cast | Price |
|---|---|---|---|---|---|---|
| Cinder Stroke (`cinderstroke`) | basic | melee, fire | 0.85 × 1 | 0.35 | 1.15 | 0.46 s cast, +11, 2.49/s |
| Reaping (`reaping`) | core | melee, physical | 1.3 × 1 | 0.8 | 2.34 | cost 28 |
| Pyre Line (`pyreline`) | core | beam, fire | 0.55 × 3 | 0.5 | 2.48 | cost 30 |
| Shield Wall (`shieldwall`) | defensive | barrier, physical | 0.9 × 1 | — | 0.90 | cd 20 s |
| Gather the Line (`hauling`) | mastery | zone, physical | 0.35 × 4 | — | 1.40 | cost 35 |

#### Emberwright (6 new)

Rime Lance is now Ice Lance's first fork (#261, [classes.md §4](classes.md#4-emberwright--hỏa-sư)); the table keeps
the other five. Call the Storm's numbers are today's in `content/skills.json`.

| Skill | Slot | Behaviour, element | Coef × pulses | DoT | Per cast | Price |
|---|---|---|---|---|---|---|
| Cinderling (`cinderling`) | basic | projectile, fire | 0.95 × 1 | 0.25 | 1.19 | 0.6 s cast, +10, 1.98/s |
| Flame Wreath (`flamewreath`) | defensive | nova, fire | 0.7 × 1 | 0.6 | 1.12 | cd 16 s |
| Ember Step (`emberstep`) | mobility | leap, fire | 0.8 × 1 | — | 0.80 | cd 9 s |
| Call the Storm (`stormcall`) | ultimate | blast, storm | 2.2 × 8 | — | 17.60 | cd 55 s |
| Static Margin (`stormring`) | mastery | zone, storm | 0.35 × 12 | — | 4.20 | cost 40 |

#### Strider (6 new)

The numbers when they were added. The branches (#403) changed all of them: `content/skills.json` has today's
([class-branches.md](class-branches.md#the-strider-as-built)).

| Skill | Slot | Behaviour, element | Coef × pulses | DoT | Per cast | Price |
|---|---|---|---|---|---|---|
| Thorn Shot (`thornshot`) | basic | projectile, poison | 0.75 × 1 | 0.35 | 1.01 | 0.58 s cast, +10, 1.75/s |
| Venom Burst (`venomburst`) | core | blast, poison | 1.3 × 1 | 0.8 | 2.34 | cost 28 |
| Shadow Fang (`shadowfang`) | core | melee, shadow | 0.9 × 3 | — | 2.70 | cost 22 |
| Hook and Line (`grapple`) | mobility | leap, physical | 1 × 1 | — | 1.00 | cd 11 s |
| Caltrops (`caltrops`) | defensive | zone, physical | 0.15 × 10 | — | 1.50 | cd 12 s |
| Nightfall (`nightfall`) | ultimate | nova, shadow | 2.8 × 1 | — | 2.80 | cd 50 s |

#### Cyborg (6 new)

| Skill | Slot | Behaviour, element | Coef × pulses | DoT | Per cast | Price |
|---|---|---|---|---|---|---|
| Backprop (`backprop`) | basic | projectile, fire | 3 × 1 | 0.5 | 4.50 | 0.3 s cast, +30, 15.00/s |
| Quantize (`quantize`) | core | nova, frost | 5 × 1 | — | 5.00 | cost 35 |
| Fine-Tune (`finetune`) | defensive | heal, poison | — | — | — | cd 8 s |
| Checkpoint (`rollout`) | mobility | dash, physical | 5 × 1 | — | 5.00 | cd 3 s |
| Regularize (`regularize`) | mastery | mark, shadow | — | — | — | cd 8 s |
| State of the Art (`benchmark`) | ultimate | zone, fire | 3 × 24 | 0.5 | 108.00 | cd 40 s |

#### Glossator (18 new)

The numbers when they were added. The branches (#403) changed most of them: `content/skills.json` has today's
([class-branches.md](class-branches.md#the-glossator-as-built)).

| Skill | Slot | Behaviour, element | Coef × pulses | DoT | Per cast | Price |
|---|---|---|---|---|---|---|
| Flick of the Nib (`inkflick`) | basic | projectile, shadow | 0.98 × 1 | — | 0.98 | 0.58 s cast, +10, 1.69/s |
| Two Strokes (`nibstroke`) | basic | melee, physical | 0.55 × 2 | — | 1.10 | 0.45 s cast, +12, 2.44/s |
| Rubric (`rubric`) | basic | projectile, fire | 0.92 × 1 | 0.3 | 1.20 | 0.62 s cast, +10, 1.93/s |
| Strikethrough (`strikethrough`) | core | beam, physical | 1.9 × 1 | — | 1.90 | cost 30 |
| Blot (`blot`) | core | blast, shadow | 2.2 × 1 | — | 2.20 | cost 28 |
| Redline (`redline`) | core | chain, fire | 1.7 × 1 | 0.4 | 2.38 | cost 30 |
| Whiteout (`whiteout`) | core | nova, frost | 1.3 × 1 | — | 1.30 | cost 32 |
| Stet (`stet`) | defensive | barrier, physical | — | — | — | cd 16 s |
| Footnote (`footnote`) | defensive | trap, shadow | 1.3 × 1 | — | 1.30 | cd 9 s |
| Correction (`correction`) | defensive | heal, frost | — | — | — | cd 14 s |
| Turn the Page (`turnpage`) | mobility | dash, physical | — | — | — | cd 7 s |
| Transpose (`transpose`) | mobility | swap, physical | — | — | — | cd 10 s |
| Circle It (`circle`) | mastery | mark, shadow | — | — | — | cd 12 s |
| Underline (`underline`) | mastery | buff, fire | — | — | — | cd 18 s |
| Ditto (`ditto`) | mastery | buff, physical | — | — | — | cd 20 s |
| Palimpsest (`palimpsest`) | ultimate | blast, shadow | 2 × 10 | — | 20.00 | cd 55 s |
| The Red Pen (`redpen`) | ultimate | zone, fire | 0.5 × 14 | 0.3 | 9.10 | cd 55 s |
| Blank Page (`blankpage`) | ultimate | nova, frost | 3 × 1 | — | 3.00 | cd 60 s |

#### Against the skills that were there before

Ranges over the three older creatable classes (the Cyborg is overpowered by design and left out). Skills that deal
no damage are left out.

| Slot | Before | New |
|---|---|---|
| basic (damage per second) | 1.53 – 2.60 | 1.69 – 2.53 |
| core (per cast) | 1.25 – 3.22 | 1.30 – 2.70 |
| defensive (per cast) | 0.70 – 1.20 | 0.90 – 1.50 |
| mobility (per cast) | 0.80 – 1.10 | 0.80 – 1.00 |
| mastery (per cast) | 2.40 – 4.50 | 1.40 – 4.20 |
| ultimate (per cast) | 3.20 – 15.60 | 2.80 – 20.00 |

#### Scattered ultimates

The upper bound of a scattered ultimate assumes that every circle lands on one target, which does not happen. This is
the expected weapon damage on one target (body radius 0.5) standing 0, 3 and 5 m from the caster, from 100,000
casts of the scatter rule in `behaviors.rs`:

| Ultimate | Upper bound | 0 m | 3 m | 5 m | Cooldown |
|---|---|---|---|---|---|
| Avalanche (older, for reference) | 15.60 | 5.98 | 4.77 | 2.58 | 50 s |
| Call the Storm | 17.60 | 1.80 | 3.27 | 2.29 | 55 s |
| Palimpsest | 20.00 | 1.53 | 3.39 | 2.90 | 55 s |

Reading the numbers:

- **Basics.** The ones with damage over time take longer to cast, so that damage per second stays inside the old
  range. Burn and bleed refresh and do not stack, so chaining one basic on one target deals less than the table says.
  Poison stacks to 5.
- **Defensive.** Caltrops (1.50) is above Snare Trap (1.20) per cast and about equal per second of cooldown (0.125
  and 0.12), and needs the target to stay in the patch. Footnote (1.30, 9 s, Vulnerable) and Flame Wreath (1.12,
  16 s, with a barrier and a knock-back) trade damage or cooldown against it.
- **Mastery.** Gather the Line (1.40) is below the old range because it is a pull. Static Margin (4.20) walks with the
  caster over 5 s, so its target has to stay close.
- **Ultimates.** Nightfall (2.80) is below the old range: it stuns, leaves foes Vulnerable and makes the Strider
  untouchable and quick. The two upper bounds above Avalanche are not outliers, as the next table shows.
- **Cyborg.** Not balanced against the others.

### Passives, key passives, boards and gear

| Class | New passives (3 ranks each) | New key passives |
|---|---|---|
| Warden | Ember Oath (+8% Fire damage per rank); Open Veins, now Slow Embers (+8% damage over time per rank); Shield Arm (+3% block chance per rank) | Cinder Oath: Your melee hits have a 30% chance to set foes Burning for 40% of the blow. |
| Emberwright | Live Wire (+3% critical chance per rank); Ashfall (+8% damage over time per rank); Rime Reader (+10% damage to Chilled foes per rank) | Living Storm: Storm damage is 20% higher (×), and you have +8% critical chance. |
| Strider | Umbral (+10% Shadow damage per rank); Snarecraft (+8% area damage per rank) | Night Walker, now Weak Spot (#403): only a blow on an Opening crits, and crit chance becomes crit damage. |
| Cyborg | Ensemble (+25% Mastery skill damage per rank) | — |
| Glossator | Steady Quill (+4% attack speed per rank); Dark Wash (+8% Shadow damage per rank); Red Ink (+8% Fire damage per rank); Hard Nib (+8% Physical damage per rank); Chalkcraft (+8% Frost damage per rank); Blotting Paper (Barriers are 15% stronger per rank); Wide Border (+4% to all resistances per rank); Light Pages (+4% move speed per rank); Close Reading (+10% damage to Marked foes per rank); Deep Inkwell (+10 maximum Wet Ink per rank); The Last Word (+5% damage per rank) | Scholiast: You deal 25% more damage (×) to Marked foes. Overwrite: Core skills have a 20% chance to cost nothing and empower your next one. Pentimento: Fallen foes show through again, bursting for 50% weapon damage. |

A mastery board with a `class` is open to that class only. The server refuses a point on another class's board, a
load drops such ranks, and the client hides those boards. Each new board has six small nodes of
15 ranks and two rare nodes behind 30 and 60 points on the board.

| Board | Class | Nodes (small, then rare with its gate) |
|---|---|---|
| The Oathbook (`oathbook`) | Warden | Blood Price ×15, Hearth Coals ×15, Honed Edge ×15, Raised Guard ×15, Briar Mail ×15, Vow of Oak ×15; rare: The Unbroken Vow (needs 30), The Red Oath (needs 60) |
| The Burnt Margin (`burnt_margin`) | Emberwright | Kindling Note ×15, Rime Note ×15, Storm Note ×15, Scorch Mark ×15, Frost Flower ×15, Pane of Glass ×15; rare: The Third Element (needs 30), Ashen Proof (needs 60) |
| The Trailbook (`trailbook`) | Strider | Nettle Sap ×15, Dusk Sketch ×15, True Fletching ×15, Far Mark ×15, Side Step ×15, Circled Quarry ×15; rare: The Long Road (needs 30), Night Trail (needs 60) |
| The Colophon (`colophon`) | Glossator | Depth of Ink ×15, Red Lines ×15, Clean Cuts ×15, White Space ×15, Circled Twice ×15, Held Margin ×15; rare: Printer’s Mark (needs 30), The Final Proof (needs 60) |

- Items: the `quill` (one hand, 10–15 damage, speed 1.2, +6% damage over time) and the `inkwell` (+10% resource
  regeneration, +6% Shadow damage), in vendor stocks and affix pools.
- Aspects for the Glossator: Second Pass (more Strikethrough strikes), Spilling (more blots), Long Correction (more
  Redline leaps) and Indelible (stronger damage over time). Unique quill: the Proofreader (stronger Circle It).
- Statuses: `underlined` (more damage while it lasts) and `ditto` (the next Core skill deals 50% more and uses up the
  buff, two stacks).

### Looks

Creation offers a tunic colour, a hair colour, a hair style, a face and a cloak. `content/looks.json` has 50 rows.

| Kind        | Choices                                                                                                |
| ----------- | ------------------------------------------------------------------------------------------------------ |
| Tunic       | 14 colours                                                                                             |
| Hair colour | 13                                                                                                     |
| Hair style  | Classic, Short Crop, Long, Top Knot, Braids, Curls, Shaved, Bob                                        |
| Face        | Cheerful, Determined, Squint, Big Grin, Worried, Wonder                                                |
| Cloak       | none, Red Capelet, Ink Capelet, Long Slate, Long Moss, Ragged Ochre, Ragged Plum                       |
| House cloak | Sepia, Graphite, Chalk: not picked. A member of a house wears its cloak instead of the one they chose. |

- A look is one 32-bit word (`items::pack_look`): tunic (8 bits), hair colour (8), cloak (8, row + 1, 0 is none),
  face shape (3) and hair-style shape (3). So `looks.json` holds at most 255 rows. The new fields default to the old
  look, so saved characters and older requests still load.
- On the wire an avatar's `EntityInfo.look` keeps tunic and hair in its low half; the high half is the gear digest
  (see [Worn on the figure](#worn-on-the-figure)). The cloak travels in `rank` and the face and hair style in
  `affix_mask`, two fields an avatar did not use, so the layout of `EntityInfo` does not change.
- In the figure shader, face, hair style, cloak, rarity class and outfit row share the one spare instance float
  (20 bits, exact).
- The Emberwright's and the Strider's hoods cover most of the hair. The hoods are part of how those classes read, so
  they stay. Hair styles show clearly on the Warden, the Glossator and the Cyborg (which draws like the Warden). A
  worn helm replaces a hood, and the Glossator's cap. Worn head gear also hides the top knot, and the Glossator's cap
  hides the tuft of the classic style, which would otherwise show through.
- All of it is drawn by the figure shader (`pencil/vendor/gfx/archetypes/humanoid.js`). There are no models or
  images.
- The Glossator's quill and inkwell are two item forms of their own (`pinion`, `inkwell`), so they match no other
  base's outline. Worn gear replaces the quill the class kit holds; the satchel stays.

### Creation screen

The screen is built from the class list: six class cards in a grid of three columns (two under 640 px). A class an account may not create yet shows as locked. The card scrolls when it is taller than the
window.

### The ten people

Each has a figure of their own (`NAMED_NPC_LOOKS` in `pencil/pencil-looks.ts`), lines in
`content/dialogue/<id>.json` and a spot in `content/areas/variety.json`.

| Person            | Zone            | Role                                                   |
| ----------------- | --------------- | ------------------------------------------------------ |
| Isolde Vellum     | Hearthmere      | reads old lines showing through; gives Unread Margins  |
| Ottilie Gesso     | Hearthmere      | primes new patches of sky                              |
| Fenwick Burnisher | Hearthmere      | binds loose pages before they tell different stories   |
| Pim the Smudge    | Hearthmere      | a smudged child who sleeps on new drawings             |
| Hobb Wick         | Larkmeadow: The Lea      | sells candles dim enough not to bleach the lines       |
| Sister Orla Umber | Larkmeadow: The Lea      | lists the barrow dead; gives Names on the Barrows      |
| Juniper Sail      | Larkmeadow: Kitefield       | flies kites to question the sky; gives A Long String   |
| Maud Wash         | Reedmarsh: The Shallows    | keeps a ferry on water that is only half drawn         |
| Eskil Deckle      | Hoarwood: Rimeholt    | burns charcoal where some trees were never coloured in |
| Perpetua Stipple  | Petalwood Verge | paints petals one dot at a time                        |

The three side quests are walks that end in talk: Unread Margins (level 6, the ghost footprint and doorframes, 30
gold), Names on the Barrows (level 11, the barrows and the walkers' cairn, 90 gold) and A Long String (level 12, the
gilded field, 100 gold). Each also gives 10% of a level's experience.

### Icons and skill effects

- Each new skill has its own icon, drawn as pencil strokes in `apps/web/src/features/mmo/skill-icons.ts` on the
  vendored icon frame.
- Each has a recipe in `packages/renderer-three/src/pencil/skill-vfx.ts` (`SKILL_FX`), spawned through the pooled
  `PencilFx`. A skill without a recipe gets one for its behaviour. The new glyph shapes (blots, strokes, rings,
  asterisks) are in `pencil/pencil-glyphs.ts`. The zone client plays them on the skill-cast event.

### Not in this work

The zone client has no skill-tree screen yet, so a player there cannot choose among these skills in the UI. The sim,
the save format and the server accept all of them.

### Balance

How strong each class is, per level, against one boss and against a pack: [balance.md](balance.md) (the DPS sim
test `class_dps`, the gate for every skill, aspect and monster-hp change).
