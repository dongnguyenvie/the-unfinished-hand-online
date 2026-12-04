# Skill Effects Design

Issue #209, step 2 of 3. This is the build design for the story in [skill-effects-story.md](skill-effects-story.md):
the stroke primitives, one recipe per skill and per fork, impact feedback, the class resources drawn in the world, the
budget and the build plan for step 3. It changes no code. Class kits and forks follow [classes.md](classes.md).
Bosses and their wind-ups follow [bosses.md](bosses.md).

Code this builds on, as it is on `main`:

- `packages/renderer-three/src/pencil/pencil-fx.ts` is the `PencilFx` pool. It holds 900 quads and 32 lights.
  - `spawn()` hands out particles. `put()` and `upright()` add held quads for one frame. Held quads share the same
    900 slots.
  - The THIN types (`mote`, `leaf`, `spark`, `puff`, `bit`, `streak`) are thinned by the Graphics `fx` density:
    High 1, Medium 0.7, Low 0.45, and half of that beyond 30 m. Every other type is always drawn.
- `vendor/gfx/passes/fx.js` is the effect pass. `registerFx(id, glsl, page)` adds a `fx_<id>` case to the switch of the
  programs that hold `page` (**§6.5: where a new shape goes**).
  - The programs are asked for together after the first frame and compile in the background; an effect is left out
    until its program is linked.
  - A shape registered on import is therefore part of them. No program is made at first use.
- `packages/renderer-three/src/pencil/skill-vfx.ts` holds `castSkillFx`, `SKILL_FX` (recipes by content id) and
  `BEHAVIOR` (defaults per behaviour).
  - A recipe is a list of stamps plus one scatter, all spawned at cast time.
  - `ELEMENT_FX` gives the colour per element.
- `apps/web/src/features/mmo/mmo-zone.ts` (`onZoneEvents`) draws the zone events:
  - SkillCast calls `castSkillFx`.
  - Damage calls `fx.hit` (gold, or red when hurt) and `plates.float`.
  - Blast draws a ring. Chain draws a sparkle.
  - **Telegraph events are not drawn at all.** Only `zone-audio.ts` plays a sound for them, although bosses.md
    describes hatched rings. This design fixes that (§4.5).
- `vendor/gfx/camera.js` has `shake`, which decays by 2.5 a second and is skipped when `still`. Nothing sets it yet.
  There is no hit-stop.

## 1. Brainstorm notes

**Where the story is strong**

- **One medium per class.** Chalk, crayon, graphite, charcoal, ink and cyan pen tell six heroes apart at a glance,
  even in a crowd. This is the main rule of this design: the class medium sets the stroke shape and the base colour.
  The element only tints the accent.
- **Wind-up, release, aftermath.** The three beats match how the sim already casts: the SkillCast event at the start
  of the wind-up, then `fire()` at `hit_at`. They also give every skill a readable "it starts here" mark.
- **Marks that stay on the page.** Scuffs, scorch, puddles and Words are cheap ground decals, and they say what the
  skill left behind (a slow, a burn, a trap) without a number.
- **The telegraph text in §8 of the story is right as written.** A thick ink border, hatching that tightens toward
  the rim, and a strong outer line on cream paper all read well on a phone.

**Where it is too costly or hard to read on a phone**

- **Sustained effects.** "Continuous spinning ribbons", "a relentless walking storm", "waves pulse across the whole
  ring" and the drone tether lines would each need a new quad every frame, for seconds. The fix:
  - A sustained effect becomes a **held mark** that follows the caster (one or two quads), plus a pulse of a few
    strokes at each damage tick. The sim already sends a Damage event per tick, so the pulses keep time for free.
- **Status marks over every foe.** "A '!' pops above every Taunted foe", crosshairs, stun stars and brackets are not
  in the snapshot. The entity flags are a full `u16`, so there is no room for them. The fix:
  - Draw them as **on-hit stamps**: after a cast, the Damage events of that caster in the next 450 ms put the
    stamp on each monster struck.
  - It shows for a fixed time (§3), not for the true length of the status.
  - The HUD target frame stays the place for exact status times.
  - [classes.md](classes.md) §11 PR 8 adds taunt and trail events. Once they exist, the "!" mark uses the taunt
    event per foe in place of the on-hit stamp.
- **Wholesale paper changes.** "The paper browns and curls", "old under-writing bleeds through" and "the grid paper
  glows" would mean a screen-space pass or tinting the ground. Instead:
  - They become one large, low-alpha ground decal around the hero, at most 4 m across.
- **Three or more parallel effects per cast.** The Cyborg's continuous beam plus scan ticks plus rails, or Read Aloud
  detonating every Word, add up fast. The rule:
  - Every recipe has a stroke budget (§6). A detonation re-uses the Word's own quad, which brightens and then
    bursts, rather than spawning a second shape over it.
- **Colour alone.** Several marks would be told apart only by hue: the three Glossator inks, frost against storm
  blue, poison green against the heal green. On a small screen and for colour-blind players that is not enough. So:
  - Each element also has its **own shape** for its spark (§4.1).
  - Each Glossator Word letter is in a different hand: a bold loop for Night, a sharp caret for Fire, a square block
    for Iron (§2, `word`).
- **Many players casting at once.** In a town square or a world boss fight, 20 heroes casting is 20 full recipes.
  - Other heroes' wind-ups are skipped at Low, and their scatters thin with density.
  - Effects of other heroes beyond 30 m keep only the release stamp (§6.3).

**What changes, and why**

| Story                                                          | Change                                                                                         | Why                                         |
| -------------------------------------------------------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------- |
| Whirl, Firestorm, Hundred Arrows, State of the Art: continuous | A held `vortex`/`zone` mark that follows the caster, plus a tick pulse per Damage event         | No quad spawned per frame; synced with sim  |
| Taunt "!", stun stars, crosshair, outlier tags on many foes    | An on-hit stamp per struck monster, fixed life                                                  | Not in the snapshot; no wire change         |
| Emberwright paper browning and curling                         | A `scorch` decal under the hero sized by Heat (§5)                                              | No screen pass                              |
| Palimpsest under-writing; Cyborg grid glow                     | One `word`/`grid` ground decal at low alpha, at most 4 m                                        | One quad                                    |
| Drone tether lines; attention beam scan ticks                  | Left out. The drone's own hits and the beam lane carry it                                      | Lines to moving targets need a quad a frame |
| Read Aloud detonating every Word                               | Each Word's held quad flares and bursts in place, plus 3 sparks; no second shape per Word      | Budget                                      |
| Blueprint "pixel-grid snaps over the floor" (Quantize)         | A `grid` decal of the skill radius that fades in 400 ms                                         | One quad, no per-tile shapes                |
| Glossator Words told apart by ink colour only                  | A different letter hand per ink, plus the colour                                               | Phone, colour-blind                         |
| Elite kill "time catches"                                      | A 60 ms visual hit-stop, only for the killer, behind a setting (§4.3)                          | Comfort; a setting to turn it off           |
| Boss telegraph                                                 | Unchanged, but now actually drawn (§4.5)                                                       | It was never drawn                          |

The pencil and book look stays. Every new shape is drawn with the vendored `pen`, `hatch` and `wobbly` helpers and
boils at the 12-step `life` rate, like the existing marks. Nothing glows without an ink outline. Lights stay rare: one
per impact that already has one today, plus crits and kills.

## 2. Stroke vocabulary

The primitives below are the only shapes a recipe uses. Most map to a shape the pool already has. Nine are new shape
cases. They all go in a new `packages/renderer-three/src/pencil/skill-glyphs.ts`, imported by `pencil-glyphs.ts`.
Because they register on import, they are compiled into the effect programs (§6.5) that are asked for after the first
frame. **Nothing compiles at first use.**

The cost of nine more cases is a longer first compile of that program. Their source is 8.4 KB, and the fragment
shader grew from 31.8 to 40.6 KB (+28 %). With a cold shader cache on a Mac mini M4 (ANGLE Metal) its background
compile grew from 171 to 212 ms (+24 %) and blocked the main thread for no measurable time
([performance](../performance.md#skill-effect-shapes-issue-209-pr-a-2026-12-01)). The first draft of this design
said that past 15 %, `dashring` and `dots` would fold into one case. That cannot meet the limit: the two are 0.9 KB
together, so folding them saves a few hundred bytes, and without either the shader would still be about 25 % larger
than before. They are not folded. The Windows (D3D11) compile of the new shader is **not measured yet**; it is the
slow one, and it is measured before the recipe PRs (C to E) merge. If it is too slow there, the saving has to come
from the larger shapes (`crack` 2.0 KB, `word` 1.3 KB, `warnring` 1.2 KB).

Every new shape must pass `scripts/check-shaders.mjs` (ANGLE Metal on older iOS): `int(gl_VertexID)`, and vector
arguments to `min`, `max` and `clamp` beside a vector.

**Cost classes**

- **S**: 1 always-drawn quad (an area, ring or mark).
- **T**: n THIN quads, multiplied by the density (×0.45 at Low).
- **H**: 1 held quad, `put()` again every frame while shown. It costs a slot every frame and no particle.
- **L**: also takes one of the 32 lights.

**New colours** for `FX_COLORS`. These are constants, so they cost nothing at run time.

| Name     | RGB          | Used for                                             |
| -------- | ------------ | ---------------------------------------------------- |
| `CYAN`   | 86, 200, 222 | Cyborg pen                                           |
| `INDIGO` | 66, 72, 150  | Glossator ink, Night Words                           |
| `OCHRE`  | 196, 142, 72 | Tamer charcoal, Rapport                              |
| `CHAR`   | 64, 52, 46   | scorch, charcoal, burnt paper                        |
| `ASH`    | 150, 146, 140 | grey chalk, ash flakes, Iron Words, graphite shadow |

Existing colours: `GOLD`, `WHITE` (chalk), `DUST`, `SKY` (storm), `LEAFY` (heal), `RED` (crimson, red pen), `FLAME`,
`MUSTARD`, `FROST` (slate blue), `INK` (graphite), `VIOLET`, `POISON`.

**The primitives**

| Primitive    | Maps to                                                                                                   | Parameters                                     | Cost   | Graphics Low                                       |
| ------------ | --------------------------------------------------------------------------------------------------------- | ---------------------------------------------- | ------ | -------------------------------------------------- |
| ground crack | **new `crack`**: ground decal, 3–5 branching fault strokes from the centre, by seed; `aspect` > 1 makes a fault line | size (half, m), aspect, life, colour, rot       | S      | same                                               |
| chalk ring   | `ring` (expanding outline), `shock` (filled shockwave), `ripple` (thin)                                    | size, grow, life, colour                        | S      | same                                               |
| guide ring   | **new `dashring`**: dashed circle drawn on as life runs, for "where it lands" and wind-ups                   | size, life, colour                              | S      | own hero only                                      |
| scribble burst | `burst` (upright star of strokes), `scrawl` (ground scribble), `flames` (crayon fire)                    | size, life, colour, rot                         | S      | same                                               |
| ink splash   | `inkblot` (ground puddle) + n × `mote` droplets                                                             | size, n, colour, gravity                        | S + T  | droplets thinned                                   |
| glyph letter | **new `word`**: handwritten letter on the ground; the hand is picked by `rot` bucket (0 loop, 1 caret, 2 block) | size, rot (hand), life, colour                  | S/H    | same (it is gameplay)                              |
| taunt mark   | **new `bang`**: a bold "!" billboard with a short underline                                                  | size, life, colour, follow                      | S      | same (it is gameplay)                              |
| ruler line   | `laser` (thin, crisp), `beam` (wide), `strike` (thick pencil bar), `underline`                              | width, length, life, colour                     | S      | same                                               |
| aim dots     | **new `dots`**: a dotted line along uv.y on the ground, drawn from the near end                              | width, length, life, colour                     | S/H    | own hero only                                      |
| smear trail  | `lane` (a dash or charge path), `streak` (short motion line)                                                | width, length, life, colour                     | S, T   | `streak` thinned                                   |
| ash flakes   | `bit` (falling flake), `puff` (dust)                                                                         | n, size, rise, gravity, colour                  | T      | thinned                                            |
| paper curl   | `sheet` (a loose leaf turning)                                                                               | size, life, colour                              | S      | skipped for others                                 |
| sigil        | `sigil`, `hex`, `loop`, `caret`, `asterisk`, `snowflake`, `spikes`, `links`                                 | size, life, colour, spin                        | S      | same                                               |
| vortex       | `vortex` (a spinning area), `cloud`, `zone`                                                                   | size, life, colour, spin                        | S/H    | same                                               |
| scorch       | `inkblot` in `CHAR` at alpha 0.5                                                                              | size, alpha                                     | S/H    | same                                               |
| pawprint     | **new `paw`**: a pad and four toe dabs in one quad                                                            | size, rot, colour                               | H      | 3 dabs maximum                                     |
| grid         | **new `grid`**: graph-paper square grid with tick marks, fading at the edge                                  | size, life, colour                              | S      | same                                               |
| warn ring    | **new `warnring`**: telegraph circle (§4.5)                                                                   | size, life (= countdown), colour                | S      | same, never thinned                                |
| warn lane    | **new `warnlane`**: telegraph rectangle (§4.5), `aspect` = length / width                                      | width, aspect, rot, life                        | S      | same, never thinned                                |

The 9 new shapes are `crack`, `dashring`, `word`, `bang`, `dots`, `paw`, `grid`, `warnring` and `warnlane`. Two came later, both the
part of a circle ahead of a monster: `warnfan` (its countdown, never thinned) and `shockfan` (its end). `aspect` carries the angle.
`beast-fx.ts` has the Ink-Drake's `inkdrop` and `inkpool` (§4.8).

Only `word` has a variant: it reads `rot` (already sent per quad, `FX_FLOATS` 16) as the hand, and turns the letter
back upright for the camera's starting yaw. That works because a `word` never spins. `bang` has one form and stays
upright whatever its `rot`.

## 3. Recipes

### 3.1 Recipe shape (PR A)

`SkillFxRecipe` grows from one list of stamps into three phases. It stays a fixed table. Every stamp spawns through
the one shared `FxOpts`, so a cast allocates nothing.

```ts
interface Phase {
  stamps: readonly Stamp[]; // Stamp gains `t` (ms after the phase starts) and `grow`
  scatter?: Scatter;
}
interface SkillFxRecipe {
  wind?: Phase; // at the SkillCast event (t = 0); drawn while the hero winds up
  release: Phase; // at R, the cast's hit delay
  impact?: Phase; // at the aim point, at R + travel
  onHit?: Phase; // on each monster this caster strikes in [R, R + 450 ms]
  shake?: number; // camera shake at release, own hero only (§4.3)
}
```

- **R, the hit delay.** `fire()` runs at `hit_at` on the server, but the client is not told when that is. PR A
  writes it into the SkillCast event's unused `flags`:
  - bits 0–1 carry the fork: 0 none, 1 fork A, 2 fork B;
  - bits 2–7 carry `hit_at` in 10 ms steps, clamped to 630 ms.

  The record layout does not change. `events.rs` already copies `flags` for every kind. Only the meaning of the bits
  changes, documented on `ZoneEventKind::SkillCast`. When the delay is under 120 ms, the wind-up merges into the
  release.
- **Travel.** For projectile, chain and beam skills, impact is at `R + min(450, dist / 28 m/s)`. Every other
  behaviour has impact at `R` plus the cell's `(+ms)`, or 0.
- **The scheduler.** Phases after t = 0 wait in a preallocated ring of 96 pending stamps: phase, stamp index, due
  time and a copy of the cast (recipe number, points). The ring and the on-hit windows are `skill-schedule.ts`, which
  `PencilFx` owns as `casts`; `PencilFx.update` steps it, and a new ground (`PencilView.setGround`) empties it. When
  the ring is full, the oldest pending wind-up goes first, then impact and on-hit stamps, and a release last.
- **Merged wind-up** (delay under 120 ms): the wind-up's stamps come with the release. A stamp that lasts until the
  release (`life: UNTIL_RELEASE`) is left out.
- **The lookup.** The recipe key is `skill` or `skill:a` / `skill:b`. At content load, `skillFxIndex` builds a
  `Uint16Array` of `SKILL_KEYS.length × 3` recipe numbers, falling back from fork to plain to `BEHAVIOR`. A cast does
  one array read and no string work.
- **On-hit stamps.** `castSkillFx` opens a window for the caster: one record per avatar slot, preallocated. A Damage
  event whose actor is that avatar, with `TO_MONSTER` and not `DOT`, inside the window puts the `onHit` stamps on the
  monster struck. At most 8 per cast; after that the window closes. This is how taunt "!" marks, crosshairs and stun
  stars appear on each foe without a wire change. The window opens 100 ms before `R`: the cast and its damage arrive
  in separate messages, which a slow link can bring closer together than the sim sent them. The caster's next cast
  closes it (or replaces it with its own).
- **Pulses** (PR C). A lasting skill (a channel, a zone around or beside the hero, blasts that fall after the on-hit
  window) has a fifth phase, `pulse`: while it lasts, the caster's hits draw its stamps on the monsters struck, at most
  4 monsters every `every` ms (300 by default). With `crit` (PR E, Hawk's Eye) only critical hits take it. It has its own window per avatar slot, because the hero keeps casting
  while the skill runs: only the next cast that has pulses ends it. A hit does not say which skill dealt it, so a basic
  attack landing in that time is marked too. A pulse's `line` points back at the caster, or at the aim (`atAim`).
- **A mark's own times.** On a projectile the on-hit window stays open for the flight too. A blast with a `delay`, and
  the landing of a leap, are timed by the stamp's `t` from the content's seconds (an upgrade or Enhance that changes
  them is not seen by the table). `life` is in seconds in the table; the cells below give ms.
- **Strokes around companions** (PR D). `pack` has its own `wind` and `release`, drawn around each of the caster's
  companions the client sees (at most 3, the first of the roster first; with `solo`, only that one). In them `self` is
  the companion and the aim is the cast's aim, or with `home` the caster. The companions are looked up when the stroke
  comes due (`SkillSchedule.companions`, given by the game: `pet-sightings.ts`).
- **A sprung trap** (PR D). `sprung` stamps wait for the Blast event the sim sends when a trap goes off: a blast of that
  caster within 0.5 m of where the cast laid a trap draws them there and ends the trap's held mark. One trap cast waits
  per avatar slot, for the trap's lifetime.
- **Stamp fields of PR D:** `ahead` and `side` (metres past and across the aim), `rot` (turns an upright mark), `fall`
  (an upright mark comes down that far over its life), `own` (the player's own hero only), and `follow` on an `aim`
  mark, which then stays on the cast's target. `lands` (a recipe field) keeps the on-hit window open until a leap
  longer than the window lands.
- **Falls** (PR E). A Blast names no skill. A recipe's `falls` stamps are drawn at each Blast of the caster's that has
  the skill's element, between `from` and `to` ms after the release (`aim` is the blast). One window per avatar slot;
  the next cast with `falls` takes its place. A blast of the same element from something else in that time is drawn
  too.
- **Stamp fields of PR E:** `others` (only other heroes' casts draw it). A `word`'s `rot` is its hand, on the ground
  too. `sprung.others` arms a trap window for other heroes only: it ends their held Word.
- **Behaviour defaults** are added for the three behaviours that have none:
  - `command`: a `streak` from the hero toward the aim, 3 m long;
  - `summon`: `dashring` 0.8 at the aim, then `puff` ×5 `OCHRE` 150 ms later (a `Scatter` also takes `t`);
  - `rally`: a `ring` from the hero, `OCHRE`, 0.6 m growing 4 m a second.

### 3.2 Notation

Each cell lists primitives, separated by `·`. A token is written `shape@at size/life COLOUR`.

- **Position (`@at`):**
  - `self` is the caster, on the ground.
  - `aim` is the aim point.
  - `→` is a line from the caster toward the aim. `L6` is its length in metres.
  - `^1.2` is upright at that height.
  - `~` is worn: it follows the caster.
  - `hit:` marks an `onHit` stamp, drawn on each monster struck.
- **Size** is the half size in metres. `R` is the skill's radius (the `radius` param, `SKILL_INFO[5]`). For a line,
  size is the half width.
- **Life** is in ms. `R` as a life means "until release". `held` means as long as the skill lasts. A held mark is
  drawn complete and does not fade until it ends. It ends after the seconds the table gives it (the content's duration
  without upgrades, except where a fork has its own row; the client is not told when a buff ends early), with the figure
  it follows, or at the caster's **next cast that holds marks of its own**: a hero has one set of held marks. The next
  cast of any kind would not do: a Warden's basic attack would take Last Stand's banner away within a second.
- **Other fields:**
  - `+120` is a start offset in ms within the phase.
  - `×6` is a scatter of 6, with spread, rise, out and gravity left at the `scatter()` defaults unless given as
    `g9` (gravity) or `r2` (rise).
  - `(+200)` in the Impact column is the impact delay after release.
- **"Lands with kit PR n"** marks an id that is not in `content/skills.json` yet ([classes.md](classes.md) §11). The
  recipe is typed in when that id exists.
- **"Cut in PR n"** marks an id the redesign removes. Its recipe goes with it.
- **Forks.** Only forks that change the shape or element get their own row. Any other fork uses the plain recipe.
- **Elements.** A skill without an element in its row uses its class medium colour. A row with an element (fire,
  frost and so on) is written in that element's colour.

**Phone rule.** At least one stamp per recipe is S class and at least 0.6 m in size, so every cast leaves one mark a
thumb-sized screen can see. Scatters are decoration and may thin to nothing.

### 3.3 Warden (chalk: `WHITE`, `ASH`)

Built in PR C. The ids are those of `content/skills.json`; a fork without a row takes the plain recipe. `pulse:` marks
the stamps of a lasting skill (§3.1).

| Key                            | Wind-up (0 → R)                               | Release (R)                                                                     | Impact / on hit / pulse                                                              |
| ------------------------------ | --------------------------------------------- | ------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| `strike`                       | `slash@self 0.6/R ASH`                        | `slash@self 2.0/250 WHITE`                                                      | `mark@aim 0.6/500 ASH` · `hit: ×4 puff 0.12/350 WHITE`                               |
| `strike:a` (Pommel Check)     | as `strike`                                   | `slash@self 1.6/250 WHITE` · `strike→ 0.16 L2/300 ASH`                           | `hit: ripple 0.9/350 ASH` · `hit: ×3 puff 0.12/350 WHITE`                             |
| `strike:b` (Sweep)             | as `strike`                                   | `slash@self 2.8/250 WHITE`                                                      | `hit: ×3 puff 0.12/350 WHITE`                                                        |
| `bash`                         | `hex^1.0~ 0.45/R WHITE`                       | `lane→ 0.9 L2.4/220 WHITE` · `ripple@self 1.6/400 ASH`                          | `hit: bang^2.4 0.35/900 WHITE`                                                       |
| `bash:a` (Ring the Shield)     | as `bash`                                     | `shock@self 2.0/400 WHITE`                                                      | `hit: bang^2.4 0.35/900 WHITE`                                                       |
| `bash:b` (Rebuke)              | as `bash`                                     | as `bash`                                                                       | `hit: bang^2.4 0.35/900 WHITE` · `hit: ×2 spark 0.14/350 GOLD r3`                    |
| `cinderstroke`                 | `slash@self 0.6/R FLAME`                      | `slash@self 2.0/280 WHITE` · `+40 slash@self 1.9/260 FLAME`                     | `hit: flames^0.8 0.4/600 FLAME` · `hit: ×2 bit 0.1/700 ASH r2`                       |
| `cinderstroke:a` (Wide Ember)  | as `cinderstroke`                             | `slash@self 2.8/300 FLAME`                                                      | `hit: flames^0.8 0.4/600 FLAME` · `hit: ×3 bit 0.1/700 ASH r2`                       |
| `cleave`                       | `dashring@self 3/R ASH`                       | `slash@self 3/320 WHITE` · `+50 slash@self 2.7/300 ASH`                         | `hit: crack 0.5/700 ASH`                                                             |
| `cleave:a` (Full Circle)       | as `cleave`                                   | `shock@self 3/380 WHITE` · `ring@self 3/450 ASH`                                | `hit: crack 0.5/700 ASH`                                                             |
| `cleave:b` (Sundering)         | as `cleave`                                   | as `cleave`                                                                     | `hit: crack 0.6/900 RED`                                                             |
| `whirl`                        | `vortex@self~ 0.8/R WHITE`                    | `vortex@self~ R/held 2 s WHITE spin 9` · `ring@self~ R·1.3/held ASH`            | `pulse: ×2 puff 0.1/300 WHITE`                                                       |
| `whirl:a` (Undertow)           | as `whirl`                                    | as `whirl`, `spin -9`                                                           | `pulse: streak 0.12/250 WHITE` (toward the hero)                                     |
| `whirl:b` (Long Spin)          | as `whirl`                                    | as `whirl`, held 6 s (a full bar of Rage at its drain)                          | as `whirl`                                                                           |
| `reaping`                      | `arc@self 1.6/R RED`                          | `slash@self 2.8/320 RED` · `+40 slash@self 2.5/280 WHITE`                       | `hit: ×4 mote 0.1/600 RED g6`; the tally and what is collected: §4.9                 |
| `reaping:b` (Broad Scythe)     | as `reaping`                                  | `shock@self 2.8/360 RED` · `slash@self 2.8/300 WHITE`                           | as `reaping`                                                                         |
| `debt_cut`                     | `dots→ 0.07 L1.8/R RED`                       | `strike→ 0.11 L1.9/300 RED` ×2, crossed (`+90`)                                 | `hit: strike^1.2 0.08 tall 4/300 RED`                                                |
| `call_in`                      | `underline→ 0.5 L3/300 RED`                   | `lane→ 0.75 L8/400 RED` · `+60 strike→ 0.13 L8/550 RED` · `×6 bit 0.12/600 WHITE` | §4.9                                                                              |
| `page_ripper`                  | `tornpage@self 3/500 RED` alpha 0.5           | `tornpage@self 9/1000 RED` · light · `sheet` ×3 · `×8 bit 0.14/900 WHITE`       | shake 0.18 · §4.9                                                                    |
| `pyreline`                     | `dots→ 0.3 L7/R FLAME`                        | `lane→ 0.5 L7/400 FLAME`                                                        | the line itself: §4.9                                                                |
| `pyreline:a` (Three Pyres)     | `dots→ 0.25 L5` ×3 at -15°, 0°, 15°           | `lane→ 0.4 L5/400` ×3                                                           | as `pyreline`                                                                        |
| `take_fire`                    | —                                             | `lane→ 0.6 L8/450 FLAME` · `ring@self 1.6/450 FLAME grow -1.6` · `×5 bit ASH`   | §4.9                                                                                 |
| `keep_door`                    | —                                             | `×5 puff 0.18/500 DUST`                                                         | the boards and the shove: §4.9                                                       |
| `rally`                        | `caret^1.4~ 0.5/R WHITE`                      | `ring@self 2.5/600 WHITE grow 1` · `+120 ring@self 2.5/600 MUSTARD` · `×5 spark 0.14/500 GOLD` | —                                                                     |
| `ironhide`                     | `hex^0.9~ 1.0/R ASH`                          | `hex^0.9~ 1.25/900 WHITE` (the Barrier ring is the resource effect, §5)         | —                                                                                    |
| `ironhide:a` (Spiked)          | as `ironhide`                                 | as `ironhide` · `spikes^0.9~ 1.3/600 WHITE`                                     | —                                                                                    |
| `shieldwall`                   | `underline→ 0.4 L2/R WHITE`                   | `shock@self R/450 WHITE` · `hex^0.9~ 1.3/900 WHITE` · `×6 puff 0.18/500 DUST`   | `hit: bang^2.4 0.35/900 WHITE`                                                       |
| `leap`                         | `dots→ 0.2 Ld/500 WHITE` · `dashring@aim R/500 WHITE` | `streak→ 0.4/fly WHITE` (comet)                                         | (+500, the landing) `crack@aim R·0.8/900 WHITE` · `shock@aim R/400 ASH` · light · `×6 puff 0.18/500 DUST` |
| `leap:a` (Quake)               | as `leap`                                     | as `leap`                                                                       | as `leap` · `+750 shock@aim R·1.2/450 WHITE`                                         |
| `charge`                       | `underline→ 0.6 L2/400 ASH` ×2 (skid)         | `lane→ 0.8 L9/450 WHITE` · `×5 puff 0.18/500 DUST`                              | `hit: bang^2.4 0.35/900 WHITE`                                                       |
| `charge:b` (Battering Ram)     | as `charge`                                   | `lane→ 1.3 L9/500 WHITE` · `×5 puff`                                            | `hit: bang` · `hit: streak 0.15 L0.8/300 ASH`                                        |
| `earthsplitter`                | `ring^1.8~ 1.0/R WHITE` (Barrier lifted)      | `slash@self 1.8/250 WHITE`                                                      | (+450) `crack→ 0.8 Ld/1100 WHITE` · `shock@aim R/400 ASH` · light · `×8 bit 0.12/700 ASH r3` |
| `earthsplitter:a` (Fault Line) | as `earthsplitter`                            | as `earthsplitter`                                                              | `crack→ 0.8 L6/1300 WHITE` from the feet                                             |
| `earthsplitter:b` (Chalk Counter) | as `earthsplitter`                         | as `earthsplitter`                                                              | as `earthsplitter` · `+450 doorfoot@aim R·0.9/500 WHITE`                             |
| `brand`                        | `sigil^1.0~ 0.3/R FLAME`                      | `flames^1.0~ 0.6/held 8 s FLAME`                                                | `pulse: ×2 spark 0.12/300 FLAME`                                                     |
| `laststand`                    | `beam^0~ 0.6/R WHITE` (a pillar)              | `ring@self~ 1.4/held 10 s WHITE` · `sigil^2.6~ 0.8/held WHITE` (banner) · light | (+10 s) `×6 heal 0.16/900 LEAFY` where the hero is then                              |
| `laststand:a` (Lasting)        | as `laststand`                                | held 15 s                                                                       | (+15 s)                                                                              |
| `avalanche`                    | `spikes^1.6~ 1.1/R FLAME`                     | `slash@self 1.8/250 WHITE` · shake 0.15                                         | at each Blast of it: `shock R·0.9/380 ASH` · `crack 1.2/900 CHAR` · `flames^0.9 1.1/600 FLAME` · light · `×4 bit` |
| `hauling`                      | `dashring@aim R/R WHITE`                      | `links→ 0.16 Ld/350 WHITE`                                                      | `ring@aim R/350 WHITE` · `+60 streak→ 0.3 Ld/300 WHITE` · `hit: links 0.12 L2.2/400 WHITE` |

### 3.4 Emberwright (crayon `FLAME`, hatching `FROST`, graphite `INK`/`SKY`)

| Key                               | Wind-up                                        | Release                                                                   | Impact / on hit / pulse                                                     |
| --------------------------------- | ---------------------------------------------- | ------------------------------------------------------------------------- | --------------------------------------------------------------------------- |
| `spark`                           | `caret^1.3 0.25/R INK`                         | `laser→ 0.08 Ld/180 SKY`                                                  | `burst@aim^1 0.4/180 SKY` (no scorch)                                       |
| `spark:a` (Forked Spark)          | as `spark`                                     | `laser→` ×3 at -15°, 0°, 15°, 0.07/180 SKY                                | `hit: burst^1 0.6/180 SKY`                                                  |
| `spark:b` (Arcing Spark)          | as `spark`                                     | as `spark`                                                                | the Chain events draw `arc` (see §4.1)                                      |
| `frostshard`                      | `snowflake^1.3 0.25/R FROST`                   | `streak→ 0.2/fly FROST` · `×3 bit 0.08/300 WHITE`                         | `snowflake@aim^1 0.6/400 FROST` · `×2 puff 0.12/400 WHITE`                  |
| `frostshard:a` (Shatter)          | as `frostshard`                                | `streak→ 0.2/fly FROST`                                                   | `snowflake@aim^1 0.6/400` · `hit: ×5 bit 0.1/450 FROST r2`                  |
| `frostshard:b` (Hoarfrost)        | as `frostshard`                                | `streak→` ×3 at -12°, 0°, 12°                                             | `snowflake@aim^1 0.6/400` · `hit: snowflake 0.35/350 FROST`                 |
| `cinderling`                      | `loop^1.2 0.2/R FLAME`                         | `burst→^1 0.25/fly FLAME` (moving mote)                                   | `inkblot@aim 0.6/700 CHAR` · `×3 spark 0.12/300 FLAME`                      |
| `cinderling:a` (Twin Motes)       | as `cinderling`                                | ×2 at ±8°                                                                 | as `cinderling`, `×2 spark`                                                 |
| `cinderling:b` (Kindle)           | as `cinderling`                                | as `cinderling`                                                           | as `cinderling`, `×2 spark` · `burst@aim^1 0.6/220 FLAME` · light           |
| `emberbolt`                       | `scrawl^1.2 0.4/R FLAME`                       | `streak→ 0.35/fly FLAME` · `×4 bit 0.1/400 ASH`                           | `flames@aim 0.8/500 FLAME` · `inkblot@aim 0.7/1200 CHAR` · light            |
| `emberbolt:a` (Trefoil)           | as `emberbolt`                                 | ×3 at -14°, 0°, 14°, 0.25                                                 | `flames` 0.6 at each                                                        |
| `emberbolt:b` (Slow Burn)         | as `emberbolt`                                 | as `emberbolt`                                                            | as `emberbolt` · `hit: flames^0.6 0.35/1500 FLAME`                          |
| `icelance`                        | `strike^1.2 0.6/R FROST` · `×2 puff WHITE`     | `laser→ 0.15 L10/260 FROST`                                               | `hit: snowflake 0.45/500 FROST` · `hit: ×3 bit 0.1/400 FROST`               |
| `icelance:a` (Rime)               | as `icelance`                                  | `beam→ 0.9 L9/held 0.5 s FROST`                                           | `pulse: ×2 bit FROST`, every 100 ms                                         |
| `icelance:b` (Shatterpoint)       | as `icelance`                                  | as `icelance`                                                             | `hit: hex 0.6/900 FROST`                                                    |
| `chainlightning`                  | `asterisk^1.4 0.3/R INK`                       | `arc→ 0.6 Ld/250 SKY` to the aim                                          | the Chain events draw `arc` per jump · `hit: burst^1 0.4/180 SKY`           |
| `chainlightning:b` (Grounding)    | as `chainlightning`                            | as `chainlightning`                                                       | as `chainlightning` · `+200 beam@aim^0 0.5/300 INK` (a bolt down) · light   |
| `mend` (Cauterize)                | `inkblot@self~ 0.9/R CHAR` shrinking           | `vortex@self~ 1.2/600 FLAME spin 6` · `×6 heal 0.16/900 GOLD`             | —                                                                           |
| `mend:a` (Searing)                | as `mend`                                      | as `mend`, `×4 heal` · `ring@self 3/400 FLAME`                            | `hit: ×2 spark FLAME`                                                       |
| `frostward`                       | `dashring@self R/R FROST`                      | `shock@self R/450 FROST` · `ring@self~ 1.6/held 5 s FROST` (Barrier)      | `hit: hex 0.6/1200 FROST`                                                   |
| `frostward:b` (Cold Snap)         | `dashring@self R·1.5/R FROST`                  | `shock@self R·1.5/500 FROST`, no Barrier ring                             | `hit: snowflake 0.4/500 FROST`                                              |
| `flamewreath`                     | `ring@self 0.9/R FLAME`                        | `flames` ×5 at 2.7 m around, 0.5/400 · `shock@self R/380 FLAME` · `ring@self~ 1.4/held 4 s GOLD` alpha 0.4 | —                                          |
| `flamewreath:a` (Wreath of Thorns) | as `flamewreath`                              | as `flamewreath`, 4 `flames`                                              | (+450) `shock@self R·0.7/350 FLAME`                                         |
| `galestep`                        | `arc@self 0.8/200 WHITE`                       | `lane→ 0.6 L6/400 WHITE` · `flames→` ×3 along the path, 0.5/900 FLAME     | `inkblot→ 0.35 L6/1500 CHAR` alpha 0.5                                      |
| `emberstep`                       | `dashring@aim 1.2/250 FLAME`                   | `streak→ 0.4/fly FLAME`                                                   | (+250, the landing) `flames@aim 1.0/600 FLAME` · `inkblot@aim 1.2/1500 CHAR` · light |
| `emberstep:a` (Banked Coals)      | as `emberstep`                                 | as `emberstep`                                                            | the `inkblot` held 5 s · `pulse: ×2 spark`                                  |
| `inkfall`                         | `dashring@aim R/1100 CHAR` · `mark@aim R/1100 FLAME` | —                                                                   | (+900) `inkblot@aim R/1400 CHAR` · `flames@aim R·0.8/500 FLAME` · `×6 bit` · light · shake 0.1 |
| `inkfall:a` (Downpour)            | as `inkfall`                                   | —                                                                         | as `inkfall` at R·0.7: the first drop; the Blast events ring the others     |
| `inkfall:b` (Ink Lake)            | as `inkfall`                                   | —                                                                         | the `inkblot` held 6 s · `pulse: ×2 spark FLAME`                            |
| `vent`                            | `crack@self 1.2/R CHAR` (paper buckling)       | `shock@self R/500 FLAME` · light · `×8 bit 0.12/700 ASH r3` · `ring@self R/800 CHAR` alpha 0.5 · shake 0.2 | —                                          |
| `vent:a` (Frost Vent)             | as `vent`                                      | `shock@self R/500 FROST` · `snowflake@self R·0.7/600 FROST` · `×8 bit`    | `hit: hex 0.6/900 FROST`                                                    |
| `vent:b` (Chimney)                | as `vent`                                      | `lane→ 1.2 L6/500 FLAME` · `beam@self^0 1.0/700 FLAME` (pillar) · `flames^1 0.9/600` · `×8 bit` | —                                                     |
| `firestorm`                       | `vortex@self 1.0/R FLAME`                      | `vortex@self~ R/held 9 s FLAME spin 6` · `zone@self~ R/held FLAME` alpha 0.3 | `pulse: flames 0.35/300 FLAME` · (+9 s) `×6 bit ASH`                     |
| `firestorm:a` (Wide)              | as `firestorm`                                 | as `firestorm` at R·1.3                                                   | as `firestorm`                                                              |
| `firestorm:b` (Eye of the Storm)  | as `firestorm`                                 | as `firestorm` · `ring@self~ 3.3/held GOLD` (the eye)                     | as `firestorm`                                                              |
| `deepfreeze`                      | `snowflake@self 1.2/R FROST spin 2`            | `shock@self R/550 FROST` · `snowflake@self R/700 FROST` · light · shake 0.15 | `hit: hex 0.7/1500 FROST`                                                |
| `stormcall`                       | `cloud@aim 4/R INK` alpha 0.5                  | `sigil@self 2.2/1000 SKY` · light · shake 0.15                            | `pulse:` per struck foe `beam^0 0.3/250 SKY` (bolt down) · `spikes 0.5/400 INK` |
| `stormring`                       | `dashring@self~ R/R INK`                       | `ring@self~ R·1.3/held 5 s SKY` · `arc@self~ R/held INK spin 5`           | `pulse: burst^1 0.3/160 SKY`                                                |
| `stormring:b` (Pull of the Storm) | as `stormring`                                 | `vortex@self~ R/held SKY spin -5` · `arc` as `stormring`                  | `pulse: streak SKY` (toward the hero)                                       |

### 3.5 Strider (graphite `INK`, ruler lines; accent `POISON`, `VIOLET`)

Built in PR D. The ids are those of `content/skills.json`; a fork without a row takes the plain recipe (`flurry` was cut
by the Strider kit: it is `shadowfang:a`). `pulse:` marks the stamps of a lasting skill, `sprung:` those of a trap that
goes off (§3.1).

| Key                          | Wind-up                                      | Release                                                              | Impact / on hit / pulse                                             |
| ---------------------------- | -------------------------------------------- | -------------------------------------------------------------------- | ------------------------------------------------------------------- |
| `quickshot`                  | `caret^1.3 0.2/R INK`                        | `streak→ 0.12/fly INK`                                               | `hit: burst^1 0.3/150 INK`                                          |
| `quickshot:a` (Split)        | as `quickshot`                               | ×2, 0.3 m apart                                                      | as `quickshot`                                                      |
| `twincut`                    | `strike^1.1~ 0.1 L0.5/R INK` ×2 crossed      | `slash@self 1.6/200 INK` · `+60 slash@self 1.6/200 INK rot 90°`      | `hit: asterisk 0.35/450 INK`                                        |
| `twincut:a` (Viper Cuts)     | as `twincut`                                 | as `twincut`, `POISON`                                               | `hit: ×3 mote 0.08/500 POISON g6`                                   |
| `twincut:b` (Lunge)          | as `twincut`                                 | `dots→ 0.12 L3/150 INK` · as `twincut`                               | as `twincut`                                                        |
| `thornshot`                  | `spikes^1.3 0.2/R POISON`                    | `streak→ 0.14/fly POISON`                                            | `hit: ×4 mote 0.08/600 POISON g4`                                   |
| `thornshot:a` (Thorn Spray)  | as `thornshot`                               | ×3 at -12°, 0°, 12°                                                  | as `thornshot`                                                      |
| `thornshot:b` (Burst Pod)    | as `thornshot`                               | as `thornshot`                                                       | `inkblot@aim 0.7/900 POISON` · as `thornshot`                       |
| `arrowfan`                   | `dots→` ×5 at -18° to 18°, 0.08 L6/R INK     | `streak→` ×5, 0.12/fly INK                                           | `hit: burst^1 0.3/150 INK`                                          |
| `arrowfan:b` (Hobble)        | as `arrowfan`                                | as `arrowfan`                                                        | `hit: links 0.3/700 ASH`                                            |
| `piercingshot`               | `dots→ 0.1 L12/R INK`                        | `laser→ 0.12 L12/300 INK`                                            | `strike→ 0.1 L12/900 ASH` (groove) · `hit: burst^1 0.35/160 INK`    |
| `piercingshot:a` (Exposing)  | as `piercingshot`                            | as `piercingshot`                                                    | groove · `hit: caret^2.4 0.3/1500 RED`                              |
| `piercingshot:b` (Twin Draw) | as `piercingshot`                            | as `piercingshot` · `+250 laser→ 0.12 L12/250 ASH`                   | as `piercingshot`                                                   |
| `shadowfang`                 | `arc^1~ 0.7/R VIOLET`                        | `slash@self 1.8/180 INK` ×3 at `+0/+90/+180`, rot 0°/120°/240°       | `hit: inkblot^1 0.3/400 VIOLET`                                     |
| `shadowfang:a` (Flurry)      | as `shadowfang`                              | ×6 at 90 ms steps (the sim's), `INK` and `RED` alternating           | `hit: ×2 mote 0.1/400 RED g8`                                       |
| `smokepouch`                 | —                                            | `cloud@self R/1400 ASH alpha 0.6` · `×6 puff 0.3/900 ASH`            | `hit: loop^2.2 0.3/900 ASH` (dizzy)                                 |
| `snaretrap`                  | —                                            | `loop@aim 0.8/held 12 s INK` (the trap)                              | `sprung: links@aim 0.6/900 INK` · `asterisk@aim^2.4 0.3/2000 INK` (crosshair) |
| `snaretrap:a` (Noose Line)   | —                                            | `loop` ×3 across the aim, 2.4 m apart                                | as `snaretrap`, each trap on its own                                |
| `caltrops`                   | —                                            | `spikes@self R/held 5 s ASH` · `×6 bit 0.1/400 ASH`                  | `pulse: ×2 spark 0.1/250 ASH` every 500 ms                          |
| `caltrops:b` (Scatter)       | —                                            | as `caltrops`, `@aim`                                                | as `caltrops`                                                       |
| `tumble`                     | —                                            | `arc@self 0.6/200 INK` · `lane→ 0.4 L5.5/350 WHITE` · `×3 puff 0.15/500 WHITE` (mist) · own hero: `dots→ 0.08 L6/600 INK` | — |
| `tumble:b` (Caltrop Roll)    | —                                            | as `tumble` · `spikes→` ×3 at 1, 2.75, 4.5 m, 0.5/held 3 s ASH       | —                                                                   |
| `grapple`                    | —                                            | `links→ 0.1 Ld/300 INK`                                              | (+350, the landing) `×4 puff 0.15/500 WHITE`                        |
| `grapple:a` (Reel In)        | —                                            | as `grapple`                                                         | as `grapple` · `hit: streak 0.15 L1/300 INK` back toward the hero   |
| `grapple:b` (Hooked)         | —                                            | as `grapple`                                                         | as `grapple` · `hit: asterisk^2.4 0.3/900 WHITE` (stun)             |
| `rainofarrows`               | `dashring@aim R/R INK`                       | `streak@aim` ×10 falling 4.9 m, 0.14/350 INK, at 40 ms steps         | (+400) `×6 bit 0.12/600 INK` (stuck shafts)                         |
| `rainofarrows:b` (Fire Arrows) | as `rainofarrows`, `FLAME`                 | 8 falling, `FLAME`                                                   | (+400) `×6 bit FLAME` · `flames@aim 0.5/400` ×2                     |
| `huntersmark`                | `caret@aim` ×4 around it, 0.2/R INK          | `asterisk@target^2.6 0.35/held 8 s INK spin 1` · `ring@aim 0.9/600 INK` | —                                                                |
| `huntersmark:a` (Pack Hunt)  | as `huntersmark`                             | as `huntersmark`, the ring 4 m                                       | —                                                                   |
| `longdraw`                   | `dots→ 0.12 L14/830 WHITE` · `×2 puff WHITE` | (+200) `laser→ 0.2 L14/260 INK` · `ripple@self 1.4/300 WHITE` · light | `hit: burst^1 0.6/200 INK`; on crit, §4.1                          |
| `longdraw:b` (Pinning)       | as `longdraw`                                | as `longdraw`                                                        | `hit: pin 0.35/900 INK`                                             |
| `hundredarrows`              | `ring@self~ 1.0/R INK`                       | `zone@self~ R/held 3 s INK alpha 0.2`                                | `pulse: streak 0.14/350 INK` falling on the foe, every 150 ms       |
| `hawkseye`                   | `caret^1.8~ 0.3/R GOLD`                      | `ripple@self 2.0/400 GOLD` · `caret^2.6~ 0.25/held 8 s GOLD`         | —                                                                   |
| `venomburst`                 | `dashring@aim R/R POISON`                    | `burst→^1 0.25/fly POISON` (flask)                                   | (+350) `inkblot@aim R/1100 POISON` · `×6 mote 0.1/500 POISON g6`    |
| `venomburst:a` (Three Vials) | as `venomburst`                              | ×3 flasks at -12°, 0°, 12°                                           | as `venomburst` at R·0.75: the first; the Blast events ring the others |
| `venomburst:b` (Lingering)   | as `venomburst`                              | as `venomburst`                                                      | as `venomburst` · `cloud@aim R/held 6 s POISON alpha 0.5`           |
| `nightfall`                  | `ring@self R/R INK grow -0.5` (shading in)   | `zone@self R/1600 VIOLET alpha 0.6` · `×5 bit 0.1/800 WHITE` (stars) | `hit: asterisk^2.4 0.3/1200 WHITE`                                  |
| `nightfall:b` (Dusk Echo)    | as `nightfall`                               | as `nightfall`                                                       | (+350, the sim's echo) `shock@self R/400 VIOLET`                    |

Where the first draft was wrong, and what is built:

- **Caltrops** are dropped at the hero's feet; only the Scatter fork throws them to the aim.
- **Noose Line** lays its traps 2.4 m apart across the aim, not 1.5 m in a row. Traps spring on a Blast event, which no
  window of §3.1 saw: `sprung` is new.
- **Hunter's Mark deals no damage,** so an on-hit stamp never fires: Pack Hunt shows its 4 m with the ring. The mark
  follows its target and goes with it; the jump to the next foe is a Chain event (§4.1), which this recipe does not
  restyle, so there are no dots to the new foe.
- **Hawk's Eye** marks on a crit through its status. PR E draws it: for its 8 s, a `pulse` with `crit` puts a red caret
  on the foes the caster crits. Its line along the aim is the Steady dots of §5, which turn with the hero. Enhance's
  longer time is not seen.
- **Smoke Pouch's Vanish** is 1.5 s of immunity, not invisibility: there is no figure flag to add, and it has no row.
- **Tumble and Grapple** fire as they are cast, so a wind-up never shows: its marks are in the release or left out.
- **Longdraw's** hit comes after about 880 ms, past the 630 ms a SkillCast can carry: the shot is drawn 200 ms after
  that release. A hero with more attack speed looses a little sooner than the line is drawn.
- **Nightfall's echo** is 350 ms after the blow, and Flurry's swings 90 ms apart, as in `systems/behaviors.rs`.
- **Burst Pod** drops its five impact motes, to stay in the basic budget.

### 3.6 Tamer (charcoal `OCHRE`, `CHAR`)

Built in PR D. Companion figures are drawn by `pet-archetypes.js`; these are only the strokes around them. `each:` marks
the strokes around each companion (§3.1 `pack`).

| Key                  | Wind-up                                       | Release                                                           | Impact / on hit                                                  |
| -------------------- | --------------------------------------------- | ----------------------------------------------------------------- | ---------------------------------------------------------------- |
| `lash`               | `loop^1.2 0.3/R CHAR`                         | `strike→ 0.1 L3.6/220 OCHRE`                                      | `hit: caret^2.4 0.3/1200 CHAR` (Pointed)                         |
| `lash:a` (Crack)     | as `lash`                                     | `strike→ 0.1 L4.4/220 OCHRE`                                      | as `lash`                                                        |
| `sic`                | `loop^1.6 0.2/R OCHRE`                        | `ring@aim 0.9/400 OCHRE` · `each: streak 0.15 L1.2/300 OCHRE` toward the target | —                                                  |
| `sketch_mastiff`     | `inkblot@self 0.6/R CHAR`                     | —                                                                 | —                                                                |
| `sketch_finch`       | `strike^1.6` ×3, 0.06 L0.4/R OCHRE            | —                                                                 | —                                                                |
| `sketch_beetle`      | `scrawl@self 0.6/R POISON`                    | —                                                                 | —                                                                |
| `sketch_moth`        | `inkblot^1.4 0.3/R ASH alpha 0.6`             | —                                                                 | —                                                                |
| `whipcrack`          | `arc@self 3.4/R OCHRE alpha 0.5` (fan)        | `slash@self 3.4/280 CHAR` · `each: burst^1 0.35/180 OCHRE`        | `hit: asterisk^2.2 0.25/700 CHAR`                                |
| `pounce`             | `each: dots→ 0.06/R OCHRE` to the target      | `ring@aim 1.4/500 CHAR` · `×5 puff 0.18/500 DUST` · shake 0.1     | —                                                                |
| `heel`               | `ring@self 1.0/R CHAR grow -0.5`              | `ring@self 1.4/600 OCHRE` · `each:` `streak 0.15 L1.2/300 OCHRE` toward the hero · `ring 0.8/600 OCHRE` | —          |
| `redraw`             | `scrawl@self 1.0/R ASH`                       | `each:` `ring 0.8/600 LEAFY` · `heal^1 0.14/700 LEAFY`            | —                                                                |
| `scamper`            | —                                             | `links→ 0.08 Ld/300 CHAR` · `streak^1` ×3 at both ends, 0.2/250 OCHRE · `ripple@aim 1.6/400 CHAR` | —                |
| `bound`              | —                                             | `dashring@aim 1.4/500 OCHRE` · `streak@self 0.35/300 OCHRE`       | (+500, the landing) `×6 puff 0.18/500 DUST` · `ripple@aim 1.6/400 CHAR` |
| `bound:a` (Stampede) | —                                             | as `bound`                                                        | as `bound` · `shock@aim 2.2/400 CHAR` · `hit: asterisk^2.4 0.3/900 WHITE` |
| `bold_strokes`       | `ring@self 1.2/R OCHRE grow -1` · own hero: the §5 pawprints rush in | `each: ring~ 0.9/held 8 s CHAR`                   | —                                                                |
| `crowded_margin`     | `scrawl@self 1.6/R OCHRE`                     | `shock@self 2.5/500 MUSTARD` · `each: ×3 spark 0.14/600 GOLD`     | —                                                                |
| `great_sketch`       | `each (the first only): sigil 1.6/R CHAR`     | `each (the first only): shock 2.0/500 CHAR` · light · shake 0.15  | —                                                                |

**The companion events** are drawn where they happen (`petSummonedFx`, `petFellFx`, `petMendFx`):

| Event                    | Companion       | Strokes                                                                     |
| ------------------------ | --------------- | --------------------------------------------------------------------------- |
| PetSummoned (42)         | `blotmastiff`   | `scrawl 0.9/500 CHAR` · `×4 puff 0.15/400 DUST`                             |
|                          | `quillfinch`    | `×4 leaf 0.1/600 OCHRE` (feather ticks)                                     |
|                          | `hatchbeetle`   | `hex 0.6/500 CHAR` · `×3 puff 0.18/500 POISON`                              |
|                          | `smudgemoth`    | `×5 mote 0.08/900 DUST r1`                                                  |
|                          | any other       | the ring and sparkle drawn before (sketch soldiers are PR E's)              |
| PetFell (44), then Blast | `hatchbeetle`   | Brood Burst: `cloud 1.6/1200 POISON`                                        |
| PetMend (45)             | all             | `heal^1 0.25/600 LEAFY`, in place of the sparkle                            |

Where the first draft was wrong, and what is built:

- **PetOrder (46) reaches only the Tamer who gave it** (`netcode/src/zone/events.rs`), the HUD buttons send it too, and
  the rally skills never do. The strokes "per companion" come from SkillCast, which everyone near receives.
- **`scamper` is the id** (the draft's `scamper → swap`; `swap` is its behaviour). `swap` and `leap` skills fire as they
  are cast, so Scamper and Bound have no wind-up.
- **The sketches' wind-up is at the hero:** they target the caster, and the companion is drawn at its side.
- **Pounce lands at the release:** the companions leap and strike at the hit point, not 300 ms later.
- **Brood Burst** is only the Brood fork's: PetFell does not say whether a beetle bursts, so the cloud waits for the
  Blast event that follows at the same point.
- **Reach follows the content:** Lash 3.6 m (Crack 4.4), Whipcrack 3.4.
- **Redraw** draws one heal cross per companion, not three, to stay in the budget at Graphics Low.

### 3.7 Glossator (ink `INDIGO`, red pen `RED`)

Built in PR E. The ids are those of `content/skills.json`; a fork without a row takes the plain recipe. `falls:` marks
what is drawn at each Blast of the caster's (§3.1), `chain:` the mark of each Chain jump (§4.1), `others:` a stamp only
other heroes' casts draw.

A **Word** of the player's own hero is a `word` held quad from `resource-fx.ts` (§5): Night is `INDIGO` with a loop
letter, Fire `RED` with a caret, Iron `ASH` with a block, and the Word of Binding `INDIGO` with a loop. Half size 0.9
(Bold Type 1.3), Binding 0.8, Palimpsest and Dog-Ear 0.7. Another hero's Word is written in Night, since the ink it was
primed in is not seen.

| Key                             | Wind-up                              | Release                                                                  | Impact / on hit / falls                                              |
| ------------------------------- | ------------------------------------ | ------------------------------------------------------------------------ | -------------------------------------------------------------------- |
| `inkflick`                      | `mote^1.3 0.12/R INDIGO` (bead)      | `mote→^1 0.18/fly INDIGO`                                                | `inkblot@aim 0.6/600 INDIGO` · `×3 mote 0.08/400 INDIGO g8`          |
| `inkflick:a` (Spatter)          | as `inkflick`                        | ×3 at -10°, 0°, 10°, 0.12                                                | `inkblot@aim 0.6` at -10° and 10°                                    |
| `inkflick:b` (Wet Spot)         | as `inkflick`                        | as `inkflick`                                                            | `inkblot@aim 0.7/2000 INDIGO alpha 0.6` · `×3 mote`                  |
| `nibstroke`                     | `strike^1.1 0.06 L0.6/R ASH` ×2      | `slash@self 1.7/200 RED` · `+70` the same turned 70° (the two slashes of the cut) | `hit: strike^1.1 0.08/400 ASH`; the correction: §4.10             |
| `nibstroke:a` (Cross-Hatch)     | as `nibstroke`                       | as `nibstroke`                                                           | `hit: asterisk^1.1 0.3/500 RED`                                      |
| `nibstroke:b` (Wide Hand)       | as `nibstroke`                       | `slash@self 2.6/240 RED` ×2                                              | as `nibstroke`                                                       |
| `rubric`                        | `mote^1.3 0.12/R RED`                | `streak→^1 0.18/fly RED`                                                 | `inkblot@aim 0.6/600 RED` · `×3 mote RED` · `hit: ×3 spark 0.1/300 FLAME` |
| `rubric:b` (Red Spill)          | as `rubric`                          | as `rubric`                                                              | `inkblot@aim 0.9/700 RED` · `×4 mote RED`                            |
| `strikethrough`                 | `strike^1.6~ 0.6 INDIGO` (the pen)   | `strike→ 0.35 L9/700 INDIGO`                                             | `falls: inkblot 0.9/1200 INDIGO` (the Blot at 80+ ink)               |
| `strikethrough:a` (Second Pass) | as `strikethrough`                   | as `strikethrough` · `+250 strike→ 0.3 L9/600 INDIGO` (0.5 m across)     | as `strikethrough`                                                   |
| `strikethrough:b` (Crossed Out) | as `strikethrough`                   | as `strikethrough`                                                       | as `strikethrough` · `hit: caret^2.2 0.3/1200 RED`                   |
| `blot`                          | `mote@aim^2.4 0.4/R INDIGO`          | —                                                                        | `falls: inkblot R/1500 INDIGO` · `×6 mote 0.08/400 INDIGO g8`        |
| `blot:a` (Spilling)             | as `blot`                            | —                                                                        | `falls: inkblot R·0.7/1500` on each of the three                     |
| `blot:b` (Soak)                 | as `blot`                            | —                                                                        | `falls: inkblot R/held 5 s` · `×6 mote` · `pulse: ripple 0.6/300` every 500 ms |
| `write_word`                    | `mark@aim 0.6/R INDIGO`              | own: the Word · others: `word@aim 0.9/held 20 s`, ended by its Blast     | —                                                                    |
| `write_word:a` (Bold Type)      | as `write_word`                      | as `write_word`, 1.3                                                     | —                                                                    |
| `write_word:b` (Living Word)    | as `write_word`                      | as `write_word` · `dashring@aim 1.2/1200 INDIGO` (tripwire)              | —                                                                    |
| `stet`                          | `dots→ 0.1 L1.4/R RED`               | `ring@self~ 1.0/500 WHITE grow -0.4` · `×4 bit 0.1/500 WHITE` rising     | —                                                                    |
| `stet:a` (Let It Stand)         | as `stet`                            | as `stet` · `ring@self~ 1.2/held 6 s INDIGO`                             | —                                                                    |
| `footnote`                      | `asterisk^0.4 0.2/R INDIGO`          | `loop@self 1.0/900 INDIGO` · own: the Word(s), `links 0.5/900` as one goes off · others: `word@self 0.8/2500` | — |
| `turnpage`                      | —                                    | `lane→ 0.6 L7/400 ASH` · `sheet@self^1 0.8/500 WHITE` · `inkblot→ 0.4 L7/1500 INDIGO alpha 0.5` | —                             |
| `turnpage:a` (Dog-Ear)          | —                                    | as `turnpage` · own: the Word, 3.5 m along · others: `word→ 0.7/2500`    | —                                                                    |
| `transpose`                     | —                                    | `loop→ 0.4 Ld RED` · `streak^1 0.2/250` and `caret^2.2 0.3/700 RED` at both ends | —                                                            |
| `circle`                        | `caret@aim^2 0.2/R RED`              | `loop@aim R/held 9 s RED`                                                | —                                                                    |
| `circle:a` (Ring Twice)         | as `circle`                          | as `circle` · `+150 loop@aim 5/held 9 s RED`                             | —                                                                    |
| `redline`                       | `caret@aim^2.2 0.2/R RED`            | `underline@aim 0.8/500 RED` · `chain: strike 0.06/250 RED`               | `hit: caret^2.2 0.25/700 RED`; copies and pulls: §4.10               |
| `read_aloud`                    | own: the Words swell (alpha 1)       | `ripple@self 6/450 INDIGO` · `sheet@self^1 0.8/500 WHITE` · own: each Word bursts at its Blast with ×3 `spark` of its ink | a Word that mends: §4.10 |
| `draft_sword`, `draft_archer`   | `scrawl@self 0.8/R GRAPHITE`         | `dashring@self 1.6/800 BLUEPRINT` · `×4 bit 0.1/500 GRAPHITE` (shavings) | `falls: inkblot 0.9/1200 INDIGO` (the Blot at 80+ ink)               |
| `first_draft`                   | `scrawl@self 2.2/R GRAPHITE`         | `dashring@self 2.5/900 BLUEPRINT` · `×10 bit 0.12/700 GRAPHITE`          | —                                                                    |
| `palimpsest`                    | `word@self 2.0/R ASH alpha 0.3`      | own: the Words, read twice · others: `word` ×3 on a ring of 2 m, 0.7/600 | `+600 shock@self R/400 INDIGO` · light · `+1100 shock@self R/400 RED` |
| `palimpsest:a` (Overwritten)    | as `palimpsest`                      | as `palimpsest`                                                          | the shocks `FROST` · `hit: hex 0.6/1200 FROST`                       |
| `redpen`                        | `strike^1.2~ 0.4/R RED` (the pen)    | `ring@self~ 1.0/held 8 s RED alpha 0.6` · `chain:` as `redline`, held 8 s | —                                                                   |
| `hand_back`                     | `dots→ 0.1 L7/R RED`                 | `strike→ 0.2 L7/600 RED`                                                 | `burst@aim 0.6/200 RED`; the stamp: §4.10                            |
| `form_up`                       | `dots→ 0.08 L6/R BLUEPRINT`          | `laser→ 0.12 L10/300 BLUEPRINT`                                          | the formation: §4.10                                                 |
| `rub_out`                       | —                                    | `×5 bit 0.1/600 GRAPHITE`                                                | the eraser: §4.10                                                    |
| `word_mending`                  | `mark@aim 0.6/R GREEN`               | `ripple@aim 2.4/500 GREEN`                                               | the Word: §4.10                                                      |
| `stet_other`                    | `dots→ 0.1 L1.4/R GREEN`             | `ring@self~ 1.0/500 GREEN grow -0.4` · `×4 bit 0.1/500 WHITE`            | the shielded: §4.10                                                  |

The sketch soldiers draw `×4 bit ASH` shavings on PetSummoned and `×3 bit ASH` on PetFell.

Where the first draft was wrong, and what is built:

- **Ids** follow the content: `write_word`, `read_aloud`, `draft_sword`, `first_draft`. The rows for the cut skills are
  gone.
- **Words** are not in the snapshot and no event names them. `resource-fx.ts` keeps the player's own page from its casts
  and Blasts, as `systems/glyphs.rs` writes it (`word-page.ts` has the rules a test runs): the cap per cast, 20 s
  (Binding 25 s), the primed ink, readings, and a
  stepped Word (Footnote, Living Word) going off. Only a Blast that says it is a Word (`flags` bit 0,
  `blast_flags::WORD`) takes one, so another blast of the same ink nearby (a Blot) leaves the page alone. It goes to
  the nearest written Word of its ink within 1.5 m that was read or can be stepped on. An evade or a death before the
  release puts the page back as it was before that cast: nothing it wrote, displaced or read stays changed. Another
  hero's page is not kept: they show their last written Word.
- **A Blot** (80+ ink) is a Blast of the sim's, so `falls` draws it for every hero, with no resource to guess. Read
  Aloud's falls among its own Words' blasts and cannot be told apart, so it only has the Blast ring.
- **Blot** lands 400 ms after the release, not 150, and Spilling's three fall where the server throws them.
- **Palimpsest** reads 600 ms and 1100 ms after the release: its shocks come then.
- **Footnote's loop** is a 900 ms stroke: a held one would outlive its Word.
- **Spatter** has two stains, to stay in the basic budget. Red Spill's stain takes the place of the burst and sparks.
- **Draft Archer's shots** are companion missiles, which no recipe sees.

### 3.8 Cyborg (technical pen `CYAN` on `grid`)

Built in PR E. Notation as §3.7. Lengths follow the content.

| Key                                 | Wind-up                                          | Release                                                       | Impact / on hit / falls / pulse                                     |
| ----------------------------------- | ------------------------------------------------ | ------------------------------------------------------------- | ------------------------------------------------------------------- |
| `pulselaser`                        | `caret^1.3 0.2/R CYAN`                           | `laser→ 0.06 L22/160 CYAN`                                    | `hit: ×2 bit 0.08/250 CYAN`                                         |
| `pulselaser:a` (Overcharged)        | as `pulselaser`                                  | as `pulselaser`                                               | `burst@aim^1 0.6/200 CYAN` · light                                  |
| `pulselaser:b` (Branching)          | as `pulselaser`                                  | as `pulselaser` · `chain: laser 0.06/200 CYAN`                | as `pulselaser`                                                     |
| `rocketfist`                        | `strike^1~ 0.5 CYAN` ×2                          | `hex→ 0.6/220` at 1.2 m · `+60 hex→ 0.9/220` at 2 m           | `grid@aim 1.2/700 CYAN` · `hit: crack 0.6/600 CYAN`                 |
| `attentionbeam`                     | `strike→ 0.04 L22/R CYAN` ×2 (0.5 m apart)       | `beam→ 0.4 L22/450 CYAN`                                      | `hit: ×1 bit 0.08/200 WHITE`                                        |
| `attentionbeam:a` (Multi-Head)      | the rails ×3 at -18°, 0°, 18°                    | `beam→ 0.3` ×3                                                | as `attentionbeam`                                                  |
| `gradientdescent`                   | `dashring@aim` R, R·0.7, R·0.4/R CYAN            | —                                                             | `falls: beam^0 0.4/220 CYAN` (column) · `ring 1.2/400 CYAN` · `+700 ripple@aim R` · light |
| `gradientdescent:b` (Local Minimum) | as `gradientdescent`                             | —                                                             | as `gradientdescent` · `zone@aim R/held 3.8 s FLAME alpha 0.4`      |
| `tokenstorm`                        | `hex^1.4 0.25/R CYAN`                            | `ripple@self 1.2/300 CYAN` · `chain: laser 0.05/200 CYAN`     | `hit: ×1 bit 0.08/300 CYAN`                                         |
| `firewall`                          | `hex@self 0.9/R CYAN`                            | `hex^0.9~ 0.9/held 6 s CYAN alpha 0.5` · `ripple@self R/400`  | `hit: ×2 spark CYAN`                                                |
| `firewall:b` (Burn-In)              | as `firewall`                                    | as `firewall` · `ring@self R/held 4 s FLAME alpha 0.4`        | as `firewall`                                                       |
| `hallucination`                     | `ring@self R/R VIOLET` · `ring@self R·0.8/R CYAN` | `shock@self R/400 VIOLET` · light · `×6 bit 0.1/400 CYAN`    | `hit: loop^2.2 0.3/900 VIOLET` (dizzy)                              |
| `hallucination:b` (Deep Dream)      | as `hallucination`                               | as `hallucination`                                            | `+350 shock@self R·0.8/400 VIOLET`                                  |
| `phaseshift`                        | —                                                | `sigil@aim 1.0/240 CYAN` · `×4 streak 0.15/200` at the start  | (+240, the landing) `beam^0 0.5/300 CYAN` · light · `grid@aim 1.2/600` |
| `droneswarm`                        | `hex^1.6~ 0.15/R CYAN` ×2                        | `ripple@self 1.6/400 CYAN` (the drones are figures)           | `pulse: ×1 bit 0.08/200 CYAN`                                       |
| `droneswarm:b` (Explosive Payloads) | as `droneswarm`                                  | as `droneswarm`                                               | `pulse: burst^1 0.35/180 CYAN`                                      |
| `overclock`                         | `arc^1.2~ 0.6/R RED`                             | `ripple@self 1.8/400 CYAN` · `hex^0.9~ 1.0/600 WHITE`         | §5: strokes while it lasts (own hero)                               |
| `singularity`                       | `vortex@aim R/R CYAN spin -3`                    | `vortex@aim R/held 3.5 s INK spin -6` · `grid@aim R/held CYAN alpha 0.4` | `+3500 shock@aim R/350 CYAN` · light (snap out)          |
| `singularity:b` (Hawking Radiation) | as `singularity`                                 | as `singularity`                                              | `+3500 shock@aim R/400 CYAN grow -1` · `+3750 burst@aim^1 1.0/250 WHITE` |
| `scalinglaw`                        | `dashring@aim R/R CYAN`                          | `dashring@aim R/1100 CYAN` · shake 0.2 at +1100               | `+1100`: `beam^0 4.4/500 CYAN` (column) · `grid@aim R/1200` · `shock@aim R/450` · light |
| `scalinglaw:a` (Emergent)           | as `scalinglaw`                                  | as `scalinglaw`                                               | as `scalinglaw` · `+1700 shock@aim R·0.7/400 CYAN`                  |
| `backprop`                          | `caret^1.2 0.25/R FLAME`                         | `streak→^1 0.2/fly FLAME`                                     | `burst@aim^1 0.6/180 CYAN` · `hit: ×2 spark FLAME`                  |
| `backprop:a` (Batch)                | as `backprop`                                    | ×3, 0.4 m apart                                               | as `backprop`                                                       |
| `quantize`                          | `grid@self R/R FROST alpha 0.5`                  | `shock@self R/400 FROST`                                      | `hit: hex 0.6/1200 FROST`                                           |
| `quantize:a` (Two Passes)           | as `quantize`                                    | as `quantize`                                                 | `+350 shock@self R·0.8/380 FROST`                                   |
| `finetune`                          | `caret` ×3 on a ring of 0.9, 0.15/R LEAFY        | `ring@self 1.2/500 LEAFY` · `×5 heal 0.14/800 LEAFY`          | —                                                                   |
| `rollout`                           | —                                                | `pin@self 0.3/held 3 s CYAN` (flag) · `lane→ 0.5 L12/400 CYAN` · `+300 dots→ 0.08 L12/900 CYAN` | —                 |
| `rollout:a` (Rollback)              | —                                                | as `rollout`, as long as the way to the aim                   | —                                                                   |
| `rollout:b` (Slow Zone)             | —                                                | as `rollout` · `grid→ 0.8 L12/held 3 s CYAN alpha 0.5`        | —                                                                   |
| `regularize`                        | `sigil@aim R/300 VIOLET`                         | `ring@aim R/900 VIOLET` · `caret@aim^2.4~ 0.3/1500 CYAN`      | —                                                                   |
| `benchmark`                         | `ring@self` ×2 growing, R GOLD                   | `zone@self~ R/held 6 s FLAME alpha 0.3` · `grid@self~ R/held CYAN alpha 0.3` | `pulse: ×1 bit 0.08/250 CYAN`                        |
| `benchmark:a` (Broader Suite)       | as `benchmark`                                   | as `benchmark` at R·1.3                                       | as `benchmark`                                                      |
| `benchmark:b` (Gravity Well)        | as `benchmark`                                   | as `benchmark` · `vortex@self~ R/held CYAN spin -4`           | as `benchmark`                                                      |

Where the first draft was wrong, and what is built:

- **Three forks were on the wrong letter.** The second wave is Hallucination's fork B (Deep Dream), Explosive Payloads
  is Drone Swarm's fork B, and the slowing trail is Rollout's fork B (Slow Zone). Rollout's fork A is Rollback.
- **Regularize deals no damage,** so an on-hit tag never fires: a ring shows the spread and a caret the foe cast on.
- **Phase Shift and Rollout** fire as they are cast, so they have no wind-up. A directional cast's aim is not where a
  dash ends, so Rollout's marks are its content's 12 m (Enhance's extra length is not seen).
- **Scaling Law** lands 1100 ms after the release: the column, the shock and the shake come then.
- **Gradient Descent** does not say which strike is the last: the light comes with a ripple 700 ms after the release.
  Its columns are drawn at the caster's storm Blasts until 1500 ms. Local Minimum's zone is one, at the aim.
- **Second waves** come when the sim's do: Quantize and Deep Dream at +350 ms.

## 4. Impact feedback

All of this is in `apps/web/src/features/mmo/zone-impact.ts` (called from `onZoneEvents` in `mmo-zone.ts`),
`PencilFx` and `pencil-telegraphs.ts`. It uses the events that already arrive. The one wire change since is what a
lane and a sector need beside their size, in the event's `flags` (§4.5).

### 4.1 Hit sparks by element and crit

`fx.hit` gains an element and a crit form. It replaces today's GOLD-or-RED call. The element comes from the Damage
event's `a`. For physical hits from an avatar, the colour comes from the class medium of the hitting avatar (the
actor's class def, known from the slot).

| Element  | Normal hit (1 S + n T)                              | Colour                                                                     |
| -------- | --------------------------------------------------- | -------------------------------------------------------------------------- |
| physical | `burst 0.6/200` + ×4 `spark`                        | class medium: Warden `WHITE`, Strider `INK`, Tamer `OCHRE`, Glossator `INDIGO`, Cyborg `CYAN`, Emberwright `FLAME` |
| fire     | `flames^1 0.5/250` + ×3 `bit` (ash, rising)         | `FLAME`                                                                    |
| frost    | `snowflake^1 0.45/300` + ×3 `bit`                   | `FROST`                                                                    |
| storm    | `asterisk^1 0.45/180` + ×4 `spark`                  | `SKY`                                                                      |
| poison   | `burst 0.5/200` + ×4 `mote` (dripping, gravity 6)   | `POISON`                                                                   |
| shadow   | `inkblot^1 0.4/250` + ×3 `bit`                      | `VIOLET`                                                                   |

- **Hurt** (a hit on the own hero or a party member) keeps today's `RED` burst, with no element shape. "I was hit"
  stays one clear signal.
- **Crit** adds `spikes^1 1.0/220` in the element's colour behind the burst, doubles the scatter, and adds one light
  (`r 4`, 0.12 s). The light is only for hits by the own hero or on its target, so crowds do not use up the 32
  lights.
- **DOT** ticks draw only the element's scatter at half count, with no S stamp.
- **QUIET** draws nothing. **BLOCKED** draws `hex^1 0.4/200 WHITE` and no scatter.
- **Chain** events draw an `arc` (storm) or a `laser`/`strike` per the recipe of the caster's last cast.
  `castSkillFx` records the cast per avatar slot, and a recipe may name its chain stamp. The default is the `arc` in
  the element colour, 0.35 m half width, 250 ms (`SKY` when the caster has cast nothing). The Red Pen's basics each
  send a free Redline and would take the place of its mark as "the last cast", so a chain with `held` (PR E) keeps a
  window of its own, and marks every jump of that caster for that long.

### 4.2 Damage numbers

These are the DOM floaters in `apps/web/src/features/world/plates.ts`: 32 pooled elements whose `className` is set
at float time. The boss scene already pays a style recalculation every frame for rising numbers (performance.md, issue
#169). So the styles below are fixed CSS classes, and the animation stays on `transform` and `opacity` only. Numbers
are digits; the one word with a number is the barrier's.

| Case                                      | Class               | Look                                                                                         |
| ----------------------------------------- | ------------------- | -------------------------------------------------------------------------------------------- |
| own hit, normal                           | `fl e<el>`          | 27 px, thin pencil weight, element colour (`e0` ink, `e1` flame, `e2` frost, `e3` sky, `e4` poison, `e5` violet) |
| own crit                                  | `fl crit e<el>`     | 38 px (30 px on touch), bold, element colour with an ink outline (`-webkit-text-stroke` 1px), a kick of scale 1.35 → 1 over the first 120 ms |
| DOT tick                                  | `fl dot e<el>`      | 20 px, 70 % opacity, no kick                                                                 |
| others' hits (party)                      | `fl far`            | 20 px, grey; drawn only for party members' hits on the own target                            |
| hurt (own hero hit)                       | `fl hurt`           | unchanged                                                                                    |
| blocked                                   | `fl miss`           | unchanged grey                                                                               |
| taken whole by a barrier (own hit or wound) | `fl miss`         | "Absorbed n" / "Chặn n", `n` the soaked amount (`zone.float.absorbed`); party hits keep `far` |
| own story companion's hit                 | `fl ally`, `ally crit` | 22 px (28 px crit; 19 and 24 on touch), the gold of Corvin's trim, a little under the hero's; at most one each 0.5 s, with a `slash` stroke on the target |

A number never says 0: a `value` of 0 shows what a barrier soaked (the event's `b`), or nothing (`damage-label.ts`).
A story companion's hits (`event_flags::BY_COMPANION`) draw a burst in his gold on every target, spend none of the
hero's on-hit stamps and cause no crit-kill pause.

A hit with no row here draws no number. "Blocked" is the own hero's hit being blocked, or a blow the own hero
blocks. The element classes set the colour and a thinner 2.6 px outline; `e0` ink also takes a paper outline, because
the pen outline of the other numbers would swallow it. The crit kick is a CSS keyframe on `transform`. The number's
place is an inline `transform`, so the keyframe adds to it (`animation-composition: add`); a browser without that,
and `prefers-reduced-motion`, show no kick, only the size.

### 4.3 Hit-stop and camera shake

**Setting.** A new switch in Settings, under Graphics: **"Screen shake and hit pause"**.

- It is stored as `impactMotion: boolean` in `MmoSettings` (`apps/web/src/features/mmo/mmo-settings.ts`).
- It defaults to on. It defaults to **off** when `prefers-reduced-motion: reduce` matches at first load.
- The text goes in the i18n keys `mmo.settings.impactMotion`, `…Hint`, `…On` and `…Off`, with `en` and `vi`.
- When it is off, shake and hit-stop are both skipped. Sparks and numbers stay.

**Hit-stop** is visual only. Simulation, prediction, input and the camera never stop.

- `PencilView` gets `pause(ms)`. While it runs, the `dt` given to `PencilFx.update`, to figure animation and to the
  floaters is 0. The camera follow and the world clock keep running.
- **Triggers:**
  - an elite kill: 60 ms;
  - a boss kill: 110 ms;
  - a crit that kills a monster: 40 ms.

  In every case the killer must be the own hero. The killer is the MonsterDied event's `other`.
- **Limits:**
  - at most 120 ms per pause;
  - at least 400 ms between pauses;
  - never while the camera is `still`, and never while the own hero is dashing or leaping (the `DASHING` flag).
    `pause()` returns false for the first two; the view does not see the hero's flags, so the trigger (PR B) does not
    ask during a dash or a leap.

**Shake** uses the existing `camera.shake`. New values take `max(current, new)` and never add up.

- **Triggers:**
  - the recipe's `shake` at release (Inkfall's: when its blot lands, 900 ms later), for the own hero only. The
    values are in §3; the largest is 0.2;
  - an elite kill: 0.22;
  - a boss kill: 0.35;
  - a boss telegraph resolving with the own hero inside it: 0.25.
- **Limits:** amplitude at most 0.4. The camera's offset is `shake² × 0.35`, so at most 0.056 m. Decay stays at
  2.5 a second.

### 4.4 Elite and boss kill burst

This runs on MonsterDied (3) for a slot whose flags carry `ELITE` or `BOSS`, wherever the killer is. Hit-stop and
shake only happen when the killer is the own hero.

| Rank  | Strokes                                                                                                                  | Cost      |
| ----- | ------------------------------------------------------------------------------------------------------------------------ | --------- |
| elite | `ring@x,z 2.4/450 WHITE grow 1` · `inkblot@x,z 1.4/1200 INK` · ×10 `streak` radial (out 6, life 350) · ×6 `bit` · light   | 2 S + 16 T + L |
| boss  | the elite strokes ×1.5 size · `shock@x,z 4/500 INK` · `spikes^1.5 2.2/300 GOLD` · ×16 `streak` · ×10 `bit` · light       | 4 S + 26 T + L |

### 4.5 Boss and elite telegraphs

This is new: the client draws every Telegraph event (0). It follows story §8 and bosses.md.

- **Circle** (`value` 0): `warnring` at `x, z`, with size `a` and life `b` seconds.
- **Lane** (`value` 1): `warnlane` from `x, z` (the monster), with length `a` and life `b`.
  - The direction is not on the wire: `other` is the avatar aimed at, not an angle (`systems/specials.rs`
    `wind_up()`). A special sets the monster's yaw
    to the lane's direction and keeps it through the wind-up, so the lane turns with the drawn yaw. With the monster
    not in view it points at `other`.
  - The event's `flags` carry the lane's half-width in decimetres, rounded up, so the drawn lane is never narrower
    than the hit (issue 288; `systems/specials.rs` works it out from the special's params). A circle carries 0.
    - **Charge:** the monster's radius, an avatar's (0.36 m) and 0.3 m.
    - **Shot:** its `r` and an avatar's radius. A boss's two side shots leave at 0.3 rad, so its lane adds how far
      they spread over the 0.9 m drawn.
    - **Volley:** a shot's reach, and how far the outer shots are from the middle one at the lane's 9 m. One lane
      covers the whole fan: it is the fan's outer bound, wider than the hit near the monster, and it also covers the
      gaps between shots.
- **Sector** (`value` 2): `warnfan` round `x, z`, with radius `a` and life `b`. It turns with the monster as a lane does. `flags` are the whole
  degrees it opens to each side, and the sim hits in those same whole degrees. A `slam` with an `arc` sends it. Its end is a `shockfan`, which
  stays inside it.
- **Every sender.** The event also announces plain monster swings, boss phase bursts (with no sender), guards,
  frenzies and summons. All are drawn. A death of the sender removes its shapes with no resolve.
- **The look of the shape** (`life` runs from 0 to 1 over the countdown):
  - **Border.** A thick ink border at 7 % of the radius, at least 0.25 m, in `INK` at full alpha. It is never
    thinned. It is the one stroke that must read on a phone.
  - **Hatching.** Diagonal hatching in `RED` fills from the rim inward as `life` rises, so the safe moment shows as
    the hatch reaching the centre. The spacing tightens from 0.5 m to 0.2 m.
  - **Final 150 ms.** The border doubles in weight and the hatch goes solid, at alpha 0.55.
  - **Resolve.** When the countdown ends, the client spawns a `shock` in the same size, `INK`, 300 ms.
  - **Elites.** An elite's telegraph uses `MUSTARD` hatching in place of `RED`. A boss's keeps `RED`. Size tells a
    boss apart. Every other sender is drawn as a boss, in `RED`.
- **Phone readability:**
  - The drawn radius is at least 1.5 m.
  - The ground decal sits above the ground pencil hatch and below figures.
  - The `warnring` shader keeps the hatch line width at 1.5 screen pixels or more at the Low render scale (0.55),
    by widening it with the uv derivative `fwidth`.
  - `fwidth` is available in WebGL2 and ANGLE Metal. It needs no extension in GLSL ES 3.0.
- **Budget.** At most 16 telegraphs live at once. More is a design bug and is dropped, oldest first. They come from
  the reserved band (§6.2).

The audio cue in `zone-audio.ts` stays as it is.

### 4.6 The Bristlehog's moves

`pencil-moves.ts` (`MonsterMoves`) draws them from the Telegraph, Special and winded Miss events and from the figure as it
is placed each frame, so every stroke starts at its body. Any figure of the archetype `bristlehog` has them. The other
monsters with moves of their own are the Ink-Horned Warden (§4.7) and those of §4.8.

| Move | Wind-up | Move | End |
| --- | --- | --- | --- |
| Quill roll (`charge`) | it stamps, leans back, its quills rise (pose 7); from 62 % a ball turning faster on the spot (pose 8), `puff` and `scrap` behind it | the ball turns by the metres it moves; `scratch` every 0.8 m, dust every 0.55 m, a shed quill every 1.6 m; the lane has no `shock`: what is left of it stays ahead of the ball | missed: on its back, feet up, `dizzy` stars for the pause (pose 9). Hit: 9 quills break off, it stands bare (pose 11) |
| Quill burst (`slam`) | it crouches, the crest rises in three rows and shakes (pose 10), dust off its feet, the usual circle | about 9 quills per metre of radius fly from the body to the circle's edge and half as many inside it; no `shock` | they stick for 0.7 to 0.9 s and fade; the hog is bare and its quills grow back in 1.2 s (pose 11) |

- The quills are a book of their own (`pencil-quills.ts`), written behind the pool. An elite's circle and lane are larger
  by the sim's rule, and the number of quills follows the radius.
- Nothing is made in a frame. `scrap` and `puff` are thinned by the Graphics setting; quills and tracks are not.
- A rolling hog is redrawn every frame, not on held drawings: it turns too far between two of them.

### 4.7 The Ink-Horned Warden's moves

The boss `overdrawn_colossus`. `horned-warden-moves.ts` (`HornedWardenMoves`) does the same for its archetype `colossus`, with
marks of its own (`horned-warden-fx.ts`: `rake`, `wingring`, `inkburn`, `hornlane`, `ghostline`). It is drawn only as meshes, and the poses are
clips of them (poses 12 to 17 in `baked/clips.ts`). Rules, areas and times are the sim's: the edge of a mark is the edge of what hurts.

| Move | Wind-up | Move | End |
| --- | --- | --- | --- |
| Blow | – | `rake`, four furrows of its claw to its full reach, as the claw passes the middle of the swing | dry scratches, gone in 1.5 s |
| Slam | it rears, wings up (pose 12), the usual circle | `wingring` to the circle's edge: the ribs of both wings at its sides, its claws ahead; 8 puffs | spent for 1.2 s; the cracked ring fades in 3 s |
| Charge (from 55 % health) | head down, a claw scrapes (13); `hornlane` along the lane, an inked and a pencilled furrow whose barbs run ahead, which turns with it | pose 14 by the metres it moves; two skid tracks, speed lines, dust | a smudge across its way; missed: winded for 1.3 s (15) |
| 55 % health | – | it calls for 1.4 s (16), three `crack`; from here its wire horn burns | its helpers come as before |
| 25 % health | – | it stomps (17); `inkburn`, the 5 m hazard for its 6 s, two drawings in turn every 0.4 s | a pale smudge. 50 s later a red ring at its feet and a `scrawl` over its head, and it stands in its wild idle |
| Death | – | it folds down (pose 5, on a clock of its own; its body stays to the end of the clip, as in §4.8) | `ghostline`, the line it was drawn with, rubbed out in 4 s |

- A phase is read from its health, and the 50 s are counted on the client: the wire tells of neither. A boss first seen
  after a phase began shows no mark for it, and no wild idle; its horn burns all the same.
- The call is as long as its clip. The sim knows nothing of it: a move or a step cuts it short.
- The burning horn and the wild idle are bits 8 and 16 of `PencilEntity.extra`, set on the client. The idle changes under a
  move or a walk, where nobody sees it change.
- The hazard has the sound of a poison cloud (`hazard:cloud`). The other sounds are those every monster has.
- `inkburn` and `hornlane` say where not to stand: they are in the reserved band and never thinned.

### 4.8 The monsters with one or two attack clips

`strike-moves.ts` (`StrikeMoves`) times the clips of nine monsters: the four of `baked/drawn-monsters.ts` and the five of `baked/beasts.ts`.
The blow of a clip is at its middle: the wind-up plays up to there, however long the content makes it, and the rest follows the blow.

| Monster | Special | Mark | Moves |
| --- | --- | --- | --- |
| Plumb-Knight | `slam`, `arc` 150 | sector, 3.0 m | the cleave; `shockfan` |
| Charcoal Hound | `charge` | lane, 6 m | it crouches to 36 % of the clip, is in the air by the metres it moves, and its teeth shut at the end; `puff` where it springs and lands |
| Lock-Box | `slam`, `arc` 70, `stun` 0.6 s | sector, 2.6 m | the lid's snap; `shockfan` |
| Blot-Ogre | `slam` | circle, 4.0 m, 1.5 s | both fists; `shock` and 8 `puff` |
| Sketch-Wyvern | `slam`, `arc` 150 | sector, 3.4 m | a sweep of the wing (pose 18); `shockfan`, `puff` and `streak` in `CHAR` over the sector |
| Charcoal Manticore | `charge` | lane, 10.5 m | `brace`, then leaps by the metres it moves, a `puff` at each landing; after a miss it stands `winded` for 1.2 s, after a hit its claws come down |
| Ink-Drake | `cloud`, `burst` | circle, 2.5 m, 1.2 s | the neck goes back and forth (pose 20). 0.3 s before the end an `inkdrop` leaves its mouth and lands as the sim hits; `inkpool` for the 4 s |
| Crosshatch Fiend | `slam` | circle, 3.2 m | both fists; `shock`, `puff` and 6 `crack` in its red, out to the edge |
| Tatter-Cloak | `cloud`, `burst` | circle, 2.4 m, 1.2 s as an elite | it draws the seal (pose 19); `inkburn` in `RED` for the 3 s |
| Tatter-Cloak, near | `shot` | the short lane of a shot | it throws the quill (its attack clip); the sim's arrow flies |

- **The Lock-Box is a chest** until it stirs: it moves, winds up, bites or is hurt. Until then it has no plate, bar, ring, outline, map dot or quest glow,
  and no skill key, Tab or touch Attack picks it. At full health and still for 5 s it is a chest again. Only the client hides it: the wire tells of it
  as of any monster.
- **`inkpool` and `inkburn` are as wide as the hazard hurts** and in the reserved band. The sim's own mark of that hazard is then not drawn
  (`StrikeMoves.drawsCloud`). A player who comes in view after the telegraph sees the sim's mark instead.
- **Their deaths take 0.8 s.** The sim frees a body after 0.4 s, so `mmo-zone.ts` keeps up to 8 of them for the rest, as figures in no slot.

### 4.9 The Warden's branches

`apps/web/src/features/mmo/branch-fx.ts` (`BranchFx`) draws what lasts or has a number in it, from the owner message, event 50 `Placed`, casts
and blasts ([mmo.md](../specs/mmo.md) §15.14). It keys on the content's params (`cash`, `wave`, `pickUp`, `free`, ...), never on a skill's
number. The seven shapes are in `branch-glyphs.ts`, on the effect page `warden` (§6.5).

**Each branch has a shape, so colour is never needed:** boards and bricks are the Wall, ruled lines and tally strokes the Ledger, tongues of flame the Oath.
The icons follow the same rule.

| What | Drawn as |
| --- | --- |
| Debt on a foe (own) | `tally` beside its head, on the side away from the hero: red strokes in fives. At 5 they stand on a slip of paper, at 10 in a red ring of rays (and 1.15 and 1.35 times as large). At least 38 CSS pixels high. Each stroke pops it. Past 10 it stays full. |
| About to lapse | the strokes shake and break up, the last seconds before the sim drops them |
| Collected | the number over the foe ("Collected 7") and strokes that fly to the hero, more and larger with the number; `redRule` through the foe when somebody else collects |
| Debt on you | the same tally reversed (pale on dark red, with a point down) over the **writer**, and `#debts` under the own frame: the count, the writer's name, the most first, four at most. Strokes too on a desktop; a phone has room for number and name. |
| Call It In is back | its slot glows as for a proc, with a sound |
| A fire line | `fireline` on the ground and up to 6 `pyre` along it, for as long as the sim says; drawn on in 0.25 s, burning down in the last 1.6 s |
| Whose it is | own: two drawn edges with ticks of flame. A stranger's: thin and pale. An enemy's: heavy dark edges and crosses all along, as danger tape. An enemy is who the hero duels or may be hurt by (PK state, a red or orange name), or who struck the hero in the last 30 s. |
| Somebody is dragged across | `pyre` ×3 and a ring where the line was crossed |
| Taken up | the lines go out, sparks run to the hero, and a flame for each large wave loaded circles its head; the number is also on the Attack slot |
| A wave | `wavecrest`, as wide as the sim's wave: the large one from the load, the small one of the brand's swings |
| Keep the Door | `doorfoot`, an arc of chalk bricks, and five standing `doorboard` ahead. Gold with rays for the free time of the row (0.9 s), then white. They crack and darken by what was soaked. |
| A blow caught in the free time | a gold flash on the boards and a ring |
| The shove | `shockfan` ahead, its reach, dust and shake by what was soaked |

- **Never thinned:** the own lines, an enemy's lines, tallies and barriers. Beyond 150 tongues in view, a stranger's line keeps one.
- **Kept:** 128 lines (the farthest that is not the hero's goes first), 8 barriers of others, 12 waves; drawn to 48 m. All arrays are made once and nothing is
  allocated per frame. The HUD list is a new array only when a number in it changes.
- `pnpm e2e warden-fx` plays all of it on the real server and films it.

### 4.10 The Glossator's branches

`apps/web/src/features/mmo/gloss-fx.ts` hands what the zone knows to one file a branch (`gloss-red.ts`,
`gloss-guard.ts`, `gloss-blank.ts`, the shared pieces in `gloss-kit.ts`); the shapes are in `gloss-glyphs.ts`, on the
effect page `glossator` (§6.5), the HUD list of corrections in `gloss-ui.tsx`, icons in `gloss-icons.ts`, sounds in
`gloss-sounds.ts`. As §4.9, it keys on the content's params and skill keys.

**Each branch has shapes and a colour family of its own:** round signs and heavy strokes in bright red (Red-Pen), ruled
lines, drafting brackets and an eraser in graphite and blueprint blue (Sketch-Guard), torn paper with handwriting in
green-ochre (Blank Page).

| What | Drawn as |
| --- | --- |
| Corrections on a foe (own) | `corrections` beside its head, on the side away from the hero: three round slots in a fixed order, **cut** (two slanted slashes), **red** (a solid drop), **ring** (a hollow circle with an overshooting end). Held: a solid red disc, the sign in paper white. Missing: a dashed graphite rim with the sign faint inside. Not Debt: that is strokes in fives on a square slip. |
| All three | a paper plate behind and a pulsing red loop round the row, a flash on the foe, a two-bell sound, and the Strikethrough slot glows while its ink suffices |
| A new correction | its slot pops; `corstamp`, the sign alone, lands on the foe, larger after Hand It Back |
| About to lapse; lapsed | the row shakes and flickers; crumbs and a falling note |
| A finisher | `redverdict`: as many heavy red strokes as corrections spent, drawn one after another, with three also a grade circle, a ring and a shake; the multiplier rises ("×2.6") |
| The Red Pen's last strikes | `redverdict`'s cross in a circle at each Blast; several on one foe stand beside each other |
| Redline's copy and pull | red bars from the foe to the one that gained, or from the one that lost to the target |
| The Blotch (event 50) | `redpool`: a wet red puddle with the drop in it. Own: a bright edge; a stranger's: pale; an enemy's: heavy and dark with tape. It dries in cells in its last second. |
| Corrections on you | the mark reversed (a dark plate with a point down) beside the **writer**, and `#marks` under the own frame: the three signs and the writer's name |
| Own soldiers | `soldierfoot`, four blue drafting corners under each |
| Wall | `ruleline`, a ruled line with ticks through the swordsmen and past them; it flashes as they snap to |
| Volley | `volleymark`, a bracket with three arrows over each own archer; all flash as they fire, with one twang |
| Which soldier Rub Out takes | `erasetag` over the weakest own soldier, once one is under half its life and Rub Out is on the bar |
| Rub Out | `rubbed`, an eraser sweeping over the spot, graphite crumbs and a pool; with Share the Ink, over the soldier that went, with blue strokes to the others |
| Ink held by soldiers | the right end of the Wet Ink bar is hatched blue by what the standing soldiers took from the maximum |
| Wet Ink drying | the bar's fill turns pale and broken; a Blank Page also gets a dotted line to its oldest Word, which grows |
| A Word that mends | `pageword`: a small torn patch with handwriting, and a double ring **at the radius that mends**. Another of the party: the same, quieter; a stranger's: thin and pale; any Word of an enemy's: a red broken ring with crosses. |
| It is read | a ring, and green crosses and bars rising from every one of the party standing in it |
| Stand By You | `stetring` under the shielded one: four stet dots close in, then a ringed barrier for its time |

What the client has to guess:

- **Whom Stand By You shields:** no event says it. The client takes the one with the least life of the caster and its party
  in reach, as the sim does, from the life it last saw. A stranger's stet marks nobody.
- **Corrections** are told to their writer and to who wears them. Nobody else sees them.
- **Formations** are told to their owner only: another hero's Form Up is a ruled line that flashes once through its swordsmen.
- **Which soldier is weakest** is worked out from the drawn life share, a swordsman counting 1.4 of an archer.
- **Other heroes' Words** are kept from their casts, without Palimpsest's and without a hidden fork of somebody out of view.

- **Kept:** 8 stamps, 12 verdicts, 32 puddles, 32 Words of others, 4 stet rings, 24 own and 48 other soldiers. All records
  are made once; a frame or an event allocates nothing but a rising number and the HUD list when it changes.
- `pnpm e2e glossator-fx` plays it on the real server with the level 60 builds and films it.

### 4.11 The Emberwright's branches

`apps/web/src/features/mmo/ember-fx.ts` (`EmberFx`) draws what lasts or has to be read, from the owner message's resource switches
([mmo.md](../specs/mmo.md) §15.14), event 50 `Placed`, casts, blasts, chains and blows. It keys on content (the params of a row, the keys of
the six new skills), and has one part per branch (`nib-*.ts`, `frost-*.ts`, `kiln-*.ts`) over a shared kit (`ember-kit.ts`) and a pool of
marks (`ember-marks.ts`). All the shapes are in `ember-glyphs.ts`, on the effect pages `emberwright` (the Kiln and the Storm-Nib) and
`emberwright-2` (Frost-Ink; §6.5). Nibs and cold lines are event 50 as the Warden's fire lines are; the Emberwright takes the ones its own skills laid, so they are no longer drawn as fire.

**Each branch has a shape and one colour family:** the Storm-Nib iron pen nibs and violet lightning, Frost-Ink pale blue chalk and thin
ice, the Kiln orange and terracotta clay with cracked glaze. The icons follow the same rule.

**The plate** (`#ember`, under the own frame; `ember-ui.tsx`) has the words and numbers: the Kiln's shut door (casts burned, what the next
one takes, what a Vent now adds, the life the door gives at), the Temper's count and its window, vented Heat that waits, and the nibs (time
left, joined or too far, Ruled Bolt's standing bonus, the triangle). It is written when a visible value changes, never in a frame. A slot
glows when it has something ready, carries a number (hot casts on Vent) or is dimmed (Back to the Nib with no nib in reach).

| Storm-Nib | Drawn as | Heard |
| --- | --- | --- |
| A nib | `nibpin` driven into the ground over `nibfoot`, a ring that drains with its 14 s | a stab and a metal tick |
| A joined pair (12 m) | `nibwire` between them, crackling as the second goes down; too far apart: two broken stubs | a crackle |
| Ruled Bolt's charge | `nibrule`, a ruled strip 16 m long drawn along the ground as the charge runs, double edged for Overcharge. An enemy's is a red lane of crosses. Gone when the caster evades, dies or drops the cast | a rising rule; a warning for an enemy's |
| The beam, Forked Tip | `nibbeam`, thin and hard (wider for Overcharge); the fork a dimmer wire to the other nib | a crack; a deeper boom for Overcharge |
| Back to the Nib | sparks along the lunge; the nib flies after (`nibfly`) with Pull-Back | a hiss, a drag or a swap |
| Living Storm | the triangle's sides armed, hot with a chime from 80 % Heat; the strike runs along them | a chime, then the strike |
| Static Margin, Chain Lightning, Squall | their zone goes to the nib it stays on; the nibs they use flash | |

| Frost-Ink | Drawn as | Heard |
| --- | --- | --- |
| Frost Rule, Rime Beam's line | `frostline`, a ruled chalk line with a rim that wears away with its time; a zigzag for Snap Frost, two hairlines for Crossbar | a chalk stroke |
| A foe crosses | a chime and a spark where it crossed. No event tells it: the client watches the foes in view against each line | a high chime; a lower one when the foe is caught |
| Snap Frost | `frostcrack`, the ice crack where the line was | a crack |
| The Temper | `frostpips`, chalk rings at the feet, filled with each change; rays when the next change freezes; a red cross when a change would be lost to the lockout | a tick, a chime when ready |
| The Freeze | a crystal bloom and `frostshell` round what it caught | a chord |
| Hammer-Tap | `frosthammer` sweeping `frostsweep`; splinters for a Chill eaten, a brighter burst for a Freeze. No event tells it: the foe's statuses just before the blow do | a ring; a brittle shatter |

| Kiln | Drawn as | Heard |
| --- | --- | --- |
| The door shuts | `kilnshut` slams over the hero; `kilnring` stays at the feet, a brick for each cast that burned, the life above the 30 % floor inside it | a heavy door; a brick for each cast |
| Near the floor | the ring beats red; the Vent slot glows | a heartbeat that quickens |
| Vent | a burst and a column of bricks (`kilnchimney`, `kilnbrick`) as tall as the casts | a roar scaled by the casts |
| The floor gives | grey crumble | a dull fall |
| Crackle Glaze | `kilnshell`, a crackled shell that shows its time and its cracks; others' fainter | a low hum with Heat |
| It breaks | `kilnburst` and `kilnshard` to the burst's radius; an enemy's with a red reach (`kilnreach`) | a ceramic crack; a warning for an enemy's |

- **Others** are drawn fainter and in fewer numbers; an enemy (as in §4.9) in red, with crosses where the shape has room.
- **Kept:** 64 marks (the farthest that is not the hero's goes first), 8 charges, 16 shells; drawn to 40 to 56 m; strangers' marks are
  thinned beyond 20 to 24 in view, 8 to 10 at Graphics Low. All records are made once.
- **Not told to the client**, so not drawn: another player's Overheat and Temper. A stranger's broken Crackle Glaze without a burst stays
  until its time is over. A foe crossing a line and a status eaten by the hammer are the client's reading and can miss.
- `pnpm e2e emberwright-fx` plays it on the real server and films it.

### 4.12 The Tamer's branches

`apps/web/src/features/mmo/tamer-fx.ts` hands what the zone knows to one file a branch (`tamer-pack.ts`,
`tamer-beast.ts`, `tamer-lash.ts`, the shared state in `tamer-kit.ts`). Each branch also has its shapes
(`tamer-<b>-glyphs.ts`, on the effect page `tamer`, §6.5), cast recipes (`tamer-<b>-recipes.ts`), icons
(`tamer-<b>-icons.ts`) and sounds (`tamer-<b>-sounds.ts`). The cords, the stance badge, the ram's lane, the pack's one
life bar and the Sketch button are drawn by §15.17's and §15.14's code. The Pointed foe, a Tandem blow, a turned foe,
the beast that falls in its Tamer's place and the pack's stance come in event 53 `PackSign`
([mmo.md](../specs/mmo.md) §15.17).

**A shape and a colour family a branch:** many small paws and loose quick strokes in warm grass green (the Pack), one
heavy hand with thick charcoal in dark brown and amber (the Great Beast), a whip, knots and hooks in pewter and rust
(Lead-Lash). An enemy's is always dark red and barbed.

| What | Drawn as |
| --- | --- |
| Who is Pointed (own) | `pointmark` over its head: a paw over a chevron (Pack), a heavy hatched wedge (Beast), a hook on a loop (Lash). Another Tamer's is small and pale; the hero's own mark hides another's on the same foe. |
| A Tandem blow | `tandemhit`: two heavy strokes crossing on the foe over a flash. Own: large, a small shake, "Tandem!" over it (at most every 1.4 s), two claps and a bright fifth. Another's: smaller and quieter. |
| An enemy Tamer's blow that reaches players | `foering`, a broken dark red ring with barbs where it lands |
| Fan Out, going out | `packarrow` from the Tamer to each companion, following it; two rising whistle notes |
| Closing in | arrows fold from each companion onto the Pointed foe; two falling notes |
| The pack out | `packmark` under each companion: three loose arcs, a paw walking outward in each |
| The pack in | a thin closed ring with three wedges pointing in under each companion, and paws pointing in round the Pointed foe. Own: it flickers pale when under 15 Rapport are left. |
| Enough Rapport to close in | the Fan Out slot glows |
| The pack falls together (one life) | `packpaw` prints scatter from each |
| Ram | `tmbskid`, heavy chevron gouges behind the beast; `tmbsplat` under each foe struck in the lane; a drum roll and a thud |
| Back to Back | `tmbback`, a half-ring on the far side of each end, so the two close round the pair: thick while a blow would be split, thin and broken when tied but too far. A flash and a muffled clap for a split. |
| One Life Between Two | the beast bursts into ink, a pale line (`tmbthread`) runs back into the hero; two heartbeats and a tearing page. Own: a shake, and `tmbgone` under the hero while the beast is gone. |
| The Lead | `leadknot`, a slip knot closing round the far end of the cord (smaller when several close at once); a whip crack, a creak while the own line is near its break |
| A line can be reeled in | `lashchev`, chevrons along the cord pointing back; the Reel In slot glows, a soft tick |
| Set Them On | `lasheyes`, red scribbled eyes over the turned foe, and `lashjag`, a jagged stroke to the one it goes for; a reed snarl. The slot glows while a held foe is not resting. |
| Whipcrack on a held foe | `lashring`, whip strokes round it, and the crack doubled |
| Reel In | strokes hurrying along the cord, a dust arc where it lands; a rising zip and a snap |
| The Whole String | five cords fanned from a knot in the hand; the knot stays while two or more are held |

What the client has to guess:

- **Which foe each companion takes** is not told: the arrows going out follow the companion.
- **Rams' knock-downs** are not told: any blow of that Tamer in the lane during the charge splashes.
- **A split blow** is a blow on one end of a braid within reach; a damage-over-time tick on the beast looks the same.
- **The Pack's fall** is two companions of one Tamer falling within 0.3 s.
- **Resting foes** (Set Them On) are the client's memory of its own turns and casts.
- **Another Tamer's branch** is learned from its casts and signs; before that its lines wear no knot and its Pointed
  mark is a plain chevron.

- **Budget:** The Whole String holds more than the six held marks of §6.1 (a knot and chevrons on five foes, the knot in
  the hand, eyes and jagged strokes): they are gameplay.
- All records are made once; a frame or an event allocates nothing but the "Tandem!" word.
- `pnpm e2e tamer-fx` plays it on the real server with the level 60 builds and films it.


## 5. Resource on screen

From the last column of [classes.md](classes.md) §9. These are held quads, put every frame, only for the **own
hero**: other heroes' resources are not in the snapshot. Each one is one or two `put()` calls with fixed arguments,
so there is no allocation and no particle.

| Class       | Resource  | World effect                                                                                     | Quads                    | Low                         |
| ----------- | --------- | ------------------------------------------------------------------------------------------------ | ------------------------ | --------------------------- |
| Warden      | Barrier   | `ring` around the boots, `WHITE`, drawn 1.1 m wide. Alpha 0.35 + 0.65 × min(1, Barrier / 25 % of max life). A short `ripple` when it goes (broken or run out: the owner state does not tell them apart), 2 `spark` when a hit takes part of it | 1 H (+1 S or 2 T)        | sparks thinned              |
| Emberwright | Heat      | `scorch` (`inkblot`, `CHAR`) under the hero, size 0.5 + 0.8 × Heat/100, alpha 0.45. At Overheat, one `puff` `ASH` rises every 400 ms | 1 H + 1 T / 400 ms   | puff thinned                |
| Strider     | Breath    | while Steady (Breath ≥ 80 %, or the line Precision and Fletcher's Patience lower it to; or for Tumble's 2 s and Hawk's Eye's 8 s), `puff` `WHITE` at the collar (`dy` 1.5) every 1.2 s, and `dots` 0.06 × 5 m ahead along the facing, alpha 0.5 | 1 H + 1 T / 1.2 s | `dots` kept, puff thinned |
| Cyborg      | Compute   | When Compute reaches full: one `grid 1.0/400 CYAN` flash under the hero. While Overclock lasts (10 s), one `streak` `CYAN` every 300 ms | 1 S per fill, 1 T / 300 ms | streak thinned |
| Tamer       | Rapport   | `paw` dabs on a ring of 0.9 m round the boots, one per 20 Rapport (0–5), `OCHRE`, alpha 0.7; a new one is bright for 300 ms; on Bold Strokes they rush in to the hero. No Tandem flash: a Tandem strike is a plain Damage event | up to 5 H | up to 3 H |
| Glossator   | Wet Ink   | with `n` = 5 × ink / max (the resource is a 0–100 fill, not stacks): one `mote` `INDIGO` falls from the hand (`dy` 1.1, gravity 9) every 1400 − 200 × `n` ms, and `inkblot` 0.15 + 0.08 × `n` under the hero, alpha 0.5. And the Words (§3.7), up to 8 | 1 H + 1 T / interval, + 1 H a Word | Words never thinned |

The Barrier ring and the Glossator Word quads count against the reserved band of §6.2. The Words are outside the six
held marks of §6.1: they are gameplay, and the sim allows eight. They are placed by
`apps/web/src/features/mmo/resource-fx.ts` through `PencilView.heldMarks`, which the view calls each frame after it has
packed the particles. `put()` takes the point of the shape's life to draw (0.5): a vendored shape drawn at 0 is only
half formed. A held quad takes one of the 900 slots left after the particles, whatever its band.

## 6. Budget

### 6.1 Strokes per effect

A stroke is one quad: a particle or a held `put()`. Counts are at the most, for one cast, with all of its phases
together.

| Effect                        | High (density 1) | Low (density 0.45, wind-up skipped for others) |
| ----------------------------- | ---------------- | ---------------------------------------------- |
| basic skill                   | 8                | 4                                              |
| core, defensive, mobility     | 14               | 7                                              |
| mastery                       | 18               | 9                                              |
| ultimate                      | 28               | 14                                             |
| held marks of one hero        | 6                | 6                                              |
| hit spark, normal / crit      | 5 / 11           | 3 / 5                                          |
| elite / boss kill             | 18 / 30          | 9 / 15                                         |
| telegraph                     | 1                | 1                                              |
| resource effect (own hero)    | 6                | 4                                              |

Recipes in §3 meet this budget. PR A adds a debug-only check, behind `VITE_DEBUG_TOOLS`, that counts the strokes of
each recipe at load and logs any recipe over its category's budget. It counts `onHit` for one monster struck,
`pack` for three companions (one if `solo`), `sprung` for one trap, and
the Low column as another hero's cast is drawn at Graphics Low: no wind-up, no `dashring`, `dots` or `sheet`, thin
strokes ×0.45. A pulse counts once, like an on-hit stamp, and the
check also logs a cast that holds more than 6 marks. It also counts one Blast of `falls` and one jump of a chain, and
leaves out `others` stamps at High. Since PR E no recipe of any class is over. The class kits (issues 260 to 264)
landed after this design's tables were written: where a table names a skill they cut, or misses one they added, the PR
that writes that class's recipes goes by `content/`, as PR C did for §3.3 and §3.4.

### 6.2 Pool sizes and the allocation rule

- `MAX` stays 900 quads (900 × 16 floats = 57.6 KB, one buffer) and `MAX_LIGHTS` stays 32.
- The pending-stamp ring holds 96 entries and the on-hit windows one record per avatar slot. Both are allocated in
  the constructor.
- **The allocation rule.** `spawn()` gets a priority, so a crowd's decoration can never block a telegraph:

| Band      | What                                                          | May spawn while `live` is below |
| --------- | ------------------------------------------------------------- | ------------------------------- |
| reserved  | telegraphs, own hero's held marks, Words, Barrier ring        | 900                             |
| normal    | S-class recipe stamps, hit bursts, kill bursts                | 780                             |
| decor     | every THIN scatter, other heroes' wind-ups                    | 640                             |

The band is the last argument to `spawn()`, after the options, defaulting to normal. A full band returns `null` as
today, and callers already treat `null` as "skip". In PR A the target mark and the quest glow take the reserved band,
and a recipe's `word`, `warnring`, `warnlane` and `warnfan`.

### 6.3 Distance and crowd rules

- **Own hero and party:** full recipe.
- **Other heroes within 30 m:** full recipe, wind-up only at Medium and High.
- **Other heroes beyond 30 m:** only the release stamps. No scatter, no impact.
- **Other heroes beyond 50 m:** nothing (they are behind the fog and plate cull anyway).
- Built in PR C (`castSkillFx`). Distance is measured at the cast, from the player's hero. A far hero's release
  keeps all its stamps, held ones included, and loses its scatter, on-hit stamps and pulse. A party member's cast is
  drawn as the player's own, Graphics Low included (thin strokes still follow the density).
- **Hit sparks:** at most 24 a frame. Beyond that, a hit draws only its S stamp.

### 6.4 Measuring

Run `pnpm perf:bench` (Mac mini M4, headed Chrome, Graphics Low and Auto), base against head, with
`pnpm perf:compare base.json head.json`:

- **field:** the common case, with one hero fighting packs.
- **boss:** the worst case, with telegraphs, kill bursts, many numbers and the party casting.
- **town:** should not change. A change here means a held mark leaked.

These figures must not regress: frame time p95, long frames and allocations per frame. Allocations per frame must stay
at 0. Write the result in `docs/performance.md`, with machine and method, as the repository asks.

### 6.5 Effect pages: where a new shape goes

The effect pass is a few programs, not one. Each draws the shapes of the page `core` and of one other **page**, and all
are asked for together, so they link side by side. ANGLE D3D11 (Chrome and Edge on Windows) takes much longer than in
proportion for a longer switch: on a Radeon 780M one program of 76 shapes linked in 9 s, five of 21 to 39 shapes in 2 s
([performance](../performance.md#the-effect-pass-in-pages-2026-12-04)). Phones and tablets, which compile fast and have
little GPU memory, keep one program with every shape.

| Page       | Shapes | What is on it                                                                     |
| ---------- | ------ | --------------------------------------------------------------------------------- |
| `core`     | 19     | in every program: particles, hit stamps, the plain strike, the rank rings         |
| `signs`    | 20     | **full**: the skill glyphs of §2, telegraphs among them, and the other pen glyphs |
| `reference`| 16     | the rest of the vendored shapes, the quest mark, drop beams, opening seams        |
| `monsters` | 12     | the Warden boss and beast shapes, quills                                          |
| `glossator`| 11     | the Glossator's branches                                                          |
| `emberwright` | 14   | the Emberwright's Kiln and Storm-Nib                                              |
| `emberwright-2` | 10 | the Emberwright's Frost-Ink                                                       |
| `warden`   | 7      | the Warden class's branches                                                       |
| `strider`  | 14     | the Strider class's branches                                                      |
| `tamer`    | 18     | the Tamer's branches, tether lines                                                |

**A new shape**

1. Name its page as the third argument: `registerFx('id', glsl`...`, 'strider')`. Add the id to the file's exported list
   as before (`FxType` in `pencil-fx.ts`).
2. **A class's branch shapes go on the page named after the class**: `warden`, `emberwright`, `glossator`, `strider` and
   `tamer` are there; `cyborg` starts its own. A new page needs nothing but its name. A monster's or boss's shape goes on `monsters`. A shape
   that is neither goes on `reference`.
3. **A page holds at most 20 shapes, `core` too, and there are at most 12 pages besides it.** `pnpm check` (the
   `shaders` step) refuses more, and a shape with no page. A full class page: start `<class>-2`.
4. **Keep off `core`** unless every fight draws the shape whatever the classes: it is compiled into every program.
5. A shape may call a helper of any shape registered before it: every program's source holds every shape's function, and
   the compiler drops those its switch does not call.

**How they draw.** The quads are drawn in their order, as before, in runs: a draw goes on while one program holds every
shape of it. With one page's shapes in view beside `core` that is one draw. In the Warden's effect flow (2,974 frames
logged, on these pages) a frame took 1 draw at the median, 5 at the 95th percentile and 20 at the most; a draw more is
about 3 µs of the page's time. Shapes that always come together belong on one page.

**Before a page links** its quads are left out, as every effect was while the one program compiled; `core` shapes are
drawn by whichever program is linked first. On ANGLE D3D11 a program's first draw compiles again for the GPU (up to
0.2 s for a full page), so each is drawn once off screen in the frame it is found linked (`renderer.js` `warmEffect`).

**What a page costs** on that machine, cold: about 2 s of one core for a full one, 0.7 s for a page of two (it holds
`core` too). They compile side by side, so the wait is the largest page's, while the cores last.

## 7. Build plan for step 3

Five PRs, in order. Each fits one coder. Every PR runs `pnpm check` and `pnpm --filter web build`. Every PR that
touches the sim or netcode also runs `cargo build -p rb_sim_world -p rb_sim_netcode` and
`pnpm --filter rust-api build:wasm`. None of them runs e2e, as the task asks.

1. **PR A: primitives and plumbing.**
   - Rust:
     - in `crates/sim/world/src/zone/systems/skills.rs`, write the fork (bits 0–1) and the hit delay (bits 2–7) into
       the SkillCast `flags`;
     - in `crates/sim/world/src/zone/world.rs`, update the SkillCast doc;
     - `crates/sim/netcode/src/zone/events.rs` needs a decode check only.
   - Renderer:
     - the 9 shapes go in a new `packages/renderer-three/src/pencil/skill-glyphs.ts`, imported from
       `pencil-glyphs.ts`;
     - the new colours, the spawn band, the pending-stamp ring and `pause()` go in `pencil-fx.ts` and
       `pencil-view.ts`;
     - `skill-vfx.ts` gets the phased recipe type, the `skillFxIndex` table, the on-hit windows, the `command`,
       `summon` and `rally` defaults, and the debug budget check;
     - `apps/web/src/features/mmo/mmo-zone.ts` decodes the flags.
   - Measure the first compile of the effect program in the warm-up, before and after
     ([performance](../performance.md)).
   - Extra checks: `node scripts/check-shaders.mjs`, and `pnpm perf:bench` field at Low, base against head.
2. **PR B: impact feedback and telegraphs.**
   - In `pencil-fx.ts`, `fx.hit` takes an element and a crit form, and the kill bursts are added.
   - In `mmo-zone.ts`:
     - draw Damage by element and crit;
     - draw the MonsterDied burst;
     - draw Telegraph as `warnring`/`warnlane` with the resolve `shock`;
     - trigger shake and hit-stop.
   - In `plates.ts` and `features/world/styles/ui.css`, add the number classes.
   - In `mmo-settings.ts` and the settings panel, add `impactMotion`.
   - In `shared/i18n/locales/{en,vi}.ts`, add the setting text.
   - In `docs/decisions.md`, note that telegraphs are now drawn and that hit-stop is visual only.
   - Extra checks: `pnpm perf:bench` boss and field at Low and Auto, then `pnpm perf:compare`.
3. **PR C: Warden and Emberwright recipes,** plus their resource effects (§3.3, §3.4, §5).
   - Files: `skill-vfx.ts`, and a small `resource-fx.ts` in `apps/web/src/features/mmo` that puts the held marks
     from the own hero's resource state.
   - Not in PR A, and built here with the first recipes that need them: `held` stamps (released by the buff's end or
     the next cast, §3.2) and the distance and crowd rules (§6.3).
   - Recipes for ids that do not exist yet wait for the kit PRs. Each kit PR adds its own rows in the same change.
4. **PR D: Strider and Tamer recipes,** plus their resource effects. **Built**; new with it: `pack`, `sprung`, `lands`
   and the stamp fields of §3.1.
   - Files: `skill-vfx.ts` and `resource-fx.ts`. The companion strokes hook the Pet events in `mmo-zone.ts`.
5. **PR E: Glossator and Cyborg recipes,** plus their resource effects. **Built**; new with it: `falls`, the held chain,
   `pulse.crit` and `others`. It also drew what PR D left out of Hawk's Eye and the lowered Steady line. The Tandem
   flash is still left out: a Tandem strike is a plain Damage event, and all eight event flag bits are taken, so it
   needs a wire change.
   - Files: `skill-vfx.ts` and `resource-fx.ts`. The Word held quads live in `resource-fx.ts`: one per written
     Word, with the reserved band.
   - Extra checks: the final `pnpm perf:bench` town, field and boss at Low and Auto against the base before PR A,
     with the result in `docs/performance.md`. It is run on the base once PR B and PR E are merged, not in PR E.
