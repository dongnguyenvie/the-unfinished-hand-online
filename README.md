# The Unfinished Hand

A pencil-drawn MMO-lite action RPG that runs in the browser. The world was drawn on paper over an older one somebody
rubbed out; you play a Wayfarer who walks the page wider. Vietnamese by default, and English.

One deterministic simulation written in Rust runs in the browser (WASM, in a worker) and on the game server, which
keeps zones in sync for many players.

**Live demo:** [unfinishedhand.birchapps.com](https://unfinishedhand.birchapps.com/). The game server is in Asia, so
from other regions the game may feel laggy.

## What is in the game

- **Six classes:** Warden, Emberwright, Strider, Tamer (with companions), Glossator and Cyborg, 102 skills, skill
  trees and loadouts.
- **A shared world:** zone rooms on shards, travel by road gates, parties, chat, guilds and houses.
- **The story, Pentimento:** chapter 1 is playable, with quests, dialogue, a journal, cutscenes and bounty boards.
- **Fighting:** six monster families, bosses, dungeons, rifts and world tiers, a world boss, PK modes with red names
  and PvP arenas.
- **Economy:** items with rarities, sockets and upgrades, crafting, vendors, a player market and mail.
- **Seasons** with races and mastery after level 99.
- **Procedural sound:** every class has its own instrument, and each biome, town, dungeon and boss has its own music.
- **Accounts:** a username or e-mail with a password, or an e-mail code.

## Tech

- **Rendering:** three.js (WebGPU or WebGL2) in the pen-and-pencil look ported from
  [procedural-rpg](https://github.com/kevintngo/procedural-rpg) (MIT, [notices](THIRD_PARTY_NOTICES.md)).
- **Netcode:** zone state sync at 20 Hz with interest culling, and client prediction of the player's hero.
- **Backend:** a Rust REST API (axum, sqlx, Postgres, Redis) and a separate Rust game server (WebSocket).
- **Content as data:** classes, items, monsters, quests and text live in [`content/`](content/README.md).
- **Performance is the design goal:** budgets are in the [specs](docs/specs), and measured results, misses
  included, are in [docs/performance.md](docs/performance.md). 1000 players were measured on one machine at about
  0.75 GB RAM and 2 cores ([capacity](docs/performance.md)).

## Credits

- The look and the procedural sound come from [procedural-rpg](https://github.com/kevintngo/procedural-rpg) by
  kevintngo (MIT).
- The project started from game-boilerplate.
- Made by [Dong Nguyen](https://github.com/dongnguyenvie) as a fun hobby project.

## License

[MIT](LICENSE), copyright 2026 Dong Nguyen. The code that was ported from other projects keeps its own credit and
license: see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## The site

The web build is two things. At `/` are the site's pages for the game, **The Unfinished Hand**: home, about, story,
classes, how to play, crafting rates and privacy and cookies, in English and under `/vi/` in Vietnamese. A reader who
has chosen no language is sent to `/vi/`. They are static HTML written at
build time from `content/` and the sim's own numbers; they load a small script and the game's paper styles, never the
game or the WASM. **Play now** opens `/play/`, the game. The code is `apps/web/src/site`
([decisions](docs/decisions.md)): `pnpm --filter web dev` serves the pages too, and
`pnpm --filter web test:site` checks the rates page against the data, the language redirect and the privacy page. The pictures in `apps/web/public/site` are
taken in the real game by `pnpm e2e site-shots` ([debug kit](docs/debug-kit.md)). The intro video on the home and How to play pages
is recorded the same way by `pnpm e2e intro-video` ([re-recording it](docs/debug-kit.md#re-recording-the-intro-video)).

## The web client

The game is at `/play/`: the title screen, sign-in, character select and the world.
[`apps/web/src/app/start.ts`](apps/web/src/app/start.ts) picks what the page boots.

| URL parameter | Values                                                          | Without it                             |
| ------------- | --------------------------------------------------------------- | -------------------------------------- |
| `lang`        | `en`, `vi` (also in `?world`)                                   | the saved choice, else `vi`            |
| `api`         | the API base, e.g. `http://localhost:7001/v1`                   | `VITE_API_URL`, else port 7001         |
| `region`      | the region placement prefers                                    | the server's choice                    |
| `lite`        | force the Low graphics preset                                   | the Graphics setting                   |
| `tier`        | `A` (SharedArrayBuffer), `B` (postMessage), `D` (inline, debug) | `A` if cross-origin isolated, else `B` |

The game speaks Vietnamese and English: Vietnamese until `?lang=` or a saved choice says otherwise; the browser's
language is not read. Settings has the picker, saved in the browser ([rules](docs/specs/mmo.md#184-languages)).
`pnpm --filter web test:i18n` tests the language rules. What the browser and server keep: [privacy](docs/privacy.md).

Open `/play/?world` instead for the pen-and-pencil world: the Brushwild look and HUD, ported from
[procedural-rpg](https://github.com/kevintngo/procedural-rpg) (MIT, [notices](THIRD_PARTY_NOTICES.md)), with a local
demo of Hearthmere and the creatures around it. Its options are `at=x,z` (start position), `hour=h` (start hour),
`view=above|behind` (camera), `lite` (the Low Graphics preset) and `debug` (`window.__world`).
[docs/specs/look-port.md](docs/specs/look-port.md) has the details.
`/play/?bestiary` draws every monster and boss silhouette on the town plaza for review
([docs/content/bosses.md](docs/content/bosses.md) lists its options; the sheet is `docs/content/bosses-sheet.png`).

## Architecture

```mermaid
flowchart LR
  subgraph Browser
    Web["apps/web: input, camera, HUD"] --> Engine["@repo/engine"]
    Engine <--> Worker["worker: sim in WASM"]
    Engine --> Renderer["renderer-three"]
  end
  Web -- REST --> API["rb_bin_api"]
  Worker -- "WebSocket /play" --> Game["rb_bin_game: shards and rooms, native sim"]
  API --> PG[(Postgres)]
  API --> Redis[(Redis)]
  Game --> Redis
```

- The sim (`rb_sim_*`) has no threads, clock or I/O. Native and WASM builds must produce the same state hashes.
- `rb_sim_contract` defines the render data layout. `@repo/contract` reads it through TypeScript generated from Rust.
- Game content (classes, items, monsters, quests, dialogue, events) is data in [`content/`](content/README.md),
  compiled by `rb_bin_content_gen` into `content/gen/content.bin`, a text bundle and TypeScript ids (MMO P1).
- The API signs a zone ticket (`/mmo/enter`). The ticket names the game server, which verifies it. Redis holds
  the game server directory.

Details: [client spec](docs/specs/client.md), [server spec](docs/specs/server.md), [MMO-lite spec](docs/specs/mmo.md). The original design,
[docs/web-game-boilerplate.md](docs/web-game-boilerplate.md) (Vietnamese), is read together with
[docs/decisions.md](docs/decisions.md), which records where the code differs.

## Repository layout

| Path                      | Contents                                                                                           |
| ------------------------- | -------------------------------------------------------------------------------------------------- |
| `apps/web`                | Vite client: boot, the MMO's sign-in, HUD and controls, `?world` and `?bestiary`                   |
| `apps/rust-api`           | the Cargo workspace ([README](apps/rust-api/README.md)), SQL migrations, Dockerfiles, fuzz targets |
| `packages/engine`         | worker host, frame transport tiers, clock, input, net client, renderer interface                   |
| `packages/renderer-three` | the 3D renderer (the only one)                                                                     |
| `packages/contract`       | render contract views over the generated layout, and the generated content ids                     |
| `content`                 | game content as JSON, the source of `content.bin` ([format](content/README.md))                    |
| `packages/sim-wasm`       | TypeScript wrapper of the WASM sim (`pkg/` is generated)                                           |
| `scripts`                 | `pnpm check`, code generators, WASM build, benches, Cloudflare Pages build                         |
| `patches`                 | the pinned three.js patch                                                                          |

Crates in `apps/rust-api/crates` are named `rb_<group>_<folder>` (`modules` → `rb_mod_*`, `bins` → `rb_bin_*`;
`app` is `rb_app`).

| Group             | Contents                                                                                 |
| ----------------- | ---------------------------------------------------------------------------------------- |
| `sim`             | contract (and derive), content, math, rng, world, netcode                                |
| `game`            | game server: ticket, room, shard, net, host, app                                         |
| `bins`            | api, worker, cli, game, wasm, contract_gen, content_gen, loadbot, site_rates, wanderers  |
| `modules`         | auth, users, admin, appconfig, matchmaking, characters, zones, and their `*_port` crates |
| `kernel`, `infra` | shared API foundations and adapters                                                      |

## Quick start

You need Node (version in `.nvmrc`), the pnpm version in `package.json` → `packageManager`, Rust stable, the
`wasm32-unknown-unknown` target and the `wasm-bindgen` CLI at the version the workspace pins:

```sh
nvm use
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version =0.2.130 --locked
pnpm install
pnpm generate                  # render contract TS, content.bin + content ids, WASM sim (all gitignored)
pnpm --filter web dev          # http://localhost:5173 (the site), /play/ (the game; needs the online stack below)
```

Deploy builds pin Rust 1.99.1 because a newer stable did not compile a dependency
([why](docs/decisions.md)). If you hit that, set `RUSTUP_TOOLCHAIN=1.99.1`.

### Local online stack

This needs Docker, or Podman with a `docker` command that runs it. The helper script starts throwaway Postgres and
Redis containers on ports 55400 and 55401 and applies the migrations. The binaries do not load `.env` files, so
export the variables in each terminal.

```sh
cd apps/rust-api
bash scripts/test-stack.sh up
```

In **two terminals**, both in `apps/rust-api`:

```sh
set -a; . ./.env.example; set +a        # dev defaults, including public dev ticket keys
eval "$(bash scripts/test-stack.sh env)" # DATABASE_URL and REDIS_URL of the containers
export CACHE_DRIVER=redis PUBSUB_DRIVER=redis QUEUE_DRIVER=redis
export AUTH_EMAIL_BYPASS=true CORS_ALLOWED_ORIGINS=http://localhost:5173
```

```sh
# terminal 1: seed reference data once, then the API on :7001
cargo run -p rb_bin_cli -- seed && cargo run -p rb_bin_api

# terminal 2: the game server on :7000
cargo run -p rb_bin_game
```

Then run `pnpm --filter web dev` in a third terminal and open <http://localhost:5173/play/>.
`bash scripts/test-stack.sh down` removes the containers. `pnpm e2e <flow>` does all of this for you on a throwaway
stack ([debug kit](docs/debug-kit.md)).

**What the MMO needs.** More than the lines above (found in the [playtest](docs/playtest/README.md)):

- `GAME_ZONES=1 GAME_DIRECTORY=redis` for the game server. With `GAME_ZONES=0` the zone socket is refused with
  `FingerprintMismatch` and the hero never enters.
- `AUTH_OTP_SECRET` (any long string) and a catch-all inbox such as Mailpit on SMTP 1025. Sign in with the real
  e-mail code, not `AUTH_EMAIL_BYPASS`; read it from the inbox at <http://localhost:8025>.
- **The worker**, `cargo run -p rb_bin_worker`: it sends the mail. Without it no code arrives.
- The title screen signs in with a username or e-mail and a password, or with an e-mail code; **Create account** takes
  a username (no e-mail, no recovery) or an e-mail verified with one code. Settings → Account adds an e-mail or a
  password later ([mmo.md §3.1](docs/specs/mmo.md#31-passwords-and-usernames)). `pnpm e2e auth` runs it end to end,
  `pnpm e2e auth-phone` measures the card on a phone held sideways.
- Optional: **the wanderers**, `cargo run -p rb_bin_wanderers` with the same `WANDERERS_KEY` for it and the API
  (`openssl rand -hex 32`) and `pnpm generate` run once: a few characters that play while a real player is online
  ([mmo.md §11.7](docs/specs/mmo.md), variables in [deploy.md](docs/deploy.md)). `pnpm e2e wanderers` runs it.
- `ADMIN_EMAIL`, `ADMIN_PASSWORD` and `APP_ENCRYPTION_KEY` (base64 of 32 bytes) for the admin API and its TOTP
  (`/v1/admin/...`, GM commands).
- Players' anonymous performance reports (`POST /v1/perf/reports`, server.md §5.12): `cargo run -p rb_bin_cli -- perf
summary [days]` prints the summary by OS, browser and GPU vendor (also `GET /v1/admin/perf/summary`, admin bearer).
- If port 7001 is taken, run the API on another `PORT` and `PUBLIC_API_URL`, and open
  `http://localhost:5173/play/?api=http://localhost:<port>/v1`.

To run the production images instead, see [Run the stack locally](docs/deploy.md#run-the-stack-locally).

## Commands

Run from the repository root.

| Command                                                      | What it does                                                                                                                                                                                                                                                                                                              |
| ------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `pnpm check`                                                 | the fast gate: format, clippy (native and wasm32), contract, content, structure, naming, shader lint (`scripts/check-shaders.mjs`: GLSL older iOS Metal cannot take), ESLint, types. No tests or builds. `--list`, `--only`, `--scope rust\|web`                                                                          |
| `pnpm format`                                                | Prettier and `cargo fmt`                                                                                                                                                                                                                                                                                                  |
| `pnpm generate`                                              | render contract TypeScript, content, and the WASM sim; `pnpm generate:contract` or `pnpm generate:content` for one part                                                                                                                                                                                                   |
| `pnpm generate:site`                                         | the site's crafting and drop numbers from the sim (`rb_bin_site_rates` → `content/gen/site-rates.json`); part of `generate:content`                                                                                                                                                                                       |
| `pnpm --filter web test:site`                                | the rates page shows exactly the data's numbers, plus the site's language and privacy rules (after `pnpm generate`; also in `gates:game`)                                                                                                                                                                                 |
| `pnpm --filter web build`                                    | type check and production build of the client (after `pnpm generate`)                                                                                                                                                                                                                                                     |
| `pnpm --filter web test:gear`                                | every item base and unique draws, and tiers and rarities differ (after `pnpm generate`)                                                                                                                                                                                                                                   |
| `pnpm --filter web test:settings`                            | the stored Graphics default (Low) and its one-time migration from Auto                                                                                                                                                                                                                                                    |
| `pnpm --filter web test:targets`                             | which monster the Attack button and a skill key fight (`target-pick.ts`)                                                                                                                                                                                                                                                  |
| `pnpm --filter web test:share`                               | the location token of a shared chat line, `/pos` (`chat-share.ts`)                                                                                                                                                                                                                                                        |
| `pnpm --filter web test:chat`                                | what Enter does in the chat field: send, close, or leave to the IME (`chat-send.ts`)                                                                                                                                                                                                                                      |
| `pnpm --filter web test`                                     | every web unit test (`apps/web/test`; the site ones need `pnpm generate`)                                                                                                                                                                                                                                                 |
| `node apps/web/tools/item-sheet.mjs`                         | redraw [docs/content/items-sheet.png](docs/content/items-sheet.png) with headless Chrome ([variety](docs/content/variety.md))                                                                                                                                                                                             |
| `node apps/web/tools/gear-bench.mjs`                         | GPU frame and compile cost with many players, before and after a change ([performance](docs/performance.md#worn-gear-gpu))                                                                                                                                                                                                |
| `pnpm bake:models`                                           | the model bake prototype (issue 338): the humanoid SDF baked into part meshes in headless Chrome, `.glb` and raw in `.bake/models/` with `bake.md` ([performance](docs/performance.md#baked-figure-meshes-p0b-issue-338-2026-12-02))                                                                                      |
| `pnpm bake:props`                                            | the prop bake (issue 338, P4): every prop SDF baked to meshes with LODs, `props.bin` and `bake.md` in `.local/bake/props/`, `--ship=1` also to `assets/models/`, where the game loads it from ([performance](docs/performance.md#the-mesh-world-as-a-production-path-issue-338-2026-12-03))                               |
| `node apps/web/tools/world-bench.mjs`                        | the world at 14 places, to set one commit against another: `--shots=1` pictures, `--time=<rounds>` ms a frame standing and running, `--cold=<runs>` a cold start ([performance](docs/performance.md#the-raymarched-world-removed-2026-12-03))                                                                             |
| `pnpm bake:humanoid`                                         | the humanoid look bake (issue 338, P2): every kit, hair style and cloak as part meshes, `.glb` in `.local/bake-humanoid/`, `--ship=1` also to `assets/models/` ([performance](docs/performance.md#baked-humanoid-looks-p2-part-1-issue-338-2026-12-02))                                                                   |
| `pnpm bake:hero`                                             | models the players' hero with Blender (`apps/web/tools/hero/hero.py`) into `assets/models/hero.bin` ([decisions](docs/decisions.md))                                                                                                                                                                                      |
| `pnpm hero:sheet`                                            | draws the new hero beside the classic one into `.local/hero-redesign/`: looks, poses, worn items; `cost` times 1 and 40                                                                                                                                                                                                   |
| `pnpm strokes:bench`                                         | the new pencil strokes against the old ones in headed Chrome, ms; `--marched=1` as iPhones draw, `--sheets=<dir>` pictures ([performance](docs/performance.md#the-new-strokes-against-the-old-2026-12-05))                                                                                                                |
| `pnpm bake:creatures`                                        | every creature, pet, drop and the arrow as part meshes in `apps/web/src/assets/models` ([performance](docs/performance.md#baked-creatures-pets-and-missiles-p3-part-1-issue-338-2026-12-02))                                                                                                                              |
| `node apps/web/tools/creature-bench.mjs`                     | the creature crowd bench (issue 338): 1, 10 and 40 creatures raymarched against baked meshes, programs' cold and warm link; `--phase=cost` (through the figures' switch, sprite cache on, `--phone`), `--phase=cold`, `--phase=meshonly` ([performance](docs/performance.md#figures-as-meshes-cost-issue-338-2026-12-03)) |
| `node apps/web/tools/creature-gallery.mjs`                   | the raymarched figure beside the mesh for every covered creature, pet, drop and arrow at two angles, on the GPU (issue 338 P3); `--acts=<move:t,...>` adds moves                                                                                                                                                          |
| `node apps/web/tools/make-icons.mjs`                         | redraw the app icons in `apps/web/public/icons/` from `tools/icon/glyph.svg` (client.md §9.5)                                                                                                                                                                                                                             |
| `node apps/web/tools/shader-bench.mjs`                       | every program's compile and link time in a headed Chrome or Edge with a cold shader cache; `--dump=<dir>` writes ANGLE's translated HLSL ([performance](docs/performance.md#windows-geekom-the-shader-compile-issue-119))                                                                                                 |
| `node apps/web/tools/load-bench.mjs`                         | a cold first visit of `/play/` in a headed Chrome or Edge: sign-in shown and usable, the world drawn, the card's typing lag; `--phone --net=4g` ([performance](docs/performance.md#windows-geekom-sign-in-before-the-world-2026-11-30))                                                                                   |
| `pnpm --filter web preview`                                  | serve that build; `preview:noisolation` drops COOP/COEP (tier B)                                                                                                                                                                                                                                                          |
| `pnpm gen renderer --keep 2d\|3d`                            | remove the other renderer; preview with `--dry-run`                                                                                                                                                                                                                                                                       |
| `pnpm --filter rust-api openapi`                             | write the API's `openapi.yaml`                                                                                                                                                                                                                                                                                            |
| `pnpm gates:game`                                            | **slow:** Rust tests, the rates page test, quest content fuzz (`scripts/fuzz-quests.mjs`), wasm build, native ↔ wasm terrain and zone rules (`check-*-parity.mjs`), bench gate                                                                                                                                            |
| `pnpm gates:web`                                             | web checks, wasm parity, web build                                                                                                                                                                                                                                                                                        |
| `pnpm e2e <flow>`                                            | an end-to-end run on a throwaway local stack with the debug kit; report and screenshots in `docs/playtest/runs/<flow>/` ([docs/debug-kit.md](docs/debug-kit.md)); `pnpm e2e list`                                                                                                                                         |
| `pnpm e2e power`, `pnpm e2e soak`, `pnpm e2e leak-dom`       | **slow:** what each screen costs the machine (frames, GPU busy, CPU, energy; `POWER_FPS`, `POWER_GRAPHICS`), a `SOAK_MIN` (30) minute session checked for leaks, and which action leaves DOM nodes behind ([performance](docs/performance.md#heat-2026-11-29))                                                            |
| `pnpm perf:bench`                                            | **slow:** the perf bench in headed Chrome on the real GPU: town, field and boss, 60 s each at Graphics Low and Auto; `bench.json` and `bench.md` in `docs/playtest/runs/perf-bench/` (`--out` for another folder) ([performance](docs/performance.md#perf-bench-2026-11-30))                                              |
| `pnpm perf:compare base.json head.json`                      | two `perf:bench` results side by side; flags regressions past the thresholds and exits 1 (the table a renderer, frame loop, HUD or netcode PR includes, [worker rules](docs/worker-rules.md))                                                                                                                             |
| `pnpm load:zone`                                             | **slow:** the zone load test (mmo.md T2) on a throwaway stack; report in `docs/playtest/runs/load-zone/` ([debug-kit](docs/debug-kit.md#the-zone-load-test-pnpm-loadzone))                                                                                                                                                |
| `pnpm load:ramp`                                             | **slow:** `load:zone` at a rising bot count until a server budget breaks; table in `docs/playtest/runs/load-zone/<prefix>/ramp.md` ([debug-kit](docs/debug-kit.md#the-zone-load-test-pnpm-loadzone))                                                                                                                      |
| `cargo test -p rb_sim_world --test class_dps -- --nocapture` | the class DPS table (levels 30, 60, 99; one boss and a pack of 8), a debug-build second; the balance gate ([balance](docs/content/balance.md))                                                                                                                                                                            |
| `cargo test -p rb_sim_world --test class_pvp -- --nocapture` | fights between players at 60 and 99: each class branch against itself, the Storm-Nib and the Bramble, time to kill both ways; fails when one blow of a branch takes over 40 % of a life or a hold lasts ([balance](docs/content/balance.md))                                                                              |
| `pnpm check:prod-build`                                      | **slow:** builds the production web bundle and the release servers and fails if any debug-kit code is in them (`--web`, `--server`, `--control`, `--profile dev`)                                                                                                                                                         |

Tests, benches and load tools are not part of `pnpm check`. [docs/performance.md](docs/performance.md) says how to
run the benches and the load bot (`rb_bin_loadbot --help`); the client is tested end to end by `pnpm e2e`. Fuzz targets run locally ([README](apps/rust-api/fuzz/README.md)).

### Tests that need Postgres and Redis

`cargo test` skips them unless the variables below are set (and passes). No Postgres client tools are needed. With the
[test containers](#local-online-stack) up, in `apps/rust-api`:

```sh
eval "$(bash scripts/test-stack.sh env)"
export TEST_DATABASE_URL="$DATABASE_URL"
cargo test --workspace
```

Run `pnpm generate:content` first: tests read `content/gen/content.bin`.

**Transfer end to end.** With the same two variables exported, `bash scripts/transfer-e2e.sh` (in `apps/rust-api`) boots
the API, the worker and two zone nodes, then signs in with the e-mailed code, walks through road gates, spends and
loses transfer tokens and drains both nodes, checking the database after each step (about a minute with a built tree;
ports 17201–17205, `E2E_PORT` to move them).

## Start a new game from this

Follow the fork guide, [docs/new-project.md](docs/new-project.md). `pnpm check:strip` looks for leftovers of this
project in your fork. It is meant to fail in this repository, and `pnpm check` does not run it.

## Deploy

[docs/deploy.md](docs/deploy.md) has the settings, variables and checks.

- **Images:** the API and game images go to GHCR through two GitHub workflows that are started by hand.
- **Servers:** a Dokploy Compose service runs `docker-compose.prod.yml`, or `docker-compose.prod-shared.yml` on a
  server with a shared Postgres and Redis.
- **Web:** Cloudflare Pages builds it with `bash scripts/build-pages.sh`.

Before real users, turn off and remove `AUTH_EMAIL_BYPASS`: while it is on, anyone can sign in as any email address.

## Working on the code

Coding agents start at [CLAUDE.md](CLAUDE.md). Its rules apply to people too.
