# game-boilerplate

A web multiplayer game boilerplate. One deterministic simulation written in Rust runs in the browser (compiled to
WASM, in a worker) and on the game server.

- **Demo game:** top-down arena, 8 players at 60 Hz, plus up to 50,000 decorative entities as render load.
- **Rendering:** three.js (3D, WebGPU or WebGL2) reads the generated render contract. The 2D PixiJS renderer was
  removed with `pnpm gen renderer --keep 3d` (MMO phase P0).
- **Netcode:** input relay with client prediction and rollback; a state-sync mode at 30 Hz.
- **Backend:** a Rust REST API (axum, sqlx, Postgres, Redis) and a separate Rust game server (WebSocket).
- **Performance is the design goal:** budgets are written in the [specs](docs/specs), and measured results, misses
  included, in [docs/performance.md](docs/performance.md).

## The site

The web build is two things. At `/` are the site's pages for the game, **The Unfinished Hand**: home, about, story,
classes, how to play and crafting rates, in English and under `/vi/` in Vietnamese. They are static HTML written at
build time from `content/` and the sim's own numbers; they load a small script and the game's paper styles, never the
game or the WASM. **Play now** opens `/play/?mmo`, the game. The code is `apps/web/src/site`
([decisions](docs/decisions.md)): `pnpm --filter web dev` serves the pages too, and
`pnpm --filter web test:site` checks the rates page against the data. The pictures in `apps/web/public/site` are
taken in the real game by `pnpm e2e site-shots` ([debug kit](docs/debug-kit.md)). An old link with a query
(`/?online`, `/?world`) is sent on to `/play/`.

## The web client

The game is at `/play/`. Opened without parameters, it is the single-player arena with bots. Add `?online` to open the online lobby:
**Quick match** or **Open room** (a shared room you drop into; humans take over bot slots,
[spec](docs/specs/open-room.md)). The lobby signs you in by email alone, a [temporary bypass](docs/decisions.md)
that the server has to enable.

| URL parameter | Values                                                          | Without it                             |
| ------------- | --------------------------------------------------------------- | -------------------------------------- |
| `lang`        | `en`, `vi` (also in `?world` and `?online`)                     | the saved choice, else English         |
| `backend`     | `webgl2`, `webgpu` (3D)                                         | chosen automatically                   |
| `mode`        | the Quick match mode, e.g. `arena8-sync`                        | `arena8`                               |
| `tier`        | `A` (SharedArrayBuffer), `B` (postMessage), `D` (inline, debug) | `A` if cross-origin isolated, else `B` |

[`apps/web/src/app/config.ts`](apps/web/src/app/config.ts) reads the others (`seed`, `deco`, `hz`, `dpr`, `zoom`,
`debug`).

The game speaks English and Vietnamese. The title screen (`?world`) and the online lobby have a language picker, saved
in the browser ([rules](docs/specs/mmo.md#184-languages)). `pnpm --filter web test:i18n` tests the language rules.

Add `?world` instead to open the pen-and-pencil world: the Brushwild look and HUD, ported from
[procedural-rpg](https://github.com/kevintngo/procedural-rpg) (MIT, [notices](THIRD_PARTY_NOTICES.md)), with a local
demo of Hearthmere and the creatures around it. Its options are `at=x,z` (start position), `hour=h` (start hour),
`view=above|behind` (camera), `lite` (the Low Graphics preset) and `debug` (`window.__world`).
[docs/specs/look-port.md](docs/specs/look-port.md) has the details.
`?bestiary` draws every monster and boss silhouette on the town plaza for review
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
- The API does matchmaking and signs a join ticket. The ticket names the game server, which verifies it. Redis holds
  the game server directory.

Details: [client spec](docs/specs/client.md), [server spec](docs/specs/server.md), [MMO-lite spec](docs/specs/mmo.md)
(design, not built yet). The original design,
[docs/web-game-boilerplate.md](docs/web-game-boilerplate.md) (Vietnamese), is read together with
[docs/decisions.md](docs/decisions.md), which records where the code differs.

## Repository layout

| Path                      | Contents                                                                                           |
| ------------------------- | -------------------------------------------------------------------------------------------------- |
| `apps/web`                | Vite client: boot, controls, HUD, online lobby, Playwright tests (`e2e/`)                          |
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
| `bins`            | api, worker, cli, game, wasm, contract_gen, content_gen, loadbot, site_rates             |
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
pnpm --filter web dev          # http://localhost:5173 (the site), /play/ (single-player)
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

Then run `pnpm --filter web dev` in a third terminal and open <http://localhost:5173/play/?online>. A dev build also has
a **Dev duel** button (two players, no bots). `bash scripts/test-stack.sh down` removes the containers.

**MMO client (`?mmo`).** It needs more than the lines above (found in the [playtest](docs/playtest/README.md)):

- `GAME_ZONES=1 GAME_DIRECTORY=redis` for the game server. With `GAME_ZONES=0` the zone socket is refused with
  `FingerprintMismatch` and the hero never enters.
- `AUTH_OTP_SECRET` (any long string) and a catch-all inbox such as Mailpit on SMTP 1025. Sign in with the real
  e-mail code, not `AUTH_EMAIL_BYPASS`; read it from the inbox at <http://localhost:8025>.
- **The worker**, `cargo run -p rb_bin_worker`: it sends the mail. Without it no code arrives.
- The title screen signs in with a username or e-mail and a password, or with an e-mail code; **Create account** takes
  a username (no e-mail, no recovery) or an e-mail verified with one code. Settings → Account adds an e-mail or a
  password later ([mmo.md §3.1](docs/specs/mmo.md#31-passwords-and-usernames)). `pnpm e2e auth` runs it end to end.
- `ADMIN_EMAIL`, `ADMIN_PASSWORD` and `APP_ENCRYPTION_KEY` (base64 of 32 bytes) for the admin API and its TOTP
  (`/v1/admin/...`, GM commands).
- If port 7001 is taken, run the API on another `PORT` and `PUBLIC_API_URL`, and open
  `http://localhost:5173/play/?mmo&api=http://localhost:<port>/v1`.

To run the production images instead, see [Run the stack locally](docs/deploy.md#run-the-stack-locally).

## Commands

Run from the repository root.

| Command                              | What it does                                                                                                                                                                                         |
| ------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `pnpm check`                         | the fast gate: format, clippy (native and wasm32), contract, content, structure, naming, ESLint, types. No tests or builds. `--list`, `--only`, `--scope rust\|web`                                  |
| `pnpm format`                        | Prettier and `cargo fmt`                                                                                                                                                                             |
| `pnpm generate`                      | render contract TypeScript, content, and the WASM sim; `pnpm generate:contract` or `pnpm generate:content` for one part                                                                              |
| `pnpm generate:site`                 | the site's crafting and drop numbers from the sim (`rb_bin_site_rates` → `content/gen/site-rates.json`); part of `generate:content`                                                                  |
| `pnpm --filter web test:site`        | the rates page (`/rates/`, `/vi/rates/`) shows exactly the data's numbers (after `pnpm generate`; also in `gates:game`)                                                                              |
| `pnpm --filter web build`            | type check and production build of the client (after `pnpm generate`)                                                                                                                                |
| `pnpm --filter web test:gear`        | every item base and unique draws, and tiers and rarities differ (after `pnpm generate`)                                                                                                              |
| `node apps/web/tools/item-sheet.mjs` | redraw [docs/content/items-sheet.png](docs/content/items-sheet.png) with headless Chrome ([variety](docs/content/variety.md))                                                                        |
| `node apps/web/tools/gear-bench.mjs` | GPU frame and compile cost with many players, before and after a change ([performance](docs/performance.md#worn-gear-gpu))                                                                           |
| `pnpm --filter web preview`          | serve that build; `preview:noisolation` drops COOP/COEP (tier B)                                                                                                                                     |
| `pnpm gen renderer --keep 2d\|3d`    | remove the other renderer; preview with `--dry-run`                                                                                                                                                  |
| `pnpm --filter rust-api openapi`     | write the API's `openapi.yaml`                                                                                                                                                                       |
| `pnpm gates:game`                    | **slow:** Rust tests, the rates page test, quest content fuzz (`scripts/fuzz-quests.mjs`), wasm build, native ↔ wasm hash and zone rules (`scripts/check-rules-parity.mjs`), bench gate              |
| `pnpm gates:web`                     | web checks, wasm parity, web build                                                                                                                                                                   |
| `pnpm e2e <flow>`                    | an end-to-end run on a throwaway local stack with the debug kit; report and screenshots in `docs/playtest/runs/<flow>/` ([docs/debug-kit.md](docs/debug-kit.md)); `pnpm e2e list`                    |
| `pnpm load:zone`                     | **slow:** the zone load test (mmo.md T2) on a throwaway stack; report in `docs/playtest/runs/load-zone/` ([debug-kit](docs/debug-kit.md#the-zone-load-test-pnpm-loadzone))                           |
| `pnpm load:ramp`                     | **slow:** `load:zone` at a rising bot count until a server budget breaks; table in `docs/playtest/runs/load-zone/<prefix>/ramp.md` ([debug-kit](docs/debug-kit.md#the-zone-load-test-pnpm-loadzone)) |
| `pnpm check:prod-build`              | **slow:** builds the production web bundle and the release servers and fails if any debug-kit code is in them (`--web`, `--server`, `--control`, `--profile dev`)                                    |

Tests, benches and load tools are not part of `pnpm check`. [docs/performance.md](docs/performance.md) says how to
run the benches, the Playwright suites (`test:e2e`, `test:perf`, `test:online` in `apps/web`) and the load bot
(`rb_bin_loadbot --help`). Fuzz targets run locally ([README](apps/rust-api/fuzz/README.md)).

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
