# Third-party notices

Code, rules, numbers and content ported into this repository from other projects. Each ported file starts with a
one-line header naming its source and pointing here (`docs/specs/mmo.md` §18.3). Add a row to the table of its
project when you port a file.

## Brushwild (procedural-rpg)

- Source: <https://github.com/kevintngo/procedural-rpg> (reviewed at commit `941a4008cf7bc64f50de5932458c148a7cbf927d`)
- Licence: MIT
- Used for: game rules (`src/game/rules`), systems (`src/game/systems`), content (`src/game/content`), world
  generation (`src/world`), the pencil shaders (`src/gfx`), the HUD (`src/ui`) and the procedural sound (`src/audio`), as planned in
  `docs/specs/mmo.md`.

The pen-and-pencil look and HUD (`?world`) came first. [docs/specs/look-port.md](docs/specs/look-port.md) maps each
reference file to its copy.

| Ported file in this repository                                                             | Source file                                                                                                         |
| ------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------- |
| `packages/renderer-three/src/pencil/vendor/**` (small changes)                             | `src/gfx`, `src/world`, `src/core`, `src/config.js`                                                                 |
| `packages/renderer-three/src/pencil/terrain-mesh/shaders.ts`                               | `src/gfx/passes/world.js`                                                                                           |
| `packages/renderer-three/src/pencil/*.ts`                                                  | `src/gfx` (renderer, camera, fx, looks)                                                                             |
| `apps/web/src/features/world/styles/ui.css`, `game.css` (as-is)                            | `src/ui/ui.css`, `src/ui/game.css`                                                                                  |
| `apps/web/src/features/world/hud.tsx`, `hud-store.ts`, `title.tsx`                         | `src/ui/hud.tsx`, `src/ui/store.ts`, `src/ui/screens.tsx`                                                           |
| `apps/web/src/features/world/icons.ts`, `plates.ts`                                        | `src/ui/icons.ts`, `src/ui/plates.ts`                                                                               |
| `apps/web/src/features/mmo/quest-ui.tsx`, `quest-marks.ts` (tracker, guide)                | `src/ui/hud.tsx`, `src/ui/guide.tsx`                                                                                |
| `apps/web/src/features/mmo/{skills-ui,character-ui,pencil-panel}.tsx`                      | `src/ui/{skilltree,panels,components}.tsx`                                                                          |
| `apps/web/src/features/mmo/skill-rules.ts`, `apps/rust-api/crates/sim/content/src/tree.rs` | `src/game/rules/tree.ts`                                                                                            |
| `apps/web/src/features/mmo/portrait.ts` (the drawing engine)                               | `src/ui/art.ts`                                                                                                     |
| `apps/web/src/shared/audio/vendor/audio.js` (changes listed in its header), `audio.d.ts`   | `src/audio/audio.js`                                                                                                |
| `apps/web/src/shared/audio/{class-voices,pet-sounds}.ts` (our sounds in its style)         | `src/audio/audio.js` (the kit, `SKILL_SOUNDS`, `BEHAVIOR_SOUNDS`)                                                   |
| `apps/web/src/features/world/world-boot.tsx`, `world-input.ts`                             | `src/main.ts`, `src/game/systems/controls.ts`                                                                       |
| `apps/web/src/features/world/demo-game.ts` (a stand-in)                                    | `src/game/systems/{player,ai,spawner}.ts`                                                                           |
| `apps/rust-api/crates/sim/content/src/{combat,items,events}.rs`                            | the data shapes of `src/game/content/*.ts`, `bounties.ts`                                                           |
| `content/*.json`, `content/text/en.json` and its `vi.json` translation                     | `src/game/content/*.ts`, `src/game/content/classes/*.ts`, `src/game/rules/stats.ts`, `src/game/systems/bounties.ts` |
| `apps/rust-api/crates/sim/world/src/rpg.rs`, `src/rpg/*.rs`                                | `src/game/rules/{stats,damage,items,loot,inventory,tree,build}.ts`, `src/game/state/character.ts`                   |
| `apps/rust-api/crates/sim/world/tests/rpg.rs`                                              | `src/game/rules/rules.test.ts`                                                                                      |
| `apps/rust-api/crates/sim/rng/src/hash.rs`                                                 | `src/core/rng.js` (`hashInt`, `hash01`, `mulberry32`)                                                               |
| `apps/rust-api/crates/sim/world/src/zone/terrain/*.rs`                                     | `src/world/*.js`, `src/core/{math,rng}.js`                                                                          |
| `apps/rust-api/crates/sim/world/src/zone/state.rs`, `world.rs`                             | `src/game/types.ts`, `src/game/game.ts`                                                                             |
| `apps/rust-api/crates/sim/world/src/zone/systems/movement.rs`, `respawn.rs`                | `src/game/systems/player.ts`                                                                                        |
| `apps/rust-api/crates/sim/world/src/zone/systems/ai.rs`                                    | `src/game/systems/ai.ts`                                                                                            |
| `apps/rust-api/crates/sim/world/src/zone/systems/specials.rs`                              | `src/game/systems/specials.ts`, `hazards.ts`                                                                        |
| `apps/rust-api/crates/sim/world/src/zone/systems/combat.rs`                                | `src/game/systems/combat.ts`                                                                                        |
| `apps/rust-api/crates/sim/world/src/zone/systems/progression.rs` (`grantXp`)               | `src/game/systems/combat.ts`                                                                                        |
| `apps/rust-api/crates/sim/world/src/zone/systems/skills.rs`                                | `src/game/systems/skills.ts`, `controls.ts` (`useSlot`), `player.ts` (`drink`)                                      |
| `apps/rust-api/crates/sim/world/src/zone/systems/behaviors/`                               | `src/game/systems/behaviors.ts`, `skills.ts` (missiles, blasts, areas, traps)                                       |
| `apps/rust-api/crates/sim/world/src/zone/systems/status.rs`                                | `src/game/systems/status.ts`                                                                                        |
| `apps/rust-api/crates/sim/world/src/zone/systems/spawner.rs`                               | `src/game/systems/spawner.ts`                                                                                       |
| `apps/rust-api/crates/sim/world/src/zone/systems/loot.rs`                                  | `src/game/systems/loot.ts`                                                                                          |
| `apps/rust-api/crates/sim/world/src/zone/systems/vendors.rs`                               | `src/game/systems/vendors.ts`                                                                                       |
| `apps/rust-api/crates/sim/world/src/zone/systems/discover.rs`                              | `src/game/systems/discover.ts`                                                                                      |
| `apps/rust-api/crates/sim/world/src/zone/systems/stakes.rs`                                | `src/game/systems/stakes.ts`, `src/game/environment.ts`                                                             |
| `apps/rust-api/crates/sim/world/src/zone/systems/hazards.rs`                               | `src/game/systems/hazards.ts`                                                                                       |
| `apps/rust-api/crates/sim/world/src/zone/systems/quests/bounty.rs`                         | `src/game/systems/bounties.ts` (the board's offer picks and pay)                                                    |

```text
MIT License

Copyright (c) 2026 kevintngo

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## fflate

- Source: <https://github.com/101arrowz/fflate>, the npm package `fflate` 0.8.3, unchanged
- Licence: MIT, Copyright (c) 2026 Arjun Barrett (the text above, with that line)
- Used for: inflating the props' file in a browser without `DecompressionStream`
  (`packages/renderer-three/src/pencil/mesh-props/pack.ts`), a chunk of its own that other browsers do not load.

## 3D models

| Files in this repository                                                                                                                                                                                                                            | Source                                                                                                                             | Author                                  | Licence                                |
| --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------- | -------------------------------------- |
| `apps/web/src/assets/models/ink_horned_warden.glb`, `apps/web/src/assets/models/ink_drake.glb` and their `.clips.bin`, `apps/web/tools/monsters/sources/cethiel.json.gz` (its skin in pieces, reshaped, with our own parts, proportions and motion) | [Cethiel's Dragon (3D)](https://opengameart.org/content/cethiels-dragon-3d)                                                        | Drummyfish, after Cethiel (OpenGameArt) | CC0 1.0 Universal (checked 2026-12-03) |
| `apps/web/src/assets/models/plumb_knight.glb` and `.clips.bin`, `apps/web/tools/monsters/sources/plumb_knight.json.gz` (its skin in pieces and parts of its clips, reshaped, with our own parts, proportions and motion)                            | [Skeleton Minion, KayKit Character Pack: Skeletons 1.0](https://github.com/KayKit-Game-Assets/KayKit-Character-Pack-Skeletons-1.0) | Kay Lousberg                            | CC0 1.0 Universal (checked 2026-12-03) |
| `apps/web/src/assets/models/charcoal_hound.glb` and `.clips.bin`, `apps/web/tools/monsters/sources/charcoal_hound.json.gz` (the same)                                                                                                               | [Wolf, Ultimate Animated Animals](https://poly.pizza/m/P1gU3Qkr9r)                                                                 | Quaternius                              | CC0 1.0 Universal (checked 2026-12-03) |
| `apps/web/src/assets/models/lock_box.glb` and `.clips.bin`, `apps/web/tools/monsters/sources/lock_box.json.gz` (the chest and its lid, reshaped, with our own parts and motion)                                                                     | [Chest, KayKit Dungeon Remastered 1.0](https://github.com/KayKit-Game-Assets/KayKit-Dungeon-Remastered-1.0)                        | Kay Lousberg                            | CC0 1.0 Universal (checked 2026-12-03) |
| `apps/web/src/assets/models/blot_ogre.glb` and `.clips.bin`, `apps/web/tools/monsters/sources/blot_ogre.json.gz` (its limbs and parts of its clips, reshaped, with our own parts, proportions and motion)                                           | [Yeti, Ultimate Monsters](https://poly.pizza/m/ceRHrn8HHE)                                                                         | Quaternius                              | CC0 1.0 Universal (checked 2026-12-03) |
| `apps/web/src/assets/models/sketch_wyvern.glb` and `.clips.bin`, `apps/web/tools/monsters/sources/ice_dragon.json.gz` (its skin in pieces, reshaped, with our own parts and motion)                                                                 | [Low Poly Ice Dragon](https://opengameart.org/content/low-poly-ice-dragon)                                                         | xTerryx (OpenGameArt)                   | CC0 1.0 Universal (checked 2026-12-03) |
| `apps/web/src/assets/models/crosshatch_fiend.glb` and `.clips.bin`, `apps/web/tools/monsters/sources/werewolf.json.gz` (the same)                                                                                                                   | [Werewolf](https://opengameart.org/content/werewolf-0)                                                                             | br-n518 (OpenGameArt)                   | CC0 1.0 Universal (checked 2026-12-03) |
| `apps/web/src/assets/models/charcoal_manticore.glb` and `.clips.bin`, `apps/web/tools/monsters/sources/tiger.json.gz` (the same)                                                                                                                    | [Tiger](https://opengameart.org/content/tiger)                                                                                     | Micket (OpenGameArt)                    | CC0 1.0 Universal (checked 2026-12-03) |
| `apps/web/src/assets/models/tatter_cloak.glb` and `.clips.bin`, `apps/web/tools/monsters/sources/cover.json.gz` (the same)                                                                                                                          | [Man Cover](https://opengameart.org/content/man-cover)                                                                             | plaggy (OpenGameArt)                    | CC0 1.0 Universal (checked 2026-12-03) |
