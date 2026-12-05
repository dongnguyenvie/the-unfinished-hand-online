# Debug kit

A standard way for an agent (or a person) to test the game end to end: set up a character in a state, drive the real
client, read what it shows, and write the evidence down. **It never ships.** Every part is compiled out of a
production build, and the server refuses to start with it on when the environment is marked production.

| Part                   | Where                                                    | Gate                                                                   |
| ---------------------- | -------------------------------------------------------- | ---------------------------------------------------------------------- |
| `/debug/*` API routes  | `apps/rust-api/crates/app/src/debug.rs`                  | cargo feature `debug-tools` **and** `DEBUG_TOOLS=1`, loopback peers    |
| Debug ops in the sim   | `crates/sim/world/src/zone/systems/debug.rs`             | cargo feature `debug-tools` (off by default)                           |
| Op delivery to a room  | `crates/game/{ticket,room,host,app}`                     | feature **and** `DEBUG_TOOLS=1` on the game server                     |
| `window.__debug`, F9   | `apps/web/src/features/debug/debug-kit.ts`               | `VITE_DEBUG_TOOLS=1` at build time (`import.meta.env`, tree-shaken)    |
| Runner `pnpm e2e`      | `scripts/e2e/`                                           | a developer tool; builds the kit on purpose                            |
| Production check       | `scripts/check-prod-build.mjs` (`pnpm check:prod-build`) | run by hand, no GitHub Actions                                         |

The admin GM commands (`/v1/admin/characters/{id}/gm/*`: give, teleport, kick, level, zone) are a separate, shipping,
audited staff feature. The debug kit does not replace them and does not use them.

## Gating and safety

- **Server.** Without `--features debug-tools` the `/debug` routes, the op decoder and the op handlers are not in the
  binary. With it, `DEBUG_TOOLS=1` (also `true`, `on`) must be set at runtime. The API and the game server each
  refuse to start with `DEBUG_TOOLS=1` when `APP_ENV` or `GAME_ENV` is `production`.
- **Loopback only.** `/debug/*` answers 403 to any peer that is not 127.0.0.1 or ::1. Every call, allowed or refused,
  is logged at `warn` under the target `debug_kit`.
- **Web.** `VITE_DEBUG_TOOLS=1` at build time installs `window.__debug` and the F9 overlay. Without it the
  `import.meta.env` check is false at build time and the module is not in the bundle. `window.__mmo` (the old probe)
  no longer exists in a production build; its content is `__debug.probe()`.
- **Never** set `DEBUG_TOOLS` or `VITE_DEBUG_TOOLS` in a deploy (`docs/deploy.md`), and never build the production
  images with the feature. `pnpm check:prod-build` proves it:

```sh
pnpm check:prod-build                 # web bundle + release binaries, markers must be absent
node scripts/check-prod-build.mjs --control --profile dev   # also builds WITH the kit and finds the markers (so a
                                                            # rename cannot blind the check)
```

It builds the web app without the flag and looks for `__debug`, `__mmo`, `debug-overlay`, `installDebugKit` and the
env name; builds `rb_bin_api` and `rb_bin_game` (release by default) without the feature and looks for the `/debug/*`
paths, the `debug_kit` log target and the op delivery strings. A hit fails the check (exit 1).

## `/debug/*` routes

At the API root (not under `/v1`). JSON in, JSON out. The character must be **online in a zone room** for an op to
run: ops are fire and forget over `mmo:gm:<character_id>`, so read the result from `__debug.probe()`, the HUD or
`/debug/characters`.

| Route                                       | What it does                                                                                           |
| ------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| `GET /debug/ping`                           | `{debug:true, ops:[...], presets:[...]}`; the way to know the kit is on                                |
| `GET /debug/otp?email=`                     | the latest e-mail sign-in code of an address (read from the cached challenge), so no inbox is needed   |
| `POST /debug/otp/cooldown` `{email}`        | lifts the one-code-a-minute resend cooldown of an address (a flow that asks one address twice does not wait a minute) |
| `GET /debug/characters?email=`              | characters of an account with level, xp, gold, quests (state per quest) and the bag item count (DB)   |
| `POST /debug/characters/{id}/op/{name}`     | one op, the body holds its fields                                                                      |
| `POST /debug/characters/{id}/ops`           | `{ops:[{op:"setLevel", level:30}, ...]}`, run in order                                                 |
| `POST /debug/characters/{id}/preset/{name}` | a named seed (below)                                                                                   |
| `POST /debug/unlock` `{email, class}`       | opens a locked class (`cyborg`) to the account, until the API stops; its hero begins at level 99      |

### Ops

| Op                      | Fields                                                  | Effect                                                                         |
| ----------------------- | ------------------------------------------------------- | ------------------------------------------------------------------------------ |
| `setLevel`              | `level`                                                 | level and its stat points; xp to 0                                             |
| `addXp`                 | `xp`                                                    | xp, level-ups as usual (their `LevelUp` event is not sent: the next tick clears it first) |
| `setGold`               | `gold`                                                  | gold                                                                           |
| `giveItem`              | `base`, `ilvl?`, `rarity?`, `equip?`, `upgrade?`, `ground?` | an item by base id (`axe`, ...) at upgrade `+upgrade`; `equip` wears it, `ground` drops it beside the hero |
| `giveMaterial`          | `material`, `count`                                     | a material (rift key, ...)                                                     |
| `dropLoot`              | `kind`, `amount?`, `count?`, `distance?` (8)             | `count` drops of `amount` each on the ground `distance` m before the hero, its own: `kind` is `gold`, `tonic` or a material's id (the drop labels, issue 238) |
| `setTier`               | `tier`                                                  | world tier opened and chosen                                                   |
| `setKeystone`           | `level`                                                 | the rift keystone level                                                        |
| `setFlag`               | `flag`, `on`                                            | a story flag (`chapter_2`, `first_term_done`, ...)                             |
| `setQuest`              | `quest`, `state` = `clear` / `active` / `done`          | a quest's state                                                                |
| `completeObjective`     | `quest`                                                 | completes the open objective of an active quest                                |
| `teleport`              | `x`, `z`                                                | inside the zone (whole world metres, a zone is 1024 m wide)                    |
| `teleportArea`          | `area`                                                  | to the centre of a named area of this zone (`content/areas.json`, `spill_basin`) |
| `zone`                  | `zx`, `zz`, `x?`, `z?`                                  | to another overworld zone (`ow:zx:zz`), the zone centre by default; a dead hero is revived first (also `dungeon`, `exitZone`) |
| `dungeon` / `exitZone`  |                                                         | into the dungeon behind the nearest door; out of a dungeon or a rift           |
| `spawn`                 | `monster`, `rank?` (0 normal, 1 elite, 2 boss), `level?`, `count?`, `x?`, `z?` | monsters from `content/monsters.json`, 4 m in front by default  |
| `clearCooldowns`        |                                                         | every skill cooldown                                                           |
| `god`                   | `on`                                                    | full life and a standing shield every tick                                     |
| `heal`                  |                                                         | revive and refill                                                              |
| `clearDrops`            |                                                         | the hero's drops off the ground (`pnpm perf:bench`'s boss fight)               |
| `ageDrops`              |                                                         | the hero's drops are in their last half minute: expiring, their label blinks (issue 306) |
| `reset`                 |                                                         | level 1, empty bags, no quests, no gold, tier I                                |
| `build`                 | `build`                                                 | a finished character by name (`BUILDS` in the sim's `systems/debug.rs`): level, branches, skill and stat points, bar, through the rules of play |
| `warp`                  | `ms` (negative goes back)                               | moves the **room's** world clock: event windows, the game day, `now_ms`        |

Content keys are the ids in `content/` (an unknown key answers `Unknown` in the game log). An op is fire-and-forget:
the game log says it was delivered to the hero's room, not what the room did with it, so a refused one (full bag, no
door in the zone, a transfer already under way) is silent; check its effect (`waitFor`). An op with a mistyped field
(a fraction in `x`) is logged by the game server; the API checks only the op name and answers 200. `god` lives in the
room's sim: it does not follow the hero into the next zone, so a flow that fights after a `zone` op sends it again.

**Presets** (each starts with `reset` and ends with `heal`): `fresh`; `ch1-done` (level 10, chapter 1 and 2 quests
done, 500 gold); `lvl30-geared` (level 30, chapter 2, equipped rare gear, 5 000 gold); `lvl60-tier3` (level 60,
chapter 3, world tier 3, equipped epic gear, 50 000 gold); `warden-wall`, `warden-ledger`, `warden-cinder`,
`emberwright-kiln`, `emberwright-frost`, `emberwright-storm`, `strider-needle`, `strider-wind`, `strider-bramble`,
`glossator-guard`, `glossator-red`, `glossator-blank`, `tamer-pack`, `tamer-beast`, `tamer-lash` (the same hero with the op
`build` of that name: a level 60 hero of the branch with all its points spent, the key passive, six skills on the bar and,
for a Tamer, the Sketch button's roster; of another class only the gear and level).

To play one by hand: start a stack that stays up (about 20 s once built). It prints the web and the API address.

```sh
E2E_ONLY='Level 14' pnpm e2e warden-branches --keep
```

Open `http://localhost:<web port>/play/?api=http://127.0.0.1:<api port>/v1`, choose to sign in with a code, as `me@example.test`,
make a Warden and enter the game. Then:

```sh
API=http://127.0.0.1:<api port>; MAIL=me@example.test
curl "$API/debug/otp?email=$MAIL"                                  # the sign-in code, after asking for one on the page
ID=$(curl -s "$API/debug/characters?email=$MAIL" | jq -r '.characters[0].id')
curl -X POST "$API/debug/characters/$ID/preset/warden-ledger"      # or warden-wall, warden-cinder; again as often as you like
curl -X POST "$API/debug/characters/$ID/op/teleport" -H 'content-type: application/json' -d '{"x":90,"z":60}'   # out of the town
curl -X POST "$API/debug/characters/$ID/op/spawn" -H 'content-type: application/json' -d '{"monster":"cragling","level":60,"count":8}'
```

Afterwards stop `rb_bin_api`, `rb_bin_game` and vite, and remove the two `rbe2e-*` containers it named.

## `window.__debug` (web, `VITE_DEBUG_TOOLS=1`)

All calls are cheap and safe to repeat; none runs per frame.

| Call                            | Returns / does                                                                                                     |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `probe()`                       | the old `__mmo.zone.probe()`: `x, z, tick, ownId`, `interpMs` `snapJitterMs` `corrections` `rttMs` `leadMs` `moveSpeed` (the own hero's prediction), `lateSamples` `heldSamples` (remote entities' draw delay, snapshot jitter, samples past the newest snapshot and past the extrapolation cap; also on the F9 overlay), `mobs` (monsters and players: slot, gen, kind, name, x, z), `npcs` (slot, key, role, def, name, x, z), `target`, `openings` (the wire ids marked as open to the hero), `loadedShot`, `dead`, net state, `walk` (auto-walk, [client.md §9.6](specs/client.md#96-auto-walk): mode, label, via, points, next, toGate, pin, `ended` `arrived`/`failed`, `follow` `going`/`following`, `followDist`, `resume`, `hops` gates left, `nextZone` behind the gate walked to, `goalZone` the target's, `carried`) |
| `snapshot()`                    | `screen`, `character`, `zone{key,name}`, `hud{level,gold,hp,xp,slots,toast,clock,...}`, `panels`, `economy`, `social`, `endgame`, `probe`, `quests` (slots, done, open, talk, marks, prompt, hint, offers, bounties, cutscene, props: the story objects standing) |
| `pose(out)`                     | writes six numbers into a `Float64Array`: the drawn hero's `x`, `z`, the camera's `x`, `z`, the corrections and the tick; allocates nothing, for a script that reads every frame |
| `moveTo(x, z)`                  | walks the hero (the same steering as a canvas click); poll `probe()` for the arrival                              |
| `target(slot or name or key or 'nearest', pursue)` | targets an entity in view; returns it or null. It walks up and attacks, unless `pursue` is false |
| `cast(index or title)`          | uses a hotbar slot                                                                                                 |
| `talk(npc)`, `choose(option)`   | the click on a town NPC; picks a dialogue choice (`[data-dialogue-choice]`) by index or text                        |
| `openPanel(name \| false)`      | `bag`, `character`, `skills`, `journal`, `shop`, `market`, `tier`, `rift`, `ladder`, `social`, `house`, `pk`, `menu`, `map`, `settings` |
| `waitFor(predicate, timeoutMs)` | resolves with the snapshot once `predicate(s)` (a function, or an expression over `s`) is truthy                    |
| `screenAt(x, z, y?)`             | where the world point `y` (1) above the ground at (x, z) is on the page, in client pixels (`sx`, `sy`; -1 off screen), so a flow can tap or click it |
| `screenshot()`                  | a PNG data URL of the canvas (the runner takes full-page JPEGs itself)                                              |
| `send(action)`, `stores()`      | a raw zone action; the page's own `economy`, `social` and `endgame` stores, for flows                              |
| `overlay(on?)`                  | the debug overlay, also toggled by **F9**: fps, tick, zone key, own id and position, target, entity ids            |
| `gfx(ms?, mode?)`               | measures the renderer for `ms` (4000): GPU ms per pass (`world`, `ink`, `entities`, `gear`, `fx`, `final`), CPU ms, frame ms, scale, output pixel ratio, Graphics setting, figures and particles drawn, and `sprites` (figures a frame marched into the sprite cache, composited from it, drawn live, and the marched share of the entity target), and `held` (held frames on, the share of frames held, the share of the world's tiles a held frame redrew; [performance.md](performance.md) "Held frames"). `mode` `'fence'` (default, a one-pixel read per pass; stalls the frame), `'query'` (timer queries, wrong on ANGLE Metal), `'cpu'` (no pass timed) |
| `pinScale(scale, quality?, dpr?)` | holds the render scale, and the world shader (`high`, `medium`, `low`) and output pixel ratio when given; `0` lets adapt() run again (or restores the Graphics preset) |
| `heldFrames(on)`                 | turns held frames (a still camera redraws only the tiles that changed, [performance.md](performance.md) "Held frames") off or on, to compare the look and the cost |
| `heldCheck(n?)`                  | compares held frames with whole ones: the seventh frame in a row drawn held is drawn again whole and the two canvases compared, up to `n` (30) frames; resolves with `frames`, `tried`, `mean` (a channel's mean difference, 0 to 255), `over8` (the share of pixels more than 8 apart) and `max` |
| `graphics(mode)`                | switches the Graphics setting (`auto`, `high`, `medium`, `low`) without saving it                                  |
| `world()`                       | what of the world the last frame drew: ground `patches`, the props' `kinds`, `instances`, `draws` and `triangles`, and the sun's shadow map's builds so far (`shadowBuilds`) |
| `zoneEvents(list)`              | plays zone events (`{kind, actor, other, x, z, a, b, value}`) as if the server had sent them: an enemy's fire line, sixty of them |
| `tally(mine, onMe?)`            | draws a tally in place of the server's until `null`: `[wire id, count, fading, kinds]` each, `kinds` the corrections (cut 1, red 2, ring 4; with them the count is 0) |
| `crowd(n, geared?)`             | `n` client-only figures (avatars of every class and tamer pets) walking round the hero, `geared` in the hero's worn gear; `0` removes them |
| `minimap(on)`                   | hides or shows the minimap, to measure it                                                                          |
| `audio(reset?)`                 | what the sound engine did ([audio.md](audio.md)): `status` (`locked` until the first gesture, then the AudioContext state), `mix`, `scape`, `night`, `counts` and `heard` per sound (`heard`: it started a voice; a `skill` is also counted as `skill:<key>`), the last 80 `events` and the mix's `peak` level; `reset` clears them. `snapshot().audio` holds the same |
| `pinHour(hour)`                 | draws the world at that hour of the day (0 to 24) for pictures; a negative hour follows the world clock again       |
| `camera(pitch, distance, yaw?)` | puts the camera at that pitch (0.2 to 1.35 rad, low looks across the land), distance (7 to 42) and turn, for pictures |
| `sprites(on)`                   | turns the figures' sprite cache off (every figure marched each frame) or on, to compare the look and the cost      |
| `meshFigures(archetypes)`       | issue 338 P1 to P3: draws the figures of these archetypes as baked part meshes; `null` goes back to raymarching all. `'humanoid'` (every kit, face, hair style, cloak, helm, gear flag and rank, worn gear by the gear pass as on a raymarched figure; the rig is `packages/renderer-three/src/pencil/baked/humanoid-rig.ts`, the models `humanoid-{body,hair,kits,cloaks}.glb`, `pnpm bake:humanoid`), any baked creature, pet, drop or arrow by archetype (`'blotmastiff'`; `'drop'` is all nine kinds) or model name (`'drop-coin'`), or `'creatures'` for every baked model the posed error lets the mesh path draw (`RAYMARCHED_ONLY` in `baked/creatures.ts` lists the rest, which stay raymarched unless asked for by name); a monster in a guard or burrow state, and every other figure, stays raymarched. Resolves to the archetypes drawn as meshes. The models are `apps/web/src/assets/models/*.glb` |
| `meshFiguresInfo()`             | the figures' production switch (`?meshfigs=1`, issue 338; [decisions](decisions.md#the-figures-as-meshes-are-one-production-switch-off-by-default-issue-338-2026-12-03)): `all` (the switch on) and the `states` of every archetype it has taken, `queued`, `loading`, `linking`, `late` (linked, waiting for a frame with none of its figures in view, or a loading screen), `on` (drawn as meshes), `failed` (raymarched for good on this page), `none` (no baked model); `null` with no switch made. With the switch off it lists none |
| `net(op, ms)`                    | fakes a network fault on the zone socket ([mmo.md §9.5](specs/mmo.md)): `stall` (silent both ways for `ms`, then what was held arrives), `drop` (the socket dies now, a wifi switch), `offline` (`drop`, and every socket and `fetch` fails for `ms`), `refuse` (`drop`, and sockets fail for `ms` while `fetch` works: the API up, the game server down); `lag` (from now on each message takes `ms / 2` more each way and up to a quarter of `ms` of jitter, in order; 0 ends it); `hold` is not a fault but the time a hidden tab keeps its socket from now on (`ms`, 0 = the default 15 min). `probe().reconnects` counts the times the zone came back, `probe().link` is the reconnect's state (`kind`: `up`, `trying` with `tries` of `max`, `lost` when the modal is up; `gaveUp` counts the modals) |
| `hide(on)`                       | makes the page report itself hidden (`visibilityState`, `hidden`) or shown and fires `visibilitychange`, the way a tab in the background does: the engine pauses its tick loop and keeps the zone socket with keepalives (Chrome's timer throttling is not faked) |
| `frameRate(fps)`                 | sets the Frame rate setting (`30`, `60`, `0` for unlimited; another number only reads) and returns the cap the page draws at now (30 on the title, behind the menu, map, Settings or Account, and without focus) |
| `darkNights(on)`                 | sets the Dark nights setting without saving it; returns true when the night is drawn light (outdoors with the setting off) |
| `reconnectTries(n)`              | the reconnect gives up after `n` tries instead of 24, to reach the connection-lost modal fast; `0` puts 24 back |
| `hitches(arg?)`                  | the hitch log (`features/debug/hitch-log.ts`, issue 168): `frames`, `over50`, `over100`, `worst` (ms) since the last reset, `log` (each frame over 50 ms with its `causes`: a program's `first draw`, `auto scale`, `auto world quality`, the canvas or targets resized, a `long frame` with its script, a `GC` heap drop, a `zone` change, or nothing seen on the main thread) `firstDraws` (every program's first draw with its time and screen: `title`, `game`, or `zone-load` while a zone's figures are warmed before it starts) and `events` (every Auto change, resize and zone change with its time). `true` starts it with its console lines (`[hitch] …`) when the page did not have `?hitches` or `localStorage['debug.hitches'] = '1'`; `'reset'` reads and clears the counts |

## The runner: `pnpm e2e <flow>`

```sh
pnpm e2e list                  # flows
pnpm e2e story-ch1             # one flow
pnpm e2e all                   # every flow, each on its own fresh stack (one build)
pnpm e2e click-talk market     # several flows: those marked independent share one stack (below); --isolated: one each
pnpm e2e mobile --part pc      # one part of a flow that has parts (`E2E_PARTS=a,b` too); default: all of them
E2E_SLEEP_TRACE=1 pnpm e2e auth  # at the end: the fixed sleeps by line, how long each line slept in all
pnpm e2e market --headed       # show the browsers
pnpm e2e market --keep         # leave the stack up (ports are printed; remove the rbe2e-* containers yourself)
pnpm e2e market --reuse-build  # skip cargo build when the debug binaries are already built with the feature
E2E_LOCALE=vi pnpm e2e story-ch1  # players in Vietnamese (default en) unless the flow names a language
E2E_ONLY='Turning the phone' pnpm e2e mobile  # only the steps whose title matches (flows whose steps stand alone)
E2E_WEB=build pnpm e2e market   # the production web bundle under vite preview (default dev; a flow may ask: mobile does)
E2E_WEB=build E2E_MINIFY=0 ...  # the same bundle unminified: function names in a profile (perf-bench PERF_PROFILE=1)
E2E_MESHFIGS=1 pnpm e2e monster-moves  # the figures as meshes in every page (0: raymarched), as `?meshfigs=1`
E2E_BROWSER=webkit E2E_WEB=build pnpm e2e mesh-world  # Playwright's WebKit (`npx playwright install webkit`); a flow that uses Chrome's CDP cannot
E2E_PLAYWRIGHT=/path/to/node_modules/playwright E2E_BROWSER=webkit pnpm e2e phone-memory  # another Playwright, for its older browser
E2E_RELEASE=1 pnpm e2e zone-change  # optimized API and game server (a flow that times what waits on them)
```

Needs Docker, Chrome (`E2E_CHANNEL`, default `chrome`; `E2E_SOFTWARE_GL=1` on a machine without a GPU; `E2E_CHROME_ARGS` adds
flags, e.g. `'--disable-gpu-vsync --disable-frame-rate-limit'` to take Chrome's 60 Hz cap away; `E2E_ENTER_MS`, default
60000, is how long entering the game may take, raised on a Windows machine where a headless page draws its first frame
late), `nvm use`, and `pnpm generate` once. Without Docker, set `E2E_DATABASE_URL` and `E2E_REDIS_URL` to a Postgres database and a
Redis of your own, both throwaway: the kit writes test data into them. One run:

0. checks that what `pnpm generate` writes (the contract layout, the content tables, the sim as wasm) is made from the
   sources as they are, and runs `pnpm generate` when it is not (`scripts/e2e/lib/generate.mjs`: by modification time,
   and by content for a file only touched; a few milliseconds when nothing changed). A run never tests a stale bundle;
1. starts a **throwaway** Postgres 16 and Redis 7 in Docker (names `rbe2e-<pid>-<id>-pg|redis`, free ports), migrates
   and seeds;
2. builds and starts `rb_bin_api` and `rb_bin_game` with `debug-tools` and `DEBUG_TOOLS=1` (`GAME_ZONES=1`, own
   ports, own keys), then vite with `VITE_DEBUG_TOOLS=1`. No Mailpit and no worker: the sign-in code comes from
   `/debug/otp`. The containers, the Rust build, vite and the browser start side by side; the migration waits for the
   first two, the API and the game server (started together) for the migration;
3. per player: signs in through the real e-mail OTP flow, creates a character, opens a headless Chrome context,
   enters the zone through the real UI (realm card, hero card), and applies a preset;
4. runs the flow's steps, taking JPEGs;
5. writes `docs/playtest/runs/<flow>/report.md` and the screenshots, then stops everything (also on Ctrl-C). A service
   (API, game server, vite) that exits during the flow ends it at once, with its log tail in the report, not at the
   next step's timeout.

### Run timing

The console and the report (`## Run timing`) say where a run's time went: the check of the generated files, the stack's
start-up with the containers, the Rust build, the web (vite, or its build), the migration, the API and the game server
side by side, the browser; then the flow, with the time of every step (the report's Time column) and the players' sign-in
and set-up summed, then the teardown. A phase listed with a dash ran inside the one above it or beside its neighbours, so
the phases do not add up to the total, which is the wall clock. Reading it: a slow start-up is a build (`cargo build`,
`check generated files`) or a container; a slow flow is its steps. `E2E_SLEEP_TRACE=1` adds the fixed sleeps by line.
On an Apple M4 (10 cores, Docker, other work on the machine), a start-up with nothing to build takes about 3 to 5 s; a
cold one (nothing built) adds the Rust build, about a minute.

### Several flows, one stack

`pnpm e2e a b c` starts one stack for the flows that may share it (the `SHARE_OK` list in `scripts/e2e/run.mjs`: flows
that make their own accounts and heroes and leave nothing a later flow reads, with the same `env` and `web`) and runs them
one after the other, each with its own report: the start-up and the teardown are paid once. Any other flow gets its own
stack, as before; `all` is one stack each; `--isolated` turns sharing off, `--share` turns it on for every flow (the
world's state is then shared: monsters left behind, heroes that linger, the room clock).

### Parts of a long flow

A flow may name `parts` and mark them with `c.part('name')` (the steps after it belong to the part). `--part a,b` (or
`E2E_PARTS`) runs only those parts and reports the others as skipped; without it every part runs, in order. `mobile` has
`visitors` (pages of their own: the upright first screen, turning the phone in the game, an old rotated-mode key, install guide, the site's phone section), `phone` (Aria's HUD, sheets,
camera, stick, taps, map, banners, death), `pc` (Bo's desktop HUD, key 1 and Tab, the phone's player menu, target ✕,
party frame; Aria is made for it when `phone` does not run) and `pets` (the tamer pet strip).

### Waiting in a flow

A fixed `sleep` stands for something the flow waits for: wait for that. `settled(p)` (`lib/page.mjs`) resolves when the
page's layout has stopped moving (after a resize, a panel, a view change), `untilTrue`, `p.waitFor`, `Story.within`
poll for a condition. Keep the sleeps that are the measurement (perf, power, soak, smoothness, video) and the ones that prove
that something does **not** happen. A position in a debug op is whole world units: `Debug.op` rounds `x` and `z` (the game
server refuses a fraction, silently for the flow).

`all` gives every flow a fresh stack: the sign-in endpoint allows only a few codes per address, so one stack cannot
sign in the accounts of all flows. Click-to-move is client-side and walks in a straight line, so `Player.walkTo`
detours sideways when a house stops the hero, and a flow that talks to an NPC walks to within 2 m (the vendor reach
is 2.6 m).

A step is `ok`, `FAIL` (the flow stops; the report adds the API and game log tails and a failure shot) or a `GAP`
(a thing the flow could not do yet, with the reason; it does not fail the run). The exit code is 0 unless a step
failed. Console errors of the pages are listed in the report.

Flows (`scripts/e2e/flows/<name>.mjs`; a flow is `{title, env?, run(ctx)}` with `ctx.newPlayer({name, preset, locale,
cutscene})`, `ctx.newVisitor({name, locale, screen})` (a page on the title screen, signed out), `ctx.debug.op(id, name, fields)`, `ctx.step(title, fn)`, `ctx.gap(...)`). `env` adds server variables to
that flow's stack. A new hero opens on a cutscene that holds them still; `newPlayer` and `newHero` skip it unless
`cutscene: 'keep'`.

| Flow         | What it covers                                                                                             |
| ------------ | ---------------------------------------------------------------------------------------------------------- |
| `story-ch1`  | arrival, click-to-move, the first quest giver, a fight, then all 22 chapter 1 quests through the dialogue window (`lib/story.mjs`; the kit does travel, quest monsters, a level 20 hero in god mode and the night clock), journal, skill tree and character sheet, and the save in the database |
| `auth`       | sign up and sign in both ways, on a phone and a desktop: a username account (bad and reserved names refused, the no-recovery warning, a case-insensitive sign-in, a wrong password), an e-mail account verified with a code, an e-mail added in Settings → Account, a password added to a code account, a forgotten password reset by code (the old one refused) |
| `auth-phone` | the sign-in card and the hero cards on the **production web build**, held sideways at 844x390 and 667x375 (touch), upright at 390x844 (the phone's own layout, no tap before the card) and on a 1280x720 desktop: Sign in, Create account (username, email), the code steps, Forgot password, the realm, create and hero cards; each card measured (fits or scrolls, inputs 16 px, taps 40 px) in a table in the report |
| `sage-panel` | the Sage's panel (a click on Alder): the three rows, a skill refund through the tree and back, an attribute reset with its confirm, desktop and 390x844, Show the way from the skill tree (a pin on Alder), and from another zone (the guide walk to the nearest sage's zone) |
| `skill-trees` | one hero per class, all six (Cyborg refused, then unlocked by the kit): K, a point spent by clicks, the class’s mastery boards |
| `warden-branches` | the Warden's branches (class-branches.md): read at 14, the Wall chosen at 15 by clicks, then the Debt Ledger and the Cinder Oath at the sage, free; with each six slots filled and every skill used on elites; level 30 with Avalanche, a paid change, Page-Ripper, two skills borrowed and a third refused; a reload; the three level 60 presets |
| `emberwright-branches` | the same flow (`scripts/e2e/lib/class-branches.mjs`) with the Emberwright's rows: the Kiln, Frost-Ink and Storm-Nib, Call the Storm at 30, Deep Freeze after a paid change, two skills borrowed from the Kiln; the three level 60 presets |
| `strider-branches` | the Strider's branches, the same steps (`scripts/e2e/lib/class-branches.mjs`): the Bramble at 15, the Needle and Wind-Bow at the sage; level 30 with Hundred Arrows, a paid change, Nightfall, two skills borrowed from the Bramble and a third refused; a reload; the three level 60 presets |
| `glossator-branches` | the same flow with the Glossator's rows: Sketch-Guard at 15, Red-Pen and Blank Page at the sage, every skill used, Palimpsest at 30, a paid change back to Red-Pen with The Red Pen, two skills borrowed and a third refused, a reload, the three level 60 presets |
| `tamer-branches` | the Tamer's branches (class-branches.md), the steps of `warden-branches` (`lib/class-branches.mjs`, one flow for any class with branches): the Pack with the Sketch button's roster picked on the skill screen, the Great Beast and the Lead-Lash, each used on elites; The Whole String; a paid change and The Great Sketch; two skills borrowed and a third refused; a reload; the three level 60 presets, and each of them on an 844x390 touch screen in Vietnamese |
| `collection` | the Collection panel (mmo.md §12.8): a hero already at level 15 logs in and gets one toast, a kill shows in its page, a reload gives nothing twice, the panel on an upright Vietnamese phone |
| `bounty-board` | the offers at Bram, one taken, hunted and paid, the board posting again, and the board in Vietnamese |
| `allies`     | Linnet and Dunstan in the cellar: they follow, kill blots while the hero casts nothing, fight the boss and leave |
| `cutscenes`  | the opening beats by Space, Next and Escape; the hero stands; a beat passing by itself with the camera on its place; Skip in Vietnamese |
| `story-props` | every chapter 1 story object where its quest is, the memory’s chalk town, the word scraps, the mend played through the UI and kept over a reload, the state after Act I, no shader error |
| `loadouts`   | two loadouts saved and switched (bar and gear), kept across a reload; no meditation on a default server |
| `meditation` | with `MMO_AFK_XP=true`: an alt sits, the day counts, walking gets them up, the highest hero is refused |
| `market`     | A lists an item at the market clerk, B buys it, both get mail, both claim                                  |
| `trade`      | direct trade in Vietnamese and English: an ask from 20 m refused with its line; the player menu's Trade, declined and withdrawn; asked again and accepted, an axe and gold on the table, a lock undone by the other side's change, both locked and confirmed, the axe and gold moved; a table closed by its ✕ moves nothing |
| `party-chat` | say chat between two accounts, a party invite and accept, party chat                                       |
| `friends` | a friend request from the player menu (desktop), pushed to a phone player who accepts; both lists online, the phone panel measured at 844x390 and 667x375, a whisper from the list, removal |
| `chat-history` | a late joiner reads the kept World-tab lines with their times and the login lines; a reload does not announce again |
| `map-chat`   | the pencil map in en and vi (M, a row centres it, Esc closes it), the typing and say bubbles between two players, a shared location's chip opening the map on its walk pin, the desktop chat log scrolling with the wheel (25 lines, no camera zoom over it), the key list in the Esc menu, fullscreen from the HUD button and F10 |
| `auto-walk`  | auto-walk in Vietnamese (client.md §9.6): a pin dropped by a left click on the map and its choice, the guide's dashed trail on the ground and the minimap, a click on the pin clears it, a walk to a new pin that arrival clears, the quest arrow as a button and a movement key taking over, a tracker row and the badge's cancel, a quest mark clicked on the map walked to until arrival, and a quest two zones away (Kitefield): at level 1 the walk stops at once with the level gate's toast, at level 10 a tracker row click walks through two gates and arrives with no key pressed. The map's top canvas has `toPx(x, z)` in a debug build, so the flow clicks where a player would |
| `click-talk` | mouse-first guidance, in Vietnamese: a left click on Bram and on the stash keeper Pell from 10+ units walks the hero up and opens the talk with no E key |
| `follow-online` | the online list and Follow in Vietnamese (mmo.md §11.6): three heroes, one in the next zone; the list from the chat-tab button with this zone first; Go to walks to a hero and follows them as they walk two legs; a movement key ends it; the player menu's Follow and Esc; Go to on the hero in the next zone heads for the road gate |
| `online-panel` | in Vietnamese, the owner's layout report: the online list with two heroes on a desktop at 1280 × 720 and 1150 × 500, every row one line (details unwrapped, buttons side by side) inside the window, and the chat tabs with Online on one row; the list as a sheet at 844 × 390 and 667 × 375 with nothing outside it; the phone chat's Send button (pale when empty, sends, empties the field, keeps the focus) |
| `player-menu` | in Vietnamese with the real mouse and a touch: a left click on a player only targets (the hint and the frame's "⋯" button show), a right click opens the menu, a right drag turns the camera and opens nothing, the button opens it, a tap targets and a long press opens it, and left clicks on a duel opponent hurt them with no menu |
| `pk-duel`    | in Vietnamese: Hearthmere outside its duel ground refuses a duel and a level 1 hero's open PK with lines that say where to go; the ground in the world and on the map (M); one inside and one outside refused; two duellists inside hurt each other, a bystander is untouched, the one who walks out loses; a level 1 duel ends at 1 hp; a Larkmeadow waystone refuses with its own line; then two geared heroes duel in the open until it ends |
| `free-kill`  | in Vietnamese, through the hotbar: a level 30 hero in Free-kill hurts a real player of level 30 in Peace (both pages); a level 19 one is never picked, and a blow at them gets a line; a wanderer is hurt, killed (+2 PK points, nothing gained) and comes back; a boss loses life, and a Warded one does not until its barrier is gone, which the target frame says; a wanderer that takes a duel fights it to the end |
| `dungeon`    | hoarwood door, a dungeon zone, a kill inside, the way out                                                  |
| `transfer`   | through a road gate and back with the client's own transfer handling, then a reload; zone, level, gold and bag in the HUD and the database after each leg (the protocol's refusals and node drains: `apps/rust-api/scripts/transfer-e2e.sh`) |
| `transfer-loop` | zone changes in a loop (Hearthmere, Larkmeadow, Kitefield, the smooth-play route) with level 30 fights between, god mode only in the first room so the hero falls now and then; any change over 30 s fails (`LOOP_ROUNDS`, default 8; `LOOP_FIGHT_MS`, default 8000) |
| `night-look` | the night look (issue 106) in Vietnamese: Hearthmere and a Larkmeadow field at noon, dusk, midnight and dawn (`pinHour`) with Dark nights off (the night drawn light) and on (the full night), the Settings panel with the toggle, a hoarwood dungeon at midnight and noon |
| `monster-moves` | a monster's moves frame by frame, pictures only: `E2E_MOVES=monster[:rank][:take+take],...` with takes `hit` and `miss` (from 6 m), `near` and `dodge` (beside it), `still` (from afar, unnoticed) and `end` (its death); per take a folder of frames with `frames.json` and a 4x4 strip. `E2E_PHONE=1` is 844x390, `E2E_HUD=1` keeps the HUD and the minimap |
| `warden-fx` | the Warden's branch mechanics (issue 403), pictures of each: Debt growing, lapsing, collected and on the hero; fire lines laid, crossed, taken up, a stranger's and an enemy's, sixty in view; waves; Keep the Door with a blow caught in its free time; a duel of two heroes; Avalanche. 1280x720, or `E2E_PHONE=1` for 844x390; `E2E_MESHFIGS=0/1`, `E2E_GRAPHICS`, `E2E_ONLY` (a pattern of step names), `E2E_FIELDS`, `E2E_FOE` |
| `emberwright-fx` | the Emberwright's branches (issue 403), pictures of each: nibs joined, apart and running out; Ruled Bolt with its forks; Back to the Nib; the Living Storm's triangle; the Temper counted and the Freeze; Frost Rule crossed; Hammer-Tap; vented Heat; Crackle Glaze whole and broken; the Kiln's shut door and its Vent; whose nibs are whose, forty in view; a duel; the icons. The settings of `warden-fx` (the stage of both is `scripts/e2e/lib/class-fx.mjs`) |
| `strider-fx` | the Strider's branches (issue 403), pictures of each: Thread Through and the Needle's other skills, an Opening taken; the Folded Arrow out, hanging and home, Run the Wind, a loaded shot, the legs of a hero that runs one way and shoots another; venom doses, trip cords, traps and Dead End; a stranger's and an enemy's. Same harness and variables as `warden-fx` (`scripts/e2e/lib/class-fx.mjs`); `E2E_ENTER_MS` for a machine where a headless page is slow to its first frame |
| `glossator-fx` | the Glossator's branch mechanics (issue 403), pictures of each: corrections written, struck through, mixed, copied and on the hero, the final strikes, Blotch puddles; formations, a volley and Rub Out; mending Words, Stand By You, drying ink and other heroes' Words; a duel of two heroes; the skill panel of each branch. Same harness and variables as `warden-fx` (`scripts/e2e/lib/class-fx.mjs`, the class is a parameter) |
| `tamer-fx` | the Tamer's branch mechanics (issue 403), pictures of each: the pack fanned out, called in, running dry and falling together; the ram, Pointed and Tandem blows, Back to Back's split blows and the beast falling in its Tamer's place (that one and the pack's fall played as events); The Lead slack and taut, Reel In, Set Them On, Whipcrack round a held foe and The Whole String; another Tamer's marks as a stranger's and in a duel; the skill panel of each branch. Same harness and variables as `warden-fx` |
| `perf-crowd` | a measurement (run `--headed`): ten heroes of the classes with branches on one elite group, one page measured: frames, GPU, CPU and its GPU passes with one hero alone, ten standing, fighting, fighting with the other nine hardly drawing, and at Graphics auto pinned. `E2E_PHONE=1` is 844x390, `PERF_ONLY`, `PERF_MS`, `PERF_PIN` |
| `hp-bars` | health bars over heroes (issue 110) in Vietnamese: own hero and another player at full and partial health with Settings > Health bars over heroes On and Off, and the Settings panel |
| `drop-labels` | drop labels (issues 238 and 303), pictures and rules: a pack of tonics, gold and a material out of reach with one counted label each and two items with a label each, labelled at the drop; 8 s later every label has faded; while Alt is held (the mouse on a drop; Settings > Drop labels: Always on; Only when held shows a new drop's label only while Alt is held) they are back; no label for the auto-picked kinds inside the magnet with labels asked for; on a phone the menu's Drop labels row shows and hides them; the hero's own rare and legendary items with a minute left (`ageDrops`) show their label, blinking, once the others have hidden; a 1280x720 page and a phone held upright (390x844) |
| `shared-drops` | public drops (mmo.md M9) in Vietnamese, two heroes: A throws an axe out with the bag's button and B sees its label and takes it; A alone kills a boss and B sees its items, not its gold, and takes one; both load the page again and the items are B's alone |
| `drop-beams` | great drops and upgrade glow (issue 192), pictures only: a rare, a legendary and a unique sword dropped beside a hero (beams, minimap marks) and the hero holding a +5 and a +7 sword, at Graphics Low and High, on a 1280x720 page and a phone held upright (390x844); the bag with a glowing +7 sword |
| `wanderers` | wanderers (issue 116, mmo.md §11.7) in Vietnamese with the service on short periods: the switch off and nobody comes; on, one or two come near a new player with a login line and an online list row, kill monsters, walk and say a line; a whisper gets a short answer or none; off again and they log off; then a reset on a 90 s period deletes the old characters and new names come |
| `scrapers` | the Scrapers (mmo.md §11.9) through the real UI, the wanderers service with only that cast: a level 14 hero in Larkmeadow sees them come in (levels, `characters.scraper`, the pale violet plate with the faction's tag); 30 s beside a calm one, which Attack, Tab and Cleave neither pick nor hurt; a weaker one warns (toast, system line, sound, a violet blip checked to be visible inside the minimap's disc where the hunter is), waits 7 s, strikes (the plate turns strong with its mark; Tab picks it) and pays when it falls (xp, `outline_scrap`, the quest, no PK points); a calm higher one clicked and attacked fights back at once and is shaken off; a fall to one costs the gold a fall to monsters costs; 60 s in the waystone's safe ring with no hunt; Sister Orla's two quests, the daily again after a `warp` of a day; the warning and a name in Vietnamese on a phone and on a desktop; with Settings > Hide Scrapers' taunts their lines stay off the page and the warning shows. Restarts the service with `SCRAPERS_LOOK_S` long, then 12 s; the kit carries heroes and Scrapers to each other; hunts and said lines are also read from the service's log. About 12 minutes; a step alone with `E2E_ONLY='^8'` (2 to 4 minutes; step 7 needs `'^(7\|3)'`) |
| `mobile` | touch mode (issue 122, client.md §9.5) in Vietnamese with touch emulation, on the **production web build** (`web: 'build'`: CSS order and chunks as deployed): the title's touch layout and the portrait hint; upright play after Chơi luôn (Threads on an iPhone: the view full height, no plate over a control or another plate, no round button over another, no banner under the controls at 390x844, 375x667 and 430x932, the first-steps card, the talk prompt, the bag, map, chat and dialogue as bottom sheets, then 844x390 again); the HUD at 667x290 to 1180x820 with no hotbar button under a plate and its coverage (at most 13 % at 667x290); the touch settings (compact HUD, hide the frame; four modes measured, kept in `mmo.touch.v1`); the camera view (client.md §9.7: 'Mặc định', 'Trên cao', 'Tự do', each with and without 'Khóa xoay', pitch and yaw from `__debug.probe`, a drag turning only when unlocked, the tilt and zoom kept after a reload); the stick walks; a tap on Bram from 10 units talks; a tap on the quest board walks up and uses it; Attack picks a monster and hurts it; a skill button casts; the bag as a sheet and the chat opened; a tap on the tracker opens the quest sheet and 'Đi tới' walks; every panel and dialog (character, bag, skills, journal, menu, settings, social, house, PK, shop, market, tiers, rifts, ladders, craft, mail, an NPC talk, the board, a confirm) as a sheet that fits 667x290 and 844x390, scrolls, has no HUD over it and no button under 36 px; the map sheet; banners (target, invite, auto-walk) clear of the controls and the tracker at five sizes; the respawn card; then a desktop page at 1280x720 with no touch HUD or settings (character and journal shots), key 1 with no target picks the nearest monster (never the player beside) and hurts it, and Tab, Tab, Shift+Tab cycle monsters; the desktop camera is today's by default and keeps its own `mmo.camera.v1` |
| `touch-use` | touch (client.md §9.5), in Vietnamese and English: beside Bram with a monster near, Attack tapped again and again hurts the monster and opens no dialogue (also with a finger held on the stick), the Talk / Use button opens the talk, is dimmed but live in the fight and gone away from the person; at 667 × 375, 667 × 290, 844 × 390 and 932 × 430, and held upright at 390 × 844, 375 × 667 and 430 × 932 (vi and en), it is 44 px or more and clear of every control, with the full HUD (compact off) too, and no hotbar button is under 44 px |
| `first-visit` | a first visit with a cold shader cache (issue 119): Chrome and Edge (`FIRST_VISIT_CHANNELS`), headed on the real GPU with new profiles; times the loading screen, the first world frame and entering the zone, 20 s in the zone for hitches, then a lost WebGL context and its notice |
| `loader` | the first-load screen (client.md §12.3) on the production build: a cold first visit over slow 4G (on the first paint within 500 ms of the first byte, the % only rising to 100, then sign-in; a GIF of the bar), the screen at 1280x720, 1920x1080, 844x390 and 390x844 in vi and en, an old rotated-mode key (cleared, the plain screen), a return visit, a boot file that fails, no WebGL2, a 20 s stall, reduced motion, Windows Chrome and Edge user agents |
| `rift`       | level 60 at tier 3 opens a rift with a keystone at the statue, a kill, the way out                          |
| `audio`      | sound ([audio.md](audio.md)) through `__debug.audio()`: locked until a click, title music, footsteps and sheets, a fight, skills, a tonic and a level up, night and day, death, travel and the dungeon’s scape, the settings (mute, a hidden tab, kept across a reload, Vietnamese), an Emberwright’s bolt, then the six classes’ skills, blows, channels and resource, and a Tamer’s companion; then the monster families and bosses, drops, a rift, cutscenes, dialogue and a quest, a duel and PK, the market and its mail, and the world boss |
| `render-perf` | client render cost (docs/performance.md "Pencil renderer frame", "Held frames"): a quiet field, the town still and walking, the market with 40 extra figures (plain and geared), a boss fight as a Glossator and as a Tamer; GPU ms per pass at a pinned scale 1.0 and what Auto reaches, with the GPU's busy share, watts and clock and Chrome's CPU and energy; then each Graphics setting standing still at noon with a PNG and `heldCheck`; to `perf.json`. `PERF_GRAPHICS=high\|medium\|low` measures a preset, `PERF_ONLY=field,tiers,...` some scenes only, `--out` keeps a before and an after |
| `perf-bench` | the perf bench (`pnpm perf:bench`, headed; docs/performance.md "Perf bench"): a busy town (20 extra figures, a say line every 1.5 s), field play (W held, a right-drag turning the camera) and a boss fight (the inkwell, elites and wisps kept up, every skill cast), 60 s each at Graphics Low and Auto on the production bundle; fps average and p5, frame-time p50/p95/p99/max, frames over 50 and 100 ms, long tasks (`scripts/e2e/lib/frames.mjs`), GPU busy (macOS `ioreg` with watts; Windows `typeperf`), Chrome CPU, scale and frame cap, to `bench.json` and `bench.md`. `PERF_GRAPHICS`, `PERF_MS`, `PERF_SETTLE_MS`, `PERF_ONLY`, `PERF_DPR`, `PERF_LABEL`, `PERF_SHOTS=1`, `PERF_HEAP=1` (JS heap growth per scene after a forced collection), `PERF_ALLOC=1` (sampled allocations per scene with each function's main callers, `*.heap.json`), `PERF_PROFILE=1` (a main-thread CPU profile per scene, `profile.md`), `PERF_TRACE=1` (a Chrome trace per scene: style, layout, paint, GC, tasks over 50 ms; `PERF_TRACE_EXTRA` adds categories), `E2E_MINIFY=0` (function names); compare two runs with `pnpm perf:compare base.json head.json` |
| `power` | what each screen costs the machine (docs/performance.md "Heat"): the sign-in card, the hero list with its live preview, town idle and walking, the map, the Esc menu and the bag open, a fight, and the tab hidden (the kit's `hide`); frames drawn and rAF a second, GPU busy (`ioreg`) and the GPU's watts and clock (IOReport, `scripts/e2e/lib/gpu-power.c`), the CPU % and energy impact of the run's Chrome processes (`top`, macOS), the scale Auto settled on, to `power.json`. 1440x900 at DPR 2. `POWER_MS` (default 12000) per scene, `POWER_FPS=30\|60\|0` sets the Frame rate, `POWER_GRAPHICS=auto\|high\|medium\|low` the Graphics setting; `--out` keeps a before and an after |
| `phone-memory` | what the game weighs on a phone's screen: programs, textures and buffers, and on macOS WebKit's GPU and page processes with their peaks, from the load to a minute in the first zone (docs/performance.md "Phone memory"). `E2E_BROWSER=webkit`; `MEM_TITLE_MS`, `MEM_ZONE_MS`, `MEM_QUERY='&meshfigs=0'`; `memory.json` |
| `soak` | a long session checked for leaks (docs/performance.md "Heat"): a level 30 Tamer and its companion, `SOAK_MIN` minutes (default 30) of rounds (town, a walk, every panel opened and closed, a zone transfer and a fight, a network drop and its reconnect, every third round back to the hero list and in again); after each round, with the garbage collected, the JS heap, DOM nodes, listeners, audio nodes and contexts, live WebGL objects, the worker's memory and each Chrome process's RSS, with their slope an hour, to `soak.json` |
| `smooth-play` | smooth play on Windows (issue 168): Chrome and Edge (`SMOOTH_CHANNELS`), headed on the real GPU with a new profile (cold) and again on it (warm, `SMOOTH_VISITS`); each visit times the loading screen, the sign-in card shown and usable, the keys typed in it, the realm card's click right after the sign-in, then `SMOOTH_MIN` minutes (default 5) of a level 30 Tamer through Hearthmere, Larkmeadow (its world boss once) and Kitefield, fighting each zone's own monsters, with each zone change timed and its frames counted apart from play; frames over 50 and 100 ms (any build) and the hitch log (`__debug.hitches`), to `smooth.json`. The production bundle (`web: 'build'`). `SMOOTH_ARGS=--use-angle=gl` runs the page without D3D11's costly first draws (the path of a Mac or a phone) on the same machine |
| `leak-dom` | which action leaves DOM nodes behind (docs/performance.md "Heat"): each soak action (idle, every panel, a zone transfer out and back, a fight, a network drop) three times on its own; after each, the nodes Chrome counts (CDP, after a GC), the elements in the document, listeners, the heap and the element classes whose count changed |
| `reconnect` | the network drops and comes back (mmo.md §9.5): a 3 s dip, a wifi switch, a 15 s silence past the server timeout, 45 s offline past the ticket (with the reconnecting badge), a frozen tab, a hidden tab whose game server refuses for 12 s, and the tries running out to the connection-lost modal and its Reconnect; after each the hero sees the other hero, the monsters and every NPC again within 10 s, by `probe()` counts. Hero A plays in Vietnamese |
| `site-shots` | the site's pictures (`apps/web/public/site`, [README](../README.md#the-site)): twelve scenes with the HUD hidden at a pinned hour, the HUD and nine panels the guide shows, and one geared hero per class close up, as WebP (1200 px and a 720 px `-sm` copy) with their sizes in `shots.json`. `SITE_SHOTS=scenes,hud,classes` takes only those groups. Commit the pictures |
| `draw-failures` | what happens when the world cannot be drawn (client.md §12.3): the props' file fails twice, never comes, comes broken or slowly, or is gone after a deploy; no `DecompressionStream`; a program or a render target of the normal form fails at High (from the start and in play), then the low form too; a slow link, which is no failure. Each is forced by an init script and must end in the game or in a message whose button works, with pictures of each message at 390x797 and 844x390. Any browser (`E2E_BROWSER=webkit`), the production bundle (`web: 'build'`). `DF_REPORT=1` also waits for the performance report and reads its `low-fallback` |
| `mesh-world` | the world's meshes in the game: live WebGL objects and their bytes over `MW_LAPS` (4) laps of three zones (they must not grow), frames a second at the default Graphics, then where Graphics Auto settles and its steps in play. `MW_SCREEN=390x797@3` a phone; runs in WebKit too (`E2E_BROWSER=webkit`) |
| `zone-change` | the stall on entering a zone (docs/performance.md "Zone changes"): in one new browser profile, a new hero's entry from the hero list, then a level 30 hero through `ZC_ROUTE` (default three overworld zones, two of them again, Hoarwood and its dungeon) by the real transfer, `ZC_DWELL` seconds (default 30) in each; per change, from outside the game: when the new zone was on the screen, the client's `zone-change:*` marks, the long frames, WebGL call time, first draws and the entering overlay (which must be gone at the end), and the slow frames of each stay; to `zone-change.json`. `ZC_CAST=1` keeps the picture held through each change's longest freeze, `ZC_NO_PRELOAD=1` turns the compiles ahead off, `ZC_PROFILE=1` and `ZC_TRACE=1` add a CPU profile and a trace. Headed on the real GPU (`--headed`) with `E2E_RELEASE=1`. The production bundle (`web: 'build'`) |
| `hero-style` | the Hero style setting (client.md §10.3): a hero made on the title, walking, fighting and in level 30 gear, Classic and New switched in view, a reload, `?hero=old`, a page without `hero.bin`, a phone in Vietnamese; which hero files each page asked for |
| `own-hero` | does the own hero rubber-band (docs/performance.md "The own hero"): a level 30 hero runs back and forth and in a circle and mashes Space standing and running, `OWN_MS` (default 15 s) each, on the local link and with `__debug.net('lag')` at each of `OWN_LAGS` (default `0,20,100` ms); per scene the prediction's corrections and how far the hero, read where it is drawn each frame, went against its run or roll, and the share of the frames of a straight run whose step is a third off; to `own-hero.json`. Fails past 5 corrections or 2 units backwards in 10 s (`OWN_STRICT=0` only measures) |
| `straight-run` | does a long straight run stop (docs/performance.md "A long straight run"): a level 30 hero runs across a zone without letting go (W held, or a finger on the touch stick), on a way that nothing blocks (`lib/long-path.mjs`), 75 s a scene (`RUN_MS`): Hearthmere, Larkmeadow and Kitefield, on foot and on a mount, Graphics Low and Auto, the page 4x and 6x slower, a phone upright and sideways, and with the link quiet (`__debug.net('stall')`) or the game server stopped (SIGSTOP, not on Windows) for a moment. Per scene the long frames and, apart from them, the time in which the drawn hero came no farther, its steps back and the camera's, each with time, place and distance; to `straight-run.json`. Fails past a frame of 50 ms (100 with the page slowed) or a stand of 100 ms (`RUN_STRICT=0` only measures). The `far-` scenes run 3 minutes there and back on an upright phone's screen (docs/performance.md "A long run on a phone"): a 4G link (`lib/link.mjs`: a proxy on the game's socket that holds both ways for 200 to 600 ms after a loss and lets the burst go), the client's worker slowed and its timers late, the 30 fps cap with the page busy for an uneven time after each frame, WebKit, and `far-gate`, to and fro through a road gate with a finger that never moves. They also keep the page's own performance report with its `hitchCauses`. `RUN_SCENES=<regex>`, `RUN_MS`, `RUN_SERIES=1` (every frame), `RUN_PROFILE=1`, `RUN_TRACE=1`; `--headed` with `E2E_RELEASE=1`. The WebKit scenes need Playwright's WebKit (`pnpm exec playwright install webkit` in `apps/web`). `RUN_SIMULATOR=<udid>` adds the `far-ios` scenes: Safari in that iOS Simulator (`lib/simulator.mjs`; Xcode with an iOS runtime) |
| `world-boss` | warps the room clock to the minute of the 20 minute warning (both heroes see it), sends both to the spill basin, warps into the window: the event raises the boss (an `inkwell` figure), two heroes kill it |
| `intro-video` | the site's intro video (`apps/web/public/site/intro-vi.*`): a Vietnamese visitor at 1280x720 signs in and makes an Emberwright, then title and end cards, a quest at Bram, a walk, the map, a fight with four skills, the camera turned, zoomed and tilted with the real mouse (with drawn hints), a party and say bubbles with a second account, the market and the world boss. Each part is a clip (CDP screencast, the game's own sound tapped from WebAudio); the cut is described in [Re-recording the intro video](#re-recording-the-intro-video). Commit the media; the raw source stays in `.local/intro-video-source/` |
| `class-video` | one class's video for the game's Facebook group (issue 403), `--class <id>`: an opening, one real fight per branch under captions, an end card; recorded and cut to `.local/class-videos/<class>.mp4` of the main checkout ([Class videos](#class-videos)). Not committed |

The latest run of each flow is committed under `docs/playtest/runs/<flow>/` as evidence; a rerun replaces it.

### Re-recording the intro video

```sh
pnpm e2e intro-video --reuse-build        # records every clip, then cuts (about 10 minutes)
node scripts/e2e/lib/intro-cut.mjs        # cuts again from the last recorded clips, no stack needed
node scripts/e2e/lib/intro-cut.mjs --from .local/intro-video-source   # cuts again from the kept raw material
INTRO_VOICE=1 node scripts/e2e/lib/intro-cut.mjs   # opt in: the offline Vietnamese voice under the game's sound
```

The script (what each segment shows, its length, the Vietnamese and English captions, the voice lines used only with
`INTRO_VOICE=1`, and the text drawn over the picture) is `scripts/e2e/lib/intro-script.mjs`; the flow is `scripts/e2e/flows/intro-video.mjs` and the
recorder `scripts/e2e/lib/recorder.mjs`. Clips land in `node_modules/.cache/intro-video/` (`clips.json` lists their
frames, sound and marks). `scripts/e2e/lib/intro-cut.mjs` needs `ffmpeg` (with libx264, libvpx-vp9, libopus) and
`cwebp`: it turns each clip into 30 fps, trims each segment from its mark (speeding up the stretch to a later mark when
one is given) at the segment's planned length, joins them with short cross-fades, keeps the game's own music and sound
(no voice) and encodes, sized to stay under 8 MB. The Vietnamese captions are **burned into the frames**: the local
ffmpeg has no libass and no drawtext, so `scripts/e2e/lib/intro-captions.mjs` draws each caption line to a transparent
PNG with the headless Chrome the flow already runs (the game's paper plate and ink, 30 px, centred 96 px above the foot: over the
hotbar and skill bar, under the quest tracker and the chat box; Vietnamese set by the browser) and the cut lays each one over the picture with `overlay` and
`enable='between(t,a,b)'`, from the same cue list as the English track. A caption faster than 18 characters a second
is reported. With `INTRO_VOICE=1` the offline macOS voice `say -v Linh` reads the `voice` lines, the game's sound
ducks under it and a segment stretches to fit its line (none when that voice is missing):

| File in `apps/web/public/site` | What |
| ------------------------------ | ---- |
| `intro-vi.mp4`                 | H.264 + AAC, two-pass, the size budget sets the bitrate |
| `intro-vi.webm`                | VP9 + Opus, two-pass |
| `intro-poster.webp`            | the poster (the title card) |
| `intro.en.vtt`                 | the English translation, one cue per segment, placed at the top of the frame; an optional track, off by default |

**The raw material is kept**, by default, in `.local/intro-video-source/` (gitignored, never committed; `--no-keep-source`
on the flow, or `INTRO_KEEP_SOURCE=0` on the cut, skips it). A run replaces it. It holds what an editor needs to cut
the film again or change it:

| In `.local/intro-video-source/` | What |
| ------------------------------- | ---- |
| `clips/<name>.mkv`              | every recorded clip, full length, 1280x720 at 30 fps, with the game's own sound at the same clock; no captions, no voice (the flow's own labels, hints and cards are in the picture) |
| `soundtrack.wav`                | the sound of the cut: the game's music and sound, the fades, -16 LUFS |
| `master-clean.mkv`              | the final cut with no burned subtitles |
| `captions/`                     | `intro.vi.vtt`, `intro.en.vtt`, `cues.json` (time, text and PNG of each cue) and the PNG plates `caption-NN.png` |
| `manifest.json`, `README.md`    | each clip (scene, length, marks, the script segments cut from it) and each segment of the cut |

`node scripts/e2e/lib/intro-cut.mjs --from .local/intro-video-source` cuts again from the folder with no recording and no
stack: change the segment lengths or the Vietnamese text in `intro-script.mjs` first. It rewrites the site's files and
the folder's master, soundtrack and captions, and leaves the clips as they are.

The run's report, the poster and three stills go to `docs/playtest/runs/intro-video/`. The site embeds the video with
`apps/web/src/site/render/video.ts` (home and How to play; its text is `video` in `site/text/<lang>.ts`): no track is
`default` (it would double the burned text), and only English pages list the English track.

### Class videos

```sh
pnpm e2e class-video --class warden               # records every part, then cuts (about 4 minutes)
node scripts/e2e/lib/class-video/cut.mjs warden   # cuts again from the last recording, no stack needed
```

One short video per class (60 to 80 s, 1920x1080 at 30 fps, H.264 and AAC, Vietnamese game and captions, the game's own
sound and music, no voice): 3 s of opening (the class's name and hook), a part of 17 to 22 s for each branch and a 3 s
end card. Needs `ffmpeg` with libx264. It writes `<class>.mp4` and a contact sheet of one frame a second, `<class>.jpg`,
to `.local/class-videos/` of the **main** checkout (`CLASS_VIDEO_DIR` for another folder). Neither is committed.

- **Words** are read from `.local/class-videos/words/<class>.json`: `{hook, branches: [{id, name, idea, captions:
  [{text, skills}]}], end, post}` (`post` is the Facebook text; the video does not show it). Without the file the names
  and lines of `content/text/vi.json` stand in, and each caption is the names of the skills it shows.
- **Scenes** are each class's own, `scripts/e2e/lib/class-video/scenes/<class>.mjs`: the hero's name, `opening`, `end`
  and one part per branch with its `color`, `field`, an unfilmed `setup` (a level 60 build of the kit, gear, ranks, the
  bar) and the filmed `play`. In `play`, `k.beat(skill, ...)` brings up the caption that names those skills, in time with
  them, and `k.still({who, hold, zoom})` holds a small sign on screen, drawn nearer by the cut (`{on: selector}` looks at
  a plate of the HUD instead). The kit is `lib/class-video/kit.mjs`. A class is added by writing its scenes file.
- **Each class plays in its own lands** (the scenes' `zone`; the Warden's is Hearthmere), so the videos do not look
  alike. The kit travels to a part's `field` before it pins the hour and the graphics, because another zone forgets both.
  A change of zone also sends away what a class has left standing (the Sketch-Guard's soldiers).
- **A scene must not depend on a damage number:** `k.far` brings fresh foes in before a beat that needs some,
  `k.standing` replaces a foe that fell too soon, and `k.must` presses a skill again until its cooldown runs.
- **Companions** are monsters to the page: the kit never aims at them. `k.sketch` draws them and `k.stance` fans them
  out or calls them in, whatever the last take left. Foes stay on the field between takes of one session.
- **A party** (`k.company`, `k.gather`, `k.fight`) is played by more heroes in a second, plain browser. Each wears a hood:
  with a bare head, the renderer draws their class's headwear on the recorded hero's head as well.
- **The picture** is recorded at 1920x900 from a headless Chrome window of its own scale (a screencast of an emulated
  viewport comes out in CSS pixels), the HUD cut down to the status bars and the skill bar. The 180 px above it are the
  caption band, so a caption never covers the hero or the fight; its letters are 1/18 of the height, two lines at most
  (a longer one is refused). A branch's title card holds its first 3 s or so, and is gone before the first caption comes.
- **What the kit does for the picture:** the build, the gear (the weakest, or the foes fall before a branch shows
  anything), monsters of level 60 put down round the hero, cooldowns cleared before a cast, loot cleared, and a heal when
  the hero falls under about half its life (the run's report counts them). Every blow is the game's own, and nothing is
  sped up.
- **The cut** (`lib/class-video/cut.mjs`) sets the sound to -16 LUFS with one gain and a limiter, and warns of a part or
  a video outside its length, a caption faster than 18 characters a second, or a true peak over -1 dBFS.
- Raw clips are in `node_modules/.cache/class-video/<class>/` (about 2 GB a class); delete them when the cut is good.

## The zone load test: `pnpm load:zone`

```sh
pnpm load:zone -- --bots 100                                     # one instance of 100 avatars, 120 s
pnpm load:zone --label t2-400x4 -- --bots 400 --zones 0:0,0:-1,1:0,-1:0 --duration 120s --warmup 15s
pnpm load:zone --reuse-build -- --bots 20 --duration 20s         # skip cargo when the optimized binaries are built
pnpm load:ramp --prefix cap --steps 200,400,600,800,1000,1200 --soft-cap 0 -- --zones 0:0,0:-1,1:0,-1:0 --duration 120s
```

`scripts/load/zone.mjs` starts the same throwaway stack as `pnpm e2e` (`scripts/e2e/lib/stack.mjs`) with optimized
builds (the API with `--release`, the game server with `--profile game-release`, both with `debug-tools`) and no
vite, then runs `rb_bin_loadbot --scenario zone` (mmo.md T2) against it. Every bot signs in through the e-mail code
(read from `/debug/otp`) with its own `X-Forwarded-For` (`TRUST_PROXY_HOPS=1`, so the per-address limits apply per
bot), creates a warden, enters through `/v1/mmo/enter` and plays on the zone wire: it wanders, fights
(`--fight`, default 50 %), says chat lines, travels between zones (`--transfer`, through `/v1/mmo/transfer`) or trades
at the market clerk (`--market`, half list, half browse and buy). Setup uses the kit: the `ch1-done` preset (level 10), `god`
(nobody dies), `setGold` for the buyers, `zone` to the bot's home zone, `giveItem` for each listing, and
`teleportArea` when the market fence stalls a bot's walk to the clerk.

Around the bots' measuring window the script samples the game node's `/metrics`, `ps` (game, API, bots) and
`docker stats` (Postgres, Redis), Redis `INFO commandstats` and Postgres `pg_stat_*`, and writes
`docs/playtest/runs/load-zone/<label>/{report.md,report.json,loadbot.json}`. The service logs stay in
`node_modules/.cache/load-zone/<run id>/`. Results and budgets are in
[performance.md](performance.md#mmo-t2-zone-load-test-2026-11-29).

- **`GAME_DEBUG_ZONE_SOFT_CAP`** (debug-tools build only, the script sets 100): the soft cap every overworld zone
  instance reports, so placement packs 100 bots into one instance instead of opening a new one at two thirds of the
  slots. `--soft-cap N` changes it, and `--soft-cap 0` leaves it unset: the production two-thirds rule (80 of 120).
- **`--zones-per-shard N`** sets the node's `GAME_ZONES_PER_SHARD` (not a debug setting: the zone rooms a shard takes,
  default 4). Six shards × 4 refused channels at 2000 bots (performance.md, "Capacity: measured").
- **`--wanderers N`** also runs `rb_bin_wanderers` (mmo.md §11.7) with `WANDERERS_MAX=N`, 1 to 2 a zone, polling every
  3 s and a line every 20 s per zone (nine times the production rate). The bots are the real players they come to; the
  script holds the bots' warmup until the wanderers are in (or none came for 90 s), and `report.md` adds the
  service's CPU and RSS. The cost of the wanderers is a run with it against the same run without.
- **The bots' process:** every load bot runs in its own process group under `nice -n N` (`--nice N`, default 0).
  `--procs N` splits `--bots` over N load bot processes (`rb_bin_loadbot --first K` numbers each one's bots on from
  K, `--go-stdin` holds each at the end of its setup until the script starts all their warmups at once). On this
  Mac the ramp keeps one process at nice 0: nice 10 did not lower the server's tick lateness (performance.md,
  "Capacity: measured").
- **The summary** in `report.md` is the run on one table: the busiest shard's step, publish and lateness p99, the
  shard loops' work without their spin (`game_busy_us_total`, as cores and as the busiest shard's share of wall time),
  egress and ingress, drops, transfers, Postgres commits and statement times (`pg_stat_statements`, loaded in the
  throwaway container), Redis commands a second and per-command latency (`INFO latencystats`, reset at the window's
  start). Process CPU is the window's CPU time over its length (`cpuPctWindow`).
- **The bots' clock** in `loadbot.json`: `lead_ms` is the server's lead feedback on every delta (its minimum over a
  player's last 32 inputs, 0 when late), `lead_negative` the deltas where it was below zero, `bot_negative_pct` each
  bot's share of those, `ahead_ticks_plus_100` the bot's input tick minus the delta's tick (+ 100), and
  `wake_late_ms` how late a bot woke for its next local tick. A bot that wakes on time with a negative lead lost the
  time between its socket write and the server's receive stamp; one far behind (`ahead` under 100) is a stalled
  client. `debug_ops.setup_resent` counts setups sent again because the level had not shown after 3 s.
- **`pnpm load:ramp`** (`scripts/load/ramp.mjs`) runs `load:zone` once per `--steps` bot count, a fresh stack each,
  labelled `<prefix>-<bots>`, and stops after the first step that breaks a server budget (`--keep-going` runs them
  all). Its table is `docs/playtest/runs/load-zone/<prefix>/ramp.md`.
- On macOS the script sets `GAME_SPIN_US=6000` (the timer is coarse there); the spin is most of the game server's
  CPU in the report.

## The mesh compare harness: `pnpm compare:mesh`

Issue #338, phase P0a. Draws fixed scenes with the raymarched figures and compares them with other pictures of the
same scenes, so a move to meshes cannot drift unseen. It is a dev page (`apps/web/compare-harness.html`, code in
`apps/web/src/dev/compare/`, driver `apps/web/tools/compare-mesh.mjs`); the page refuses to start without
`VITE_DEBUG_TOOLS=1`, which the driver sets, and nothing in the game imports it. Needs `pnpm generate` and Chrome
(headless, SwiftShader unless `--headed`; about 40 s a figure case on a laptop). A figure case is drawn on a
1152 × 1152 canvas so its crop is at least 256 px (the figure at the middle distance is about 180 px tall).

```sh
pnpm compare:mesh                         # the smoke subset (cases.ts), report in .local/compare-mesh/latest/report.html
pnpm compare:mesh --subset=full           # the whole turntable: kit x 8 angles x 3 distances, every look axis and pose
pnpm compare:mesh --only=hair,view-town   # ids or groups; --list prints the ids
pnpm compare:mesh --update-baseline       # keep this run's raymarched pictures as the baseline of the CONTENT_HASH
```

- **Cases** (`src/dev/compare/cases.ts`, data only): kit, face, hair, cloak, helm, gear flags, poses idle/walk/attack/cast,
  and the town, field, boss, crowd and dungeon views (the dungeon: a crypt floor, `runner.ts`). Seeded random, fixed
  cameras, the clock frozen at noon.
- **Pairs per case:** `self` (the renderer drawn again, must pass), `perturbed` (a 2 px shift and a tint, one case per group,
  must FAIL: it proves the metrics bite), `baseline` (against the stored picture of this content hash) and `mesh`
  (`mesh-path.ts`: each mesh renderer registers a named path, `--path=` picks one, default the first; with none the
  gallery says "pending"). `figures` (P1, `figures-path.ts`, the default) draws the case with `meshFigures(['humanoid'])`:
  a figure the baked humanoid meshes do not cover stays raymarched, and the gallery and the summary say how many figures
  each render drew as meshes.
  The shader bench turns the same figures on with `--meshfigs=1` (`--wardens=1` for the 12 figures in the warden's kit,
  `--crowd=<n>` for n humanoids in mixed looks, `--abfigs=8` for the entity pass's GPU ms with them off and on in one
  page, `--meshlod=<px>` for the level 1 limit); a creature case draws its own archetype as meshes, and
  `node apps/web/tools/creature-bench.mjs` times a mixed creature crowd (1, 10, 40) raymarched against meshes, and the
  programs' cold and warm link (`--phase=link --path=ray|mesh --salt=<digits>`). Through the figures' production switch:
  `--phase=cost` (1, 10, 40 figures running and standing, the sprite cache on, `--graphics`, `--phone` for 844 x 390 at
  ratio 3 and scale 0.55, `--budget` for level 1 in place of every model over its triangle budget), `--phase=cold --path=ray|mesh --salt=<n>` (files to first frame), and `--phase=meshonly`
  (the dev figure drawn only as meshes, `src/dev/mesh-only.ts`: its states and pictures, `--shots=<dir>`).
  `creature-gallery.mjs --acts=<move:t,...>` adds poses (a monster's moves) to its sheet.
- **Metrics** (`src/dev/compare/metrics.ts`, pure, tests in `apps/web/test/compare-metrics.test.ts`): silhouette IoU (mask =
  the pixels that differ from the same view without the figure), depth difference in the shared mask (figure cases: the
  distance the entity target's second attachment holds, where a figure was written), SSIM on luma, a FLIP-style error with a heat map, ink-line chamfer distance, mean colour ΔE per colour
  region. The FLIP is **not** NVIDIA's reference (see the file header): compare its numbers between runs of this harness
  only. The bars are `DEFAULT_THRESHOLDS`; P1 tunes them.
- **Output:** `.local/compare-mesh/` (gitignored): `latest/` and `runs/<stamp>/` hold `report.html` (old | new | heat map,
  pass/fail, numbers) and `report.json`; `baselines/<CONTENT_HASH>/` holds the baseline pictures. Exit code 1 when a pair
  does not behave as expected.

## Adding to the kit

- A new op: `DebugOp` and `apply` in `systems/debug.rs`, `DebugOpDto` in `crates/game/ticket/src/mmo.rs`, the
  conversion in `crates/game/host`, the name in `OPS` in `crates/app/src/debug.rs`, and a row above.
- A new probe field or call: `debug-kit.ts` (and `DebugEntity`/hooks in `mmo-zone.ts`). Text shown to a person (the
  overlay) goes through `t()` (`dbg.overlay.*`).
- Keep everything behind the two gates and run `pnpm check:prod-build` before the PR.
