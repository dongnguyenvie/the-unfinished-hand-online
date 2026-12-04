# Pen-and-pencil look port

The Brushwild look and HUD from [kevintngo/procedural-rpg](https://github.com/kevintngo/procedural-rpg) (MIT,
commit `941a4008`, credit in `THIRD_PARTY_NOTICES.md`) ported into `packages/renderer-three` and `apps/web`.

The target is the reference pictures (`docs/title.jpg`, `docs/fight.jpg`, `docs/night.jpg` in that repository).
They should look the same: the same shaders, colours, world generator and HUD.

## 1. Scope

- 3D only. The 2D pixi renderer and the arena `ThreeRenderer` were left unchanged (both were removed later).
- Shaders: pencil hatching, paper grain, ink outlines, day and night, fog, the reveal hole around the hero, the hurt
  vignette and the minimap.
- Procedural world: ground, biomes, cobblestone, trees, houses, mushrooms, rocks and the Hearthmere town.
- Figures: the humanoid (hero and townsfolk) and the creature archetypes (sproutling, puffcap, bristlehog, wisp,
  cragling, shellsnap), plus drops and missiles.
- Camera: isometric-ish chase camera. Right-drag rotates, the wheel zooms.
- Preact HUD: player frame (level, HP, mana, gold, xp), target frame, zone toast, minimap ring with the zone and the
  time of day, skill bar 1–4 plus R/F potions and evade, the menu buttons, name plates and damage numbers. Also the
  title screen with "Begin". Fonts: Alegreya, Patrick Hand and Atkinson Hyperlegible.
- One addition the reference does not have: a language picker under the title card's key help (mmo.md §18.4), styled
  by `title-lang.css` so the vendored sheets stay as they are. The HUD's words come from the web locale files, and
  `names.ts` translates the English words of the vendored world generator (hours, townsfolk roles, site names).
- Out of scope: the reference game rules (skills, loot, quests, saves, dungeons, panels behind the menu buttons). A
  small local demo (`apps/web/src/features/world/demo-game.ts`) drives the scene until server state does.

## 2. Why the shaders are vendored, not rewritten in three

The reference draws everything with raw WebGL2: SDF raymarched figures, a full-screen terrain pass and post passes
sharing a G-buffer. (The terrain pass is gone since 2026-12-03: the world is meshes that fill the same G-buffer,
[decisions.md](../decisions.md) "The raymarched world is gone". The figures are still raymarched.) Rebuilding that on three materials would change the picture, and a pixel-faithful copy was asked
for. So the reference `gfx`, `world` and `core` JS is copied as-is into `packages/renderer-three/src/pencil/vendor`
and typed TS glue is written around it (`docs/decisions.md`). The package keeps one renderer per dimension: `./pencil`
is an export of `@repo/renderer-three` (it was beside the arena renderer, removed with the arena shooter).

## 3. File map

| Reference (`procedural-rpg/src/…`)                         | Here                                                                         |
| ---------------------------------------------------------- | ---------------------------------------------------------------------------- |
| `config.js`                                                | `packages/renderer-three/src/pencil/vendor/config.js`                        |
| `core/math.js`, `core/rng.js`                              | `…/vendor/core/`                                                             |
| `gfx/gl.js`, `renderer.js`, `camera.js`, `shaderlib.js`    | `…/vendor/gfx/` (`renderer.js`: a marked `compact` start for touch pages, client.md §9.5) |
| `gfx/glsl/{common,lighting,pencil,terrain}.js`             | `…/vendor/gfx/glsl/` (hatching, paper grain, ink outline, light)             |
| `gfx/passes/{entities,fx,post,minimap}.js`                 | `…/vendor/gfx/passes/` (`minimap.add` patched to write in place, the disc cached) |
| `gfx/passes/world.js` (raymarched the world)               | `…/pencil/terrain-mesh/shaders.ts` and `mesh-props/`: its paint, light, water and sky on meshes |
| `gfx/archetypes/{humanoid,critters,missiles}.js`           | `…/vendor/gfx/archetypes/` (cyborg and device archetypes dropped; humanoid kit 6, the Tamer's hat, satchel and lash, added in one marked branch) |
| (none: brushwild-online's own)                             | `…/pencil/pet-archetypes.js`: the Tamer's four companions (`docs/content/variety.md`), drawn with the vendored shader library |
| `gfx/worldTextures.js`                                     | `…/vendor/gfx/world-textures.js` (renamed for ls-lint)                       |
| `world/{world,worldgen,biomes,props,sites,finds}.js`       | `…/vendor/world/` (the props' shapes apart from their paint, in `prop-shapes.js`, for `pnpm bake:props` alone; dungeon generator dropped: `pencil/dungeon-ground.ts` wraps the wasm one) |
| `game/environment.ts`                                      | `packages/renderer-three/src/pencil/pencil-env.ts` (allocation-free)         |
| `game/systems/fx.ts`                                       | `…/pencil/pencil-fx.ts` (pooled, allocation-free)                            |
| `game/content/{looks,monsters}.ts`, `classes/*`, `spawner` | `…/pencil/pencil-looks.ts` (colours and sizes only)                          |
| `game/render.ts` (scene to batches)                        | `…/pencil/pencil-view.ts` (`PencilView`)                                     |
| `game/types.ts` (entity fields the renderer reads)         | `…/pencil/pencil-types.ts` (`PencilEntity`, `PencilScene`)                   |
| `main.ts` (loop, layout of the map rect)                   | `apps/web/src/features/world/world-boot.tsx`                                 |
| `game/controls.ts`                                         | `apps/web/src/features/world/world-input.ts`                                 |
| `game/game.ts` and systems (rules)                         | `apps/web/src/features/world/demo-game.ts` (a small local stand-in)          |
| `ui/store.ts`                                              | `apps/web/src/features/world/hud-store.ts` (`@preact/signals`)               |
| `ui/hud.tsx`, `ui/components.tsx`                          | `apps/web/src/features/world/hud.tsx`                                        |
| `ui/screens.tsx` (`Title`)                                 | `apps/web/src/features/world/title.tsx`                                      |
| `ui/icons.ts`                                              | `apps/web/src/features/world/icons.ts`                                       |
| `ui/plates.ts`                                             | `apps/web/src/features/world/plates.ts` (pooled DOM, no per-frame objects)   |
| `ui/ui.css`, `ui/game.css`                                 | `apps/web/src/features/world/styles/{ui,game}.css` (as-is)                   |

Added since the port (not in the reference): worn and dropped items (`pencil/gear`,
[content/variety.md](../content/variety.md)), drawn as meshes by their own pass, with marked edits to
`archetypes/humanoid.js` (a geared figure puts away its kit) and `passes/entities.js` (one line calls the gear pass).
The gear pass repeats the shading of `entities.js`, so a change to one belongs in both.

The pencil strokes are not the reference's: `pencil/strokes.js` ([decisions.md](../decisions.md) "The new strokes are on
every figure"), by marked edits under `FORM_STROKES` in `passes/entities.js` and `passes/post.js`. `glsl/pencil.js` is as it
was and draws the ground, and everything in the Classic style.

The players' heroes are not the reference's figure either: a modelled mesh with strokes of its own (`pencil/hero`,
[decisions.md](../decisions.md) "The heroes are modelled"). Townsfolk, and heroes in the Classic style, are the reference's.

The hero preview on the character screens (`apps/web/src/features/mmo/hero-preview.ts`) is the reference's
`session.preview` (src/main.ts): the title camera in `portrait` with `shift`, plus one marked edit to `gfx/camera.js`,
`lift`, the vertical twin of `shift`, so the hero can stand over the card on a phone.

The story objects of chapter 1 (`pencil/story-props.js`) are entity-pass figures too, in two archetypes (standing and
flat), drawn from `PencilScene.props`: no shadow blob, never picked, no collision. One marked edit to
`passes/entities.js`: an archetype's `outline` thins its ink lines (1, the reference, for every other figure).

Render cost changes (marked `brushwild-online:`, [decisions.md](../decisions.md) "Pencil renderer: the output pixel
ratio is the main quality knob"): the Graphics setting (`PencilView.setGraphics`: Auto, High, Medium, Low) sets the
render scale, the canvas pixel ratio, the shadow map's size and the share of thin fx particles; Auto runs the
reference's `adapt()` to a GPU budget (65 % of a 60 Hz frame) while it settles after a zone loads, then holds the scale
in play; the pixel ratio follows the scale at settle points only (a zone load, a menu; issue 170). Past 240 thin
particles their share shrinks too (`pencil-fx.ts` `THIN_MAX`). Low is the default (`PencilView` without a setting, and
the Settings default). Figures and particles outside the view are not drawn,
and the entity billboard is an octagon.

Round 2 ([decisions.md](../decisions.md) "Pencil renderer round 2"): figures that are not too near or too large are
marched into cells of a sprite cache (`pencil/sprite-cache.ts`) and composited from them, marched again when out of
date within a per-frame budget; small figures are marched with fewer steps and one shade lay (`entities.js`, the
`vLod` lines; the gear pass keeps both lays, its items are a few pixels at that size). The minimap disc is cached in a
texture and redrawn on movement or at 4 Hz (`passes/minimap.js`, read back in `post.js`). Scalar uniforms go in
through preallocated `Float32Array`s.

Compile time on Windows ([decisions.md](../decisions.md) "Windows: the world shader in two stages", issue 119; the
world's two stages went with the pass): the entity shader's march and `entNormal` are one loop on
ANGLE D3D11 only, and there only for a figure whose GLSL is over `ONE_LOOP_GLSL` (6000 characters: the humanoid and the
story's two; `ENT_ONE_LOOP` in `passes/entities.js`, issue 170), the reference's elsewhere and for every creature. The world target is ordered sheet, gbuf, mark, lay (the reference: lay first).
`gl.js` `Program` compiles in the background (`poll()`, `KHR_parallel_shader_compile`) instead of reading its status at
once, and `Target.bind(n)` lists only the `n` buffers drawn.

## 4. Data the renderer reads

`PencilView.render(scene, realDt)` takes a `PencilScene`: the entity list, the player, the target, the hour, the
scene time, hurt and fade. Each `PencilEntity` is plain data (kind, archetype, position, yaw, scale, walk phase,
action and its progress, flash, colours, rank). A server snapshot can fill the same fields later: positions and
yaw from the instances channel, the archetype and colours from a look id. The renderer owns only `shade` and `pose`.

The HUD reads only `hud-store.ts` signals (hero, target, place, clock, slots with their cooldowns and counts, toast,
screen). Each is a primitive, so the demo writes all of them every frame and Preact redraws only what changed. A
network client can write the same signals.

## 5. Running it

`/play/?world` boots the pencil world (a lazy chunk). Without it the page boots the MMO (the arena and its
`?online` lobby were removed). The camera, the world seed (`20261123`), the day length (720 s) and the start hour (9.5) are the reference
values. Hearthmere (the town at the origin) has its four townsfolk, and the fields around it have creatures from
the biome's monster list.

| Parameter          | Effect                                                                     |
| ------------------ | -------------------------------------------------------------------------- |
| `at=x,z`           | start position (default 3.5, 6.5 in Hearthmere)                            |
| `hour=h`           | start hour, 0–24 (default 9.5)                                             |
| `view=above\|behind` | camera after the title: `above` (pitch 0.8, default) or `behind` (0.36) |
| `lite`             | the Low Graphics preset: the reference's cheaper shaders, scale 0.55, pixel ratio 1 |
| `debug`            | exposes `window.__world = { game, view }` for scripted pictures            |

Controls are the reference's: left click (or hold) to walk, click a creature to fight it, WASD, 1–4 skills, R and F
tonics, Space to evade, right-drag to turn, the wheel to zoom, Enter to begin.

The default camera after the title is the reference's `above` view, the one its screenshots use; the reference
itself starts `behind`. The hotbar follows the reference screenshot (four skills, then R and F tonics); the current
reference has one tonic and an evade slot.

## 6. Allocation

The glue follows `client.md` §0.2: batches, casters, lights, fx and minimap blips are written into preallocated
typed arrays, and plates and floaters reuse pooled DOM nodes. The vendored code still allocates a little per frame
(most likely numbers V8 boxes in `camera.update`, `adapt` and `WorldTextures.update`; `docs/performance.md`). They are accepted
exceptions, listed in `docs/decisions.md`, so the vendored files stay close to the reference.

## 7. Variety archetypes

Beyond the six reference creatures, the zone client draws every monster with its own silhouette
([docs/content/bosses.md](../content/bosses.md)). They are **not vendored**: `…/pencil/variety-archetypes.js` is
original code that uses the same `registerArchetype` entry point and the shared GLSL prelude conventions as the
reference archetypes (28 ray-marched SDF figures, no meshes, no bitmaps), and the pencil shaders draw them like any
other figure. A monster row's `archetype` key selects one; the client reads the compiled `MONSTER_LOOK` table
(`[archetype, scale, radius, height, stride, glow, three colours]`) through `creatureFromRow`, so a new monster needs
no TypeScript. `PencilEntity.extra` is a bitmask for monsters: 1 a shield (or guard) is up, 2 burrowed, which the
bulwark plate and the burrow mound read. Flying archetypes (`FLYING_ARCHETYPES`) lift a little off the ground.
The `?bestiary` page (`apps/web/src/features/world/bestiary-boot.ts`) draws every figure for review and for the
screenshot sheet `docs/content/bosses-sheet.png`.
