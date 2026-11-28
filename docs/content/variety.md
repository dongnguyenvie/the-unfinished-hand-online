# Content variety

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
| The Redline            | Warden      | 52   | Sanguine March                | Overdrawn Colossus   |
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
  digest of it, so a client sees the change in the frame (the render contract stays v2).
- The client sets one outfit row per avatar (seven mesh ids), only when it changes. A frame allocates nothing: the
  figure carries the row number and the pass copies its instance floats into arrays that only grow.
- The humanoid shader only puts away the class kit (and the hood under a helm); it draws no gear itself.
- The first version raymarched gear inside the humanoid: 40 geared players cost 4.7 times the frame. The numbers are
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
  content really sets: `first_term` for levels 10–44, `overdrawn` for 45–69, `margin` from 70.
  No content sets `chapter_2`, so nothing can wait on `low_tide`.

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
| Stats                       | `petDamage`, `petLife`, `petSlots`, `petHaste`, `petSolo` (appended, `STAT_COUNT` 75) |
| Skill tag, behaviours       | `minion`; `summon`, `command`, `rally`                                              |
| Wire                        | `ZKind::Pet` 6, ids 2240..2624, `Kind::ZonePet` 12 (render contract 3), owner `PETS`, `Action::Pet`, events 42..=46 |
| Looks                       | `tunic_fern`, `hair_bramble` (creatable by every class)                             |

### Lore

The Pentimento keeps what was drawn over. A tamer is someone who learned to coax the doodles in its margins back out:
a hound made of one heavy blot, a finch of three quick strokes, a cross-hatched beetle, a moth rubbed out of a
thumbprint. Their own hand is weak (a short rawhide lash); their Rapport with what they draw does the fighting.

### The companions (`content/pets.json`)

Numbers at tamer level 1 / 30 / 60, before stats, bonds and the owner's primary attribute (`life = base + per_level ·
(level − 1)`, same for damage and armor; dps = damage / (attack time + cooldown)).

| Companion     | Attack | Life (1 / 30 / 60) | Damage   | Dps        | Armor    | Taunt | Back after | Cap |
| ------------- | ------ | ------------------ | -------- | ---------- | -------- | ----- | ---------- | --- |
| Blot Mastiff  | melee  | 120 / 758 / 1418   | 8 / 46 / 85 | 4.7 / 26.9 / 49.8 | 10 / 74 / 140 | 2.5 | 12 s | 1 |
| Quill Finch   | ranged (7) | 34 / 208 / 388 | 4 / 26 / 48 | 2.7 / 17.2 / 32.2 | 2 / 16 / 32 | 0.4 | 6 s | 3 |
| Hatch Beetle  | melee, poison | 90 / 554 / 1034 | 5 / 31 / 58 | 2.4 / 14.8 / 27.7 | 16 / 103 / 193 | 1.6 | 10 s | 2 |
| Smudge Moth   | mend (6) | 40 / 243 / 453   | 3 / 18 / 33 | 1.2 / 7.3 / 13.5 | 3 / 20 / 38 | 0.3 | 9 s | 1 |

What scales them (`pets::numbers`):

- **Level**: the owner's level, through the per-level columns.
- **Attributes**: damage × the owner's `main_mult` (1 + 1% per point of the primary attribute, Vigor for the
  Tamer); life × (1 + 0.4% per Vigor point).
- **Stats**: `petDamage`, `petLife`, `petHaste` (add and more); `petSolo` multiplies damage and life while exactly
  one companion is out; `petSlots` opens the 2nd and 3rd roster entries.
- **Bond (pet levels)**: each kind levels by the kills it is out for (`2 + monster level / 4` bond xp per kill, `40 ·
  level²` to pass a level), up to bond 20, +3% damage and life per bond level. Bonds are saved per kind.
- **Boosts**: Sic (attack speed), Bold Strokes, Crowded Margin and The Great Sketch (damage and speed), timed.

A `mend` companion heals the most hurt of its owner and its kin in reach (below 90%) for `2.2 × damage × healing`
instead of attacking.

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
Loyal Ink (life), Shared Breath (Rapport regen), Wild Margins (move speed), **Full Page** (+1 companion), **One True
Beast** (lone companion bonus), Menagerie (companion and own damage).

### Three builds

| Build | Keys | Bestiary (mastery) | How it plays |
| ----- | ---- | ------------------ | ------------ |
| One big pet | **Great Beast** (+60% lone companion damage and life, 30% more companion life) + One True Beast | Heavy Inks, Big Bones, **Titan Sketch** | one Blot Mastiff that holds every fight; The Great Sketch |
| Swarm | **Pack Leader** (+1 companion, 10% more speed) + Full Page | Flock Feed, Swarm Nibs, **Crowded Page** (+1) | three finches (or two beetles and a moth); Crowded Margin |
| Hybrid | **Bonded Hand** (25% more own damage, +15% companion damage, life on hit) | Sure Hand, Kin Lines, **Bond of Ink** | hound plus lash; Sic and Bold Strokes |

Slots: 1 + Full Page + Pack Leader + Crowded Page, at most 3. A summon on a full roster replaces the oldest companion
of another kind; a kind at its cap re-sketches its weakest.

### PvP

- A companion attacks a player only while `pvp::can_damage(owner, player)` holds: PK modes, the level-20 floor, safe
  areas, dungeons, duels, wars and arenas all apply unchanged, and only after the two traded blows (8 s memory).
- Its hits go through `pvp::pet_hit_avatar`: the owner takes the aggressor flag and the kill, a duel stops at 1 life.
- Players hurt an enemy companion only when they may hurt its owner (area skills and melee swings).
- Companion damage on players is scaled by `pets::PVP_SCALE` = **0.4**.

Measured (`tests/pets.rs` `a_starter_tamer_does_not_out_duel_a_starter_warden`, debug build, Apple M4): a
tamer with its hound and lash against a warden with strike, both with starter gear, walking at each other and
swinging; 4 seeds per level, the duel ends at 1 life.

| Level | Tamer wins | Ticks to end (20 Hz) | Damage dealt, tamer / warden |
| ----- | ---------- | -------------------- | ---------------------------- |
| 20 | 0 / 4 | 203–219 | 431–514 / 733–737 |
| 30 | 0 / 4 | 251–271 | 630–722 / 1043–1049 |
| 40 | 3 / 4 | 279–311 | 930–933 / 1249–1365 |

At `PVP_SCALE` 0.45 the tamer won 7 of 12, at 0.35 2 of 12. The tamer's bigger life pool (Vigor primary: 692 life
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
