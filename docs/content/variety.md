# Content variety

Design notes for the work that adds more heroes, skills, looks and people. Each worker owns one section.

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
| Content table               | `pets` (`PetDef`, `Kind::Pet`), `CONTENT_FORMAT_VERSION` 14                         |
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

### Known gaps

- Monster missiles, clouds and specials (leaps, charges) do not hit companions; only the basic attack does.
- Player missiles pass through enemy companions (areas and melee swings hit them).
- Pet gear is not built: bond levels are the upgrade path.
