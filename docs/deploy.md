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
| `MATCHMAKING_FILL_WAIT_MS` | optional, default `1000`: how long `arena8` waits for more players before bots fill the room; `0` starts a solo player at once |
| `GAME_ZONES` | optional, default `0`: `1` runs MMO zone rooms (`POST /v1/mmo/enter`, mmo.md P9). The image ships `content.bin` and sets `GAME_CONTENT_PATH`; the API reuses the `MATCHMAKING_*` ticket key and game servers for zones. A zone node also joins the social bus (Redis pubsub on `GAME_REDIS_URL` or `REDIS_URL`, with `REDIS_KEY_PREFIX` matching the API's). The arena queues (`arena1`..`arena3`, mmo.md §15.8) make zone rooms too, so every game server that matchmaking may pick needs it for them to work |
| `GAME_ZONES_PER_SHARD` | optional, default `4`: zone rooms (channels of up to 120 players) a shard thread takes; a node with every shard at it refuses new channels (`busy`). A node holds about shards × this × 80–120 players; raise it and `GAME_MEM_LIMIT` (about 0.5 GB at 1000 players) together ([performance.md](performance.md#capacity-measured-2026-11-29)) |
| `MMO_AFK_XP` | optional, default `false`: `true` lets zone rooms grant AFK meditation xp (mmo.md §13.2, off by the owner's choice) |
| `AUTH_EMAIL_BYPASS` | **temporary**, default `false`: `true` lets anyone sign in as any email with no code (`POST /v1/auth/email-bypass`, the web lobby's email field). Turn it off and remove it before real users |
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

### Secrets

Needs OpenSSL 3 (macOS: `brew install openssl@3`; the system LibreSSL has no Ed25519 here).

```bash
openssl rand -hex 32        # POSTGRES_PASSWORD
openssl rand -base64 32     # run once each: AUTH_OTP_SECRET, APP_ENCRYPTION_KEY, MARKETING_UNSUBSCRIBE_SECRET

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
  The site's pictures (`/site/`) keep their names when retaken, so they get a one-day cache.
- `404.html`: the site's pages and the game (`/play/`) are fixed paths, so there is no SPA fallback.

The build writes the site's pages ([README](../README.md#the-site)) as `index.html`, `about/index.html`, ...,
`vi/...`, and the game as `play/index.html`. Without `VITE_SITE_URL` the canonical, `hreflang` and `og:` URLs are
relative; link previews need it absolute, so set it to the address the site is served at.

## Check after deploying

```bash
curl -fsS https://api.example.com/readyz
curl -sI https://game.example.com/play/ | grep -i cross-origin   # both headers
# 101 for your origin, 403 for any other:
curl -s -o /dev/null -w '%{http_code}\n' --http1.1 --max-time 5 -H 'Origin: https://game.example.com' \
  -H 'Connection: Upgrade' -H 'Upgrade: websocket' -H 'Sec-WebSocket-Version: 13' \
  -H 'Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==' https://play.example.com/play
```

The online lobby is `https://game.example.com/play/?online=1`. Its only sign-in is the email field, which works with
`AUTH_EMAIL_BYPASS=true` (temporary, see the table above). Without it, pass an access token as `?token=`, which you
get from the API's sign-in endpoints (for example `POST /v1/auth/email-otp`, then `/v1/auth/email-otp/verify`).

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
