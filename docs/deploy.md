# Deploy

| Part | Where | From |
|---|---|---|
| `apps/web` | Cloudflare Pages | `scripts/build-pages.sh` → `apps/web/dist` |
| `bins/api`, `bins/game`, Postgres, Redis | Dokploy, one Compose service | `docker-compose.prod.yml` |

The browser calls the API at `VITE_API_URL`. A match ticket carries the game server's WebSocket URL
(`serverUrl`, from `GAME_PUBLIC_URL`), so the web build has no game URL of its own.

## Domains

Example names; use your own.

| Domain | Points to | Serves |
|---|---|---|
| `game.example.com` | Cloudflare Pages (custom domain of the project) | the web client |
| `api.example.com` | the Dokploy server (A/AAAA) → service `api`, port 7001 | REST under `/v1` |
| `play.example.com` | the Dokploy server (A/AAAA) → service `game`, port 7000 | WebSocket `wss://play.example.com/play` |

Keep `api` and `play` **DNS only** in Cloudflare (grey cloud). If you proxy the API through Cloudflare, there
are two hops: configure Traefik's `forwardedHeaders.trustedIPs` with Cloudflare's ranges and set
`TRUST_PROXY_HOPS=2`. Without the trusted ranges every client has Cloudflare's address in the rate limits.

## Ports

| Service | Port | Exposure |
|---|---|---|
| `api` | 7001 | public through Traefik (HTTPS) |
| `game` | 7000 (`/play`) | public through Traefik (WSS) |
| `game` admin | 7001 inside the `game` container | private: `/metrics` has no authentication |
| `postgres` | 5432 | private |
| `redis` | 6379 | private |

The compose file publishes no host ports. Do not add a domain for the admin port.

## Health endpoints

| URL | Means | Used by |
|---|---|---|
| api `GET /healthz` | the process answers | compose healthcheck |
| api `GET /readyz` | database and cache answer, not draining (else 503) | uptime monitor |
| game `GET :7001/healthz` | the process answers | compose healthcheck |
| game `GET :7001/readyz` | not draining | inside the network only |
| game `GET :7001/metrics` | Prometheus | inside the network only |

| api `GET /v1/mmo/version` | the content hash and zone fingerprint of the game node, never cached | the web client |
| web `GET /version.json` | the content hash and build id of the web, `no-store` | the web client |

The healthchecks use `/healthz` because Traefik removes an unhealthy container from routing.

## Dokploy

It needs:

1. A **Compose** service (Docker Compose type) on this repository, compose path `./docker-compose.prod.yml`.
2. The variables of [`.env.prod.example`](../.env.prod.example) in the **Environment** tab, filled in.
3. Two entries in the **Domains** tab, both HTTPS with a Let's Encrypt certificate and path `/`:
   `api.example.com` → service `api`, port 7001; `play.example.com` → service `game`, port 7000.
   Dokploy adds the Traefik labels and its network. Traefik forwards WebSocket upgrades without extra settings.
4. The images on GHCR (next section). The server only pulls them, it does not build.
5. A backup of the `postgres-data` volume (or Dokploy's database backup). `redis-data` holds the job queue and, with
   MMO zones, saves not yet applied.

**Item uids** (mmo.md §8.6). Every uid block is reserved in Postgres (`item_uid_blocks`, one row) before anything can
use it, so a lost, flushed or replaced `redis-data` (or a new `REDIS_KEY_PREFIX`) reuses no uid and needs no step by
hand. Redis only hands blocks to the game nodes and keeps a copy of the mark (`<REDIS_KEY_PREFIX>mmo:uidblock`).
Before it issues a zone ticket, the API leaves a block for the ticket's room
(`<REDIS_KEY_PREFIX>mmo:uidroom:*`) and tops up 64 spares (`<REDIS_KEY_PREFIX>mmo:uidpool:*`). Losing any of these
keys only wastes some blocks. Whatever else was only in Redis, saves not yet applied among them, is still lost with
it.

- **If Redis goes back to older data without restarting, delete the block keys.** The keys of blocks name the server's
  `run_id`, so nothing a restarted server brings back is used; a restart, a restore from a file and a failover to a
  replica all change it. Data put back into a running server (keys re-imported with `RESTORE` or `MIGRATE`, or a
  managed service that rolls its data back and keeps its `run_id`) is not caught: a node could take a block a second
  time, and two items would get one uid. Stop `api` and `game`, delete `<REDIS_KEY_PREFIX>mmo:uidroom:*` and
  `<REDIS_KEY_PREFIX>mmo:uidpool:*`, then start them. Keep `<REDIS_KEY_PREFIX>mmo:uidblock`: an old copy of it does
  no harm.
- **Upgrading from a pool alone** (no `mmo:uidroom:*` keys) needs nothing: old and new `api` and `game` may run side by
  side. A new node falls back to the spares for an old API's tickets, and an old node takes only spares.
- **Upgrading from the Redis counter** (migration `20261129000800_characters_uid_blocks.sql`): stop `api` and every
  `game` node, then deploy both new images. Old and new versions must not run side by side: an old node takes blocks
  from the Redis counter on its own, and can get one the new API is reserving at that moment. A new node with an old
  API finds no block and cannot open a room. There is nothing to set: the migration starts the mark 10000 blocks above
  every uid in the database, and the API also starts above the old counter while Redis still has it.
- **Going back to a version with the Redis counter:** with `api` and `game` stopped, first set
  `<REDIS_KEY_PREFIX>mmo:uidblock` to the result of `SELECT high_water + 10000 FROM item_uid_blocks`.
- **Restoring Postgres from a backup:** stop `api` and `game` first. With Redis kept, its copy of the mark is ahead of
  the restored one and the API starts above it, so saves still queued keep their uids to themselves.

### Images

`ghcr.io/<owner>/brushwild-online-api` and `ghcr.io/<owner>/brushwild-online-game` are built and pushed by two
GitHub workflows that run only by hand: Actions → **API image** / **Game image** → Run workflow, with a
comma-separated `tags` input (default `latest`, e.g. `latest,v0.1.0`). Run both before the first deploy, and
again after a backend change; then redeploy in Dokploy. `IMAGE_TAG` picks the tag (default `latest`).

GHCR packages of a private repository are private. Either make both packages public (package settings →
Change visibility), or add a registry in Dokploy (`ghcr.io`, your GitHub user, a classic token with
`read:packages`) and select it on the service.

On every deploy the one-shot `migrate` service runs `cli migrate up` and `cli seed` (both safe to repeat), and
`api` starts only after it exits with 0. If the API does not start, read the `migrate` log first. The seed
publishes **placeholder** Terms, Privacy and Community Guidelines: replace them in the admin API before real
users sign up.

Run one replica of `api` (`DEPLOY_MODE=single` also runs the job worker in it) and one of `game`. A redeploy
drains the game node: no new matches, and running ones get `GAME_DRAIN_GRACE_S` (30 s) to end. Raise it, and
`GAME_STOP_GRACE_PERIOD` above it, if matches must not be cut.

## Variables

`.env.prod.example` lists every variable the compose file reads; `apps/rust-api/.env.example` says what each
API setting means. Compose refuses to start without the first group.

| Variable | Value |
|---|---|
| `GHCR_OWNER` | the lowercase GitHub user or organisation that owns the images |
| `POSTGRES_PASSWORD` | URL-safe; stored by Postgres on the first boot |
| `PUBLIC_API_URL` | `https://api.example.com` |
| `PUBLIC_WEB_URL` | `https://game.example.com` |
| `CORS_ALLOWED_ORIGINS` | the Pages origins, exact, comma separated |
| `GAME_ALLOWED_ORIGINS` | the same origins; `/play` answers 403 to any other |
| `GAME_PUBLIC_URL` | `wss://play.example.com/play` |
| `JWT_PRIVATE_KEY`, `JWT_PUBLIC_KEY` | RS256 pair, base64 PEM |
| `AUTH_OTP_SECRET`, `APP_ENCRYPTION_KEY`, `MARKETING_UNSUBSCRIBE_SECRET` | three different random values |
| `MATCHMAKING_TICKET_KEY`, `GAME_TICKET_KEYS` | Ed25519 seed and `1:<public key>` |
| `GAME_ZONES` | optional, default `0`: `1` runs MMO zone rooms (`POST /v1/mmo/enter`, mmo.md P9). The image ships `content.bin` and sets `GAME_CONTENT_PATH`; the API reuses the `MATCHMAKING_*` ticket key and game servers for zones. A zone node also joins the social bus (Redis pubsub on `GAME_REDIS_URL` or `REDIS_URL`, with `REDIS_KEY_PREFIX` matching the API's). The arena queues (`arena1`..`arena3`, mmo.md §15.8) make zone rooms too, so every game server that matchmaking may pick needs it for them to work |
| `GAME_ZONES_PER_SHARD` | optional, default `4`: zone rooms (channels of up to 120 players) a shard thread takes; a node with every shard at it refuses new channels (`busy`). A node holds about shards × this × 80–120 players; raise it and `GAME_MEM_LIMIT` (about 0.5 GB at 1000 players) together ([performance.md](performance.md#capacity-measured-2026-11-29)) |
| `MMO_LOGIN_ANNOUNCE` | optional, default `true`, read by the API: `false` stops the World line "Name (level N) has come online" sent when a hero enters the game (mmo.md §11.1); reconnects and zone changes never send it |
| `WANDERERS_KEY` | 32+ random characters (`openssl rand -hex 32`), read by the `api` and `wanderers` services: the key of the wanderers' internal routes. Empty: no wanderers (the routes answer 404, the service idles). See [Wanderers](#wanderers) |
| `WANDERERS_ENABLED` | optional, default `true` in the compose files: the switch of the wanderers |
| `SCRAPERS_ENABLED` | optional, default `true`: the switch of the Scrapers, the hostile faction, played by the same service with the same key. See [Scrapers](#scrapers) |
| `MMO_AFK_XP` | optional, default `false`: `true` lets zone rooms grant AFK meditation xp (mmo.md §13.2, off by the owner's choice) |
| `AUTH_EMAIL_BYPASS` | **temporary**, default `false`: `true` lets anyone sign in as any email with no code (`POST /v1/auth/email-bypass`; the web client no longer calls it). Turn it off and remove it before real users |
| `SMTP_HOST`, `MAIL_FROM` | the mail server and sender; set `SMTP_PORT`, `SMTP_USER`, `SMTP_PASSWORD`, `SMTP_SECURE` to match |

Fixed in the compose file, so not variables: `APP_ENV=production`, `GAME_ENV=production`, the database and Redis
URLs, the Redis drivers, `DEPLOY_MODE=single`, `GAME_DIRECTORY=redis`, `SMS_PROVIDER=twilio`.

`DEBUG_TOOLS` and `VITE_DEBUG_TOOLS` belong to the local debug kit ([debug-kit.md](debug-kit.md)). **Never set them in a
deploy**: the images are built without the `debug-tools` cargo feature, and a server that is started with
`DEBUG_TOOLS=1` while `APP_ENV` or `GAME_ENV` is `production` refuses to start.

`TRUST_PROXY_HOPS` is 1 (Dokploy's Traefik): the API then reads the client address from `X-Forwarded-For` for
its rate limits. The game node does not limit by address and has no such setting.

A page on another origin, such as a `*.pages.dev` preview, works only if its exact origin is in both origin
lists. Wildcards are not supported.

Keep `GAME_REGION=local`: it is the matchmaker's default, and the web client asks for another region only with
`?region=`.

### Wanderers

The `wanderers` service (issue 116, `rb_bin_wanderers`, the game image with another entrypoint) plays a few
characters so a new player does not find an empty world. Every `WANDERERS_POLL_S` it asks the API where the
real players are (`GET /v1/internal/wanderers/demand`), and keeps `WANDERERS_PER_ZONE_MIN` to `WANDERERS_PER_ZONE` wanderers in each
overworld zone that has one, near their level and place, `WANDERERS_MAX` in all; with nobody online, none
play. Each one is an account of its own (the reserved username `wanderer.<slot>`, which no player can take, and
`characters.wanderer`, never sent to a client), signs in, enters and plays through the same API and socket as the web client. They never trade,
list, mail, ask for a duel (they take some) or flag for PvP (a player in Free-kill may hurt one, and it hits back), and they are left out of every ladder and standing (mmo.md §11.7).

| Variable | Default | Meaning |
|---|---|---|
| `WANDERERS_ENABLED` | `true` (compose), `false` (binary) | the wanderers' switch: `false` and none plays (the [Scrapers](#scrapers) have their own) |
| `WANDERERS_KEY` | empty | shared with the `api`; empty or shorter than 32 characters: off |
| `WANDERERS_MAX` | `48` | wanderers online at once, every zone together (at most 512) |
| `WANDERERS_PER_ZONE` | `8` | most in one zone |
| `WANDERERS_PER_ZONE_MIN` | `4` | fewest in a zone with a player (held to 1 to `WANDERERS_PER_ZONE`); each zone wants this many to `WANDERERS_PER_ZONE`, changing hourly; below it the next one comes about 15 s after the last, above it about a minute |
| `WANDERERS_CHAT_EVERY_S` | `180` | at most one unprompted line per zone this often (mean); answers are extra and rare |
| `WANDERERS_RESET_S` | `259200` (3 days) | a character older than this is deleted with its account's others and made again with a new name |

A wanderer's level is believable, with no new variable. A name never goes down and gains at most one level per
session and one per 2 hours (the service's memory; a restart starts it fresh). The director sends a zone the free
slot whose character is closest to the level wanted there (the player's level plus the slot's −3..+2 lean). A
character more than 5 levels above or more than 4 below the wanted level is retired instead: the account is reset
as for `WANDERERS_RESET_S` and a new character (new name, class and look) starts at the wanted level. A retired
name is not used again for 24 hours.
| `WANDERERS_SESSION_MIN` | `40` | the mean minutes of one session (0.5–1.5 times this), then the slot rests about a seventh of that (6 minutes for 40) |
| `WANDERERS_EN_PCT` | `10` | the share of wanderers who chat in English |
| `WANDERERS_POLL_S` | `20` | how often the director asks for the players |
| `WANDERERS_ORIGIN` | `PUBLIC_WEB_URL` | the `Origin` of its game sockets; must be in `GAME_ALLOWED_ORIGINS` |
| `WANDERERS_MEM_LIMIT` | `96m` | the container's memory limit |

Fixed in the compose files: `WANDERERS_API_URL=http://api:7001`, `WANDERERS_GAME_URL=ws://game:7000/play` (inside
the stack), the content and pool paths in the image. To turn wanderers off, set `WANDERERS_ENABLED=false` and
redeploy (stopping the service stops the Scrapers too). Their characters stay until the next reset; `cli` has no
command for them.

### Scrapers

The hostile faction (mmo.md §11.9) is the second cast of the same service: accounts `wanderer.<slot>` from slot
500, flagged `wanderer` and `scraper`, shown to players for what they are. They play only in overworld zones whose
level band lies within 1 to 22 and that have a real player, at levels from 3 below to 2 above a player's (4 to 19,
at least half of a zone below). Calm, they play as wanderers do; every few minutes one looks for a player of a
higher level in view and asks to hunt them, and it fights a player who attacks it. They talk in near chat only, in
their own lines.

| Variable | Default | Meaning |
|---|---|---|
| `SCRAPERS_ENABLED` | `true` (compose and binary) | the Scrapers' switch, independent of `WANDERERS_ENABLED`; both need `WANDERERS_KEY` |
| `SCRAPERS_MAX` | `12` | Scrapers online at once (at most 12: account slots 500 to 511) |
| `SCRAPERS_PER_ZONE` | `4` | how many a zone of theirs with a player wants; the first about 20 s after the player, the next about 15 s apart |
| `SCRAPERS_LOOK_S` | `210` | the mean seconds between a calm Scraper's looks for a player to hunt, each wait 4/7 to 10/7 of it (2 to 5 min); 1 to 86400. Not passed by the compose files: add it to the `wanderers` service's environment to change it |
| `SCRAPERS_POOL_PATH` | `scrapers.json` beside `WANDERERS_POOL_PATH` | their names and lines; a missing or broken file turns the Scrapers off with one warning |

Everything else is shared with the wanderers: the key, the addresses, `WANDERERS_CHAT_EVERY_S` (their unprompted
lines have their own turn per zone), `WANDERERS_RESET_S`, `WANDERERS_POLL_S`, `WANDERERS_SESSION_MIN` and
`WANDERERS_EN_PCT`. `WANDERERS_MAX` above 500 reaches their slots and turns them off.

**One process per cast.** Two processes may split the casts (each with the key, one with `SCRAPERS_ENABLED=false`,
the other with `WANDERERS_ENABLED=false`), but two processes must never play the same cast: they would fight over
its accounts.

### Secrets

Needs OpenSSL 3 (macOS: `brew install openssl@3`; the system LibreSSL has no Ed25519 here).

```bash
openssl rand -hex 32        # POSTGRES_PASSWORD
openssl rand -base64 32     # run once each: AUTH_OTP_SECRET, APP_ENCRYPTION_KEY, MARKETING_UNSUBSCRIBE_SECRET
openssl rand -hex 32        # WANDERERS_KEY

openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out jwt.pem
openssl pkey -in jwt.pem -pubout -out jwt.pub.pem
echo "JWT_PRIVATE_KEY=$(base64 < jwt.pem | tr -d '\n')"
echo "JWT_PUBLIC_KEY=$(base64 < jwt.pub.pem | tr -d '\n')"

openssl genpkey -algorithm ed25519 -out ticket.pem
echo "MATCHMAKING_TICKET_KEY=$(openssl pkey -in ticket.pem -outform DER | tail -c 32 | base64)"
echo "GAME_TICKET_KEYS=1:$(openssl pkey -in ticket.pem -pubout -outform DER | tail -c 32 | base64)"

rm jwt.pem jwt.pub.pem ticket.pem
```

With Rust, `cargo run -p rb_game_ticket --features sign --example keygen` (in `apps/rust-api`) prints the ticket
pair too. The ticket keys in the `.env.example` files are public: never deploy them. **A malformed
`MATCHMAKING_TICKET_KEY` does not stop the API:** it logs `bad MATCHMAKING_TICKET_KEY; using the dev key` and
signs with the public key. Search the log for that line after the first deploy.

## Cloudflare Pages

| Setting | Value |
|---|---|
| Root directory | the repository root |
| Build command | `bash scripts/build-pages.sh` |
| Build output directory | `apps/web/dist` |
| `VITE_API_URL` | `https://api.example.com` (no `/v1`) |
| `VITE_SITE_URL` | `https://game.example.com`: the site's canonical and link-preview URLs become absolute (optional) |
| `NODE_VERSION` | the content of `.nvmrc` |
| `PNPM_VERSION` | the version in `package.json` → `packageManager` |

The build needs the wasm and the contract layout, which are generated from Rust and not committed. The Pages
image has no Rust, so the script installs it and the `wasm-bindgen` CLI. That runs on every build and takes
several minutes.

To build on your own machine and upload instead:

```bash
pnpm generate
VITE_API_URL=https://api.example.com pnpm --filter web build
npx wrangler pages deploy apps/web/dist --project-name <project>
```

`VITE_API_URL` is written into the bundle, so changing it needs a rebuild. The script stops a Pages build that
does not set it.

`apps/web/public/` is copied into the output:

- `_headers`: `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp` (without
  them there is no `SharedArrayBuffer` and the engine drops to tier B), a one-year immutable cache for the hashed
  files in `/assets/`, and `Content-Type: application/wasm`. Under `require-corp`, a third-party script, image or
  iframe loads only if it sends CORP or CORS headers (spec §15).
  The site's pictures (`/site/`) keep their names when retaken, so they get a one-day cache. The app manifest
  (`/manifest.webmanifest`, served as `application/manifest+json`, one-hour cache) and its icons (`/icons/`, one-day
  cache) make `/play/` installable (client.md §9.5); the installed app gets the same COOP/COEP headers, so it keeps
  `SharedArrayBuffer`. There is no service worker.
- `404.html`: the site's pages and the game (`/play/`) are fixed paths, so there is no SPA fallback.

The build writes the site's pages ([README](../README.md#the-site)) as `index.html`, `about/index.html`, ...,
`vi/...`, and the game as `play/index.html`. Without `VITE_SITE_URL` the canonical, `hreflang` and `og:` URLs are
relative; link previews need it absolute, so set it to the address the site is served at.

## What players see during a release

The game node and the web switch a few minutes apart. A page that can read the versions (it shipped with this
feature, so it takes effect from the deploy after the one that ships it) tells by itself, when entering the world
fails, the zone drops, or right after sign-in:

- the web already serves the node's version: "Có bản mới, đang tải lại…", and the page reloads (once per version);
- the node or the web has not switched yet: "Máy chủ đang phát hành bản mới" with a 5:00 countdown, both versions read
  every 10 s; when they match the page reloads (web changed) or enters again (only the node changed). After 5:00:
  "Lâu hơn dự kiến" and a Retry button. The hero list stays usable behind it;
- same versions: the usual reconnect.

Deploy the game node and the web together and in either order; nothing needs to be set. The node's versions
reach the API through its heartbeat, so the API must be the build that has `/v1/mmo/version` too.

## Check after deploying

```bash
curl -fsS https://api.example.com/readyz
curl -sI https://game.example.com/play/ | grep -i cross-origin   # both headers
# 101 for your origin, 403 for any other:
curl -s -o /dev/null -w '%{http_code}\n' --http1.1 --max-time 5 -H 'Origin: https://game.example.com' \
  -H 'Connection: Upgrade' -H 'Upgrade: websocket' -H 'Sec-WebSocket-Version: 13' \
  -H 'Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==' https://play.example.com/play
```

The game is `https://game.example.com/play/`. It signs in with the e-mail code (`POST /v1/auth/email-otp`, then
`/v1/auth/email-otp/verify`), so the worker must be able to send mail.

## Run the stack locally

```bash
docker compose -f docker-compose.prod.yml --env-file <filled env file> config -q   # validate
docker compose -f docker-compose.prod.yml --env-file <filled env file> up -d --wait              # GHCR images
docker compose -f docker-compose.prod.yml -f docker-compose.build.yml --env-file <filled env file> up -d --build --wait  # from source
```

A source build needs about 8 GiB of memory (both are Rust release builds).

On macOS with Podman, if a build fails with `faccessat ...: connection refused`, the machine's `/Users` mount is
stale. Restart the machine, or build through its API socket so the context is uploaded:
`DOCKER_HOST=unix://<podman machine inspect socket> DOCKER_BUILDKIT=0 docker-compose ... build`.

## Server with a shared Postgres and Redis

`docker-compose.prod-shared.yml` is the same stack without the `postgres` and `redis` containers, for a server
that already runs shared ones. Set `DATABASE_URL` (a database and role made for this app),
`REDIS_URL` (a free db index) and a unique `REDIS_KEY_PREFIX` (e.g. `my-game:`); `POSTGRES_PASSWORD` is not used.
The shared Redis must use `maxmemory-policy noeviction`, since the job queue lives there, and be 6.2 or later (item
uid blocks use `GETDEL` and `GETEX`). Keep this file in step with `docker-compose.prod.yml` when either changes.
