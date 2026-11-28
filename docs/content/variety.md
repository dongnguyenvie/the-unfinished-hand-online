# Content variety

Design notes for the work that adds more heroes, skills, looks and people. Each worker owns one section.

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

The `tamer` class and its companions belong to another worker and are not built here.

### Shared limits this work changes

- `MasteryBoardDef` gains an optional `class`: a board with it belongs to that class only. A second class board
  should use the same field.
- `MAX_MASTERY_NODES` (now 64, with 32 used) goes up to 128.
- The class creation screen is built from the class list, so that it holds six classes.

What this section added: 42 skills (6 each for the Warden, Emberwright, Strider and Cyborg, 18 for the new
Glossator), 20 passives, 6 key passives, 4 class mastery boards with 32 nodes, 4 aspects, 1 unique, 2 statuses, 35
looks, 10 named people and 3 side quests. Everything is data in `content/` on the existing 14 skill behaviours. The sim
gained no new behaviour.

![Classes, creation screen, looks, townsfolk, skill icons and skill effects](classes-sheet.png)

The sheet is eight captures from real Chrome of `PencilView`, the creation screen, the skill icons and the skill
effects: the class line-up, the creation screen, faces and hair styles, cloaks from behind, the ten people, the new
icons and two shots of skill effects.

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
| Warden      | Red Ledger (bleed)    | Gash, Reaping; Open Veins; The Red Oath                                       |
| Warden      | Cinder Oath (fire)    | Cinder Stroke, Pyre Line; Ember Oath; key passive Cinder Oath                 |
| Warden      | Wall (tank, control)  | Shield Wall, Gather the Line; Shield Arm; The Unbroken Vow                    |
| Emberwright | Fire                  | Cinderling, Flame Wreath, Ember Step; Ashfall; Scorch Mark                    |
| Emberwright | Frost                 | Rime Lance with the older frost skills; Rime Reader; Rime Note, Frost Flower  |
| Emberwright | Storm                 | Call the Storm, Static Margin; Live Wire; key passive Living Storm            |
| Strider     | Longshot              | the older bow skills; True Fletching, Far Mark                                |
| Strider     | Venom and traps       | Thorn Shot, Venom Burst, Caltrops; Snarecraft; Nettle Sap                     |
| Strider     | Knife and shadow      | Shadow Fang, Nightfall; Umbral; key passive Night Walker                      |
| Glossator   | Blot and shadow       | Flick of the Nib, Blot, Footnote, Circle It, Palimpsest; Dark Wash, Scholiast |
| Glossator   | The Red Pen (fire)    | Rubric, Redline, Underline, The Red Pen; Red Ink; aspect Long Correction      |
| Glossator   | Strikethrough duelist | Two Strokes, Strikethrough, Ditto, Stet; Hard Nib; Overwrite, Second Pass     |
| Glossator   | Whiteout (control)    | Whiteout, Correction, Blank Page; Chalkcraft; White Space                     |

The Cyborg stays overpowered on purpose and is not creatable by a new account. Its six skills give it a beam,
swarm, collapse or brawler loadout.

### Skill numbers

Coefficients are multiples of weapon damage and go through the existing damage formula unchanged. "Per cast" is the
upper bound against one target, before ranks, upgrades and stats: coefficient × pulses × (1 + burn + bleed +
poison). Pulses are strikes, beam waves, zone ticks, projectiles or scattered circles. A basic shows damage per
second of cast time; the others show their resource cost or cooldown in seconds.

#### Warden (6 new)

| Skill | Slot | Behaviour, element | Coef × pulses | DoT | Per cast | Price |
|---|---|---|---|---|---|---|
| Gash (`gash`) | basic | melee, physical | 0.9 × 1 | 0.35 | 1.22 | 0.48 s cast, +11, 2.53/s |
| Cinder Stroke (`cinderstroke`) | basic | melee, fire | 0.85 × 1 | 0.35 | 1.15 | 0.46 s cast, +11, 2.49/s |
| Reaping (`reaping`) | core | melee, physical | 1.3 × 1 | 0.8 | 2.34 | cost 28 |
| Pyre Line (`pyreline`) | core | beam, fire | 0.55 × 3 | 0.5 | 2.48 | cost 30 |
| Shield Wall (`shieldwall`) | defensive | barrier, physical | 0.9 × 1 | — | 0.90 | cd 20 s |
| Gather the Line (`hauling`) | mastery | zone, physical | 0.35 × 4 | — | 1.40 | cost 35 |

#### Emberwright (6 new)

| Skill | Slot | Behaviour, element | Coef × pulses | DoT | Per cast | Price |
|---|---|---|---|---|---|---|
| Cinderling (`cinderling`) | basic | projectile, fire | 0.95 × 1 | 0.25 | 1.19 | 0.6 s cast, +10, 1.98/s |
| Flame Wreath (`flamewreath`) | defensive | nova, fire | 0.7 × 1 | 0.6 | 1.12 | cd 16 s |
| Ember Step (`emberstep`) | mobility | leap, fire | 0.8 × 1 | — | 0.80 | cd 9 s |
| Call the Storm (`stormcall`) | ultimate | blast, storm | 2.2 × 8 | — | 17.60 | cd 55 s |
| Static Margin (`stormring`) | mastery | zone, storm | 0.35 × 12 | — | 4.20 | cost 40 |
| Rime Lance (`glaciate`) | core | beam, frost | 0.5 × 4 | — | 2.00 | cost 30 |

#### Strider (6 new)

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
| Skip to the Margin (`margin_leap`) | mobility | leap, shadow | 0.9 × 1 | — | 0.90 | cd 10 s |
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
| Warden | Ember Oath (+8% Fire damage per rank); Open Veins (+8% damage over time per rank); Shield Arm (+3% block chance per rank) | Cinder Oath: Your melee hits have a 30% chance to set foes Burning for 40% of the blow. |
| Emberwright | Live Wire (+3% critical chance per rank); Ashfall (+8% damage over time per rank); Rime Reader (+10% damage to Chilled foes per rank) | Living Storm: Storm damage is 20% higher (×), and you have +8% critical chance. |
| Strider | Umbral (+10% Shadow damage per rank); Snarecraft (+8% area damage per rank) | Night Walker: Shadow damage is 20% higher (×). Evading grants Ambush. |
| Cyborg | Ensemble (+25% Mastery skill damage per rank) | — |
| Glossator | Steady Quill (+4% attack speed per rank); Dark Wash (+8% Shadow damage per rank); Red Ink (+8% Fire damage per rank); Hard Nib (+8% Physical damage per rank); Chalkcraft (+8% Frost damage per rank); Blotting Paper (Barriers are 15% stronger per rank); Wide Border (+4% to all resistances per rank); Light Pages (+4% move speed per rank); Close Reading (+10% damage to Marked foes per rank); Deep Inkwell (+10 maximum Wet Ink per rank); The Last Word (+5% damage per rank) | Scholiast: You deal 25% more damage (×) to Marked foes. Overwrite: Core skills have a 20% chance to cost nothing and empower your next one. Pentimento: Fallen foes show through again, bursting for 50% weapon damage. |

A mastery board with a `class` is open to that class only. The server refuses a point on another class's board, a
loaded save with such a point is invalid, and the client hides those boards. Each new board has six small nodes of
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

- A look is one 32-bit word (`items::pack_look`): tunic, hair colour, cloak, face shape and hair-style shape. The
  new fields default to the old look, so saved characters and older requests still load.
- The Emberwright's and the Strider's hoods cover most of the hair. The hoods are part of how those classes read, so
  they stay. Hair styles show clearly on the Warden, the Glossator and the Cyborg (which draws like the Warden).
- All of it is drawn by the figure shader (`pencil/vendor/humanoid.js`). There are no models or images.

### Creation screen

The screen is built from the class list: five class cards now, in a grid of three columns (two under 640 px), with
room for a sixth. A class an account may not create yet shows as locked. The card scrolls when it is taller than the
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
