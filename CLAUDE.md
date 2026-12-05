# CLAUDE.md

Instructions for coding agents. [README.md](README.md) has setup, the local online stack and all commands.

## Project map

| Task                                           | Where                                                                                                               |
| ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| Game rules, state, physics, bots               | `apps/rust-api/crates/sim/world`                                                                                    |
| Render data layout                             | `apps/rust-api/crates/sim/contract` → `packages/contract`                                                           |
| Wire protocol, prediction, state sync          | `apps/rust-api/crates/sim/netcode`                                                                                  |
| WASM exports, culling, snapshot writing        | `apps/rust-api/crates/bins/wasm`, `packages/sim-wasm`                                                               |
| Rooms, shards, sockets, tickets                | `apps/rust-api/crates/game`                                                                                         |
| REST API, matchmaking, auth                    | `apps/rust-api/crates/modules`                                                                                      |
| Characters, saves, epoch fencing               | `apps/rust-api/crates/modules/characters`, DTOs in `crates/game/ticket/src/mmo.rs`                                  |
| Zone entry, placement, zone rooms              | `apps/rust-api/crates/modules/zones` (`/mmo/enter`), `crates/game/{room,shard,host}/src/zone`                       |
| Worker, tiers, clock, input, net client        | `packages/engine`                                                                                                   |
| 3D drawing (the only renderer)                 | `packages/renderer-three`                                                                                           |
| Boot (`/play/`), camera, HUD, sign-in          | `apps/web/src`                                                                                                      |
| Site pages (`/`, `/vi/`; the game is `/play/`) | `apps/web/src/site` (text in `site/text`), pictures `apps/web/public/site` (`pnpm e2e site-shots`)                  |
| Pencil look and HUD (`?world`)                 | `packages/renderer-three/src/pencil`, `apps/web/src/features/world`                                                 |
| Sound: synth, events, music, settings          | `apps/web/src/shared/audio`, `features/mmo/{zone,ui}-audio.ts` ([audio](docs/audio.md))                             |
| Monster and boss silhouettes (`?bestiary`)     | `packages/renderer-three/src/pencil/variety-archetypes.js`, `docs/content/bosses.md`                                |
| Item meshes, icons, worn gear                  | `packages/renderer-three/src/pencil/gear`, `features/world/icons.ts` (`docs/content/variety.md`)                    |
| Baked figure meshes (prototype, not drawn yet) | `apps/web/tools/bake-models.mjs` (`pnpm bake:models`), `packages/renderer-three/src/pencil/baked`                   |
| The world: terrain, props, sun's shadow map    | `pencil/{terrain-mesh,mesh-props,prop-file.ts}`, `features/mmo/world-props.ts`, `pnpm bake:props`                   |
| The players' hero (model, strokes, poses, fit) | `apps/web/tools/hero/hero.py` (`pnpm bake:hero`, Blender), `pencil/hero`; see it with `pnpm hero:sheet`             |
| Pencil strokes (figures, gear, hard props)     | `pencil/strokes.js`; old against new: `pnpm strokes:bench` (`--sheets=<dir>` pictures)                              |
| Baked humanoid looks (not drawn yet)           | `apps/web/tools/bake-humanoid.mjs` (`pnpm bake:humanoid`), `baked/humanoid-looks.ts`                                |
| Baked creature meshes, drawn (debug)           | `bake-creatures.mjs`, `baked/{rigs,creature-pass.ts}`, `.glb` in `src/assets/models`                                |
| Monsters from outside models (Warden, nine)    | `pnpm bake:monsters` (Blender), `baked/{horned-warden,drawn-monsters,beasts}.ts`, `{horned-warden,strike}-moves.ts` |
| Tamer companions                               | `apps/rust-api/crates/sim/world/src/zone/systems/pets/`, [design](docs/content/variety.md)                          |
| Achievements, collection book                  | `sim/world/src/zone/systems/book.rs`, `content/achievements.json`, `features/mmo/book{.ts,-ui.tsx}`                 |
| Game content (data) and its compiler           | `content/` ([format](content/README.md)), `apps/rust-api/crates/sim/content`, `bins/content_gen`                    |

More rules: [apps/rust-api/CLAUDE.md](apps/rust-api/CLAUDE.md), [packages/engine/CLAUDE.md](packages/engine/CLAUDE.md).

## Read before changing

- `docs/specs/` (`client.md`, `server.md`, `mmo.md`): follow them. If a spec is wrong, fix it in the
  same PR and say so in your report. `mmo.md` is the MMO-lite design (not built yet) with its phase plan.
- Code ported from another project keeps its credit: a header line per file and a row in `THIRD_PARTY_NOTICES.md`.
- `docs/web-game-boilerplate.md` (v4, Vietnamese) is the original design. It also names things that were never
  built, so check the code. `docs/decisions.md` records the differences.
- Orca or other dispatched workers: also [docs/worker-rules.md](docs/worker-rules.md).

## Build and check

Run `nvm use` first and use the pinned pnpm.

```sh
pnpm generate                 # needed once, and after contract, sim or content changes
pnpm check                    # fmt, clippy, contract, content, structure, naming, shaders, ESLint, types
```

**Definition of done:** `pnpm check` is green **and** what you touched builds:

- Rust: `cargo build -p <crate>` in `apps/rust-api`
- sim or `bins/wasm`: `pnpm --filter rust-api build:wasm`
- web or packages: `pnpm --filter web build`

Do not run or write slow tests (`cargo test` suites, `pnpm gates:game`, `pnpm test:game`, Playwright, benches,
load tests, fuzzing) unless the task is a test or performance task. Small compile-only checks are fine.

## Never trigger GitHub Actions

Never run `gh workflow run` or start a workflow any other way. Every workflow must use only `on: workflow_dispatch`.

## Conventions

- Crates are `rb_<group>_<folder>` (`rb_mod_*` for modules, `rb_bin_*` for bins, `rb_app`). Rust files and folders
  are `snake_case`, TypeScript ones `kebab-case`.
- Dependency rules between crates are enforced by `apps/rust-api/tools/check_structure/check-structure.mjs`. Change
  the code, not the rule, unless the task is to change the design.
- Pin each Rust dependency once, exact, in `[workspace.dependencies]`.
- Performance is the design goal. **No allocation in hot loops** (sim tick, snapshot write, netcode, room step and
  publish, every browser frame), in Rust or TypeScript. The rules and accepted exceptions are in
  `docs/specs/client.md` §0.2 and `docs/specs/server.md` §7.
- The repository is 3D only (`pnpm gen renderer --keep 3d` ran in MMO phase P0). A change to the render contract
  or to `RendererAdapter` updates `renderer-three`.
- `packages/contract` keeps the Rust sim and the web client in step. Its layout is generated
  (`packages/contract/src/gen`, gitignored): never edit it. After a layout change, bump `RENDER_CONTRACT_VERSION`
  in `crates/sim/contract/src/registry.rs`, run `pnpm generate:contract` and commit `contract.fingerprint`. It does
  not cover the REST API: the `apps/web/src/features/mmo/*-api.ts` clients are written by hand.
- Game content is data in `content/` (mmo.md M4): `rb_bin_content_gen` validates it in `pnpm check` and writes
  `content/gen/` and `packages/contract/src/gen/content-ids.ts` (gitignored). A content change bumps nothing by hand;
  a change to the shape of a table in `crates/sim/content` bumps `CONTENT_FORMAT_VERSION` and updates
  `content/README.md`. Prose lives only in `content/text/<lang>.json`.
- **Never hard-code player-facing text** (mmo.md §18.4). The game ships Vietnamese (the default shown) and English
  (the source: every key exists in it). The browser's language is never read. Content
  prose goes in `content/text/<lang>.json` by key, web UI text in `apps/web/src/shared/i18n/locales/<lang>.ts`
  through `t()`. Every new key needs `en`, and `vi` is expected in the same change (`pnpm check` warns about a missing
  one). The site pages (`apps/web/src/site`) are built ahead of time and keep their text in `site/text/<lang>.ts`, one
  typed object per language (the type checker refuses a missing `vi` line); game names there come from the content. Vietnamese follows [docs/i18n-glossary.md](docs/i18n-glossary.md). Resolve strings when the UI is built: no
  `t()` with parameters in per-frame code.

## Debug kit and end-to-end runs

[docs/debug-kit.md](docs/debug-kit.md) is the reference. To test the game end to end, run `pnpm e2e <flow>`
(`story-ch1`, `auth`, `auth-phone`, `market`, `trade`, `party-chat`, `friends`, `chat-history`, `map-chat`, `auto-walk`, `auto-hunt`, `click-talk`, `follow-online`, `online-panel`, `pk-duel`, `free-kill`, `player-menu`, `dungeon`, `rift`, `world-boss`, `transfer`, `transfer-loop`, `audio`, `first-visit`, `loader`, `render-perf`, `perf-bench`, `power`, `soak`, `smooth-play`, `mesh-world`, `draw-failures`, `leak-dom`, `reconnect`, `site-shots`, `intro-video`, `class-video --class <id>`, `night-look`, `hp-bars`, `monster-moves`, `drop-beams`, `drop-labels`, `shared-drops`, `wanderers`, `mobile`, `phone-memory`, `touch-use`, `zone-change`, `own-hero`, `hero-style`, `straight-run`, `warden-branches`, `tamer-branches`, `emberwright-branches`, `warden-fx`, `strider-fx`, `glossator-fx`, `emberwright-fx`, `glossator-branches`, `strider-branches`, `tamer-fx`, `perf-crowd`, `scrapers`, `collection`; `pnpm e2e list`): it starts a
throwaway local stack with the kit, drives headless Chrome through the real UI, and writes `report.md` and screenshots
to `docs/playtest/runs/<flow>/`. For a manual run, build with the cargo feature `debug-tools` and `VITE_DEBUG_TOOLS=1`,
set `DEBUG_TOOLS=1`, and use `window.__debug` (`probe`, `moveTo`, `target`, `cast`, `talk`, `waitFor`, ...) and the
loopback-only `/debug/*` routes (ops, presets, `/debug/otp`).
`pnpm load:zone` is the zone load test (mmo T2) on the same throwaway stack: `rb_bin_loadbot --scenario zone`, with
server metrics, CPU, RAM, Redis and Postgres load in `docs/playtest/runs/load-zone/<label>/` (a load task only).
`pnpm load:ramp` runs it at rising bot counts until a server budget breaks (`<prefix>/ramp.md`).
`pnpm perf:bench` is the client perf bench (headed Chrome, town, field and boss at Graphics Low and Auto, `bench.json`);
`pnpm perf:compare base.json head.json` flags regressions ([performance](docs/performance.md#perf-bench-2026-11-30)).

- The kit is **never** in a production build: new debug code goes behind `#[cfg(feature = "debug-tools")]` or
  `import.meta.env.VITE_DEBUG_TOOLS`. `pnpm check:prod-build` proves a production web bundle and release binaries hold
  none of it. Run it when you touch the kit. Never set `DEBUG_TOOLS` or `VITE_DEBUG_TOOLS` in a deploy.
- `window.__mmo` is gone; `__debug.probe()` is its replacement. The admin `gm/*` commands are a separate, shipping
  feature: do not mix them with `/debug/*`.

## Tables that must stay in step

Adding or changing a game mode means checking every row:

| File                                                          | Table                                          |
| ------------------------------------------------------------- | ---------------------------------------------- |
| `apps/rust-api/crates/modules/matchmaking/src/domain/mode.rs` | `MODES`: API name, mode id, matching rules     |
| `apps/rust-api/crates/game/app/src/modes.rs`                  | `MODES`: room settings per mode id             |
| `apps/rust-api/crates/sim/netcode/src/lib.rs`                 | `online_zone`: client zone config per mode id  |
| `apps/web/src/features/mmo/zone-ticket.ts`                    | `ZONE_MODE_HZ`: client tick rate per mode name |

Every mode is a zone room (mode ids 5 to 11). The arena shooter's modes (ids 1 to 4) were removed
(`docs/decisions.md`).

## Other traps

- `patches/three@0.187.0.patch` is tied to the exact three version. A three upgrade must redo the patch, or drop it
  and measure allocations again (`docs/decisions.md`).
- `docker-compose.prod.yml` and `docker-compose.prod-shared.yml` must stay in step. A new variable also goes in
  `.env.prod.example`.
- `AUTH_EMAIL_BYPASS` is a **temporary** sign-in without proof of identity. Do not build on it or turn it on by
  default; it is removed before real users (`docs/decisions.md`).
- The ticket keys in `.env.example` are public. Never deploy them or commit real secrets.
- `pnpm gen renderer --keep 2d|3d` has run (`--keep 3d`); it removed its `gen:` markers. Do not bring PixiJS back.
- `packages/renderer-three/src/pencil/vendor` and `apps/web/src/features/world/styles` are vendored from
  procedural-rpg (MIT): keep them close to the reference and keep `THIRD_PARTY_NOTICES.md`
  ([docs/specs/look-port.md](docs/specs/look-port.md)).
- GLSL must suit ANGLE Metal on older iOS: read `gl_VertexID` as `int(gl_VertexID)` and give min/max/clamp a vector, not
  a bare number, beside a vector argument (`max(q, vec3(0.0))`). `pnpm check` runs `scripts/check-shaders.mjs` for both.
- A `flat` varying takes a triangle's first vertex where the browser can (`vendor/gfx/gl.js`): an indexed mesh uploads its
  indices through `flatIndices(gl, ...)`, or the varying has another vertex's value.
- `pnpm check:strip` is the fork guide's leftover check ([docs/new-project.md](docs/new-project.md)). It fails in
  this repository by design and is not part of `pnpm check`.

## Docs to update

| Change                                        | Update                                                        |
| --------------------------------------------- | ------------------------------------------------------------- |
| A deviation from the spec, or a design choice | `docs/decisions.md` (newest first)                            |
| What the app stores or sends                  | `docs/privacy.md` and the site's privacy page                 |
| A measured number or budget result            | `docs/performance.md`, with machine and method; report misses |
| Behaviour a spec describes                    | that file in `docs/specs/`                                    |
| Deploy settings or variables                  | `docs/deploy.md`                                              |
| A command, path or setup step                 | `README.md` and the `CLAUDE.md` files                         |

## Delivering

Branch from the latest `origin/main` and open a PR to `main` whose body lists the evidence. Do not merge it.
