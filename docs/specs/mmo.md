# MMO-lite spec: accounts, characters, zones, combat, quests, progression, endgame, social, PK, saves

> Design for implementation tasks. Builds on `docs/specs/server.md` (rooms, shards, tickets, state sync),
> `docs/specs/client.md` (sim rules, allocation). The arena shooter these were first written for is gone
> (`docs/decisions.md`, "Arena shooter removed"): every room is a zone room and the client lives at `/play`.
> Game rules and content come from the reference game **Brushwild** (`github.com/kevintngo/procedural-rpg`, MIT,
> `src/game/rules`, `src/game/systems`, `src/game/content`, `src/world`). Every file ported from it keeps its MIT
> credit in `THIRD_PARTY_NOTICES.md` (§18.3).
> Status: **P1–P4 (content, reference content, rules, terrain), P5 (`ZoneWorld` core), P6–P7 (skills, loot and vendors), P8 (persistence), P9 (zone rooms, saves, `/mmo/enter`), P10 (zone netcode), P12 (zone transfer), P14 (social bus), P15 (quest engine), P17 (progression), P20 (trade, item saves), P21 (mail and marketplace), P23 (world events, §12.6c), P24 (world tiers, keys, bosses, §14.7), P25 (rifts and ladders, §14.8), P27 (PK), P28 (house wars, house cup, arena, §15.11), P30 (PK and social UI) and P31 (anti-cheat and ops, §16) are built**; the rest is design. Types, tables and wire layouts below are the contract implementation tasks
> follow. If one is wrong, fix this file in the same PR and say so in the report. Choices are logged in
> `docs/decisions.md` ("MMO-lite spec").

Contents: §0 scope and numbers · §1 decisions · §2 big picture · §3 accounts and auth · §4 characters and
persistence · §5 world layout · §6 zone rooms on rooms/shards · §7 zone transfer · §8 zone sim and the rules port ·
§9 zone netcode · §10 interest management · §11 chat, party, guild, faction · §12 quest engine and dialogue ·
§13 progression, loot and economy · §14 endgame: dungeons, rifts, bosses, tiers, seasons · §15 PvP and PK · §16 saves and anti-cheat · §17 client · §18 ops, config, notices · §19 phase plan · §20 owner answers.

---

## 0. Scope and numbers

**MMO-lite** here means: one shared persistent world of a few thousand concurrent players, split into zones;
server-authoritative action combat in the Brushwild style (click-to-move or WASD, skills on a bar, telegraphed
monster specials); persistent characters; a Diablo-style loot and build game (rarities, affixes, aspects, uniques,
sockets) on a classic grind loop (kill monsters at training spots, level, spend skill and stat points, buy and
upgrade gear, §13); dungeons, rifts, bosses, world tiers and seasons (§14); a magic academy whose houses are the
factions (§11.4); parties, guilds, chat; quests tied to story chapters; a marketplace; switchable PK modes (§15).
Not in scope: seamless borders (a zone change is a short transition, §7), player housing, voice, mobile-native
apps, bots that play for the player (§13.2 covers the optional AFK rule).

Renderer: **3D only** (`packages/renderer-three`). The 2D renderer is removed with `pnpm gen renderer --keep 3d`
before the first render-contract change (phase P0), so contract changes touch one renderer.

| Number | Value | Why |
|---|---|---|
| Zone | 1024 × 1024 units = 4 × 4 reference site cells (`ROAD_L` 256) | a market town every ~5 cells in the reference; a zone holds 1–2 towns and their roads |
| World at launch | 7 × 7 zones, zone coords `zx, zz ∈ −3..=3`, Hearthmere at (0, 0) | ≈ 7 km across; monster level `levelAt(dist)` reaches ≈ 37 at the rim; more rings later |
| Zone tick | 20 Hz (`tick_hz` 20; the removed arena shooter ran 30/60) | the 100p @ 20 Hz row of server.md §8 |
| Players per zone instance (channel) | soft cap 80 (placement), hard cap 120 (node rejects) | encoder budget ≤ 5 ms for 100 clients (B3); 20 % headroom |
| Entities per zone instance | avatars 128, monsters 768, NPCs 64, drops 1024, missiles + areas 1024 | wire id is 12 bits (4096, server.md §4.6) |
| Dungeon and rift instance | 1–5 players (one party); raid and boss lair 6–20 (raid group) | reference dungeons are solo; party size of common ARPGs |
| World tiers | I–IV (§14.1); realms: eternal + the live season (M16) | each `(zone, realm, tier)` has its own channels |
| Rooms per shard thread | 4 zone instances (`GAME_ZONES_PER_SHARD`) | 4 × (≤ 4 ms sim + ≤ 5 ms encode) < 50 ms tick; measured rooms take ≈ 1 ms a tick (performance.md, "Capacity: measured") |
| Interest radius | 64 units (8 cells of 8 units), hysteresis 1 s | reference monsters spawn at 26–58 units, render view 108 |
| Byte budget | 800 B per client per tick (128 kbit/s) | the removed arena shooter used 600 B; RPG entities carry more fields |
| Periodic save | every 30 s of play, plus on events (§16.1) | ≤ 30 s of progress lost on a node crash |

---

## 1. Decisions this spec makes

Each is also in `docs/decisions.md` ("MMO-lite spec").

| # | Decision | Why |
|---|---|---|
| M1 | A zone instance is a **new room kind, `ZoneRoom`**, beside `Room` in `rb_game_room`; the shard holds `enum RoomSlot { Match(Box<Room>), Zone(Box<ZoneRoom>) }`. Arena modes are unchanged (the arena shooter and `RoomSlot::Match` were removed later; `docs/decisions.md`). | The arena `World` is fixed at 8 players (server.md F3) and relay-first. A second world type behind one shard loop keeps every existing mode and test as is. |
| M2 | The zone world is **`rb_sim_world::zone::ZoneWorld`**, a second hand-written SoA world in the same crate, with the rules in `rb_sim_world::rpg`. It keeps the sim rules (no clock, no threads, no `HashMap`, `rb_sim_math`, PCG streams). | The task puts the rules in `crates/sim/world`. Determinism makes server tests replayable and lets the client predict its own avatar with the same code (§9.3). |
| M3 | **State sync + interest** only, for every zone room. No relay, no rollback. The client predicts its own movement and evade, and interpolates everything else. | Relay needs ≤ 8 players and every input on every peer; an MMO zone has 100. |
| M4 | **Content is data** in `content/` (JSON, one file or folder per table), compiled by `rb_bin_content_gen` into `content/gen/content.bin` (postcard) plus a generated id table for TS; Rust reads ids from the decoded `ContentDb` (no generated Rust). Sim code reads a `&'static ContentDb`. Skill and monster *behaviours* stay code (a closed enum of behaviours, each with data parameters). | Quests, dialogue, items and monsters are authored without code changes. Closures in the reference (`fire: () => void`) cannot be data; the behaviour enum keeps them typed. |
| M5 | **Persistence keys are stable string ids**, sim keys are dense `u16` ids. The side runtime converts at load and save. | A content rebuild may renumber; a save must not break. |
| M6 | Game nodes still have **no database access** (check-structure denies `sqlx` for game crates). Loads come from the cache (written by the API), saves go through the queue to `bins/worker`. | Keeps server.md's split. The API and worker are the only Postgres writers. |
| M7 | **Lease epoch fencing.** `characters.lease_epoch` is bumped by the API every time a character enters a zone; every save carries `(epoch, seq)` and is applied only if `epoch = lease_epoch AND seq > save_seq`. | A zombie node or a reordered job can never overwrite newer progress or duplicate items. |
| M8 | **One online character per account.** The account's stash is loaded with that character and saved with it. | The reference stash is shared by every hero; one holder at a time removes a cross-zone stash race. |
| M9 | **Personal rolls, public items** (the owner's change of 2026-12-04; before, a drop was visible to its roller only): each eligible player gets their own rolls, and the unbound **items** a monster drops (bosses, dungeons and rifts included) are there for everybody who sees the spot: the first to pick one up owns it. So is an unbound item a player throws out of the bag. Items are only ever taken on request (a click or a tap), never by walking by. Personal still, visible to their owner alone: gold, materials and tonics (they fly to their owner), bound items, the items of chests, caches and quest, rift and nemesis rewards, and the satchel. Items a red-named player drops on death are the killer's for 30 s, then public (§15.5). A wanderer or Scraper takes no public item, and what its own kills drop is its own. | The owner wants players to see each other's drops, share them and race for them. Own rolls keep a party from splitting one pool; the deliberate pick-up keeps a passer-by from sweeping up what others fought for by accident. |
| M10 | **Zone borders are transitions**, not seamless. Borders sit on roads at gates; crossing shows a short pencil page-turn while the client reconnects (≤ 1 s target). | Seamless borders need cross-node ghosting; out of scope for MMO-lite. The transfer path is also the drain path (§7.4). |
| M11 | `rb_infra_pubsub` joins `GAME_SAFE_API` (check-structure). Game nodes subscribe to party, guild, whisper and kick channels and publish chat. | Cross-zone chat and party updates must reach players on other nodes with sub-second latency. |
| M12 | Zone DTOs between API and nodes go in **`rb_game_ticket::mmo`** (serde derives only), next to `directory` (D9). Ticket **version 2** adds `character_id` and `lease_epoch`. | `rb_game_ticket` is the only game crate the API may use. |
| M13 | **No scripting language** in quests: a closed set of objective, condition and action kinds (§12). | Deterministic, alloc-free, validated at build time, safe to run on the shard thread. |
| M14 | The reference's per-hero **difficulty** (Story … Nightmare) becomes a **world tier** per instance (§14.1): every overworld channel, dungeon and rift has one tier, and a character picks the tier it plays in. | A shared overworld cannot have per-player monster stats; per-channel tiers keep the Diablo endgame ladder. |
| M15 | The world clock is shared: `world_hour = ((unix_ms / 1000) % 7200) / 300` (one game day = 2 real hours). The room passes `unix_ms` into each tick; the client derives the same hour from its synced clock. | Night rules (reference `stakes.ts`: aggro, damage, pay) must be the same for everyone in a zone. |
| M16 | **Seasons are realms** (§14.5). `realm` 0 is eternal, `realm` n is season n. Characters, stash, market, ladders and zone instances carry a realm; realms never meet (no shared channel, party, trade or market). At season end the worker moves seasonal characters to realm 0. | Fresh starts without wiping anyone; one column, not a second world. |
| M17 | **Mail and marketplace settle inside the save transaction** (§13.7). An item or gold leaves a character only through a save that carries the ledger entry; the same transaction creates the listing, buys it or writes the mail. Mail enters a character only through a save that claims it. | Gives escrow without the node touching Postgres, and the epoch fence (M7) then covers the market too: no dupes on a crash. |
| M18 | **The API applies the handoff save** at `/transfer` and `/enter` (§7.2), in the transaction that bumps the epoch. The queued copy of that save is then a no-op. | The final save of the old zone, and the side effects in its ledger, are applied exactly once even when the old epoch is fenced off right after. |

---

## 2. Big picture

```
 browser ──HTTPS──► bins/api  (auth, users, characters, zones, social, matchmaking)  ──► Postgres
    │                  │  writes mmo:char:*, game:match:*        reads game:zone:*, game:srv:*
    │                  ▼                                                     ▲
    │              Redis (cache + pubsub + queue) ◄───── jobs: characters.save, chat.log, pk.log ─── bins/worker ──► Postgres
    │                  ▲   ▲ pubsub mmo:party:* mmo:guild:* mmo:whisper:* mmo:kick:*
    │                  │   │
    └──WS binary──► bins/game (one or more nodes)
                       io runtime: sessions ── side runtime: admission, CharacterSource, SavePipe, pubsub, heartbeat
                       shard threads: RoomSlot::Zone(ZoneRoom{ ZoneWorld }) … RoomSlot::Match(Room{ World }) …
```

| Concern | Owner |
|---|---|
| Sign-in, sessions, member tokens | `rb_mod_auth` (unchanged) |
| Account profile, deletion, export | `rb_mod_users` (export gains characters, §3) |
| Characters, items, quests, PK data: CRUD, leases, save jobs; mail, marketplace, seasons, ladders (one transaction boundary with items, M17) | **new `rb_mod_characters`** |
| Zone instances, placement, enter, transfer, tickets | **new `rb_mod_zones`** (ticket edge like matchmaking) |
| Chat archive, reports, mutes, parties, guilds, academy houses (factions) | **new `rb_mod_social`** |
| Arena and duel queues | `rb_mod_matchmaking` (new modes, §15.8) |
| Live zone state: avatars, monsters, combat, loot, quests | `ZoneRoom` / `ZoneWorld` on a shard thread |

---

## 3. Accounts and auth

Reuse the boilerplate: sign-in methods, member tokens (`MemberAuth`), sessions, consent, deletion. The one
addition is username or email plus password (§3.1). Rules:

- Every MMO REST route is member-authenticated. A route that acts on a character checks `characters.user_id =
  member.id` in the same query (no separate ownership lookup).
- `AUTH_EMAIL_BYPASS` stays temporary and off by default (CLAUDE.md). Nothing in this spec depends on it.
- The game node never sees member tokens. It trusts only tickets (server.md §4.7), now v2:

```
TicketBody v2 { match_id: [u8;16], user_id: [u8;16], slot: u8 /* 0xFF in zones */, server_id: &str,
                exp_unix_ms: u64, nonce: u64,
                kind: u8 /* 0 match, 1 zone */, character_id: [u8;16], lease_epoch: u64 }
```

  Header `version = 2`, same signature scheme, still ≤ 256 bytes. Nodes accept v1 (arena) and v2. `match_id` is
  the zone instance id. Expiry 30 s.
- **Account deletion** (`rb_mod_users` purge flow) also purges the account's characters, items and social rows:
  `rb_mod_characters` and `rb_mod_social` subscribe to the existing account-purged event. The data export adds
  `characters.json` (characters, items, quest log, PK history).
- **Bans and mutes** are `rb_mod_social` rows (§11.5); a ban also revokes sessions through the auth port and kicks
  the online character (`mmo:kick:<character_id>`).

### 3.1 Passwords and usernames

The email code (`/auth/email/otp/*`) keeps working unchanged. A player can also sign up with a **username and a
password** (no email) or an **email and a password** (verified once with the usual code), and then sign in with
either name in one field. The tokens, sessions, consent and tickets are those of any other sign-in.

| Route                          | Who    | Does                                                                                     |
| ------------------------------ | ------ | ---------------------------------------------------------------------------------------- |
| `POST /auth/sign-up/username`  | public | `{username, password, consent, device}` → session; `USERNAME_TAKEN` (409) when in use     |
| `POST /auth/sign-up/email`     | public | `{email, password, locale}` → OTP challenge; `verifyEmailOtp` on it signs in and stores it |
| `POST /auth/password/sign-in`  | public | `{identifier, password, consent?, device}` → session                                      |
| `POST /auth/password/forgot`   | public | `{identifier, locale}` → OTP challenge (`RESET` code to the recovery address)             |
| `POST /auth/password/reset`    | public | `{challengeId, code, newPassword, device}` → session; every other session ends            |
| `PUT /auth/password`           | member | `{currentPassword?, newPassword}`; needed when one is set; ends the member's other sessions |
| `GET /auth/credentials`        | member | `{username, hasPassword, recoveryEmail}` for the account page                             |
| `POST /me/email-change[/confirm]` | member | adds or changes the recovery email with a code (the existing `rb_mod_users` route)     |

- **Storage.** Table `credentials` (one row per member with a username or a password; migration
  `20261129100000_auth_credentials.sql`). Accounts without one have no row and keep working. A username account's
  `users.email` is the synthetic `user-<id>@username.invalid`, never mailed and never shown.
- **Username.** 3–20 of `A–Z a–z 0–9 _`, unique case-insensitively (`username_key = lower(username)`), shown as
  typed. Reserved names (`admin`, `support`, `gm`, ... and any name containing `admin`, `brushwild`, `moderator`,
  `gamemaster`, `official`) and a profanity list are refused: `INVALID_USERNAME` with `reason` `shape`, `reserved`
  or `blocked`.
- **Password.** 8–128 characters, not in the common-password list (`domain/common_passwords.txt`), not the
  username or the email: otherwise `WEAK_PASSWORD` with `reason` `too_short`, `too_long`, `common` or `personal`.
  Argon2id (`argon2` pinned in the workspace) on the bounded hasher pool; a saturated pool is 503
  `TEMPORARILY_UNAVAILABLE`, never a failure. The check is constant time.
- **No enumeration.** A wrong password, an unknown name or email, and an account without a password are the same
  401 `INVALID_CREDENTIALS` and cost one Argon2id each (a dummy hash). Email sign-up answers the same challenge for a
  new and a known address; for a known one the verified code is proof enough to replace its password. Forgot
  answers the same challenge for every identifier and mails only an account with a verified recovery address.
- **Limits (Redis).** Password sign-in 20 per client address per 10 min; sign-ups 10 per address per hour; codes
  keep their limits (30 per address per hour, 10 per email per day, 60 s cooldown per address). **Lockout:** 5
  wrong passwords within an hour lock the account (or the unknown name, alike) for 30 s, doubling per further miss
  up to 15 min: 429 `TOO_MANY_ATTEMPTS` with `retryAfterSeconds`. A right password or a reset clears it. A wrong
  current password in `PUT /auth/password` is 400 `INVALID_CREDENTIALS` and counts towards the same lockout.
- **Audit rows** (`audit_logs`, entity `member`): `member.signed_up_username`, `member.password_set`,
  `member.password_changed`, `member.password_reset`, `member.password_lockout`.
- **Recovery.** A username-only account has none until it adds an email; the sign-up form notes this calmly. The
  web client has Sign in / Create account tabs, "Sign in with a code instead", "Forgot password?", and an Account
  panel in Settings (username, recovery email, add or change the password). Field-specific refusals (`ApiError.field`)
  and client checks render inline under each input with `aria-invalid`, `aria-describedby`, live rule ticks, and a
  password visibility toggle; form-wide errors (wrong sign-in credentials, lockouts, rate limits, busy) appear in a
  banner directly above the submit button.

---

## 4. Characters and persistence

### 4.1 What a character is (from reference `state/character.ts`)

| Reference field | MMO field | Notes |
|---|---|---|
| `classId`, `name`, `look` | `class`, `name` (unique, case-folded), `look` | Cyborg (starts at 99, all maxed) is not creatable at launch (§20) |
| `level`, `xp`, `gold` (glint) | same, `gold` is `bigint` | xp curve `xpToNext` ported, cap 99; mastery levels after 99 (§13.3) |
| `tree`, `bonusPoints`, `bar` | `skill_ranks`, `bonus_points`, `bar` | respec cost rule kept (§13.3) |
| — | `stat_points`, `attributes` (allocated points), `mastery_level`, `mastery_xp`, `mastery_board`, `loadouts` | new: stat points and the post-99 board (§13.3) |
| `equipment`, `bag` (33), stash (3 × 50, account) | `items` rows (§4.3) | every item has a server-issued `uid` |
| `materials`, `potions`, `potionTier` | `materials` (jsonb map), `potions`, `potion_tier` | |
| `journey` (found, known, ways, lands, boon, satchel, bounty, dungeons) | `journey` jsonb, bounded bitsets in the sim (§8.2) | `bounty` becomes a quest (§12.6) |
| `quests` (unused in the reference) | `character_quests` rows | §12 |
| `zone`, `pos`, `hp`, `resource` | `zone_key`, `pos_x`, `pos_z`, `hp`, `resource` | position restored only in the overworld; in a dungeon the character returns to the dungeon door |
| `tally` | `tally` jsonb | kills, deaths, elites, bosses, dungeons, legendaries, plus PvP kills |
| `difficulty`, `hour`, `view` | `world_tier` (M14, §14.1); `hour` dropped (M15); `view` is a client setting | |
| — | `realm` (M16), `rested_xp` (§13.2), `durability` on items (§13.5) | |
| — | `faction` (the academy house), `pk_mode`, `pk_points`, `pk_decay_s`, `guild_id` (copy), `flags` (story flags bitset) | §11, §15 |

### 4.2 Migrations (Postgres, `apps/rust-api/migrations`)

New files only (applied files are never edited). `pnpm db:new <name>` creates each. User ids are bare `uuid`
(no cross-module foreign keys, as in `matchmaking_requests`).

```sql
-- <ts>_characters.sql  (rb_mod_characters)
CREATE TABLE characters (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL,
  name text NOT NULL,
  name_key text NOT NULL,                 -- lower(NFKC(name)); unique among live characters
  class text NOT NULL,
  look jsonb NOT NULL,
  level smallint NOT NULL DEFAULT 1,
  xp bigint NOT NULL DEFAULT 0,
  gold bigint NOT NULL DEFAULT 0 CHECK (gold >= 0),
  skill_ranks jsonb NOT NULL,             -- {"strike":1,…}
  bonus_points smallint NOT NULL DEFAULT 0,
  stat_points smallint NOT NULL DEFAULT 0,
  attributes jsonb NOT NULL DEFAULT '{}', -- allocated stat points {"might":12,…} (§13.3)
  mastery_level smallint NOT NULL DEFAULT 0, mastery_xp bigint NOT NULL DEFAULT 0,
  mastery_board jsonb NOT NULL DEFAULT '{}',
  loadouts jsonb NOT NULL DEFAULT '[]',   -- ≤ 2 saved loadouts (bar, gear uids), §13.3
  realm smallint NOT NULL DEFAULT 0,      -- M16: 0 eternal, n season n
  world_tier smallint NOT NULL DEFAULT 1, -- §14.1; ≤ highest unlocked (journey)
  rested_xp bigint NOT NULL DEFAULT 0,    -- §13.2
  rest jsonb NOT NULL DEFAULT '{}',       -- added by 20261128100600: {saved_unix_ms, meditation_day, meditation_s}
  bar jsonb NOT NULL,                     -- 6 skill ids or null
  materials jsonb NOT NULL DEFAULT '{}',
  gems jsonb NOT NULL DEFAULT '{}',       -- added by 20261130230000: unsocketed gems, gem key -> count (§13.6)
  potions smallint NOT NULL, potion_tier smallint NOT NULL DEFAULT 0,
  journey jsonb NOT NULL,                 -- found/known/ways/lands/boon/satchel/dungeons (string keys)
  flags bytea NOT NULL DEFAULT '\x',      -- story flags bitset, index = content flag id order (stable: append-only list)
  tally jsonb NOT NULL,
  faction smallint,                       -- academy house, null until sorted (§11.4)
  pk_mode smallint NOT NULL DEFAULT 0, pk_points smallint NOT NULL DEFAULT 0, pk_decay_s integer NOT NULL DEFAULT 0,
  zone_key text NOT NULL DEFAULT 'ow:0:0', pos_x real NOT NULL, pos_z real NOT NULL,
  hp integer NOT NULL, resource integer NOT NULL,
  played_s bigint NOT NULL DEFAULT 0,
  lease_epoch bigint NOT NULL DEFAULT 0,  -- M7: bumped by zones.enter
  save_seq bigint NOT NULL DEFAULT 0,     -- last applied seq within lease_epoch
  data_version smallint NOT NULL DEFAULT 1,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz
);
CREATE UNIQUE INDEX characters_name ON characters (name_key) WHERE deleted_at IS NULL;
CREATE INDEX characters_user ON characters (user_id, realm) WHERE deleted_at IS NULL;

-- Every item that exists. uid is issued by the zone sim (§8.6); owner moves only through a save (M17) or a trade commit.
CREATE TABLE items (
  uid bigint PRIMARY KEY,
  realm smallint NOT NULL,                -- M16; an item never changes realm except at season end (§14.5)
  owner_kind smallint NOT NULL,           -- 0 character, 1 account (stash), 2 market listing, 3 mail
  owner_id uuid NOT NULL,                 -- character id, user id, listing id or mail id
  place smallint NOT NULL,                -- 0 bag, 1 equip, 2 stash, 3 escrow
  slot smallint NOT NULL,                 -- bag index, equip slot index, stash tab*50+index, 0 in escrow
  base text NOT NULL, rarity smallint NOT NULL, ilvl smallint NOT NULL,
  quality smallint NOT NULL DEFAULT 0,    -- 0 normal, 1 sacred (tier III), 2 ancestral (tier IV) (§14.1)
  affixes jsonb NOT NULL,                 -- [{"id":…,"roll":0..65535,"greater":bool,"skill":…}]
  aspect jsonb, unique_id text, set_id text, class text,
  sockets jsonb NOT NULL DEFAULT '[]',    -- [gem id | null] × 0..3 (§13.6)
  upgrade smallint NOT NULL DEFAULT 0,    -- +0..+10 (§13.6)
  reroll_slot smallint,                   -- added by 20261130230000: affix slot locked by the first reroll (§13.6)
  reroll_count smallint NOT NULL DEFAULT 0, -- added by 20261130230000: rerolls done; the cost doubles per reroll
  durability smallint NOT NULL, durability_max smallint NOT NULL,
  bound boolean NOT NULL DEFAULT false,   -- soulbound: never drops on PK death, never trades or lists
  source smallint NOT NULL,               -- 0 drop, 1 vendor, 2 quest, 3 starter, 4 pk-loot, 5 trade, 6 gm, 7 craft, 8 market
  created_at timestamptz NOT NULL DEFAULT now(),
  -- checked at commit, so one save can swap two items' slots
  CONSTRAINT items_place UNIQUE (owner_kind, owner_id, realm, place, slot) DEFERRABLE INITIALLY DEFERRED
);

CREATE TABLE character_quests (
  character_id uuid NOT NULL REFERENCES characters (id) ON DELETE CASCADE,
  quest text NOT NULL,
  state smallint NOT NULL,                -- 0 active, 1 done, 2 failed, 3 abandoned
  stage smallint NOT NULL DEFAULT 0,
  counters smallint[] NOT NULL DEFAULT '{}',   -- one per objective of the stage
  completions integer NOT NULL DEFAULT 0,
  available_at timestamptz,               -- repeatables: next time it may be taken
  updated_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (character_id, quest)
);

-- Append-only economy and audit trail, written by the save job from the save's ledger (§16.1).
CREATE TABLE character_ledger (
  id bigserial PRIMARY KEY,
  character_id uuid NOT NULL,
  epoch bigint NOT NULL, seq bigint NOT NULL,
  kind smallint NOT NULL,                 -- gold, item_in, item_out, xp, level, pk_kill, pk_death, quest_reward, vendor, …
  amount bigint NOT NULL, item_uid bigint, ref text,
  at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX character_ledger_char ON character_ledger (character_id, at);

-- Saves refused for review (§16.3): a uid owned by someone else without a trade or PK-loot entry, or a
-- save that breaks the item rules. The admin list of flagged characters (P31).
CREATE TABLE character_flags (
  id bigserial PRIMARY KEY, character_id uuid NOT NULL, epoch bigint NOT NULL, seq bigint NOT NULL,
  reason text NOT NULL, detail jsonb NOT NULL, reviewed_at timestamptz, at timestamptz NOT NULL DEFAULT now()
);
```

Migration files follow `check:migrations` (`<ts>_<module>_<what>.sql`): `characters_core`, `characters_economy`,
`zones_instances`, `social_core`, `characters_pvp`, all added in P8.

```sql
-- <ts>_economy.sql  (rb_mod_characters: mail, market, seasons, ladders; §13.7, §14.5, §14.6)
CREATE TABLE mail (
  id uuid PRIMARY KEY,
  realm smallint NOT NULL,
  character_id uuid NOT NULL,             -- recipient
  kind smallint NOT NULL,                 -- 0 market sale, 1 market purchase, 2 market return, 3 refund, 4 season, 5 gm, 6 event reward
  gold bigint NOT NULL DEFAULT 0 CHECK (gold >= 0),   -- items of this mail: items.owner_kind = 3, owner_id = mail.id
  ref text,                               -- listing id, event id …
  claimed_epoch bigint, claimed_seq bigint, claimed_at timestamptz,   -- set by the save that takes it (M17)
  expires_at timestamptz NOT NULL,        -- 30 days, then the worker deletes it with its items (P21)
  created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX mail_open ON mail (character_id) WHERE claimed_at IS NULL;

CREATE TABLE market_listings (
  id uuid PRIMARY KEY,                    -- chosen by the sim (uid space), so the save is idempotent
  realm smallint NOT NULL,
  seller uuid NOT NULL,                   -- character id
  item_uid bigint NOT NULL UNIQUE,        -- items row with owner_kind 2, owner_id = id
  price bigint NOT NULL CHECK (price > 0),
  fee bigint NOT NULL,                    -- listing fee taken at listing (sink, kept on cancel)
  -- search columns copied from the item at listing time
  base text NOT NULL, slot_kind smallint NOT NULL, rarity smallint NOT NULL, ilvl smallint NOT NULL,
  class text, power integer NOT NULL, affix_ids text[] NOT NULL,
  status smallint NOT NULL DEFAULT 0,     -- 0 open, 1 sold, 2 cancelled, 3 expired
  buyer uuid, sold_at timestamptz,
  expires_at timestamptz NOT NULL,        -- 48 h
  created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX market_search ON market_listings (realm, slot_kind, rarity, ilvl) WHERE status = 0;
CREATE INDEX market_affix ON market_listings USING gin (affix_ids) WHERE status = 0;
CREATE INDEX market_seller ON market_listings (seller) WHERE status = 0;

CREATE TABLE seasons (id smallint PRIMARY KEY, name text NOT NULL, theme text NOT NULL,     -- theme = content mechanic id
                      starts_at timestamptz NOT NULL, ends_at timestamptz NOT NULL, merged_at timestamptz);

CREATE TABLE ladder_entries (           -- §14.6; one best row per (board, character)
  realm smallint NOT NULL, board smallint NOT NULL,   -- 0 level race, 1 rift solo per class, 2 rift party, 3 arena, 4 house cup, 5 mastery
  class text, character_id uuid NOT NULL, score bigint NOT NULL, time_ms integer, detail jsonb NOT NULL,
  at timestamptz NOT NULL, PRIMARY KEY (realm, board, character_id)
);
CREATE INDEX ladder_top ON ladder_entries (realm, board, class, score DESC, time_ms);

CREATE TABLE rift_runs (id uuid PRIMARY KEY, realm smallint NOT NULL, instance uuid NOT NULL, level smallint NOT NULL,
                        members uuid[] NOT NULL, classes text[] NOT NULL, time_ms integer NOT NULL, success boolean NOT NULL,
                        at timestamptz NOT NULL);

CREATE TABLE economy_daily (            -- worker rollup of character_ledger, for the sink dashboard (§13.8)
  day date NOT NULL, realm smallint NOT NULL, kind smallint NOT NULL, reason text NOT NULL,
  gold_in bigint NOT NULL, gold_out bigint NOT NULL, items integer NOT NULL, PRIMARY KEY (day, realm, kind, reason)
);
```

```sql
-- <ts>_zones.sql  (rb_mod_zones)
CREATE TABLE zone_instances (            -- like matchmaking_matches: one live room a node runs
  id uuid PRIMARY KEY,
  zone_key text NOT NULL,                 -- 'ow:<zx>:<zz>' | 'dg:<site>:<n>' | 'rift' | 'raid:<id>' | 'boss:<id>' | 'arena:<mode>' | 'jail'
  realm smallint NOT NULL,                -- M16
  tier smallint NOT NULL,                 -- world tier (§14.1)
  channel smallint NOT NULL,              -- 1.. per (zone_key, realm, tier) ("Ashford Vale 2")
  kind smallint NOT NULL,                 -- 0 overworld, 1 dungeon, 2 raid, 3 arena, 4 jail, 5 rift, 6 boss lair
  rift_level smallint,                    -- rifts only (§14.3)
  key_affixes text[],                     -- dungeon keys and rifts (§14.2)
  server_id text NOT NULL, server_url text NOT NULL,
  seed bigint NOT NULL,
  owner_party uuid,                       -- dungeon/raid instances
  status smallint NOT NULL,               -- 0 live, 1 closed
  created_at timestamptz NOT NULL DEFAULT now(), closed_at timestamptz
);
CREATE INDEX zone_instances_live ON zone_instances (zone_key, realm, tier, channel) WHERE status = 0;

CREATE TABLE zone_state (                -- the few things a zone keeps across restarts (§5.4)
  zone_key text NOT NULL, key text NOT NULL, value jsonb NOT NULL, epoch bigint NOT NULL, seq bigint NOT NULL,
  updated_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (zone_key, key)
);
```

```sql
-- <ts>_social.sql  (rb_mod_social)
CREATE TABLE parties (id uuid PRIMARY KEY, leader uuid NOT NULL, kind smallint NOT NULL /*0 party 1 raid*/,
                      loot_rule smallint NOT NULL DEFAULT 0, version integer NOT NULL DEFAULT 0, created_at timestamptz NOT NULL DEFAULT now());
CREATE TABLE party_members (party_id uuid NOT NULL REFERENCES parties (id) ON DELETE CASCADE,
                            character_id uuid NOT NULL UNIQUE, slot smallint NOT NULL, joined_at timestamptz NOT NULL DEFAULT now(),
                            PRIMARY KEY (party_id, character_id));
CREATE TABLE guilds (id uuid PRIMARY KEY, name text NOT NULL, name_key text NOT NULL UNIQUE, tag text NOT NULL,
                     faction smallint, leader uuid NOT NULL, version integer NOT NULL DEFAULT 0, created_at timestamptz NOT NULL DEFAULT now());
CREATE TABLE guild_members (guild_id uuid NOT NULL REFERENCES guilds (id) ON DELETE CASCADE, character_id uuid NOT NULL UNIQUE,
                            rank smallint NOT NULL, joined_at timestamptz NOT NULL DEFAULT now(), PRIMARY KEY (guild_id, character_id));
CREATE TABLE chat_log (id bigserial PRIMARY KEY, channel smallint NOT NULL, scope text NOT NULL, from_character uuid NOT NULL,
                       text text NOT NULL, at timestamptz NOT NULL);   -- kept 14 days (worker schedule), for reports
CREATE INDEX chat_log_at ON chat_log (at);
CREATE TABLE social_reports (id uuid PRIMARY KEY, reporter uuid NOT NULL, target_character uuid NOT NULL, reason smallint NOT NULL,
                             chat_ids bigint[] NOT NULL DEFAULT '{}', status smallint NOT NULL DEFAULT 0, created_at timestamptz NOT NULL DEFAULT now());
CREATE TABLE social_sanctions (id uuid PRIMARY KEY, user_id uuid NOT NULL, kind smallint NOT NULL /*0 mute 1 ban*/,
                               until timestamptz, reason text NOT NULL, by_admin uuid NOT NULL, created_at timestamptz NOT NULL DEFAULT now());
CREATE INDEX social_sanctions_user ON social_sanctions (user_id);
```

```sql
-- <ts>_pvp.sql  (rb_mod_characters: PK data belongs to the character)
CREATE TABLE pk_kills (id bigserial PRIMARY KEY, killer uuid NOT NULL, victim uuid NOT NULL, zone_key text NOT NULL,
                       lawful boolean NOT NULL, reason smallint NOT NULL, at timestamptz NOT NULL);
CREATE INDEX pk_kills_pair ON pk_kills (killer, victim, at);
CREATE TABLE pk_vendettas (id uuid PRIMARY KEY, hunter uuid NOT NULL, target uuid NOT NULL,
                           until timestamptz NOT NULL, done boolean NOT NULL DEFAULT false, created_at timestamptz NOT NULL DEFAULT now());
CREATE INDEX pk_vendettas_live ON pk_vendettas (hunter) WHERE done = false;
CREATE TABLE arena_ratings (character_id uuid NOT NULL, bracket smallint NOT NULL, rating integer NOT NULL DEFAULT 1500,
                            wins integer NOT NULL DEFAULT 0, losses integer NOT NULL DEFAULT 0, PRIMARY KEY (character_id, bracket));
```

Later columns and places come in their own migrations; the story companion's `characters.companion` and `items.place`
4 are in §13.10.

### 4.3 Load at zone entry

`POST /v1/mmo/enter { characterId }` (`rb_mod_zones::app::enter`), one transaction:

1. `SELECT … FROM characters WHERE id = $1 AND user_id = $member AND deleted_at IS NULL FOR UPDATE`.
2. One online character per account (M8): `mmo:online:acct:<user_id>` names a character that is live (another
   one, or this one still on a node) → publish `mmo:kick:<that character>` (`Kick{Replaced}`), wait ≤ 3 s for its
   final save (§7.2 handoff record, §11.1 kicks), go on.
3. If the handoff record `mmo:hand:<id>` has `epoch = lease_epoch` and `seq > save_seq` (a save still in the queue),
   **apply it now** with the save handler of §4.4, in this transaction (M18). Then `lease_epoch += 1`,
   `save_seq = 0`.
4. Build `CharacterDto` (character + items + realm stash + active quests + done-quest list + PK data + party and
   guild ids + unclaimed mail, §13.7) and write `mmo:char:<id>:<epoch>` (TTL 120 s).
5. Place (§6.4), insert or reuse the `zone_instances` row, write `game:match:<instance>` if the room is new, mint a
   v2 ticket. Answer `{ serverUrl, ticket, zone: { key, channel, name }, epoch }`.

The node's admission reads `mmo:char:<character_id>:<lease_epoch>` through the new port `CharacterSource`
(`rb_game_host::ports`, adapter over `rb_infra_cache` in `rb_game_app`), converts it to an `AvatarRecord` (§8.2) on
the side runtime and sends it with `ShardCtl::Join`. A missing record → `Reject{CharacterNotFound}`; the client asks
`/enter` again.

### 4.4 Save path

```
ZoneWorld (shard)  ──SavePipe (pool of 256 Box<AvatarRecord>, bounded(256) full ⇄ bounded(256) empty)──►  side runtime
side: AvatarRecord → CharacterSaveDto (string ids, ledger) → rb_infra_queue job "characters.save" (JSON, Redis driver)
      + for handoff/leave: also cache set mmo:hand:<id> (TTL 120 s) BEFORE the client is told to move (§7)
bins/worker: rb_mod_characters::app::apply_save (also called by the API for handoffs, M18) → one transaction:
      UPDATE characters SET … , save_seq = $seq WHERE id = $id AND lease_epoch = $epoch AND save_seq < $seq
      0 rows → stale save: drop, count `characters_save_stale_total` (normal after a transfer or a crash)
      else settle save.mail_claims (§13.7: mark claimed, the mail's rows become the character's),
           upsert items of this owner, settle save.market in order (list → escrow, buy, cancel),
           delete rows of this owner not in the save, upsert character_quests, append ledger rows,
           insert pk_kills; the new mails are announced on mmo:mail:<id> after the commit
      a uid owned by someone else (or bound) without a trade or PK-loot entry → reject the whole save,
      `character_flags` row (§16.3); a save that fails the shape checks (slots, ranges, duplicate uids) too
```

- The `UPDATE` never writes `faction`: the academy house is `rb_mod_social`'s (§11.4), and the save holds it only as
  the session loaded it.

- `seq` increases per save within an epoch; the queue may reorder, the `save_seq < $seq` guard keeps the newest.
- **Rows that travel once keep their order** (T1): market operations, mail claims, PK kills, cup points and `pk-loot` rows ride one
  save and no later one. If a later save were applied first, theirs would be dropped as stale while the later state
  already shows their effect (a listed item gone, a claim's gold kept). So every save carries `requires_seq` = the
  last earlier save of the lease that had such rows (or the trade save below, whichever is newer), and waits for it
  like a save after a trade. Audit rows (gold flows, the craft ledger) need no order. A required save that was
  **refused** for review (its `character_flags` row) releases the saves that wait for it: its rows are lost with it,
  and the character is not stuck until the job gives up.
- A save is a **full** character (≈ 10–40 KB JSON). At 30 s cadence and 3 000 players: 100 jobs/s, ≈ 3 MB/s into
  Postgres; batched items upsert (`UNNEST`) keeps it to ~6 statements per save.
- The pool is the only way out of the shard (D1: no allocation there). An empty pool defers the save one tick and
  counts `zone_save_deferred_total`; a defer of more than 5 s is a warn.
- A full effect queue loses no save. Filling a record moves the rows that travel once (ledger, market, mail
  claims, gold flows, kills, cup points) out of the room, so the shard holds a refused record until it is sent and
  sends no other zone effect before it (counted in `zone_save_deferred_total`). A closed room stays on its shard
  until its effects are out. At shutdown the shard waits for the queue.
- A healthy room its shard hands back at shutdown (no pooled record, or an effect list too full for `abort`) still
  owes its saves. The side runtime runs `ZoneRoom::drain_final` on it: queued saves are written and every avatar
  still in the world gets a `Drain` save.
- **A panicked room's in-memory state is never saved** (a step, a publish, a write, the abort, or a control call such
  as a join or a social message panicked): it may be half way through a trade, a craft or a market operation. Only
  what completed steps had queued goes out
  (`ZoneRoom::drain_committed`): each save as the character stood at the end of the last completed step, with its
  ledger, market and mail rows, plus queued zone state, war scores, arena and rift results.
  What the panicking step or call, or the abort, queued is dropped. Every character otherwise keeps its last good save, as after
  a node crash. The room id and tick are logged, with the number of saves written and dropped. A panic during
  `drain_final` falls back to the same.
- For that, every step that completes keeps a copy of each record that has a save queued (one buffer per slot,
  17.7 KB, allocated with the room: the tick that copies does not allocate).
- **Trade commit** (two characters in one zone, §16.2) is one job `characters.save-pair` with both saves, written in
  one transaction, so an item can never be in both or neither. Both rows are locked in id order; a stale epoch on
  either side drops the pair whole (the trade belonged to a fenced lease); a replay is stale; a forged or failing
  half (`validate_pair`: the two `Trade` ledgers must mirror, a given uid must be in the receiver's save only)
  rejects both and flags both characters (`trade_rejected`).
- **A save before a trade** (2026-12-05): the pair moves rows, so what a side gives must be its row by then. A
  monster's drop has none before its taker's next save, and a thrown item's is still its thrower's. So a trade both
  sides confirmed commits only once a save of each side that gives items was written with the offer in it, and no
  other save is queued unwritten (it would be written from the world after the trade, before the pair). The room
  takes that save at once, so the trade commits a tick later, and the pair's `requires_seq` names it.
- **Ordering after a trade** (P20): every later save of either character carries `requires_seq` = its trade save's
  seq. `apply_save` answers `Waiting` (the job retries: 0.5 s backoff, 10 attempts) until that seq is applied, so no
  later save can land before the trade and leave an item in neither or both. A handoff save that waits makes
  `/enter` answer `409 OPERATION_IN_PROGRESS` without bumping the epoch (the client retries); if the trade save
  never reached the queue (a node crash), the handoff record expires (`HAND_TTL_S`) and both characters load as they
  were before the trade.
- **Aborted trades** (P20): a pair whose other lease was replaced, or that is refused, never commits. Each side
  still on its lease gets a `trade_aborts` row: its waiting saves apply at once, with the uids and gold it got taken
  out, and what it gave comes back by refund mail. Both sides end with their state before the trade.
- **Market and mail** (P21) need no extra job: they ride the save (M17) as `CharacterSaveDto.market`
  (`MarketOpDto` List / Buy / Cancel, in sim order; a List carries the escrowed `ItemDto`, its fee and search
  columns) and `mail_claims` (mail id, gold, item uids), with `MarketList`/`MarketBuy`/`MarketCancel`/`MailClaim`
  ledger rows for the audit. `apply_save` settles them; ids are the listing (from the room uid space), hold and mail
  ids, so a save applied by the API at a handoff and then again from the queue changes nothing the second time (the
  `save_seq` guard already drops it). Claims settle before the item upsert (the claimed rows must be the
  character's to be placed), market ops after it and before the delete of unlisted rows (a listed item is in
  escrow by then).

### 4.5 Crash and recovery

- Node crash: the zone's characters lose up to 30 s. Their `mmo:online:*` keys (TTL 30 s, refreshed every 10 s by
  the node) expire. The next `/enter` bumps the epoch; any save of the dead node still in the queue is stale.
- Worker down: jobs wait in Redis; nodes keep playing. Handoff records cover transfers in the meantime (TTL 120 s;
  a transfer after that reads Postgres and may lose the queued saves: alert on queue age > 60 s).
- API down: players in zones keep playing; transfers and entry fail until it is back.

---

## 5. World layout

### 5.1 Zones

- `zone_key`: `ow:<zx>:<zz>` covers world x in `[zx·1024 − 512, zx·1024 + 512)`, same for z. Zone (0, 0) is centred
  on Hearthmere (reference site (0, 0)).
- **Terrain is generated, not stored.** One world seed (`MMO_WORLD_SEED`, never changed after launch) drives the
  ported generator (§5.3). Server and client generate the same heightfield, biomes, sites, props and collision.
- **Borders** follow the 256-unit site grid. Each zone side has 2–4 **gates** where roads cross it (the generator
  already lays roads on `ROAD_L`); `ZoneTerrain` clamps movement to the zone's `1024 × 1024` collision grid without
  altering the shared heightfield (since `±512` sits on `2 × ROAD_L` road and site lines and chunks must match
  `packages/renderer-three/src/pencil`). A gate is an area that starts a transfer (§7).
- Zone metadata (name, level band, minimum level, story chapter, PvP policy, house owner, music, which towns are
  safe, training spots, vendor tier) is content (`content/zones.json`, spots in `content/spots.json`), keyed by
  `zone_key` (`at`). The level band is content too, from the story's zone table (`docs/story/saga.md`): the reference
  `levelAt(dist)` stops near 37 and chapters run to 99. `min_level` is the level at which the zone's chapter opens
  its ring (1, 10, 25, 45, 70). The **level gate** (§13.9) is checked at the gate and at `/enter`.
- Placement keys are `(zone_key, realm, tier)`: the same zone runs separate channels per realm (M16) and per world
  tier (§14.1).

### 5.2 Instances

| Kind | Created | Closed | Who is placed |
|---|---|---|---|
| Overworld channel | when every live channel of the zone is at soft cap, or none exists | 10 min with no player (zone state saved first) | anyone; party members together (§6.4) |
| Dungeon | `enter` at a dungeon door (reference `dungeon.js` sites) | 5 min empty, or 2 h | the party (owner_party); solo = party of one |
| Raid | raid door + raid group of ≥ 6 | as dungeon | the raid group |
| Rift | rift obelisk in a town + a rift key or keystone (§14.3) | run end + 60 s, or 30 min | the party |
| Boss lair | summoning altar + the summoning materials (§14.4) | fight end + 60 s | the party or raid group |
| Arena | matchmaking (§15.8) | match end | the matched teams |
| Jail | PK sentence (§15.6) | never (one channel per node region, ≥ 1) | sentenced characters |

### 5.3 Terrain port

`src/world/{worldgen,biomes,sites,finds,props,dungeon,world}.js` → `rb_sim_world::zone::terrain` (Rust, `rb_sim_math`,
`rb_sim_rng` ports `hashInt`/`hash01` and `mulberry32` so seed `20261123` matches `packages/renderer-three/src/pencil`).
Output per 32-unit chunk: `WorldTextures`-ready `height` (`32² × 4` f32), `color` and `mat` (`32² × 4` u8), `props_a`
(`8² × 4` f32), `props_b` (`8² × 4` u8), dominant `biome` (`32²` u8), props (type, pos, rot, scale, collision radius),
and per-zone site and find lists. `bins/wasm` exports `ZoneChunks::zone_chunk(cx, cz)` (`@repo/sim-wasm`
`createZoneChunks` / `createDungeonChunks`), writing reusable buffers the renderer uploads directly into textures as
`worldTextures.js` does. Server-side `ZoneTerrain` keeps only what movement and AI need: a walkability / collision grid
(1-unit cells, 1024² bits = 128 KiB per zone), the height (for line of sight, 4-unit `257 × 257` grid), site, find,
gate and area lists. Parity rule: `crates/sim/world/tests/terrain.rs` and `scripts/check-terrain-parity.mjs` generate 36
overworld and dungeon chunks in native and wasm, compare 64-bit hashes, and check overworld chunks against the pencil
demo generator. The zone rules have the same kind of check (T1): `scripts/check-rules-parity.mjs` builds the scripted
runs of the wasm bin's test-only `parity` feature natively (`game-release`) and for wasm32 (as the shipped sim) and
compares their traces line by line: the server's movement against the client's own-avatar prediction (equal to the
bit on every tick), and a state hash per tick of overworld and rift fights with every playable class and of runs
that cast every skill of every class, a bar at a time.

### 5.4 Persistent zone state

Most of the world is regenerated from the seed. `zone_state` keeps only: territory owner and war score (§15.7),
world-event progress that spans restarts (§12.6: content world flags and counters, by key), and GM flags. The zone
room loads it from `mmo:zone:<realm>:<zone_key>:state` (written by the API at instance creation from `zone_state`)
and saves through the queue (`zones.save`, same fencing with an instance epoch). One instance per
`(zone_key, realm)` owns it: **channel 1 of world tier 1**. Placing that instance raises the epoch; every other
channel and tier loads a copy and never writes it. Dungeons, raids and event instances have no zone state.

---

## 6. Zone rooms on the rooms/shards system

### 6.1 Mode table

One game mode per room kind (CLAUDE.md "Tables that must stay in step"; every row is checked):

| id | name | NetMode | tick | slots | notes |
|---|---|---|---|---|---|
| 5 | `zone` | `StateSync` | 20 | 120 | overworld channel and jail |
| 6 | `dungeon` | `StateSync` | 20 | 5 | |
| 7 | `raid` | `StateSync` | 20 | 20 | also boss lairs |
| 11 | `rift` | `StateSync` | 20 | 5 | §14.3 |
| 8 | `arena1`, 9 `arena2`, 10 `arena3` | `StateSync` | 20 | 2/4/6 | via `rb_mod_matchmaking` (§15.8) |

`ModeSpec` gains `kind: RoomKind { Match, Zone }`. `online_zone` in `rb_sim_netcode` returns a mode's `ZoneConfig`
(`online_world`, the arena shooter's `WorldConfig` table, was removed). Zone modes are not
matchmaking modes (`rb_mod_zones` places them); arena modes are.

### 6.2 `ZoneRoom` (`crates/game/room/src/zone/`)

Same rules as `Room` (server.md §5.3): synchronous, clockless, alloc-free after `new`, built on the side runtime.

```rust
pub struct ZoneRoomConfig {
    pub instance_id: MatchId, pub mode: &'static ModeSpec, pub zone: ZoneConfig,     // zone key, seed, kind, bounds, content
    pub uid_block: u64,              // high 24 bits of every item uid this room issues (§8.6)
    pub state: ZoneStateRecord,      // §5.4
    pub save_every_ticks: u32,       // 600 (30 s)
    pub reconnect_grace_ticks: u32,  // 200 (10 s): the avatar stays in the world, standing still, then is saved and removed
    pub empty_close_ticks: u32,      // 12 000 (10 min), 0 = never (jail)
}
pub struct ZoneJoin { pub session: SessionId, pub character: Box<AvatarRecord>, pub epoch: u64,
                      pub entry: EntryPoint, pub input: rtrb::Consumer<Inbound>, pub outbox: Box<dyn Outbox> }
impl ZoneRoom {
    pub fn new(cfg: ZoneRoomConfig, content: &'static ContentDb, timeline: Arc<TickTimeline>) -> Result<Self, ZoneError>;
    pub fn join(&mut self, j: ZoneJoin) -> Result<(), (ZoneJoinError, ZoneJoin)>;   // Full, Duplicate, Closed
    pub fn leave(&mut self, session: SessionId);
    pub fn social(&mut self, msg: &SocialCtl);    // party/guild/faction/mute changes, injected chat for "say"
    pub fn step(&mut self, now_us: u64, unix_ms: u64) -> StepReport;
    pub fn publish(&mut self) -> PublishReport;
    pub fn peek_effect(&mut self) -> Option<&ZoneEffect>; pub fn effect_sent(&mut self);
    pub fn retired(&mut self) -> Option<Retired>;        // sessions and returned AvatarRecord boxes
}
pub enum ZoneEffect { Save(SaveTicket /* pooled record, epoch, seq, reason */), TransferOut(TransferOut),
                      ZoneStateSave(…), PkKill(PkKillRecord), ChatOut(ChatOut), Audit(AuditRecord), Closed }
```

Avatar slots are separate from sessions: a slot keeps its avatar during the reconnect grace and a reconnecting
ticket of the same character and epoch takes it back (no reload). The `step` order: drain inputs and actions →
`ZoneWorld::apply` → `ZoneWorld::tick(unix_ms)` → collect world events into effects (saves due, transfers, PK
kills, chat) → interest + encode in `publish`.

### 6.3 Shard and host changes

- `rb_game_shard`: `RoomSlot` enum (M1); `ShardCtl::{AdoptZone, JoinZone, Social}`; the `SavePipe` pool next to the
  metrics pipe; per-room cost metric so the host can see a hot zone (`game_room_step_us{kind}` summary, label is the
  kind, never the room).
- `rb_game_host`: ports `CharacterSource` (load `AvatarRecord`), `SaveSink` (`characters.save`, `characters.save-pair`,
  `zone.save` jobs), `HandoffStore` (`mmo:hand:*`, `mmo:transfer:*`), `SocialBus` (pubsub, M11), `Presence`
  (`mmo:online:*` refresh); the router keys zone rooms by instance id like matches.
- `rb_game_app`: adapters for those ports, the zone mode rows, `ContentDb` loaded once at start
  (`GAME_CONTENT_PATH`, default the `content.bin` baked into the image; its hash is checked against the one the
  client sends in `Hello`).

### 6.4 Placement (`rb_mod_zones::app::place`)

Node heartbeats already give `game:srv:<id>`. Zone rooms add `game:zone:<instance_id>` → `ZoneInstanceDto {
players, capacity, soft_cap, accepting, step_p99_us, updated_unix_ms }` (TTL 6 s, every 2 s).

1. Live instances of the target `(zone_key, realm, tier)` come from `zone_instances` (Postgres), as open rooms do.
2. Prefer, in order: the channel where the most members of the character's party are; the channel of the
   character's guild majority; the fullest channel under soft cap (keeps zones lively).
3. Claims: `incr game:zone:<id>:pending` (TTL 10 s) counts tickets not yet connected; `players + pending <
   soft_cap` admits. The node enforces the hard cap (`Reject{Full}` → the client calls `/enter` again, and the API
   skips that instance for 10 s).
4. No instance fits: create one on the server with the lowest `rooms × step_p99` among non-draining servers of the
   region (one creator at a time with `incr game:zone:new:<zone_key>`, a create lock).

---

## 7. Zone transfer

### 7.1 Triggers

A gate area, a dungeon door, a waystone jump (reference `Zones`/waystones, now cross-zone), a portal from a quest
action, a jail sentence, an arena match, or a drain. The sim raises `TransferOut { avatar, target: ZoneTarget,
entry: EntryPoint }`; gates map to the neighbour zone and the mirrored gate point.

A gate takes an avatar the moment it walks in. A dungeon door takes it only after it stands still in the door for
`zones::DOOR_STILL_S` (2 s): doors stand on road crossings, and roads (and auto-walk routes to NPCs) run through
them. After `DOOR_NOTICE_S` (0.4 s) still, the level and chapter checks run (a refusal turns it back as before) and
the owner gets a `DoorWait` event; any move cancels the wait. A fight (a hit dealt or taken in the last 5 s) and the
channel of a paid jump hold it: the 2 s start after them. A door does not take in an avatar whose link is lost: back in
play, it steps out and in again, as after an arrival.

The gate of an instanced world event (§12.6c) works the same way, judged once a second: the avatar goes in after
standing still in the gate for `zones::GATE_STILL_S` (3 s). After the first still second the owner gets a `DoorWait`
event with `flags` 2; a move, a fight, a paid jump or leaving the gate cancels it (`flags` 3, once told). An avatar
whose link is lost is not taken in until it moves. No NPC stands within reach of a gate (`p23_events.rs` checks it):
walking up to one never stands the avatar in it.

### 7.2 Sequence

```
client          zone A node (room + side)                 API (rb_mod_zones)                zone B node
  │ walks into gate ─►
  │                 sim: TransferOut; avatar frozen, invulnerable, removed at once from others' interest
  │                 room: final save (reason=handoff, seq n) through SavePipe
  │                 side: SET mmo:hand:<char> {epoch e, seq n, CharacterSaveDto}   ┐ both before the client
  │                       SET mmo:transfer:<token> {char, from, target, entry, party} ┘ hears of the transfer
  │                       enqueue characters.save (e, n)
  │ ◄─ ZoneTransfer{token, target name, hint} (then room retires the session)
  │ ── POST /v1/mmo/transfer {token} ───────────────────────►  read token (single use: delete), check member owns char
  │                                                           enter() steps 3–5: apply handoff save (e, n), epoch e+1
  │ ◄──────────────────────────── {serverUrl, ticket, zone} ─┘  writes mmo:char:<char>:<e+1>
  │ ── WS Hello(ticket v2) ─────────────────────────────────────────────────────────────────────► admission: CharacterSource
  │ ◄── Welcome + first deltas (own entity first) ◄──────────────────────────────────────────────  join; first save (e+1, 1)
```

- The API applies A's final save `(e, n)` from the handoff record in the transaction that bumps the epoch (M18), so
  its ledger side effects (market, mail, PK kills) land exactly once. The queued copy reaches the worker after the
  epoch moved to `e+1` and is dropped as stale. B's state starts from the handoff record and B saves `(e+1, 1)`
  right after the join.
- The client keeps rendering zone A's terrain and starts generating zone B's chunks around the entry point while
  the API call and connect run (the page-turn hides ≤ 1 s). It prefetches B's chunks as soon as the avatar is
  within 96 units of a gate.
- The party travels separately; placement puts members in the same channel (§6.4). A dungeon door sends the party
  leader's choice (world tier, key or rift level) in the token.
- Failure: the token expires (60 s) or B rejects → the client calls `/v1/mmo/enter` with the character, which
  places it back from the handoff record. No item or gold can be lost: the handoff record is the newest state and
  the epoch fence blocks every older write.

- Built (P12): the room snapshots the avatar and leaves the world in the same step, then sends a `Handoff` save
  carrying the transfer; the host writes `mmo:hand`, clears presence and writes the token, then answers the room
  `Ready` (send `ZoneTransfer`, retire the session) or `Failed` (kick). The token is single use (`GETDEL`); a
  pending trade save (P20) answers 409 and the token is kept for a retry. Dungeon doors and waystone jumps use the
  same path with entry `Door { site }` or `Waystone`. See `docs/decisions.md` (P12).
- **The client never waits silently.** After `ZoneTransfer` the page asks for the ticket (`zone-travel.ts`
  `travel`); one not there in `TRAVEL_MS` (15 s) is given up: the page shows `zone.travel.slow` and goes the
  reconnect way of §9.5 (`/mmo/enter`, the reconnect badge, the lost-link modal when its tries run out). Once the next
  zone is launched its own socket watchdog takes over.
- **Waystone travel (teleport, #239).** A character attunes a zone's waystone by walking up to it
  (`zones.per[a].ways`, one bit per overworld zone) and may then jump to that zone from the zone map. The server
  decides (`zone/systems/zones.rs`, `Travel{zx, zz}`); the same refusals hold wherever the hero stands: an instance
  (`INSTANCE`: any zone that is not overworld, so dungeons, rifts and the like), an outlaw, the world's edge, not
  attuned, below the zone's level gate.
  - **At a waystone** (within `ATTUNE_RANGE`): free and at once. A jump to the zone the hero is in does nothing.
  - **Anywhere else in an overworld zone**: it costs the fare of §13.8. Refused while in combat (`IN_COMBAT`: hit, or
    a hit dealt, in the last 5 s) or short of gold (`NO_GOLD`, with the fare). Else a channel of `waystone.cast_s`
    (3 s) begins. Move input, being moved more than 0.25 units, combat or death cancels it, and so does another jump
    request (which then starts its own). Nothing is paid until the channel ends: the refusals are checked again, the
    gold leaves (ledger `waystone_fare`) and the jump is made. A jump inside the zone goes to the hero's own waystone
    in place, with no transfer.
  - The hero arrives beside the waystone, just outside `ATTUNE_RANGE` (the P12 entry point), so the next jump is free
    only after stepping up to the stone.
  - Client: `Journal` carries the attuned zones; the map lists them with the price on each button (`Teleport (N gold)`,
    free at a waystone). The press is the confirmation. The client computes the shown price and "at a waystone" with
    the server's formula and a slightly shorter range; the server's answer is what counts. The `Recall` event drives
    the start, cancel and arrival notices.

### 7.3 Same node

When B is on the same node the flow is identical (new session). An in-process move is a later optimisation.

### 7.4 Drain

SIGTERM on a node: `draining = true`; for each zone room the host sends `TransferOut { target: same zone_key,
any channel elsewhere }` to every avatar, a few per tick, then closes the room. Players see a channel change.
Arena matches drain as in server.md. Built (P12): `DRAIN_PER_TICK` avatars per tick get a channel transfer with entry `Saved` and
`skip_instance` set to the draining instance, so placement picks another channel.

---

## 8. Zone sim and the rules port

### 8.1 Crates and files

| New code | Holds | Ported from (reference `src/`) |
|---|---|---|
| `crates/sim/content` (`rb_sim_content`) | `ContentDb` types, postcard decode, id newtypes; `CONTENT_HASH` is `Content::hash`, read from the file header (built, P1) | `game/content/*.ts` (as data) |
| `crates/bins/content_gen` (`rb_bin_content_gen`) | reads `content/`, validates, writes `content/gen/content.bin`, `content/gen/text/<lang>.json` (a text bundle per language, §18.4) and `packages/contract/src/gen/content-ids.ts` (built, P1; format in `content/README.md`) | — |
| `rb_sim_world::rpg::stats` | `STAT_IDS` as `enum StatId`, `Totals` (`[f32; N]` add + more), `derive`, `xp_to_next`, `xp_factor`, `level_at` | `game/rules/stats.ts` |
| `rpg::damage` | `AttackerView`, `DefenderView`, `HitSpec`, `resolve_hit`, `armor_mitigation`, `circumstance` | `game/rules/damage.ts` |
| `rpg::items`, `rpg::loot`, `rpg::inventory` | `ItemInstance` (fixed size), `generate_item`, `roll_rarity`, `roll_drops`, equip/unequip/move/salvage rules | `game/rules/{items,loot,inventory}.ts` |
| `rpg::tree`, `rpg::build` | skill tree nodes, rank rules, `Build` (totals, derived, skill params, on-hit rules, triggers) | `game/rules/{tree,build}.ts` |
| `zone::world` | `ZoneWorld`, `ZoneConfig`, SoA state, `apply`, `tick`, read side | `game/game.ts`, `entities.ts`, `types.ts` |
| `zone::systems::{movement, ai, specials, skills, behaviors, combat, status, spawner, loot, hazards, stakes, discover, vendors, zones, quests, pvp, chat_local}` | the tick systems | `game/systems/*.ts` of the same names; `quests`, `pvp` are new |
| `zone::systems::{progression, crafting, market, mail, rift}` | xp, rested, points, respec, mastery, durability (§13.1–13.3, §13.5); craft, upgrade, sockets (§13.6); listing, holds, mailbox (§13.7); rift timer and progress (§14.3) | new; `crafting` extends the reference `vendors.ts` ops |
| `zone::terrain` | §5.3 | `world/*.js` |

Client-only reference code is **not** ported to the sim: `controls.ts`, `faces.ts`, `tutorial.ts` hints, `fx.ts`,
`view.ts`, the camera and every `gfx/`, `ui/` file (those belong to the client and HUD tasks). `tutorial.ts`'s
steps become a starter quest chain (§12.6).

Port rules:
- Numbers and formulas are kept exactly (parity tests port `rules/rules.test.ts` and add golden values computed by
  the reference); `Math.random`/`Rng` become `Pcg32` streams (`LOOT`, `AI`, `COMBAT`, `SPAWN`, `QUEST`), so the
  same seed gives the same fight.
- f64 → f32 for positions and timers; gold, xp and item values are integers (`u32`/`u64`), rounding where the
  reference calls `Math.round`.
- `Record<string, …>` → dense arrays indexed by content id; `Set`/`Map` → bitsets and fixed slot arrays;
  `statuses: StatusInstance[]` → `[StatusInstance; 8]` per actor (the reference rarely stacks more; a 9th replaces
  the shortest).
- Behaviour closures (`skills.ts` `timers.push({fn})`, `Behavior.fire`) become a fixed **pending action queue**
  per world (`[Pending; 2048]`: due tick, kind, caster, params) and a `match` over `BehaviorId`.

### 8.2 `ZoneWorld` state (SoA, capacities from §0)

| Array set | Per entry (main fields) |
|---|---|
| avatars (128) | session-free slot state; pos, vel, yaw, hp, resource, barrier, invuln, cast, dash, cooldowns `[u16; 24]`, statuses `[_; 8]`, target, `Build` (recomputed only on gear/tree/status change: `dirty`), the `AvatarRecord` (inventory, quests, journey, flags), pk state, party/guild/faction ids, interest-relevant flags |
| monsters (768) | def id, rank, affixes `[u8; 4]`, level, hp, armor, dr, pos, AI state (`AIState` of the reference), threat table `[(avatar, f32); 4]`, home, leash, personal-to (quest spawns, §12.4) |
| npcs (64) | def id, role (smith, alchemist, warden, stash, tinker, sage, quest giver, guard), site, dialogue id, escort state |
| drops (1024) | payload (gold / item / material / potion), owner avatar (0xFF = public), the avatar it fell for (its roll or its throw, public or not), the character that had it before (a thrown item, a red name's gear), age, life (gold, materials, tonics 2 min; an item by rarity: common 2, magic 5, rare 10, legendary, unique and mounts 20 min; `EXPIRING` in its last minute), the age it turns public (a red name's drop); at most 80 unkept drops per avatar they fell for, the least worth of its own evicted first; a full pool first gives up the public drops of players who left |
| missiles + areas (1024) | shots, blasts, zones, traps of `skills.ts`, monster shots; owner, team for PvP |
| world | tick, `unix_ms`, world hour, night factor, spawn timers per site cell, event state, item uid counter, rng streams |

`AvatarRecord` is fixed-size and `Copy`-free of heap (≈ 24 KiB: bag 33 + equip 10 + stash 150 items at ≈ 56 B,
materials `[u16; 64]`, skill ranks `[u8; 128]`, active quests `[QuestSlot; 25]`, done-quest bitset 4 096 bits,
repeat timers `[(u16, u32); 32]`, story flags 4 096 bits, discovered sites bitset 28 × 28, finds bitset, lands
bitset, attributes and mastery board, 2 loadouts, aspect codex bitset, mailbox `[MailSlot; 32]`, open market holds
`[Hold; 8]`, vendor buy-back `[ItemInstance; 12]`). 128 avatars ≈ 4 MiB per room, reserved at `new`.

### 8.3 Tick pipeline (fixed order, 20 Hz)

1. prologue: clear events, world clock from `unix_ms` (M15), night factor (`stakes.ts`)
2. `apply` latched inputs and actions (move, cast slot k at target/point, evade, potion, pick up, interact, inventory op,
   dialogue choice, PK mode, trade step); each one validated (§16.3)
3. `movement` (avatars from input + click-to-move path, collision grid; dashes; knockback)
4. `ai` (monster states idle/chase/attack/special/home, threat, leash, night aggro) and `specials` (leap, charge,
   cloud, shot, slam, guard, and the P26 volley, summon, burrow, frenzy, bulwark: telegraph event at windup start,
   hit at the end; a `flee` monster runs its own loop in `ai`, never attacks and is never begun as a special). A row's optional
   `near_special` is tried when its own special is out of range, on the same timer. A charge hits only the lane and a
   slam only the circle its telegraph drew, or the sector of it ahead of the monster (`arc`); a slam may stun (`stun`). A cloud with a `burst` hits
   everyone in its circle once as it lands. A `still`
   monster does not wander while it is idle
5. `skills` (cast progress, pending actions, behaviours) and `combat` (hits through `rpg::damage::resolve_hit`,
   PvP gate `pvp::can_damage`, on-hit rules, triggers, xp and kill credit)
6. `status` (ticks, expiry, DoT by the reference formula: potency × tick × (1 − resist) × vulnerability, no crit,
   dodge or block)
7. `loot` (rolls per eligible avatar, drops, pickups, despawn), `vendors` and `crafting` (buy, sell, repair, salvage,
   craft, imprint, reroll, upgrade, socket, gamble, tonics; only next to the NPC), `market` and `mail` (§13.7),
   `progression` (xp, level up, points, durability)
8. `spawner` (training spots §13.2, site-cell spawns around players, elites and elders, despawn far from everyone,
   NPCs of sites)
9. `hazards` (environment hazards), `discover` (caches, standing stones and boons, beacons, waystones, lands)
10. `quests` (event-driven objective progress, §12.5) and world events
11. `pvp` (mode timers, aggressor flags, PK decay, guards, safe areas)
12. `respawn`, `zones` (gates, doors → `TransferOut`), save scheduling
13. epilogue: tick += 1

### 8.4 Combat and AI in a shared world

- **Targets.** Reference monsters chase *the* player; here each monster keeps a 4-entry threat table: damage dealt
  × 1, healing near it × 0.5, proximity on aggro. Target = top threat in leash; ties by distance. Taunt skills add
  threat. Leash 24 units in the overworld (60 in dungeons) as in `ai.ts`; reset heals to full.
- **Kill credit and xp.** Every avatar with damage on the monster gets xp × `xp_factor(level, monster level)`; a party
  in 50 units shares (xp × (1 + 0.1 per extra member) / members). Kill events go to every credited avatar (quests).
- **Elites and bosses**: affixes and phase change at half health as in the reference; boss hp scales with players
  in the instance (dungeons, raids): `hp × (1 + 0.75 × (n − 1))`.
- **Hit stop** (`HOLD` in `combat.ts`) is a client effect; the server sends the hit event, it never pauses the sim.

### 8.5 Determinism and allocation

Same lints as the arena world (`crates/sim/clippy.toml`). `ZoneWorld::new` is the only call that allocates
(content is borrowed `&'static`). `tick`, `apply` and the quest engine are alloc-free (counting-allocator test in the
zone ticket). `state_hash` exists for tests and replays (not exchanged with clients).

### 8.6 Item uids

`uid = (uid_block << 40) | counter` (u64, stored as `bigint`). `uid_block` (24 bits) is taken once per room, when the
room is built (side runtime); 2⁴⁰ items per room. Vendor and quest items use the same counter. The API mints starter
items with blocks of its own, one per process.

**No block is given out twice, whatever happens to Redis.** Every block is reserved in Postgres before anything can use
it: one row, `item_uid_blocks.high_water`, raised by an `UPDATE` that commits on its own, never inside another
transaction. The highest saved uid would not do: a running room holds a block that no row shows yet.

- Game nodes have no database. The API reserves their blocks and leaves them in Redis, and a node takes one with
  `GETDEL`; it never makes one up.
- **Every room a ticket leads to has a block of its own**, `mmo:uidroom:<incarnation>:<instance>` (24 h). Before it
  mints a zone ticket (`/mmo/enter`, `/mmo/transfer`, `/mmo/arena/enter`) the API makes sure that key exists: it
  starts the key's life again with `GETEX`, which never brings back a block a node has taken, and reserves one only
  when there is none. So however many rooms are built between two tickets, each finds the block its own tickets left.
  A ticket into a running room leaves a block waiting, for the day the room is built again.
- **64 spare blocks** (`mmo:uidpool:<incarnation>:<slot>`, 24 h) are topped up with each ticket. A node takes one when
  the room's own is gone: a room built again within a ticket's life with no ticket since, or a build that failed after
  its take and was tried again. They also serve a node or an API of the version that had the pool alone. With neither
  the room fails to build (`Reject` internal) and the next ticket brings a block.
- A Redis that restarted may offer blocks it had already given out (its snapshot or append-only file can be behind).
  So the keys of blocks carry the server's `run_id`, read before and after a take: nothing from an earlier run is
  used. Data put back without a new `run_id` is not caught; [deploy.md](../deploy.md) says what to do.
- `mmo:uidblock` keeps a copy of the mark, which the API takes as a floor. It carries over the counter of earlier
  versions, and covers a Postgres restored from a backup ([deploy.md](../deploy.md)).

---

## 9. Zone netcode (`rb_sim_netcode::zone`)

Zone modes speak `ZONE_PROTO_VERSION` in `Hello.proto`; `NET_PROTO_VERSION` numbers the shared control layout (server.md
§4) and the directory's `proto`. The two are numbered
apart: every zone version has the high bit `ZONE_PROTO_BIT` (0x8000) and no `NET_PROTO_VERSION` may (a compile-time
assert), so a bump of either cannot reach the other. The fingerprint adds `CONTENT_HASH` and `ZONE_RULES_VERSION`.

### 9.1 New message tags

| Tag | Dir | Message | Notes |
|---|---|---|---|
| `ZoneWelcome` | S→C | instance id, zone key, channel, own entity id, world seed, server tick, unix time, own `OwnerState` full | replaces `Welcome` in zone modes |
| `ZoneDelta` | S→C | `StateDelta` header + `ZEntity` records (§9.2) | per tick, byte budget 800 |
| `EntityInfo` | S→C | for entities entering interest: def id, level, name (avatars), look, worn gear (avatars), guild tag, faction, PK colour, title | reliable, once per entity per interest entry, and again when an avatar's gear changes; batched |
| `ZoneEvents` | S→C | hits (target, amount, crit, element), telegraphs (kind, point, radius, dir, windup), casts, deaths, pickups, level ups, quest toasts | events of entities in interest only; ≤ 64 per tick per client |
| `OwnerState` | S→C | diff of private state: inventory slots, gold, xp, resource, cooldowns, bar, quest log, PK points, buffs | reliable, on change, ≤ 4 per second batched |
| `Dialogue` | S→C | npc, node id, allowed choices (bit mask) | text comes from the client content bundle |
| `Journal` | S→C | the quests turned in, and those an NPC or an area would hand out now (a bit per quest) | on change only |
| `Book` | S→C | the achievements and the collection book (§12.8) | on a new achievement or page, else at most every 5 s while it changes |
| `ActionResult` | S→C | action seq, ok or reason code | answers every `Action` |
| `Chat` | S→C | channel, from character id, from (name, guild tag), text | from the room (say, yell) or the social bus; channel `Offline` answers a whisper to a character not online (tag `0x0B`) |
| `ZoneTransfer` | S→C | token, target zone name, kind | §7 |
| `Action` | C→S | seq u16 + one of: Cast{slot, target, point}, Evade{dir, input tick}, Potion, PickUp{drop}, Interact{entity}, Inventory{op}, Vendor{op: buy, sell, buyback, repair, salvage, craft, imprint, reroll, upgrade, socket, unsocket, combine, gamble}, Market{List, Buy, Cancel}, MailTake{id}, AllocateStats{[u8; 4]}, Respec{kind}, Loadout{n}, MasteryNode{id}, SetWorldTier{t}, OpenRift{key}, Talk{npc}, Choose{node, choice}, QuestAbandon{id}, SetPkMode{mode}, Vendetta{target}, DuelInvite/Answer, Trade{step}, Respawn{at}, Emote | reliable, ≤ 20 per second (rate-limited) |
| `ChatSend` | C→S | channel, target character id (whisper), text ≤ 200 chars | ≤ 1 per second burst 5 (tag `0x0C`) |

`Input` (C→S) is unchanged in layout: `move_xy` = stick or click-to-move direction, `aim` = facing, buttons =
attack-move / stand-still. Click-to-move destination goes in an `Action::MoveTo{x, z}` (server pathing).

**As built (P10).** Tag values: control `Chat` `0x0B`, `ChatSend` `0x0C` (P14, `rb_sim_netcode::chat`),
`ZoneWelcome` `0x0D`, `Dialogue` `0x0E`, `ActionResult` `0x0F`, `ZoneTransfer` `0x10`, `Action` `0x11`; stream
`ZoneDelta` `0x43`, `EntityInfo` `0x44`, `ZoneEvents` `0x45`, `OwnerState` `0x46`. `Action` ops built so far: `Cast`,
`Evade`, `Potion`, `PickUp`, `Target`, `Stop`, `Inventory`, `Vendor`, `Trade` (P20 `TradeOp`, partner by wire id) and
`Progress` (P17 `ProgressOp`: tree, stats, bar, mastery, sage respecs, loadouts, meditation); `MoveTo`, `Interact`,
`Respawn` and `Emote` are on the wire and answer `Unsupported` until their systems land (P15: `Interact` on an NPC
wire id is a `Talk`; the avatar respawns on its own after the delay); the rest of the list comes
with its phase (variants are appended: postcard numbers them in order). The session drops `Action`s past 40 per
second (burst 40) and the room answers `RateLimited` past `ACTIONS_PER_TICK`. A `Trade` event goes only to its two
sides. The room publishes the zone frames first, then the say and yell lines, and sends no `Chat` before
`ZoneWelcome`. `OwnerState` cooldowns (bar slots, evade, tonic) are the tick they end on, and **0 while ready**: a
ready one sent as "this tick" changed every tick and resent the bar and the vitals every tick (92 B a client a tick,
found by the T2 load test).

**As built (P15).** `Action` gains, appended: `Talk{npc}` (wire id), `Choose{node, choice}`, `CloseDialogue`,
`UseObject{object, element}` (`ObjectKind` index; `element` a puzzle element or `0xFF`), `QuestAccept{quest}`,
`QuestAbandon{quest}`, `QuestTurnIn{quest, pick}` and `BoardTake{slot}`, all run by the quest step
(`ZoneCommandKind::Quest(QuestOp)`). `Dialogue` is `npc` (wire id or `0xFFFF`), `node` = `dialogue id << 8 | node
index` (`u32::MAX`: closed) and the allowed-choice mask; the room sends it whenever the avatar's `DialogueView.seq`
moved. `OwnerState` gains section `QUESTS` (bit 3): `n u8`, then per slot `slot u8 · quest u16 (0xFFFF free) · stage
u8 · state u8 (1 ready) · done u8 · counters 4 × u16`, only the slots that changed (every used slot on a full send);
`OWNER_STATE_MAX` 512. Quest steps reach the owner as `ZoneEvents` of kind `Quest` (29: `value` a `quest_code`,
`other` the quest or event id; zone-wide ones, `actor` none, go to everyone). `ZONE_WIRE_FINGERPRINT` …0002.

**As built (P27).** `Action` gains, appended, `Pvp(PvpAction)`: `Mode{mode}` (a `PkMode` index), `Duel{target}`,
`DuelAnswer{from, accept}` and `Vendetta{target}` (avatar wire ids), run by `ZoneCommandKind::Pvp(PvpOp)`; wasm
`zone_pvp(op, a)`. `ZEntity` flags `RED_NAME` (bit 5) and `AGGRESSOR` (bit 6) carry the name colour: neither white,
`AGGRESSOR` orange, `RED_NAME` red, both dark red. `ZoneEvents` kinds `PkMode` (37: `value` the mode, `flags` 0 set,
1 channel started, 2 channel cancelled; owner), `PvpRefused` (38: `flags` a `pvp::refused` code, owner), `PkKill`
(39: `value` points gained, `flags` a `kill_reason`; interest), `Duel` (40: `value` a `duel_code`; the pair) and
`Vendetta` (41: declared or done; the pair). `TransferRefused` gains `SENTENCE` (5, the jail door; `value` points)
and `OUTLAW` (6, a waystone; `value` points). `ZONE_WIRE_FINGERPRINT` …0003.

**As built (P30).** `OwnerState` gains section `PVP` (bit 4, `OwnerPvp`): PK mode, mode on its channel, PK points,
the tick each timer ends (channel, switch cooldown, return to Peace; 0 when idle) and the duel (opponent wire id,
phase, end tick). It is sent when it changes, so a client counts the timers down from the end ticks and its own clock.
`OWNER_STATE_MAX` 576, `ZONE_WIRE_FINGERPRINT` …0004. The wasm client now sends `ChatSend` (`zone_chat_send`) and
hands received `Chat` lines to the host (`zone_chat_ptr`/`zone_chat_len`); the engine forwards them as `zone-chat`
messages in every tier. The 35 owner words end with the PK words (`ZONE_OWNER.PK_*`).

**As built (P29).** `OwnerGear` (`0x47`, S→C, on change only) carries the bag and gear: `tag · tick u32 · sections u8`,
then items (`n`, per item `slot u8` and a 96-byte block, or one zero byte when the slot is empty), counts (`n`, `idx u8 ·
u32`) and progress (76 bytes: 8 attributes, stat points left, mastery level, one rank per mastery node). Slots: bag
0..33, worn 33..43, buy-back 43..55, vendor stock 64..80, the open trade table's own offer 80..88 and the partner's
88..96 (`GEAR_SLOTS` 96, at most 128; `Trade` `OFFER` carries offered gold in `a`/`b`; `ZONE_WIRE_FINGERPRINT` …002e). Invites also arrive as a marker chat frame (`guild_tag
\u{1}invite`, empty text); the client polls only every 30 s as a fallback. Party and guild invites can be declined.

**As built (P24).** `Action` gains, appended: `WorldTier{tier}` (the design's `SetWorldTier`), `UseKey{slot}` (a key
ring slot; 255 puts the key away) and `Summon{boss}` (a `bosses.json` row), run by `ZoneCommandKind::Endgame`.
`TransferRefused` gains `TIER_LOCKED` (7; `value` the tier asked for), `NO_STATUE` (8), `BAD_KEY` (9; `value` the
slot) and `NO_MATERIAL` (10; `value` the material id). `quest_code` gains `KEY` (23: a key dropped into the owner's
ring; `other` the dungeon theme, `value` the affix mask) and `BOSS_WARN` (24, zone-wide: `other` the boss row,
`value` the minutes left). `ZONE_WIRE_FINGERPRINT` …0007. Keys are not in `OwnerState` yet (P29).

**As built (P25).** `Action` gains, appended, `OpenRift{how}` (the design's `OpenRift{key}`: 0 with a rift key, 1
with the character's keystone). `TransferRefused` gains `NO_KEYSTONE` (11). `OwnerState` gains section `ENDGAME`
(bit 5, `OwnerEndgame`, 10 bytes): `world_tier u8 · tier_open u8 · keystone u8 · rift_level u8 (0xFF outside a rift) ·
rift_state u8 (0 none, 1 waiting, 2 running, 3 guardian, 4 cleared, 5 cleared late) · rift_percent u8 · rift_end u32`
(the tick the time limit ends, once cleared the tick the rift closes). `quest_code` gains `RIFT` (25, the avatar's
own: `other` 1 in time, `value` the keystone it holds now, then the clear time in seconds). `ZONE_WIRE_FINGERPRINT`
…0008.

**As built (the Tamer, [variety.md](../content/variety.md)).** `ZKind::Pet` (6) is a tamer companion: wire ids
2240..4032 (the pool slot: first one block of three per avatar slot, avatar · 3 + roster entry, then one block of
11 sketch soldiers per avatar slot, #189; a story companion takes its avatar's first roster id, §13.10;
`ZONE_WIRE_FINGERPRINT` …0019), `EntityInfo` `def` its `pets.json` row,
`level` the owner's level, `rank` its bond level, `value` the owner's wire id. The encoder always holds a client's own
companions (weight as a party member). `Action` gains, appended, `Pet{order}` (0 attack, 1 guard, 2 heel), run by
`ZoneCommandKind::Pet`. `OwnerState` gains section `PETS` (bit 6, 33 bytes): `order u8 (bits 2-6: §15.17) · slots u8 ·
formation u8 · 3 × (wire id u16
(0xFFFF while down) · pet u16 (0xFFFF empty) · hp u8 · bond u8 · ready tick u32)`. Event kinds 42..=46: `PetSummoned`,
`PetHurt` (`flags` `FROM_MONSTER` or `FROM_AVATAR` name the source), `PetFell`, `PetMend`, `PetOrder`; `other` (a
mend's `actor`) is the companion's wire id. `ZONE_WIRE_FINGERPRINT` …000a (after item variety took …0009).

**As built (content variety, [variety.md](../content/variety.md)).** An avatar's `EntityInfo` `rank` is its cloak (look
row + 1; 0 none) and `affix_mask` its face (bits 0..3) and hair style (bits 3..6); `look` keeps the tunic and hair in
its low bytes. The record layout is unchanged. `OwnerGear` holds 128 mastery ranks. `ZONE_WIRE_FINGERPRINT` …000b.

**As built (pursuit prediction).** `OwnerState` gains section `PURSUIT` (bit 7, 6 bytes): `target u16` (the monster's
wire id; 0xFFFF for no pursuit) · `stop f32` (the distance the walk stops at, `engage_range + radius - 0.2`). The
server sends it on change, set while the avatar walks to its clicked target (`movement::pursuit`). It is the last
bit of the section mask. `ZONE_PROTO_VERSION` 3, `ZONE_WIRE_FINGERPRINT` …000c.

**As built (quest UI).** `Journal` (`0x48`, S→C): `tag · done_len u8 · done_len × u64 · open_len u8 · open_len × u64`,
trailing empty words left off. `done` is the quests turned in (a repeatable until it resets), `open` those an NPC or an
area giver would hand out now; the room reads it when the quest log's version moved and once a second, and sends it
only when it differs. The progress block of `OwnerGear` also carries the bonus skill points, the skill tree ranks
(128, node order of `rb_sim_content::tree`) and 25 sheet numbers (`f32`: weapon, multipliers, defences, find bonuses,
life, resource, xp to the next level and the attributes with gear). The wasm client hands the quest slots to the host
in the owner words, the journal and the open `Dialogue` in `zone_journal_ptr` and `zone_dialogue_ptr`, and sends
`zone_choose`, `zone_close_dialogue`, `zone_use_object` and `zone_quest`. `ZONE_WIRE_FINGERPRINT` …000d.
An NPC's wire id is its slot, and its generation moves on when another NPC takes the slot (a quest spawn reusing a
freed one), so the client is sent a full record and a new `EntityInfo`.

**As built (story pieces).** `Journal` ends with the bounty rows: `offers u8 · offers × row · taken u8 · taken × row`,
a row `slot u8 · quest u16 · target u16 · need u16 · xp u32 · gold u32`. Offers are listed only while the avatar stands
at a board (the terrain site or the turn-in NPC); `taken` is what the board filled into the bounties held. The client
takes one with `ActionOp::BoardTake`. The progress block of `OwnerGear` ends with the two saved loadouts (`saved u8 ·
6 × skill u16 · items u8`) and meditation (`flags u8` 1 allowed, 2 sitting · `today_s u32` in 15 s steps · `cap_s u32`;
zero unless `MMO_AFK_XP`). An ally NPC is sent with its velocity and, while it strikes, the attack action.
`ZONE_WIRE_FINGERPRINT` …000e.

**As built (chat bubbles).** `ActionOp::Typing { on }` (`zone_typing` in the wasm client) asks the room to show or
clear the avatar's typing flag; event kind 47 `Typing` (`actor` the avatar, `value` 1 on, 0 off) goes to the interest
set. `ZONE_PROTO_VERSION` 4, `ZONE_WIRE_FINGERPRINT` …000f.

**As built (nemeses, §14.10).** The `ENDGAME` owner section grows to 31 bytes: after `rift_end`, three nemesis
entries `monster u16 (0xFFFF empty) · level u8 · first u8 · second u8 · wire id u16 (0xFFFF while away)`.
`quest_code` gains `NEMESIS` (27, the owner's: `other` 0 born, 1 stronger, 2 slain, 3 gone; `a` the entry; `b` the
monster row). `OWNER_STATE_MAX` 600; the wasm owner words end with two words per nemesis (`ZONE_OWNER.NEMESES`).
`ZONE_WIRE_FINGERPRINT` …0013 (after the weekly rift took …0012).

**As built (Commonplace Book).** The progress block of `OwnerGear` ends with the aspect codex: `GEAR_CODEX_WORDS` (8)
`u64` LE, bit `i` aspect `i` learned (`CraftProgress::codex`). The wasm client hands it on as 16 words (low, high
halves) after meditation. The smith's craft tab lists it, offers an imprint of each fitting aspect on a selected rare
or legendary, and a recipe with `uses_aspect` offers one craft per fitting aspect; fitting is the server's slot and
class check, read from the generated `ASPECT_FIT` and `RECIPE_ASPECT` tables. `ZONE_WIRE_FINGERPRINT` …0016 (after mounts took …0014 and …0015).

**As built (teleport, #239).** `Travel{zx, zz}` no longer needs a waystone in reach (§7.2). `Journal` ends with
`ways u64`, the attuned zones (bit `zones::zone_bit`). `ZoneEvents` kind `Recall` (48, owner: `flags` 0 cancelled,
1 channel started, 2 paid and jumping; `value` the fare). `TransferRefused` code 3 is now `INSTANCE` (was "no waystone
in reach") and gains `IN_COMBAT` (12) and `NO_GOLD` (13; `value` the fare). `ZONE_WIRE_FINGERPRINT` …0017.

**As built (tally, placed marks).** The end of section `PURSUIT` carries the tally, and event kind 50 `Placed` a mark on the
ground, with scope `Near`: §15.14.

**As built (door dwell).** `ZoneEvents` kind `DoorWait` (49, owner: `flags` 0 cancelled, 1 started; `value` the
milliseconds left before the avatar goes in, 0 when cancelled). No layout change; `ZONE_WIRE_FINGERPRINT` …001e.
An event's gate uses the same kind with `flags` 3 cancelled and 2 started (§7.1); `ZONE_WIRE_FINGERPRINT` …002a.

**As built (The Register, 2026-12-05).** `Journal` ends with `register_box u16 · register_flags u8 · register_mins_left u8`
(bit 0 of `register_flags` is present today; `register_mins_left` is 0 when present, else whole minutes left).
`ZoneEventKind::Quest` adds `quest_code::REGISTER` (31; `other` box index 0..27, `a` 0 first sheet / 1 repeat sheet).

### 9.2 `ZEntity` record

The server.md §4.6 record plus RPG fields, same op scheme (full / delta / remove):

| Field | Bits | Notes |
|---|---|---|
| id, op, gen, kind | 12, 2, 8, 8 | kinds: avatar, monster, npc, drop, missile, area |
| x, y (zone-local, origin = zone min) | 18 each | 1/64 unit over 4 096 units |
| vx, vy | 12 each | |
| yaw | 10 | |
| hp | 8 | fraction × 255 (exact numbers in `ZoneEvents` and `OwnerState`) |
| flags | 16 | dead, casting, invuln, elite, boss, red name, aggressor, safe, party, hostile-to-you … |
| action, action_t | 8, 8 | animation id (swing, cast, leap…) and phase |
| status bits | 16 | visible statuses (burn, chill, freeze, stun, poison, bleed, vulnerable, marked, …) |

`hostile-to-you` is per client (PvP rules differ per viewer), so like the lead field it makes each frame per-client,
which the encoder already is.

### 9.3 Replica and prediction (client)

- `ZReplica` (server.md §5.10.4, `zone/replica.rs`) keeps the last 16 frames and is drawn at the render tick of
  `RenderClock` (`zone/interp.rs`, as built 2026-12-01; it replaced a fixed 2 ticks behind the ping clock's server
  tick):
  - **Render tick from arrivals.** A snapshot of tick `T` arriving at local time `a` gives `a − T·dt`; `base` is its
    low edge (follows earlier arrivals at once, later ones by 1/64 of at most a tick per snapshot). `jitter` is an
    EWMA (gain 1/16, RFC 3550) of `|inter-arrival − ticks·dt|`, one deviation capped at 8 ticks. The target is
    `delay = clamp(1.25 + 3·jitter/dt, 1.25, 4)` ticks behind `(now − base)/dt`. The clock runs at `1 ± 0.1` of real
    time toward it (gain 0.1 per tick of error), never backwards; more than 6 ticks behind (a tab back from the
    background) it jumps forward. A hidden page's arrivals are not counted as jitter.
  - **Bounded extrapolation.** Past the newest frame an entity goes on along its last replicated velocity for at most
    200 ms, then holds. Not extrapolated: the dead, `HELD` or `DASHING`, a `DEATH`, `DASH` or `LEAP` action, faster
    than 40 units/s, standing still, new since the frame before, or a teleport.
  - **Teleport.** More than 4 units a tick between two frames (or a new generation or kind) is drawn at once at the
    newer frame, not slid.
  - **Blend back.** When frames come while the last sample was past its newest, each entity keeps the step between
    what was drawn and the new data at that render tick as an offset that decays (`1/(1 + elapsed/0.12 s)` a sample,
    about exponential at 120 ms); an offset over 4 units, or a new generation or kind, is dropped (drawn at once).
  - `ZoneStats` carries `interp_us` (delay drawn), `snap_jitter_us`, and the cumulative `extrapolated` / `held`
    sample counts; the debug overlay shows them. `cargo test -p rb_sim_netcode --test zone_jitter -- --nocapture`
    measures stalls and snaps under jitter (docs/performance.md, "Remote entities under jitter").
- **Own avatar prediction** (closes server.md §11 item 4 for zones): the client steps only its own avatar with
  `zone::systems::movement::step_avatar(&terrain, &mut AvatarMove, &InputFrame, dt)`, the same function the server
  runs, keeps a ring of 32 inputs and reconciles on each `ZoneDelta` (`ack_input_tick` + own record). The evade is
  predicted; casts show the animation at once and wait for the server's hit events.
- **Evade** (as built 2026-12-02, docs/decisions.md "The own hero does not stutter"): a press rolls on the first local
  tick the server would take it (`skills::evade_ready`: cooldown, dash, stun), within `EVADE_BUFFER` (0.25 s; the time
  stands still during a dash), or is dropped. Only then is the `Action` sent, stamped with that input tick. The room
  keeps it until the tick and runs a late one at once; the sim takes it up to `EVADE_GRACE` (0.15 s) before the
  cooldown ends, owed to the next one, and latches a refused one for `EVADE_BUFFER`. The replay places the server's
  roll by the `Evade` event; until that or the refusal is in, the roll is replayed as starting on the next tick.
- **Errors.** Up to 0.15 units or half a tick's walk (1.2 during a roll) the prediction goes on and closes a tenth of
  the error a reconcile; up to 6 units the state is taken and the drawn hero keeps an offset that decays at 8/s; more
  (a teleport) jumps.
- **Late inputs.** The room runs the newest input at or before the tick: one that comes late replaces the one it
  repeats, so a turn takes effect a tick late and never waits for the next input that is on time.
- **Pursuit walk** (move to attack, as built): with the stick idle and `OwnerState` `PURSUIT` set, the predictor walks
  toward the target with the server's `pursuit_input` and `step_pursuit`. The target's position is the replica's
  newest frame, moved on by its replicated velocity for the ticks the client is ahead (8 at most). A moving stick ends
  the walk on both sides. The pursuit walk is not slowed by a cast (the stick walk is). The reconcile of a delta waits
  for the next local step, so the same tick's `OwnerState` (sent after the delta) is in. Not predicted: the tick a
  pursuit starts (the server applies the click when it arrives) and the death of its target. Each costs one
  smoothed correction at most.
- **Casting while running** (`run_cast`, §15.14): `OwnerState` names the share and the last tick of the slow once, when the
  cast starts, and the replay walks exactly those ticks at it (`RunCast::slow_at`), so the end is on time on both sides. The start
  is learned a round trip late. What that can cost (10 ticks of the missing share, 0.5 units at most) is added to the error the
  prediction lives with, from the cast to 10 ticks after it, and closes a tenth a reconcile. The own hero also takes the
  server's facing then. `SLOWED` is only the 20 % of every other cast.
- The client never predicts damage, loot, inventory or quests.

### 9.4 Wasm and engine

`bins/wasm` exports `zone_*` (connect, push bytes, read replica into the snapshot slot, chunk generation) behind
feature `zone`. `@repo/engine` `NetClient` gains a zone mode. The render contract gains the zone kinds and the
per-entity fields renderers need (archetype, colours, action) with a `RENDER_CONTRACT_VERSION` bump (phase P10).

**As built (P10, contract v2).**

- Kinds `ZoneAvatar` 6, `ZoneMonster` 7, `ZoneNpc` 8, `ZoneDrop` 9, `ZoneMissile` 10, `ZoneArea` 11, `ZonePet` 12
  (a tamer companion, render contract 3).
  `FrameHeader.zone_offset` (was `reserved`) points at a `ZoneMeta` array, one entry per instance slot:
  `archetype` = def | level << 16 | rank << 24, `look`, `action` = action | (phase × 255) << 8 | status << 16,
  `state` = hp × 255 | flags << 16.
- The zone frame (`zone_slot_layout()`, `ZONE_INSTANCE_CAP` 4 032) uses the wire id as the instance slot. The static
  ranges are the wire id blocks: avatars 0..128, monsters 128..896, NPCs 896..960, drops 960..1984, hazards 1984..2240,
  companions 2240..4032 (pets, sketch soldiers and story companions, §13.10).
  `ZoneMissile` and `ZoneArea` both cover the hazard block, and the renderer draws an instance only when its
  `Meta.kind` is the range's kind.
- Pose: x = zone x, y = −zone z, z = terrain height, rot = −yaw − π/2. The statics carry no walls (the terrain comes
  from `ZoneChunks`).
- `ZoneSim` (wasm) exports `zone_*`: hello, messages, advance, outbox, stats, events (8 words each: kind | flags << 8,
  actor | other << 16, x, z as f32, a, b, value, tick), owner words (16 vitals, then skill and ready for the 6 bar
  slots), `zone_info(id)` (8 words and 6 name words), and one call per action. It also implements the `Sim` surface
  `SimRunner` uses, so the worker draws a zone through the same tiers. `FIRE` held means stand still.
- `NetClient` talks to the `zonePort` (the arena shooter's `arenaPort` and `NetSim` are gone). `SimRunner` always
  builds a `ZoneSim`, with `content.CONTENT_HASH`, and `NetInfo.zone` carries the zone stats.

### 9.5 Reconnect (as built)

The network drops and comes back: a short dip, a wifi switch, a long outage, a sleeping tab, a tab left in the
background for hours. The hero is back in the same zone on a new socket and sees everyone again by itself, with no
trip to the title; when it cannot come back the page says so and the player picks.

**Detect (`NetClient`).** The browser does not always notice a dead link (a half-open TCP after a network change, a
stalled wifi), so the client watches it: an open socket that brings nothing for `SILENT_MS` (6 s) is closed with
`wsClose` 4000 (`WS_CLOSE_SILENT`); the server sends a `ZoneDelta` every tick and a `Pong` four times a second, so
silence means the link is gone. A socket still connecting after `CONNECT_MS` (8 s) is closed with 4001
(`WS_CLOSE_CONNECT_TIMEOUT`). A gap of over a second between two ticks is the page asleep (a hidden or frozen tab),
not the link: the connect clock starts again from the wake, and the silence clock is left `WAKE_GRACE_MS` (2 s) to
run, so a link that died while the tab slept is found 2 s after the wake, not 6. A close the page asks for keeps its
code in `wsClose` but closes the socket with 1000 (a page may not send 1003 or 1009).

**Hidden tab (keepalive).** A hidden tab's tick loop is paused (no tick, no drawing, no sound), but its socket keeps
its place in the zone, so the tab shown again goes on at once, with no reconnect. The server's idle timeout
(`limits.rs`, 10 s without a message) would otherwise drop it. The server keeps sending (a `ZoneDelta` every tick), and
while the page is hidden `NetClient` runs `zone_keepalive` from those messages, at most once a second
(`KEEPALIVE_MS`): not from a timer, as a hidden page's timers are throttled (on the main thread, tier D, to once a
minute after five minutes) and its socket events are not. `ZoneClient::keepalive` steps in place of `advance`: it moves
the input clock on by the due ticks (and the lead's snaps) and sends a `Ping` and one `Input` for the newest tick, the
last aim with no move and no button. The room repeats the last input it got, so without it a hero hidden while walking
would walk on; with it the hero stands. The lead and the clock stay valid, so the first `advance` after the tab is
shown runs on as if it had never slept. The keepalive runs no prediction (it starts again from the next delta), keeps
no events (nobody draws them; a level up still reaches the replica) and draws nothing. The hero stays in the world,
AFK, as in a shown tab nobody plays: it can be attacked, and it is saved on the room's 30 s schedule.

A tab hidden longer than `HIDDEN_HOLD_MS` (15 minutes) lets go: the page closes the socket with `wsClose` 4002
(`WS_CLOSE_AWAY`), the server saves the hero and frees the slot, and the tab shown again reconnects as below. A link
that dies while the tab is hidden is found when it is shown (`WAKE_GRACE_MS`).

**Decide (`mmo-zone.ts`).** `wsClose` set with no `ZoneTransfer` is a loss, reported once (`onLost`). It is final
when `ZoneStats.close` says the server meant it: 1 (protocol), 100 and 101 (`ProtoMismatch`,
`FingerprintMismatch`: a client too old), 201 (`Replaced`: the hero went in from another tab), 203 (`Protocol`) and
208 (`Banned`). A final loss goes back to the hero list with `mmo.zone.disconnected`. Every other close is the
network and is reconnected.

**Reconnect (`zone-reconnect.ts`).** Each try asks `/mmo/enter` for a fresh ticket: the old one is spent and lives
30 s, and enter kicks the old session if the server still holds it (it saves; §7.2). The tries wait 0.5, 1, 2, 4 and
then 5 s, 24 in all (about two minutes); the `online` event and the tab becoming visible try at once. A hidden tab
does not try: its next try waits for the tab to be shown, so a night in the background spends none of them. While it
tries a small badge at the top (`mmo.lost.trying`, then `mmo.zone.reconnecting`, try n of 24) says so; it takes no
input. An enter that fails offline, busy or with a save in flight is tried again. A ticket handed to the zone whose
socket neither runs nor is lost within `JOIN_MS` (20 s) counts as lost (a report that went missing must not strand
the episode), and `NetClient.reconnect` sends a forced report at once, so the page's gate on the old socket's last
reports (`fresh`) opens in order, before the new socket's close can be taken for the old one's. A ticket for the same instance and server goes to
`MmoZoneHandle.reconnect`, which keeps the engine and the renderer: it forgets what the page knew of each slot
(`slotGen`, `infoReqGen`: names, defs, looks and info are asked for again), the own id and the target, and calls
`Engine.netReconnect`. A ticket for another instance starts the zone afresh, as a transfer does. The zone running
again (`onBack`) ends the episode; a new socket that is lost too schedules the next try.

**Give up (`reconnect-ui.tsx`).** The tries run out (24), or the outage is older than `RECONNECT_LIMIT_MS` (120 s, wall
time: the machine may have slept) and three tries since have failed: a modal in the HUD's pencil style
(`mmo.lost.title`, `mmo.lost.body`) covers the stale world and takes every key, so nothing reaches the zone's
controls or the chat. **Reconnect** starts a fresh round at once (the badge again); **Reload** reloads the page. The
network coming back does not close it: the player picks. An enter refused with 401 (the session ended meanwhile) signs
out and opens the sign-in card with `mmo.lost.signedOut`; 403 or 404 (barred, no such hero) opens the hero list with
`mmo.lost.heroGone`; both add the server's reason.

**Rebuild.** The new `Hello` is a fresh join (`resume_tick` stays `None`): the ticket's newer epoch makes the room
drop the stale avatar and join a new one, or the same epoch takes the slot back (§6.2); both call
`SlotNet::restart`, which resets the slot's `ZoneClientSync`, so the first deltas carry every entity in interest in
full (nearest and most important first, within the byte budget). The client's non-resync welcome resets the
replica, the prediction, the owner state and the events, so nothing of the old world is kept, and the frames after
it draw what the server sends. Until the new socket opens `NetInfo.state` reads `AwaitWelcome`, so the page does not
take the old `Running` for a way back. The test is `a_reconnect_rebuilds_the_whole_world_from_a_fresh_join`
(`crates/sim/netcode/tests/zone_codec.rs`); `pnpm e2e reconnect` drives nine cases through the debug kit's
`__debug.net`, `__debug.hide` and Chrome's page freeze: the five network faults, a hidden tab whose game server
refuses the new socket, a tab hidden three minutes while walking (back at once, no reconnect, the hero where it was),
a tab hidden past its hold (`__debug.net('hold', ms)`), and the tries running out (`__debug.reconnectTries(3)`) to the
modal and its Reconnect. After each the hero sees the other hero, the monsters and every NPC it saw before.

---

## 10. Interest management

- Grid: `rb_sim_netcode::interest::Grid` over the zone (1024², 8-unit cells, 128 × 128). Rebuilt once per tick from the
  quantized frame (`max_items` 4 096).
- Candidates per client: grid query, radius 8 cells around its avatar; plus, regardless of distance: its own
  entity, its party members (sent at most every 10th tick when far, for the party frames and map), its current target,
  monsters with it in their threat table, the drops that fell for it.
- Visibility filter before priority: personal drops (M9: not the items of a monster or a thrown one) and personal quest spawns are only for their owner (or party,
  §12.4); invisible GM avatars never. As built (P15): `ZoneFrame::visible_to(id, slot, party)` reads the entity's
  owner and owner party (monsters `personal_to` / `party_to`, NPCs `owner` / `party`).
- Priority weight by kind: own ∞ (first), target 8, threat-on-me 6, party 6, missiles/areas 5 (only within 40
  units: they are short-lived), avatars 3, monsters 2, the drops that fell for the client's hero 2 (flag `PERSONAL`), NPCs 1, other drops 0.5. Accumulator and `select_top` as today.
- Hysteresis 20 ticks (1 s) before an out-of-range entity is removed. `EntityInfo` is resent when an entity re-enters.
- Events ride the same interest: an event is sent to a client only when its subject or object is in that client's
  sent set (or is the client).
- Budget per room (100 clients): grid rebuild ≤ 0.3 ms, encode ≤ 5 ms (B3 numbers), so a zone room is ≤ 10 ms per
  50 ms tick with the sim.

---

## 11. Chat, party, guild, faction

### 11.1 Chat channels

| Channel | Scope | Path |
|---|---|---|
| Say | 30 units | room only (`chat_local`), with the avatar position |
| Yell | zone instance | room only |
| Zone | every channel of the zone key | social bus `mmo:chat:zone:<zone_key>` |
| Party, Raid | party | social bus `mmo:party:<id>` |
| Guild | guild | `mmo:guild:<id>` |
| Faction | faction | `mmo:faction:<id>` (rate limit 1 per 10 s) |
| Whisper | one character | `mmo:whisper:<character_id>` (the target's node delivers, or an "offline" answer) |
| System, World | everyone | `mmo:world` (API/GM announcements, world events; the ink flood's announcement comes from each zone room instead, §14.11) |

- The node side runtime handles `ChatSend`: length ≤ 200, NFC normalise, strip control chars, check mute
  (`mmo:mute:<user_id>` cache key written by `rb_mod_social`), rate limit (a token bucket in the session reader, 1 per
  second burst 5; one online character per account makes it per user), then either inject into the room (say, yell:
  `SocialCtl::Chat`, fanned out in `ZoneRoom::publish`) or publish. Every accepted message also goes to a `chat.log`
  batch job (every 2 s) for reports.
- Bus chat payloads are `ChatBusDto` JSON (`rb_game_ticket::mmo`: channel name, from character, name, guild tag,
  text, whisper target); `PartyChanged` and `GuildChanged` share the party and guild channels with chat. A node
  learns of a party or guild its character just joined from the same message on that character's whisper channel
  (`rb_mod_social` publishes `PartyChanged` to every member's whisper channel, `GuildChanged` to the joiner's).
- **Kicks** (`mmo:kick:<character_id>`, raw `replaced` from `/enter` or a `KickNotice` from a ban): the node sends
  `SocialCtl::Kick` for every lease of the character it holds; the room sends `Kick{Replaced|Banned}`, saves the avatar
  (`Leave`, after any pending trade pair) and takes it out at the next step. Presence names a node only once its kick
  channel is subscribed, and is cleared only after the `Leave` handoff is written, so `/enter`'s kick wait (§4.3) ends
  with the handoff in place.
- Delivery to sessions bypasses the shard: the host keeps a clone of each session's social sender
  (`mpsc::channel::<Bytes>(32)`, a second queue the writer task selects on). A full queue drops chat (counted).
- Client-side profanity masking is a setting; moderation works on reports (`POST /v1/mmo/reports`).
- **Shared location (as built, issue 305).** `ChatSend.loc` (`ChatLoc { x, z }`, whole metres) shares the sender's
  position on any channel a client sends on; the text may then be empty and is at most `CHAT_TEXT_BYTES −
  CHAT_SHARE_BYTES` (48). The node (`rb_game_host` `share.rs`) never takes a zone from the client: it parses the
  sender's own session zone key, clamps the point into that overworld cell (`ZoneTerrain::zone_bounds`) and puts the
  token `\u{2}loc:<zx>:<zz>:<x>:<z>:<instance>\u{3}` before the words. A dungeon, raid, rift, lair or event instance
  names the cell of its town with `instance` 1 (the point is the door the sender's client last stood at in that cell,
  else the cell's middle); the jail and the arena share nothing (dropped). One share per 10 s per character
  (`SHARE_EVERY_MS`, dropped past it, on top of the chat rate). It is a one-time snapshot, PK zones included: nothing
  follows the hero. The token rides in `Chat.text`, the bus, the history and `chat.log` unchanged; no player can type
  it (control characters are stripped from what a client sends).
- **History (as built, issue 114).** The node keeps every accepted Zone, Party/Raid and Guild line, and each login line,
  in a capped Redis list `mmo:chat:hist:<scope>` (`world`, `zone:<zone_key>`, `party:<id>`, `guild:<id>`): the newest
  50 per scope, oldest first, each a `ChatHistoryDto` (the bus line, the sender's account, the time in Unix ms). A
  scope nobody spoke in for 7 days expires. The write is one Lua script (`RPUSH`, `LTRIM`, `PEXPIRE`) run on the side
  runtime after the publish, never in the room loop. Say, Yell and Faction lines are not kept, and Whisper lines never
  are. The lists outlive a node restart and are shared by every node; a Redis restart without persistence loses them.
  The client reads them once when its zone session binds, and again only when the zone key changes, with
  `GET /v1/mmo/characters/{id}/chat-history?zoneKey=…` (owner only; World, the zone, the character's party and guild).
  The API leaves out the lines of a sender whose mute or ban is in force (`social_sanctions`), and the client leaves out
  the names it mutes. The client merges the lines by time with those already shown (the same channel, speaker and text
  within 60 s count as one line) and shows `HH:MM` before every line.
- **Login line (as built, issue 114).** `/v1/mmo/enter` sets `CharacterDto::announce_login` when the character was
  not already online (presence `mmo:online:acct:<user>` names another character or none). A reconnect, a second tab, a
  zone transfer (`/v1/mmo/transfer`) and a dungeon door do not set it. The node that admits the hero publishes, once
  at `Entered`, a World line with the hero as the speaker, the tag `\u{1}online` and the level as the text; the client
  words it "<name> (level N) has come online" (`social.chat.online`). `MMO_LOGIN_ANNOUNCE=false` on the API turns it off.
- **Server news (as built).** Notable realm events publish one World line on `mmo:world` (and into World chat history)
  with `NEWS_TAG` (`\u{1}news`, `rb_game_ticket::mmo`) and a short machine payload of content keys and numbers (never
  prose):
  - **Boss (`boss|<monster_key>|<helpers>`):** a world boss or lair boss died. Names the real player with the highest
    credit and how many other real players helped.
  - **Rare find (`rare|<rarity>|<unique_key>|<base_key>|<aspect_key>`):** a real player picked up a legendary or unique
    item for the first time it existed in a player's hands (from a monster, boss or chest drop, `!d.held && d.from == 0`;
    not from trade, market, mail, craft, thrown-out or PK drops).
  - **Duel streak (`duel|<streak>`):** a real player won 5, 10, 15, ... duels in a row against real players; any loss
    against a real player resets the loser's streak. Wanderers and Scrapers never count and never appear.
  The sim records events without allocation into a fixed `NewsBuf`; the room forwards them as `ZoneEffect::News`
  (dropped if the effect queue is half full). Off the room loop, `rb_game_host::news::NewsGate` tracks duel streaks in
  node memory (surviving zone changes on the same node, resetting on node restart or moving to another node), enforces
  one line per player per kind every 5 minutes, and caps the node at 6 news lines per minute. The client renders one
  World line (with rarity colour on rare-find item names) and a short non-blocking toast for boss kills and rare finds
  (toggleable via the `newsToasts` setting; unknown payloads are ignored).
- **Typing and say bubbles (as built).** While the player types a say line (not a `/` command), the client sends
  `Typing{on}` at most once per 3 s; it clears it on send, on blur, on leaving the Say tab (or All with Say picked) and
  when the field empties.
  The room (`systems/typing.rs`) latches the last ask per tick, ignores a new start within 0.5 s of the last one, ends
  a flag after 8 s without a refresh, repeats an "on" every 3 s for avatars that walk into view, and clears the flag
  when the avatar dies or leaves (a sent line clears it through the client's "off"). Over the head (`features/mmo/chat-bubbles.ts`): three moving dots
  while typing, then the said line for 5 s, cut to 64 characters at a word. Only say lines show; party, guild, whisper,
  world and system lines never do, and a muted player's lines and typing are not shown.

### 11.2 Parties

- REST (`rb_mod_social`): `POST /v1/mmo/parties` (create), `POST …/{id}/invites { characterName }`,
  `POST …/invites/{id}/accept`, `POST …/{id}/leave`, `POST …/{id}/kick`, `PATCH …/{id} { leader, lootRule }`. Each
  change bumps `parties.version` and publishes `PartyChanged { id, version, members, leader }` on `mmo:party:<id>`.
  Invites reach the target through its whisper channel.
- The node subscribes to `mmo:party:<id>` for every party with a member in one of its rooms and forwards
  `SocialCtl::Party` to the room (older versions ignored). The sim uses the party for shared xp and kill credit,
  personal-spawn visibility, interest, PvP (§15) and placement.
- Sizes: party 5, raid 20 (up to 4 parties under one raid id).

**As built (P30).** `GET /v1/mmo/characters/{id}/social` (owner only) returns what the HUD shows: the party with
member names, levels, online state and slots; the guild; pending party and guild invites with who sent them; and the
count of mail with something left to claim. `GET /v1/mmo/social/lookup/{name}` returns a character's id for a whisper.
The client reads the first after its own actions and every 30 s. An invite also reaches the target's node on its
whisper channel (`PartyInviteNotice`, `GuildInviteNotice`); the node sends the client a marker chat frame (guild tag
`"\u0001invite"`, `SocialEvent::Invite`) and the client reads the overview at once. "Decline" removes the invite;
"Not now" hides the notice on that client and the invite expires. Party
health bars come from the entities in sight (matched by name), so a member out of view has no bar.
Each party member also carries its `class` and `zoneKey` (the zone of its last save), for the HUD party frame
(client.md §11.1). While in a party the client reads the overview every 10 s, and at once (at most every 5 s) when a
player in sight carries the party flag against the member list it knows.

### 11.3 Guilds

REST like parties (create with a gold cost charged through the character's save path: the API asks the node to
charge with a `SocialCtl::Charge` and the node's ack, or create only from a guild NPC in-game via `Action`; pick the
in-game path, which keeps gold changes in the sim). Ranks: leader, officer, member, recruit. Guild tag shows on
`EntityInfo`. A guild may join a faction (§11.4); then all members must be of that faction.

### 11.4 Academy houses (the factions)

The world's factions are the **houses of the magic academy** in Hearthmere. "Faction" in this spec, in code and
in the `faction` columns always means a house.

- **Count and names**: **3 houses**, the studios Sepia, Graphite and Chalk of story A (§20.2), each with a colour, crest, common
  room (a safe area in the academy with the house's vendor and quest board) and a stat flavour for its house
  boons (cosmetic and small: no house is a required pick for a class).
- **Sorting**: at level 10 the main story's chapter 1 ends with the sorting quest (`kind: faction`). The player
  picks a house (the dialogue can recommend one from their answers). Changing house: once per season, at a gold
  cost and a reset of house reputation.
- **House reputation** (`faction_rep`, tiers neutral → honoured → exalted) from house dailies and weeklies, world
  events and wars; tiers unlock house vendor stock (recipes, cosmetics, a few aspects) and titles. Built: house
  recipes at 100, 300 and 600, and `vendors.json` `studio_stock` (300 pins a smith's or alchemist's last stock row
  to rare, 600 to legendary); a holding house's members get `houses.json` perks in its territory (Sepia repairs for
  less, Graphite's first stock row is a legendary ghost-shop piece).
- **House cup**: every quest, event score, rift clear and lawful war kill also gives **house points**; the season's
  house cup ladder (§14.6) is the sum per house; the winning house gets a season-long cosmetic and a small xp buff.
- Drives house chat, the Faction PK mode (§15.1), territory wars (§15.7), house quest chains and dailies.
- **Owner**: `character_houses` (`rb_mod_social`); `characters.faction` is its copy, written by sorting and changing
  house, never by a zone save. The lease takes the house from the owner and restores a copy that differs. A running
  zone is not told of a house joined: it applies at the next zone change or sign-in, and the house panel says so. A
  save's reputation counts only for the house its session loaded.
- Guilds: a guild may declare a house; then every member must be of that house (§11.3).

### 11.5 Sanctions

`social_sanctions` rows: mute (cache key `mmo:mute:<user_id>` with TTL = remaining time) and ban (revokes sessions
through the auth port, publishes `mmo:kick:<character_id>`). Admin routes in `rb_mod_admin` style.

### 11.6 Online list and Follow (issue 115)

The Social panel and a button beside the chat tabs open **Online players** ("Người chơi trực tuyến"): the heroes online
in the caller's realm, with the ones in the caller's zone first.

- **Roster.** Every game server keeps, per loaded hero, the last position the room reported (`ZoneEffect::Seen`, one
  slot per tick round-robin, each hero about every 40 ticks, capped at half the effect buffer) and its level. On each
  heartbeat (2 s) the host writes a `RosterDto` (`rb_game_ticket::mmo`) to the cache key `mmo:roster:<server_id>`
  with a 6 s TTL: character id, user id, name, class, level, realm, zone key, instance, position and the party and
  guild marks from the social hub. A stopped server's roster expires on its own.
- **Endpoint.** `GET /v1/mmo/characters/{id}/online` (member auth) reads the rosters of the configured game servers in
  one `get_many`. The caller's character must be in a roster with the caller's user id, else 404. The reply has the
  same realm only, without the caller, one row per character, sorted same instance, then same zone, then by name,
  at most 200 rows. **`x`/`z` are given only for a hero in the caller's zone instance**, who is visible there anyway.
- **Client.** `features/mmo/online.ts` polls every 3 s while the panel is open, a follow runs or a follow waits for a
  gate transfer, and never otherwise. Rows show name, level, class, zone and party/guild marks, with Go to, Whisper
  and Invite to party. On a desktop each row is one line (the details cut short with an ellipsis, never wrapped, the
  buttons side by side) and the panel widens to fit it inside the window; narrower, the buttons move under the name
  together. `pnpm e2e online-panel` checks it at 1280 × 720, 1150 × 500, 844 × 390 and 667 × 375.
- **Go to** ("Đi tới") is the auto-walk of client spec §9.6 in a follow mode: same path, guide line and stop rules.
  It walks to the hero, retargets as they move and then follows 2.5 m behind. A hero in another zone that a road
  gate leads toward gets a gate leg; after the transfer the follow resumes for 30 s once the list places the hero in
  the new zone. A zone no gate leads to disables the button and names the zone.
- **Follow** ("Theo sau") in the player menu starts the same follow on a hero in view.
- Both sit behind the client switches `ONLINE_LIST` and `FOLLOW` (`online.ts`). Nothing is stored; the server only
  moves the hero by the same commands held keys send.

### 11.7 Wanderers (issue 116)

A few computer-played characters keep a quiet world from feeling empty. They are played by a separate service,
`rb_bin_wanderers` (the compose service `wanderers`, the game image with another entrypoint), which plays as the
load bot does: the REST API and a zone socket, the same messages as the web client. The server and the client have
no wanderer code path beyond the rules below.

- **Accounts.** One account per slot (0 to `WANDERERS_MAX` − 1), the reserved username `wanderer.<slot>`
  (`check_username` refuses a dot, so no player can take or sign in with it), made on first use by
  `POST /v1/internal/wanderers/session` with no password. A slot's characters carry `characters.wanderer`, set by
  `POST /v1/internal/wanderers/characters/{id}/setup` (with the slot's own session) before each entry. The flag never leaves the server: no DTO the web
  client reads has it. The internal routes take `X-Wanderers-Key` (`WANDERERS_KEY`, at least 32 characters); an empty
  key, or a wrong one, answers 404.
- **Demand.** Every `WANDERERS_POLL_S` the director reads `GET /v1/internal/wanderers/demand`: realm, level, zone
  and place of each real character online now that saved in the last 2 minutes (no id or name). Each overworld
  zone with a player wants `WANDERERS_PER_ZONE_MIN` (4) to `WANDERERS_PER_ZONE` (8) wanderers (a per-zone hash that
  changes hourly), at most `WANDERERS_MAX` (48) in all, the first about 20 s after the player, the next ones about
  15 s apart while the zone is below its minimum, and later ones about a minute apart. A zone whose
  players left keeps its wanderers 90 s (a reload or a zone change finds them), then they log off. Nobody real
  online: nobody plays.
- **A session.** Setup places the wanderer 12 to 60 m from a real player of that zone at a level near theirs (−3
  to +2 per slot). The director gives the zone the free slot whose known character is closest to that level; a
  character's level never goes down and rises by at most 1 per session and 1 per 2 hours (kept in memory), and
  one more than 5 above or 4 below the wanted level is retired (account reset, a new character with a new name at
  the wanted level; a retired name rests 24 hours). Setup adds plain bound
  gear of that level for the slots a player would have filled by then. Then it enters through `/mmo/enter`, so it
  gets the World login line (§11.1) and a row in the online list (§11.6). It walks to a hunting ground of the zone
  (a content `spots` row, by day) whose monster levels are closest to its own (wanderers of a zone spread over the
  grounds: the fewest taken first, and not the one under the player they were sent to), along the auto-walk's A* route
  (`client.md` §9.6, by stick input like a player; one shared finder for the service), and hunts monsters up to 3
  levels above its own that it meets on the way and there, loots its own drops, drinks a potion when low, rests when hurt or every few minutes, visits a
  nearby NPC now and then (and takes and turns in quests there, or a board bounty), wanders between spots within
  140 m of that ground, and logs off after `WANDERERS_SESSION_MIN` (0.5 to 1.5 times). A slot rests
  about a seventh of a session between two; its next session is wherever a player is then, so the same faces turn
  up in other zones. A road gate its walk crosses takes it through like a player (`/mmo/transfer`).
- **Chat.** Lines come only from `content/wanderers/<lang>.json` (casual Vietnamese without diacritics, a shorter
  English pool), compiled to `content/gen/wanderers.json`. Each zone has one shared turn: at most one unprompted
  line per `WANDERERS_CHAT_EVERY_S` on average (Say, or World 30 %), plus a greeting for a newcomer close by (25 %)
  and a bye at logoff. A whisper, or a Say line that names it, gets a short reply 3 to 10 s later 70 % of the time,
  at most one answer per 45 s and never to the same player twice in a row.
- **Out of the economy and the rankings.** The sim refuses a wanderer the market and stash clerk, opening a trade,
  asking for a duel, and vendettas either way (`pvp::wanderer`); a trade request gets a line 40 % of the time and no table. It
  never answers a party invite. Ladders, season standings and the house cup leave `wanderer` characters out.
- **Open PK** (the owner, 2026-12-05). A player in **Free-kill** may hurt a wanderer as a player in Peace: both at level
  20, the area's policy, respawn protection and the party count. No other mode, vendetta, war or arena reaches one. The
  attacker pays as for a player in Peace (aggressor flag, +2 points, name colour, `PkKill`); the kill pays nothing: no
  `pk_kills` row, no quest event, no loot (its gold satchel is its own, as after any death). A wanderer never starts a
  fight and two never hurt each other. It hits back at the player who hurt it last for 10 s after the blow
  (`pvp::STRIKE_BACK_S`), under the same checks; the service lets go when that player is down, in a safe area, out of
  sight or 25 m away (`rivals`). What it makes a red name drop is public at once. It stands up as any hero does and goes
  on.
- **Duels** (the owner, 2026-12-05). A wanderer never asks, and takes about half of the duels it is asked to, at any
  level and place where players may duel (§15). The service rolls once per invite (`rivals`) and answers 2 to 6 s later;
  the same player gets the same answer for 10 min. It ends a fight with a monster first (25 s at most; one it only walks to it leaves) and walks up
  to the one who asked. It turns a duel down under 60 % life or while a player fights it, does not answer while it logs
  off, and lets a quarter of those it would not take run out. It stands through the countdown and fights with bar slots
  0 and 1, with no tonic. Every rule of a duel holds (the ring, 1 hp, a partner who leaves), and a duel pays nobody, as
  between players. A Scraper turns every duel down.
- **Reset.** When a slot's oldest character is older than `WANDERERS_RESET_S` (3 days), the next session first calls
  `POST /v1/internal/wanderers/reset`, which purges every character of that account and all they own (refused while
  one is online), and makes a new one with a new name from `content/wanderers/names.json`.
- **Switch.** `WANDERERS_ENABLED=false` (or no key) and the service idles; stopping it logs every wanderer off.
  Defaults and compose settings: `docs/deploy.md`.

### 11.8 Friends

A friends list per character (the same unit as party and guild membership: a name, a realm, a level and an online
state are per character). Two tables (`20261130100000_social_friends.sql`): `friend_requests` (one row per waiting
request, unique per ordered pair, never to oneself) and `friends` (two rows per friendship, one per side, so each list
is one index read).

- **Rules.** Both characters in the same realm (M16). At most 100 friends a character, 20 requests it sent and 50
  waiting on it; the check counts both sides (`FRIEND_LIMIT`, `FRIEND_REQUESTS_FULL`). No second request either way
  while one waits (`FRIEND_REQUEST_PENDING`), none to a friend (`ALREADY_FRIENDS`) or to oneself (422). A request to
  someone who had already asked us accepts theirs. Changes to two lists take a transaction advisory lock on each id
  (`friends:<id>`, in id order), so two requests at once cannot pass a cap. There is no block list yet (moderation has
  mutes and bans only); a refused player can only decline. Sending is limited to 20 per character per 10 minutes
  (`rl:social.friendRequest:char:<id>`, the shared limiter, fails open; 429 `RATE_LIMITED`).
- **REST** (`rb_mod_social`, owner only: a caller acts only for a character of its own account):
  - `GET /v1/mmo/characters/{id}/friends` (`characterFriends`): friends with name, level, class, the zone of the last
    save and an online flag (presence, one `MGET`), online first, then by name; the waiting requests both ways.
  - `POST /v1/mmo/characters/{id}/friends/requests { characterName | characterId }` → 201 `{ requestId, friends }`
    (`friends` true when it accepted theirs).
  - `POST /v1/mmo/friends/requests/{id}/accept` (the target), `…/decline` (the target), `…/cancel` (the sender): 204.
  - `DELETE /v1/mmo/characters/{id}/friends/{friendId}`: ends the friendship on both lists, 204.
  - The overview (§11.2) also lists `friendRequests` (waiting on us) and `friendRequestsSent`.
- **Notice.** A new request, and an acceptance, publish `FriendNotice { inviteId, fromId, fromName, kind }` on the
  target's whisper channel. It has the invite notices' `inviteId`, so the node reads it as `SocialEvent::Invite` and
  sends the marker frame of §11.2: no new socket message. The client reads the overview, shows a new request as a
  notice with Accept, Decline and Not now, and when a request it sent is gone and that player is now on the list,
  says so.
- **Client** (`social.ts`, `social-ui.tsx`, `online-ui.tsx`, `person-ui.tsx`): "Add friend" in the player menu (the
  card on a mouse, the sheet on touch) and on the Details card (client.md §11.2) that every list's "Chi tiết" opens,
  hidden for a friend or a waiting request; a Friends button in the right column and in the touch menu, with the number of waiting requests; the
  panel has an add-by-name field, the waiting requests, the friends (online dot, name, level, class, zone; Whisper,
  Invite to party, Details, whose card has Follow and Remove, which asks once more) and the requests we sent (Cancel). The list is read when the panel
  opens, after each action and once per character, so the player menu knows who is a friend.
- **Deletion.** Purging a character (a deleted character, or the account purge of §3) deletes its requests and both
  rows of each friendship.

---

### 11.9 Scrapers (the hostile faction)

Status: built. `pnpm e2e scrapers` plays it through the real service, sim and UI.

The Scrapers (Vietnamese **Vô Danh Hội**; saga: Mother Rasp's Erased, who lift Wayfarers' outlines) are a faction
**played only by the wanderers service** (§11.7). Nobody can join it. A Scraper is a real avatar: one of the five
classes, with that class's skills, gear and a name. Levels 4 to 19, zones of band 1 to 22 (Hearthmere too,
outside its safe town): only a lower Scraper hunts, so nobody under level 5 is hunted.

**They are shown as what they are.** A violet name with the faction's label; calm: pale, fighting you: strong, with a
mark. Never passed off as a player: that is the one difference from a wanderer.

| State | What it does | Who may hurt whom |
|---|---|---|
| **Calm** (most of the time, about 80 %) | hunts monsters, loots, rests, levels as a wanderer does | nobody |
| **Hunting** | follows a player of a **higher level** than its own, after a warning | both, once the warning is over; the player at once |
| **Provoked** | a player attacked it, whatever the levels: it fights back at once | both |

- **Data.** `characters.scraper` (boolean, only with `wanderer`), set by the setup call (`scraper`, default false) →
  `CharacterDto.scraper` → `PvpRestore.scraper` → `PvpSlot.scraper`. It keeps every wanderer rule (no market, trade,
  duel, ladder) but the PvP ones.
- **Who may hurt whom** (`scrapers`, asked by `pvp::can_damage` first when one of the two is a Scraper): a Scraper and a player only
  while the two are **engaged**, and never in a safe area, under respawn protection or at 0 life. Scrapers never hurt
  each other or a plain wanderer. The level floor of §15.2, PK modes, aggressor flags, PK points and kill records do not
  apply either way. One engagement per pair; a Scraper has one foe, a player at most 2 Scrapers hunting it.
- **A hunt.** The service sends `ActionOp::Hunt{target}`. The sim accepts it only from a calm Scraper, with a target that
  is alive, a real player, of a **higher** level, within 40 m, not in a safe area, above half life, not fighting a
  boss, not in a dialogue (its NPC beside them) or shop, and not hunted in the last 8 minutes (kept by character in this room). A refusal is silent. It answers with event `Hunt` (kind 54, to both):
  `WARNED`, then `FIGHT` after 7 s (at once if the player strikes first).
- **The end.** `ESCAPED` when the player is 36 m from where the hunt began, or from where they last hurt the Scraper (it
  runs as fast as they do, so running off at the warning must be enough), the two are 45 m apart for 4 s, the player enters a safe area, or 60 s pass without a
  blow; `SLAIN`; `FELL`. Then the Scraper is calm. `ActionOp::Hunt{target: 0xFFFF}` from a Scraper gives up.
- **Provoking.** Only a `Cast`, or a `Target` with `pursue`, that **names** the calm Scraper: `PROVOKED`. An area skill,
  a splash or a companion never hurts or wakes a calm one, and the client never picks one by itself (Attack button, Tab,
  skill with no target). Calm Scrapers of a lower level than the player within 15 m may join by a `Hunt` without the 7 s
  (at most 1; the service does not ask for it yet). A higher one stops when the player is 25 m away.
- **Damage.** Blows land as between players, under two limits on **life** (barriers apart): a cap on one blow, and a pace,
  the share of a life that may go in a second, counted on the one who is hurt, so more Scrapers are no faster than one.
  The player's side is strict: nobody falls in under 8 s. The Scraper's is looser and grows with the levels its foe is
  above it. Numbers in `scraper_rules.json`.
- **Reward.** The kill pays as an elite of the content monster `scraper` at the Scraper's level (xp, gold, loot,
  quest kills with the tag `scraper`, its material `outline_scrap`). That row never spawns. Nothing of the Scraper's own
  gear drops. A player it kills loses what a monster's kill costs (§15.5, first row).
- **Talk.** Near chat (Say) only, from `content/scrapers/<lang>.json`, kinds `calm`, `hunt`, `fled`, `won`, `losing`, `again`,
  `provoked`, `ambushed`. At most 3 lines a fight, never the same twice running. A client setting hides them; the warning is
  never hidden.
- **The warning** is the client's, from the event: a private line from the system in the chat, a toast, a sound and
  a violet blip. Name, class and level; retreat or fight.
- **Where.** Ground like a wanderer's, plus their camp: area `scraper_camp` in The Pressing, away from its spots. The
  service fills them under its own limits (`SCRAPERS_MAX`, `SCRAPERS_PER_ZONE`), slots from 500 up, only where a player
  is; in a zone, levels are spread from 3 below a player's to 2 above. They never level past the band.
- **Module boundaries.** The faction can be changed, switched off or taken out without touching the rest:
  - Sim: all of it in `zone/systems/scrapers/`. Other systems only call its few functions (may hurt, is a Scraper, a blow
    landed, an avatar fell, left), never read its state.
  - Numbers: `content/scraper_rules.json` (times, ranges, damage, caps, level band), as `nemesis.json`: tuning is no code change.
  - Service: one director and one mind, run per **cast** (slots, limits, names, lines, levels, behaviour). `WANDERERS_ENABLED`
    and `SCRAPERS_ENABLED` are independent, so a second process can play only one cast. One process per cast.
  - Client: `features/mmo/scrapers.ts` (and `scrapers-ui.tsx` if it needs one); the zone loop, plates and chat only call it.
  - One faction, one flag. A general faction table waits for a second faction.
- **Not in the first version:** a named captain, a bounty on players who hunt them, their own zone, joining them.

## 12. Quest engine and dialogue

### 12.1 Model

Data in `content/quests/*.json` and `content/dialogue/*.json`, compiled to dense ids (M4).

```
QuestDef {
  id, kind: main | side | chain | explore | bounty | escort | puzzle | coop | raid | event | daily | weekly | pk | faction
          | world_boss | cargo | treasure,
  level,                               // the xp budget and the journal's band (§12.7)
  chapter: Option<chapter id>,
  giver: Npc(id) | Board(site kind) | Auto(condition) | Area(area id) | Item(id) | Event(event id),
  turn_in: Option<npc id>,             // none: it completes where its last stage ends
  requires: Condition,                 // all prerequisites
  repeat: Once | Daily | Weekly | Cooldown(seconds),
  group: Solo | Party { min, max, shared_credit } | Raid { min },
  timer_s: Option<u32>,                // fails when it runs out
  stages: [StageDef],                  // ≤ 16
  rewards: [Reward],                   // xp (or xp-by-level table), gold, items (fixed or rolled), materials, flag, title, faction rep, pk_points(-n)
  fail_if: Condition,                  // e.g. escort npc dead, left instance
  bounty: Option<bounty template>,     // kind bounty only (§12.6)
}
StageDef { id, objectives: [ObjectiveDef] (≤ 4), mode: All | Any | InOrder,
           on_enter: [Action], on_complete: [Action], next: Stage(id) | ByChoice([(choice, stage)]) | Done }
ObjectiveDef { kind, target, count, area: Option<AreaRef>, show_on_map: bool }
```

**Objective kinds** (each listens to one world event kind, §12.5):

| Kind | Event | Parameters |
|---|---|---|
| `Kill` | `Killed` | monster id or tag (beast family, elite, boss, elder), count, area (where it dies or where it was spawned, so a chase out of the area still counts) |
| `KillPlayer` | `PvpKill` | lawful only, faction filter, area (war zones) |
| `Collect` | `Picked` / inventory count | item base or material, count, consume on turn-in |
| `Deliver` | `Talked` + inventory check | item, npc |
| `Talk` | `Talked` | npc (a dialogue node reached is a `Signal`) |
| `Signal` | `Signaled` | done by a `signal(quest)` action from a dialogue choice or node |
| `Reach` | `Entered` | area or site key, radius |
| `Discover` | `Discovered` | site kind (cache, standing stone, beacon, waystone, land), count |
| `Interact` | `Interacted` | object (lever, rune, altar, door), optional order |
| `Puzzle` | `PuzzleSolved` | puzzle def (§12.4) |
| `Escort` | `EscortArrived` | npc def, path or destination area, follow radius |
| `Defend` | `WaveCleared` | area, waves (spawn groups) |
| `Survive` | timer | seconds in area |
| `ClearDungeon` | `DungeonCleared` | theme or site, world tier ≥, key affix count ≥ |
| `ClearRift` | `RiftCleared` | rift level ≥, time ≤ |
| `Craft` | `Crafted` | recipe tag, upgrade level reached, gem socketed (crafting tutorials, smith chains) |
| `ReachLevel` | `LevelUp` | level or mastery level ≥ (chapter gates) |
| `UseSkill` | `Cast` | skill tag, count (training quests) |
| `Contribute` | `EventScore` | world event id, score ≥ |
| `Reputation` | `RepChanged` | faction, level ≥ |
| `Hold` | timer | seconds the party holds an area (war stones, the raid's last stand) |
| `Carry` | `Entered` | cargo item, destination area; dropped on death (cargo runs, PK notices) |
| `Bounty` | per template | the board fills the target and count at offer time (§12.6) |

**Conditions** (closed set, composable with `All`, `Any`, `Not`): `level_ge`, `class_is`, `house_is` (the faction),
`realm_is`, `world_tier_ge`, `chapter_ge`,
`quest_state(id, state)`, `flag(id)`, `item_count_ge`, `party_size_ge`, `in_area`, `world_hour_in`, `pk_points_le`,
`guild_rank_ge`, `event_phase(id, phase)`, `rep_ge`, `escort_lost` (for `fail_if`), `counter_ge` / `counter_lt` (P15).

**Actions** (on stage enter/complete, dialogue choices, rewards): `spawn(group, at, visibility: instance | party |
personal)`, `despawn(group)`, `give_item`, `take_item`, `give_gold`, `xp`, `set_flag`, `clear_flag`,
`start_dialogue`, `start_event`, `teleport(area | zone target)`, `open_door`, `mark_map`, `unlock_waystone`,
`grant_boon`, `play_cue` (client cutscene or sound id), `pk_points(delta)`, `faction_rep(delta)`, `offer_quest`,
`signal(quest)`, `choose(quest, choice)` (picks a `ByChoice` branch), `counter_add(counter, n)`, `fail_quest(quest)`
(P15). Rewards also take `chance(pct, reward)` and `per_counter(counter, pct, reward)`; a stage may have `requires`;
objective `quests_done(kind?)` (P15).

### 12.2 Dialogue

```
DialogueDef { id, entries: [Entry { if: Condition, node: NodeId }],
              nodes: [Node { id, speaker: Npc(id) | Player, text: TextKey, actions: [Action],
              choices: [Choice { text: TextKey, show_if: Condition, actions: [Action], goto: NodeId | End }] }] }
```

The server holds the graph, never the text. `Talk{npc}` starts at the NPC's entry node for that character (the first
node of the first `entries` row whose condition holds, so one NPC serves many quests); the server sends `Dialogue{node, allowed choices}`;
`Choose{node, choice}` is checked (dialogue open, node current, choice allowed, avatar within 4 units of the NPC)
before its actions run. Text, names and voice cues live in the client content bundle (`text/<lang>.json`, §18.4).

### 12.3 Runtime state

Per avatar: `[QuestSlot; 25] { quest u16, stage u8, counters [u16; 4], started_tick, timer_until }`, the done bitset,
repeat timers. Per room: escort and puzzle instances `[QuestInstance; 64]` (owner avatar or party, entity ids,
step).

### 12.4 Instancing, phasing, puzzles, escorts

- **Visibility**: a `spawn` with `personal` or `party` visibility marks the monster or NPC with an owner; the
  interest filter (§10) shows it only to them, combat only lets them hit it and it only targets them. This is how
  an escort or a story boss runs in a shared overworld without other players interfering. A `party` spawn is the
  party's: the first member to enter the stage in the zone spawns it, later members share it, and when that member
  leaves the zone it passes to a member of the party still there (it goes only when none is left).
- **Escort**: the NPC runs the `follow` behaviour along a content path (waypoints), waits when no owner is within
  follow radius, fails the quest if it dies or after `alone_s` alone (60 s by default). Ambush spawn groups at
  waypoints.
- **Puzzle**: `PuzzleDef { kind: Order | Toggle | Plates | Match, area, elements: [{ object, at }], solution: Fixed([index]) | Seeded { len } }`
  (`Seeded` draws the answer from `hash(owner, puzzle)`). State lives in
  the `QuestInstance` (personal or party) or in the dungeon instance. Interactions are `Interact` actions validated
  by range. Solutions are never sent to the client.
- **Co-op**: `group: Party{min}` blocks acceptance and progress unless the party is big enough; `shared_credit`
  gives every member in 50 units the progress.
- **Raid**: a raid quest's stages run inside a raid instance; the raid boss phases are boss data (§8.4), the quest
  listens to `Killed` of the boss.

### 12.5 Evaluation (alloc-free, event-driven)

The systems write `QuestEvent { kind, subject (avatar or party), a: u16, b: u16, area: u16, amount: u16 }` into a
per-tick buffer (cap 1 024). The quest system keeps a **listener index**: for each event kind, a fixed table of
`(avatar, slot, objective)` rebuilt only when a quest is accepted, advanced or dropped (bounded by 128 avatars × 25
quests × 4 objectives). Per tick it walks events × matching listeners, bumps counters, then evaluates stage
completion for touched slots only, runs actions, and writes `OwnerState` quest diffs. No per-tick scan of all
quests. Area membership is computed on movement (enter/leave events) from the area grid.

### 12.6 The quest types, expressed

| Type | How |
|---|---|
| **Main story** | `kind: main`, chain of quests grouped into **chapters** (§13.9), gated by `quest_state(prev, done)` and `level_ge`; each chapter's last quest sets the `chapter_n` flag that opens the next zone ring, dungeon, vendor tier and crafting tier; story flags drive NPC entry nodes and world `spawn`s with personal visibility; zone unlocks via `unlock_waystone` |
| **Side quests** | `kind: side`, giver NPC, 1–3 stages |
| **NPC chains** | `kind: chain`, `requires: quest_state(prev, done)`; same giver or a hand-off NPC; branching via `ByChoice` |
| **Exploration** | `Discover`/`Reach` objectives (ports `discover.ts`: caches, standing stones, beacons, waystones); the reference's **Long Walk** (pay per new country) is an auto-given repeatable `explore` quest with `Discover(land)` |
| **Bounties** | the warden's board (`bounties.ts`): a **template** quest family (`cull`, `gather`, `elder`, `scout`, `delve`) whose targets are filled at offer time by the ported offer functions (seeded by `hash(character, day, bounties_done)`) into the slot's counters and params. Its xp is a share of the level (`xp_pct`) when it is taken; the first 5 finished in a game day pay xp, later ones gold only (§12.6b) |
| **Escort** | `Escort` objective + personal/party spawn + `fail_if` npc dead (§12.4) |
| **Puzzle** | `Puzzle` / ordered `Interact` objectives (§12.4) |
| **Co-op / raid** | `group: Party{min}` / `Raid{min}`, raid instance, boss `Killed` |
| **World events** | zone-owned **event quests**: the zone runs `EventDef { schedule: Every{minutes, offset} \| Daily{at} \| Weekly{day, at} \| WorldHour{from, to} \| Trigger, area, quest (its stages are the phases), scoring, tiers, pvp?, success_flag?, memory }`; avatars in the area auto-join an `event` quest slot, earn `EventScore` per contribution (damage, defense, captures), rewards by score tier at the end. Faction wars are world events (§15.7) |
| **Dailies / weeklies** | `repeat: Daily` (reset 00:00 UTC) / `Weekly` (Monday); a daily pool picks N per character per day by hash, so everyone in a guild sees comparable dailies |
| **Tutorial** | the reference tutorial steps (walk, look, fight, skill, bounty) become the starter chain in Hearthmere, with client hint cues (`play_cue`) |
| **PK penance** | `kind: pk` quests from the jail warden or a shrine, reward `pk_points(−n)` (§15.6) |

### 12.6b As built (P15)

`rb_sim_world::zone::systems::quests` runs at tick step 10 (after the spawner):

- **Quest xp by level.** `progression.json` `repeat_xp.bands` multiplies the xp (flat and `xp_pct`) of bounties, quests
  with a `repeat` and event tiers by the avatar's level: 2.0 to 20, 0.7 to 44, 0.45 to 69, 0.3 to 84, 0.15 to 99. The xp
  of one-time quests has its own multiplier (`once`): 2.0 to 20, then 1.0. Gold and items are never multiplied. `repeat_xp.board` names the daily character counter (`board_xp_today`) that
  holds the board's paid bounties of the day. At the limit the journal's bounty rows carry 0 xp, and so does the
  hand-in. A bounty pays the smaller of the xp it was filled with and the rule's share at the hand-in, so one from an old
  save cannot pay its old amount.
- **State.** Per avatar a `QuestLog` (fixed, `Copy`, ≈ 4 KiB): 25 `QuestSlot`s (quest, stage, state active or
  ready, counters `[u16; 4]`, done bits, the picked branch, timer, instance, a bounty's `Fill`), done and failed
  bitsets (4 096), 32 repeat timers, character flags (4 096), titles (256), 64 counters with their period, house,
  reputation, PK points, guild rank, realm, tier, bounties done and a per-character seed. It travels in
  `AvatarRecord.quests`; `rb_game_host::zone::quests` converts it to `QuestDto` rows (a ready quest is bit 14 of
  `stage`, a bounty's fill rides in `counters[4..]`, an active quest's fail time in `available_unix_ms`), the done
  list, `flags` and `pk_points`. Per zone: world flags and counters, 64 instances (escort, puzzle, defend), up to 16
  world event runs, the resolved areas.
- **Events.** The step turns the tick's `ZoneEvent`s (kill, pickup, ops, trade, found, level, mastery, cast, damage,
  death, evade) into `QuestEvent`s, adds its own (talked, signaled, entered and left from area membership recomputed
  when an avatar moved, interacted, puzzle solved, escort arrived, wave cleared, quest done, a second), and other
  systems push theirs with `ZoneWorld::push_quest_event` (dungeon and rift cleared, crafted, PvP kill: P12, P19, P25,
  P27). The listener index is a counting sort of active objectives by event kind, each run in avatar order (binary
  searched per event), rebuilt only after an accept, advance or drop. Up to four rounds per tick settle what a
  finished stage writes. `shared_credit` parties share interact, discover, puzzle, dungeon, rift, PvP and reach
  progress within 50 units; kills are shared by kill credit (§8.4).
- **Givers.** `npc` within talk range (4) or an `offer_quest` offer, `board` at a site of that kind or the quest's
  turn-in NPC (a board with no terrain twin), `item` held, `area` on entering (and each second while
  inside, so a quest that opens there is given without walking out and back), `auto` checked each second, `event` by
  joining the run. A quest in a daily pool is taken only on a day (week) it is in the character's pick
  (`hash(seed, period)`). `Talk` turns in ready quests whose turn-in is that NPC (unless a reward is picked: then
  `QuestTurnIn`), counts `talk` and `deliver` (the goods are taken), and opens the NPC's dialogue.
- **Escorts** walk at 3.2 u/s along `from` + `points`, then to `to`, while an owner (or party member) is within
  `follow_radius`; attacking monsters within 2.2 units take `atk × dt` of its `60 × level` hit points; dead or alone
  `alone_s` sets `escort_lost`. **Puzzles** as `content/README.md` describes; seeded answers draw from the party id or
  the character's seed. **Defend** waves spawn at the objective's area, owned like the quest, and the next comes when
  none of the group lives. **Carry** hands over one cargo on arrival, drops it in public on death, and a `fragile`
  carry fails on an evade.
- **World events** start on their schedule (checked once a second, once per minute for clock schedules), end on
  success, after `duration_s` or at a `world_hour` `to`. Members join while alive in the area; the phase objectives are
  shared counters of the run; score accrues per `scoring` rule; at the end each member gets the best tier its score
  and rank reach and the run's slots free. Event slots are not saved (the run belongs to the zone).
- **Rooms.** A zone room's content zone is the `zones.json` row whose `at` is its `ow:<zx>:<zz>` (host
  `build::content_zone`); `ZoneWorld::set_zone` places that zone's areas, its content NPCs and its events. Zone
  teleports are `ZoneWorld::quest_requests` for P12.
- Not yet: the quiz picks no questions from a pool (one puzzle row per pool); house wars' per-house scores came with
  P28 (§15.11),
  PK modes (P27 reads `pk_points` from the log).

### 12.6c As built (P23)

- **Multi-zone events (E6).** `EventDef.zones` adds `(zone, area)` places; each zone runs its own run. `zone_pick:
  all` starts every place, `by_hour` only place `UTC hour mod places` (judged at the scheduled minute). A `spawn`
  at another zone's area does nothing, so one `on_enter` can list every place's pack.
- **Event instances (E1, E8).** `EventDef.instance {theme, max_players}` with `gate_s`. The overworld zone has no
  run, only the gate: during the `gate_s` before a scheduled minute, an avatar that stands still in the event's area
  for `GATE_STILL_S` (§7.1) and passes both `requires` is sent to `ev:<zx>:<zz>:<event>:<minute>:<theme>:<max>` (`zone_instances.kind` 7, no party owner:
  entrants fill shared channels). It uses a dungeon terrain seeded by the key, and mode 6 up to 5 players, else
  mode 7 (≤ 20). Only the zone's `site` and `zone` areas exist there (sites map onto dungeon rooms). The one run
  starts at that minute and lasts `duration_s`; a room built after that stays idle. The ticket and other stage 0
  `take_item`s are taken from each member **on joining**, not at the gate. Leaving by the entrance goes to the
  overworld zone's waystone; so does `/enter` for a character saved inside. An instanced event needs a clock
  schedule, one zone and no `success_flag`.
- **Scores and results (E2).** `tiers[].time_left_mul` multiplies a successful run's tier rewards by
  `1 + mul × time left / duration`. A puzzle or defend wave the run solves scores `objective` for every member.
  A member who reached a tier, or saw the run succeed, counts it for `quests_done`. A lawful PvP kill (§15.3)
  scores `player_kill`; the instance of an `arena` event is `arena` while its run is on (§15.4), and an event's area
  policy follows the run's area in each of its zones. `heal` scores nothing: no skill
  heals another player yet.
- **Boss phases** (data, `monsters[].phases`, ≤ 4, falling `hp_pct`; boss rank only): each is entered once as
  health falls to it, may replace the special (one under way is dropped), multiply speed and attack, summon a spawn
  group or copies, leave a hazard, put up a barrier (`barrier_pct`), drop timed floor bursts round the boss (`bursts`,
  each drawn first as a Telegraph event) and enrage after `enrage_s` in combat (× 1.5 speed, × 2 attack). A new phase
  drops a held stance (shield, burrow, guard). An `Enraged`
  event carries the phase number. A boss that leashes home starts over. A boss without `phases` keeps the single
  half-health enrage.
- **Daily and weekly.** Resets are periods, not jobs (P15). P23 saves character counters and titles in
  `journey`, reads house reputation from `character_houses` into the lease and writes it back in the save's
  transaction (a rise also adds house cup points), and loads the guild rank.
- **World state.** At most 64 world flags and 16 world counters (checked by `content_gen`): the record travels in
  the room's inline effect queue. A change sends `ZoneEffect::ZoneStateSave`, as does closing.
- **The Register (`zone/systems/register.rs`, `content/register.json`).** 28-box daily attendance sheet. Once per UTC
  day (`day_of`), 10 minutes of active play (movement or command within `grace_seconds`; idle and meditation excluded;
  disabled in arena) ticks the next box, pays its rewards at once (bound gear; full bag scatters a personal drop at
  feet), and triggers a priority save. Progress uses three character counters (`register_present_today`, `register_box`,
  `register_active_s`) saved in `journey.counters`. Missed days keep the place; after box 28 the sheet wraps to
  `repeat_sheet`.

**As built (ally NPCs).** An NPC row with `ally` and a spawn group stand a companion up for a quest's owner
(`zone/systems/allies.rs`, after the companions step). It walks at 5.8 u/s to within 2.2 units of the owner, is brought
back past 16, fights monsters within 8 of the owner that the owner may engage, and its blows are the owner's. It has no
hit points and monsters do not target it. Chapter 1's cellar (m2.07, m2.08) brings Linnet and Dunstan; there is still
no cellar story instance.

### 12.7 Content pipeline and validation

`rb_bin_content_gen` (runs in `pnpm generate`; its outputs are gitignored like the contract, the source JSON is
committed) checks: every id referenced exists (npcs, monsters, items, areas, flags, dialogue nodes); every stage is
reachable and every quest can finish; no cycles in prerequisites; rewards within the level band's budget (xp per
quest, and a bounty's share, ≤ k × `xp_to_next(level)`); the repeatable-xp bands cover every level; dialogue choices with actions have a server-checkable condition; no chain of
`start_dialogue` node actions leads back to itself (it would recurse in the sim); text keys exist
in `text/en.json`, and the translations match it (§18.4). `pnpm check` runs it (it always checks and writes). A content change bumps nothing by hand:
`CONTENT_HASH` is the FNV-1a 64 of `content.bin`'s body, in its header and in `content-ids.ts`, and the client and
node must match (`Hello` fingerprint). A table shape change bumps `CONTENT_FORMAT_VERSION`. The format, every check and
the text key rules are in `content/README.md`; the Rust types in `crates/sim/content` are the schema.

The quest engine trusts content the compiler accepted. `scripts/fuzz-quests.mjs` (in `pnpm gates:game`) checks that
trust: it mutates the quest, dialogue and event sources, then drives the engine over every mutant the compiler
accepted. A panic or a stack overflow there means a compiler check is missing.

### 12.8 Achievements and the collection book

Something to work on without PK; the rewards are titles and a little gold, never power. Built in
`zone/systems/book.rs`, opened from the game menu ("Collection", `features/mmo/book-ui.tsx`).

- **Monsters.** Every monster kind with the character's kills, in steps: met (1), known (25), mastered (200). The world
  and lair bosses of `bosses.json` use 1, 5 and 20. Credit is that of a kill quest (`earns_kill`: whoever damaged it, and
  their party members in range). A chapter's page holds the monsters of its zones' training spots; meeting them all
  gives the title `col_<chapter>`. Bosses have a page without a title. Quest foes show once met.
- **Rare finds.** Every unique is ticked when the character picks one up. One that came another way (trade, mail, a
  quest) is ticked at the next login while it is worn or in the bag. A quarter, half and all of them give
  `col_uniques_quarter`, `_half` and `_all`. One not found shows "???" and its `zones` and `monsters` where
  `uniques.json` names them.
- **Companions.** A Tamer's page of kinds and bonds, read from the companions' own save.
- **Achievements.** `content/achievements.json`: `{ id, goal: { kind, target }, title?, gold? }`, at most 64. A goal reads
  the level, quests turned in, zones visited, the book, bosses, duels won against players, the highest rift cleared,
  nemeses beaten or the highest upgrade owned.
- **Once.** The reached bit, the title and the gold change in one tick and go out in one save, which an achievement asks
  for at once.
- **Login.** Three seconds after a join the sim counts what the character already did (level, quests, zones, uniques and
  upgrades it carries). Kills, bosses, duels, rifts and nemeses start at 0. One check tells everything it gave with one
  `quest_code::ACHIEVEMENT` (32): `other` the first row, `a` how many more. The client holds that toast until the zone is
  on the screen.
- **Bots** (wanderers, Scrapers) keep no book, and a duel against one counts for nobody.
- **Saved** as `journey.book` by content key, without a migration; keys a build does not know stay. The zones visited are
  the overworld keys of `journey.zones`.
- **Wire.** `Book` (`0x49`, S→C), at most 302 bytes: sent after a join and with a new achievement or page, else at most
  every 5 s while it changes. Layout in `netcode/src/zone/book.rs`.

---

## 13. Progression, loot and economy

The loop is the classic one: **kill monsters at a training spot → level up → spend skill and stat points → loot
and buy gear → upgrade, socket and craft it → move to the next level band → finish the chapter → next zones**,
with gold flowing out through repairs, upgrades, fees and taxes so the economy stays healthy. Every rule below runs
in the zone sim (gold and items change only there, §16.2) except market settlement (M17).

```
        ┌──────────── story chapter n (§13.9): unlocks zone ring, dungeon, vendor tier, recipes ────────────┐
        ▼                                                                                                   │
 training spot (§13.2) ──kills──► xp ──level up──► skill + stat points (§13.3) ──► stronger build ──► next band
        │                                                                                     ▲
        └──drops (§13.4)──► keep / salvage → materials ──► craft, upgrade, socket (§13.6) ────┤
                           sell to vendor / list on market (§13.7) ──gold──► vendor gear, potions (§13.5) ──┘
 gold out: repair · upgrade fees · socket removal · respec · market fee + tax · waystone fares · vendetta · guild
```

### 13.1 Levels and xp

- Curve: the reference `xpToNext(level) = round(36 × level^1.55)`, cap 99, xp per kill × `xpFactor(player level,
  monster level)` (less xp for grey monsters, more for higher ones). It is **tuned for a grind**: monster xp is
  scaled by a per-band table in content (`xp_scale.json`) so a level in the 1–20 band takes ≈ 10 min at a spot and a
  level in the 80–99 band ≈ 2 h. The table, not the curve, is the tuning knob.
- Party share (§8.4): party in 50 units splits xp with a bonus of +10 % per extra member (max +40 %).
- **Rested xp**: offline time in a safe area (or logged out) fills `rested_xp` at 5 % of the level's xp per 8 h
  (cap 150 % of a level); while rested, kill xp is doubled and the doubling is drawn from the pool. "The level" is
  the current level or, at 99, the current mastery level. Offline is the time since the character's last save.
- Death in PvE: no xp loss (reference rule); a durability hit (§13.5) and the gold satchel.
- Endgame xp after 99 goes into **mastery** (§13.3).

### 13.2 Grinding: training spots

- A **training spot** is content: an area in a zone with a level range, monster pack table, density, respawn time
  (fast: 20–40 s per pack) and a map mark (`content/spots.json`). Each zone has 4–8 spots covering its band; the
  content author places them at fixed coordinates on open ground of the world seed, clear of safe sites. The spot
  system (`zone/systems/spots.rs`, part of the spawner step of §8.3) keeps `packs` packs of the spot's level range
  filled while an avatar is within 60 units; a pack's respawn time starts when it is cleared. Idle packs are removed
  once nobody is within 82 units. `night` spots fill only after dark. The web client's zone map marks them. Spots with fixed
  respawns are what makes the "go to the spot for your level" loop.
- Contested spots: personal rolls (M9) and threat-based credit (§8.4) mean two parties at one spot both progress;
  spot density scales with the parties in it (× 1 + 0.5 per extra party, cap × 3). Each channel has its own spots, and
  all spots of one channel together hold at most `channel_cap` (320) monsters.
- **Elite and champion packs**: a new pack may be led by an elite (5 %, plus 8 % at full night) or be a champion pack
  (1.5 %: three elites of one kind sharing their affixes). All numbers of this section but the spots themselves are in
  `content/spot_rules.json`.
- **Treasure creature** (issue 191): a new pack that is neither elite-led nor a champion pack brings a Blot Thief along
  with `treasure_chance` (0.5 %, the top of the same roll). It never attacks: it wanders until a player comes within
  its notice range or hits it, then runs from the nearest player (`flee` special, a little slower than a player) and
  vanishes 12 s later (`life`). Each hit from a player may spill a drop of gold or a material for that player alone,
  up to 12; the kill gives each player who earns it the normal roll, two chest rolls and one or two
  first-grade gems into the gem pouch (M9, as for elites). Numbers in the monster's `spill` and `special`.
- Elites and elders roam between spots (reference spawner), dropping better loot; ambient packs keep out of the spot
  circles. In a content zone, ambient and den levels come from the zone's band, not `levelAt`: an ambient pack takes a
  level in the range of the nearest spot, and a den elite is one above that range, capped at the band's top.
- **AFK and offline grind (optional, off by default: `MMO_AFK_XP=false`)**: no offline or server-side combat. The
  client's auto hunt (client.md §9.9) fights only while the player is online in the zone. If enabled,
  "meditation" in a house common room or a town shrine gives 1 % of a level per 10 min online, capped at 4 h per day,
  only below the account's highest level in the realm minus 5 (it helps alts catch up, not the race). Walking,
  fighting or casting ends it. Until common rooms and shrines are in the terrain, any safe town counts. Offline
  training beyond rested xp is not designed.

### 13.3 Points and builds

- Per level up: **1 skill point** (reference tree, `tree.ts` ranks and prerequisites) and **5 stat points** into the
  four attributes `might`, `grace`, `vigor`, `mind` (the reference `STAT_IDS` attributes; their derived effects are
  the reference `derive`). Bonus skill points from quests stay (`bonus_points`). Stat points are added to the
  `Totals` as `add` mods from a synthetic "attributes" source, so `derive` needs no change.
- The skill tree, skill bar of 6, and skill behaviours are the reference's; legendary **aspects** and **uniques**
  change skills (reference `Build` on-hit rules and triggers). **Sets** are a content extension
  (`item_sets.json`): a set is a few uniques, with bonuses (any effects) at the piece counts its row names
  ([variety.md](../content/variety.md)).
- **Mobility and defensive rules** (#204, first half; [classes.md §2.2](../content/classes.md)) are parameters
  on the existing behaviours: `taunt`, `carry`, `reflect`, `rewind`, `allies`, the movement trail (`trail`,
  `trailCoef`, `trailSlow`, `trailDur`), `dropThreat` and `recall`. Taunt and `dropThreat` act on monsters only,
  never on players, and nothing is reflected to a player.
- **Mobility and class rules, second half** (#204): the `swap` behaviour (the caster and its partner trade places:
  the caster's companion; with `with` 1 or more also a sketch soldier of theirs, with 2 also a monster, nearest the aimed point within `range`; every grid
  cell on the straight line between them must be walkable; players, bosses and monsters that cannot be knocked back
  stay; with no partner the cast does not happen), skill `charges`, Scamper and Transpose on it, the Emberwright's
  Heat rules (storm reads Heat as crit, frost damage and Frost Ward's Barrier grow with what is vented, Gale Step's
  fire line, Cauterize, Flame Wreath and Firestorm against the self-burn, Inkfall twice while Overheated, Deep
  Freeze longer) and the Strider's Steady (resource rule `steady`, `CastBonus.pierce`) and Breath refills.
  `inscribe` is not built; the sketch soldiers are #189.
- **Respec** at the sage (a town's warden until sage NPCs are placed): free at levels < 20, then `level² / 10` gold
  per full respec of skills, of stats or of the mastery boards; a single tree node costs a tenth of that. All are
  gold sinks. A full skill respec keeps the class's starting skills.
- **Free respec after a skill change** ([classes.md §2.5](../content/classes.md#25-ids-saves-and-text)): the state
  keeps `journey.tree_version`. A character saved under an older number than its class's (`tree_version(class)` in
  `rb_game_ticket::mmo`: one per class, so a release of one class refunds only that class) that spent a
  point beyond its starting skills gets every skill point back at its next zone load, free; the bar and the loadouts
  lose what is no longer learned. The skill panel says why until a skill is learned.
- **Class branches** ([class-branches.md](../content/class-branches.md)): a class with rows in `content/branches.json` has
  a trunk and three branches. Below level 15 the trunk and each branch's basic and first skill are open (no forks). From 15
  `ProgressAction::ChooseBranch { npc, main, second }` sets the main branch, which opens whole (its ultimate from level 30,
  its key passives from 40, its resource rules if it has its own), and a second, which lends skills and their enhancements,
  at most 2 on the bar. The server checks every learn, bar slot and loadout against it. Filling an empty place is free and
  needs no sage; replacing a branch needs one and costs the respec price. Points in what a choice shuts come back. The
  choice is `journey.branches` in the save and the last 2 bytes of the `OwnerGear` progress block (0xFF: none). The
  Warden, the Emberwright and the Glossator have branches; a class without them plays as described above.
- **Loadouts**: 2 saved loadouts of **skill bar + gear** (gear uids per slot) only. Skill ranks, stat points and the
  mastery boards belong to the character and are the same in every loadout, so switching is never a free respec:
  respec stays a paid operation at the sage. Switching costs nothing and works anywhere **out of combat**: no damage
  dealt or taken in the last 5 s (damage over time and hits a barrier absorbs count). A saved skill that is no longer
  learned leaves its bar slot empty; a saved item that is gone leaves its gear slot as it is; with no bag room for
  what comes off, nothing changes.
- **Mounts** (issue 211): an 11th equipment slot, `mount`, holds one item of kind `mount`. A worn mount multiplies
  the derived move speed by `1 + bonus`, with the bonus by rarity in `item_rules.json` `mount.speed` (common +20 %,
  magic +25 %, rare +30 %, legendary +35 %, unique +40 %). It applies **only out of combat**, with the same rule as
  the loadout switch: no damage dealt or taken and no cast or attack started in the last 5 s. It is off while the
  rider is PvP-flagged (an aggressor, in free-kill mode or fighting a duel) and in dungeons, rifts, arenas and the
  jail. It is on in towns and open zones. A cast, an attack or a hit dismounts at once, and so does entering an
  instance. The mount comes back by itself after 5 s out of combat. There is no button, because the sim works the
  state out every tick (`systems/mounts.rs`). A mount has no affixes, sockets, durability loss or combat effect, and
  it never raises damage. Sources: Tamsin, the Hearthmere smith, gives a bound Paper Steed for the level 10 side
  quest `paper_steed` (6 hog bristle, 4 oak planks). The smiths of Hearthmere and Hob's Halt sell a common Paper Steed
  for 2000 gold at level 10+ and an Ink Stag for 8000 gold at level 20+ (`vendors.json` `mounts`, always in stock,
  bound when bought). Elites (`elite_chance`) and world bosses (`boss_chance`) rarely drop a magic, rare or legendary
  one, and dropped mounts are tradeable. A world boss has pity (`boss_pity`): each kill without a mount adds 2 % to that
  character's next chance (a never-resetting character counter, `mount_boss_misses`, at most 50), and a mount clears it. One unique
  (`quillwing`) is a ladder reward (`seasons.json` `ladder[].item`, mailed soulbound with the ladder title when the
  season freezes, §14.5). Each world and lair boss has **its own mount** (`bosses.json` `mount`, a `special` base in the boss's colours
  and one of the three shapes): each avatar that earns its loot rolls it at 1.5 % (`own_chance`), with the same
  rarity weights, tradeable, and no faster than any other mount of its rarity. Other clients see the `MOUNTED` zone
  flag and draw a mount mark left of the name. The mount is the 8th piece of an avatar's `GearLook` in its
  `EntityInfo`. There is no 3D mount model for now: the one that was built (issues 270 and 301) is reverted until the
  owner has checked it ([decisions](../decisions.md)), so the client draws nothing for the 8th piece.
- **Mastery (after 99)**: xp continues into `mastery_level` (curve: `xp_to_next(99) × 1.05^m`); each mastery level
  gives 1 point on the **mastery board** (content: boards of small stat nodes and a few rare nodes, Diablo-style
  paragon: 4 shared by every class and one for each of the Warden, Emberwright, Strider, Tamer and Glossator, which
  only that class may spend on). Mastery is capped per season at 300 and resets with seasonal characters (§14.5).
- **Class kits** (resources, skills per cluster, upgrade forks, builds, effects and the implementation order): the
  redesign is in [classes.md](../content/classes.md) (issue #207, design; built piece by piece).
- **Class resources** (#205, built): each class's resource is a `pool` (spent by `cost`) or a `fill` (starts at 0,
  casts add to it) with a closed list of data rules (`regen`, `on_hurt`, `decay`, `unhurt`, `hurt_loss`,
  `on_pet_hit`, `on_spend`, `overflow`, `throttle`; [classes.md §2.1](../content/classes.md#21-resources-205)) run by
  `systems/resource.rs`. Skills read it through `fill`, `vent`, `consume`, `perUnit` and `minUnit`. Warden Resolve:
  pool, built by hits taken and basics, decays out of combat, every point spent gives 0.1 % of max life as Barrier.
  Emberwright Heat: fill, fire builds it, frost vents it for damage, dries 8/s 2 s after the last cast, and at 100 it
  Overheats for 4 s (fire +30 % more, each cast burns 3 % of life, no Heat gained), then empties. Strider Breath:
  pool, regen ×2 after 2 s unhurt, each hit taken costs 10 (a monster's ground-cloud tick is not
  a hit taken: damage over time, as for a Warden's `on_hurt`). Tamer Rapport: pool, regen 2/s, +2 per companion hit
  (once per 0.2 s), spent by commands and sketches. Glossator Wet Ink: fill, casts write it, dries 10/s 2.5 s after
  the last cast, Strikethrough spends all of it (+1.2 % per point, at least 20). Cyborg Compute: pool, casts are 30 %
  slower under 25 %. The hero plate draws a fill with quarter marks, a throttle line, and an overflow warning near
  the top and while it burns, and Steady's line at 80 Breath. Not built yet: the Pointed and Blot (at 80+ ink)
  signatures.

### 13.4 Loot (Diablo-style)

Rules are the reference's (`rules/items.ts`, `rules/loot.ts`, `content/items.ts`), ported exactly, with MMO additions.

| Concept | Rule |
|---|---|
| Rarities | `common`, `magic` (1–2 affixes), `rare` (3–4), `legendary` (3 + an aspect), `unique` (fixed affixes and effect); colour and sell value from `RARITY_INFO` |
| Item level and power | `ilvl` from the monster level (+ tier bonus §14.1); `itemPower = ilvl × 10 + RARITY_BONUS`; required level `ilvl − 2` |
| Affixes | the reference affix pools per slot, `roll` 0..65535 between min and max for the ilvl; **greater affixes** (× 1.5 roll) only at tier III+ (§14.1) |
| Quality | `sacred` at tier III (+5 ilvl, 15 % greater-affix chance), `ancestral` at tier IV (+10 ilvl, 25 % greater-affix chance); shown as a prefix |
| Sockets | 0–3 by rarity and base (weapons and chest up to 3, rings 1); every fresh item rolls them (drop, craft, stock, gamble) within its rarity's `sockets` range in `item_rules.json` (common 0, magic 0–1, rare 0–2, legendary 1–3, unique 0–1), capped by the base; the count comes from the item's uid, not the loot stream (§13.6) |
| Drops | `rollDrops` per eligible avatar (M9): gold, items, materials, potions; ranks `normal`/`elite`/`boss`/`chest`; `NIGHT_BONUS` at night; world tier multiplies rarity weights (§14.1) |
| Target farming | a unique may name its sources (zones, monsters) and level band, so players can farm a chase item ([variety.md](../content/variety.md)); per-boss aspect tables are not built |
| Regional bases | a base may name the zones and levels it drops in; random picks (drops, caches, quest rolls, gamble) keep to them |
| Bound | quest rewards, mastery-board rewards, season rewards and vendor mounts are bound; drops are not |
| Torn pages | lore notebooks (`notebooks.json`, issue #195): an elite or boss kill (per earning avatar) and a dungeon or rift clear (per avatar paid) roll each unfinished notebook's chance in table order; the first hit gives one page the character does not hold (never a duplicate). The roll hashes the zone seed, tick and character, not the `LOOT` stream. The last page grants the notebook's title. Pages live in the quest log (`QuestLog::pages`), reach the client in `Journal` and are saved as `journey.pages` (`<notebook>.<page>` keys, no column) |
| Smart loot | 85 % of item drops pass the killer's class (`loot.ts`), with a 75 % class-usable base roll inside `generate_item` (`items.ts`, ≈ 64 % class-tailored) |

Items render on the client from content (the reference draws every item in code): each base names a silhouette
family, and one part list per family, tier and unique ornament draws both the mesh and the icon
([variety.md](../content/variety.md)).

### 13.5 Vendors, repair, potions

- **Vendors per town** (reference roles): smith (weapons, armour, repair, salvage, upgrade, sockets), alchemist
  (potions, tonics, potion tier upgrade), tinker (gamble), sage (respec, identify-free lore), stash, warden (bounty
  board), plus the **jeweller** (gems, socket removal) and **market clerk** (§13.7). Stock comes from
  `vendors.json`: per town vendor tier (chapter, §13.9), item bases, rarity weights and a cap on the stock's item
  level (the chapter's top level); the file also holds the prices. Stock is rolled per character
  by hash `(character, vendor, world_day)` and refreshes at 00:00 UTC (no shared stock, no sell-out races).
- Vendor prices: buy = item value × 4 (common to rare only), sell = item value (reference `sell` factors). Buy-back of
  the last 12 sold items within the session.
- **Durability** (new, not in the reference; a value of the item, 0..100): each equipped item loses 1 durability per
  40 hits taken or dealt (damage over time is no hit) and 10 % on death; at 0 it gives no stats until repaired. Repair cost = `ilvl × rarity factor × missing / max`, at any
  smith; repair-all button. This is the steady gold sink every player pays.
- **Potions**: the reference potion charges and `potionTier`; refill at the alchemist (cost by tier) and on
  waystones (free up to half charges). The hotbar drinks them two ways from the one count: R heals (the reference
  tonic), F restores the class resource. Tonics (timed buffs) from the alchemist.
  A belt holds `4 + potionCharges` tonics, **at most 6**. R heals 35 % of max life at once and 15 % more over 3 s
  (`mending`), F restores 50 % of the max resource at once; both are × (1 + `potionHeal`) × (1 + 0.10 × `potionTier`),
  so tier 4 is ×1.4 (49 % + 21 % = 70 % life). One shared cooldown of **2.0 s** between two tonics. The numbers are
  `TONIC_*` in `zone/systems/skills.rs` and `POTION_*_CHARGES` in `rpg/stats.rs` (decisions.md, 2026-12-01).

### 13.6 Crafting, upgrading, socketing

All at town NPCs, as `Action::Vendor{op}` validated by range; results are rolled with the `LOOT` stream on the server.
The smith of a generated town (a site NPC) works the forge like a content smith; there is no site jeweller. A site
NPC has no content row: its `EntityInfo` carries `def` 0 and its `SiteNpcRole` in `rank` (a content NPC's is 0xFF),
and the client opens its counter on a click instead of talking.
Each op that succeeds writes one craft ledger row, buffered per avatar (`MAX_CRAFT_LEDGER`, 32) until a save takes
them; with the buffer full the next op is refused with `Busy` (nothing changes) rather than done without its row.
The forge and jeweller panels grey out an op the server would refuse (price, materials, the +7 chapter gate, the
socket cap per slot from `ITEM_BASE_SOCKETS`), and salvage asks once before it breaks the item.

| Op | Rule |
|---|---|
| Salvage | item → materials by rarity and slot (reference; a common or magic item also gives one `soot`), plus legendary → its **aspect** into the character's aspect codex (`journey.codex`); gems in its sockets go back to the gem pouch |
| Craft | `recipes.json`: materials + gold (+ codex aspect) → an item of a base and ilvl range with rolled affixes; recipes unlock by chapter and house reputation (read live from the quest log, so a chapter finished this session counts at once); a recipe's chapter is the one before its ilvl band, like a dungeon's gate, and house recipes step up at 100, 300 and 600 reputation |
| Imprint | put a codex aspect on a legendary or rare (rare becomes legendary); gold + materials; the aspect's value is rolled like a dropped one's (so is a crafted aspect's) |
| Reroll (enchant) | the reference enchant: reroll one affix, the same affix slot stays locked after the first; cost doubles per reroll on that item; the new affix keeps to the class the item was rolled for (the customer's class for an item rolled for none) |
| Upgrade | `+0 → +10`, each level + 5 % to the item's base stats; cost gold + materials by level (`soot` and `scrap` to +4, `oak_gall` and `thread` to +7, `lampblack` and `inkstone` to +10; `soot` comes from salvage and from inkblots and wisps from level 5, not only from the level 38 Cinderfell monsters); success 100 % to +4, then 80/65/50/40/30/20 %; a failure at +7 and above drops one level (never destroys); a **ward scroll** (`fixative`, rare drop, tradable) prevents the drop and is used up only by a failure it saved; upgrading **to +7 and above** waits for chapter 3 (§13.9: the flag of chapter 2, refused with `Locked`); the `OpResult` event of an upgrade carries the level the item ended at in `b`, so the forge can say whether the roll held |
| Socket | insert a gem (gems: 5 kinds × 5 grades, `gems.json`, each a `Mod` per slot kind); free to insert; removal at the jeweller costs gold and keeps the gem; adding a socket to an item with fewer than its max is a rare material |
| Gem combine | 3 of a grade + gold → 1 of the next grade |

Every op writes ledger entries (gold out, item changed) and is a priority save when it costs > 1 000 gold.

### 13.7 Trading, marketplace and mail

- **Direct trade** in one zone room (§16.2, `characters.save-pair`).
- **Marketplace** (per realm, all zones): list and buy only at a market clerk in a town; browse anywhere through
  REST (`GET /v1/mmo/market?slot=&rarity=&ilvlMin=&affix=&class=&sort=` on `market_listings`, read-only, cached 5 s).
  - **List**: the sim checks the item (not bound, in the bag), takes the listing fee (2 % of the price, minimum 10
    gold), moves the item out of the bag into an escrow slot and writes ledger `market_list { listing id (from the
    room uid space), item uid, price }`; the save that carries it creates the listing and moves the item row to
    `owner_kind 2` in the same transaction. A priority save follows.
  - **Buy**: `Action::Market{Buy{listing, price}}`; the sim takes `price` gold into a hold (ledger `market_buy {hold
    id, listing, price}`) and forces a priority save. `apply_save` locks the listing: still open at that price → sold,
    the item goes to the buyer's **mail**, `price × 0.92` goes to the seller's mail (8 % tax is a sink); otherwise the
    hold comes back to the buyer as a refund mail. The buyer sees "pending" until the mail arrives (≤ 1 s normally).
  - **Cancel and expiry**: cancel is a save op like buy (only the seller's open listing); expiry (48 h) is job
    `characters.market-expiry` (every minute on `bins/worker`, `SKIP LOCKED` batches). Both send the item back by
    mail. Limits: 20 open listings per character (the sim counts from `CharacterDto.market_open`; over the limit at
    settlement, the item and the fee come back by a return mail), price ≤ 10⁹. Red names are refused.
  - Ops (P21): `Action::Market{List{npc, bag, price}, Buy{npc, listing, price}, Cancel{npc, listing}}` (`0x0500..`)
    and `MailTake{npc, mail}` (`0x0510`); arrival is an `OpResult` event `0x0511`. The clerk and the mailbox are the
    `market_clerk` or `stash` NPC (the site stash NPC in generated towns). `GET /v1/mmo/market` takes
    `realm`, `slot` (`BaseSlot` index), `rarity`, `ilvlMin`, `affix`, `class`, `sort` (`new`, `price_asc`,
    `price_desc`, `power`), `limit`, `offset`; `GET /v1/mmo/characters/{id}/mail` lists unclaimed mail.
- **Mail** is the only way items or gold reach a character from outside its zone (market, season merge, GM, event
  rewards). Unclaimed mail is in `CharacterDto` at entry; for an online character the worker publishes
  `mmo:mail:<character_id>` after commit (`MailNoticeDto` with the whole mail) and the node forwards it
  (`SocialCtl::Mail`). The sim adds it to the avatar's mailbox (deduplicated by mail id, and by the ids taken in this
  room; 32 mails sharing 16 item slots, a mail that does not fit waits for the next entry); taking it at a mailbox (every town) writes ledger
  `mail_claim {mail id}` and `apply_save` marks it claimed **in the same transaction** that adds the items and gold,
  only if still unclaimed. A crash before the save leaves the mail unclaimed (it comes again at the next entry), so
  nothing is lost or doubled. A claim of a mail that is gone or taken gives nothing (its gold and items are taken
  out of the save, `mail_claim_failed` flag); one naming other gold or items than the mail refuses the save. The
  refund mail of an aborted trade (P20) is claimed the same way. Unclaimed mail past 30 days is deleted with its
  items, except for characters online at that moment.

### 13.8 Gold sinks and economy health

- Sources: monster gold, vendor sales, quest gold, bounty pay, Long Walk pay, market sales (minus tax).
- Sinks: repair (§13.5), upgrade and crafting fees, gem combine, socket removal, imprint, reroll, respec, potion
  refills and tonics, market fee and tax, waystone fares (below), vendetta, guild
  creation and guild hall upkeep, house change, gamble.
- **Waystone fare.** A jump from anywhere but a waystone (§7.2) costs `5 × zone distance × level` gold. A jump from a
  waystone is free. The zone distance is counted in zones along the longer axis (as the level rings are), and a jump
  inside the zone counts as one. The 5 and the 3 s channel are content: `progression.json` `waystone`
  (`fare_per_zone`, `cast_s`).
- The worker rolls `character_ledger` into `economy_daily` (gold in and out by reason, per realm). Targets: sinks ≥
  85 % of sources per week at level 60+; total gold per active character grows ≤ 10 % per week. Tuning knobs are
  content (prices, tax rate in `economy.json`); a miss is reported in `docs/performance.md`'s economy table.
- **Ledger rows (P22).** The sim counts the gold of each avatar by reason between saves (`zone/systems/economy.rs`:
  `loot`, `quest` (with bounty pay), `vendor_sell`, `vendor_buy`, `buy_back`, `repair`, `potions`, `gamble`,
  `respec`, `vendetta`, `satchel`, `waystone_fare`), and a save writes one `gold` row per reason that moved. Crafting, market, mail
  and trade gold keep their own rows. The starter purse is not in the ledger.
- **Rollup (P22).** Job `characters.economy-daily` (minute 10 of every hour, on the worker) rebuilds yesterday and
  today (UTC, by the time the save was applied) from the ledger, plus a `market_tax` row from the day's sold
  listings. Faucets: `loot`, `quest`, `vendor_sell`, `mail_season`, `mail_gm`, `mail_event`. Transfers, in neither
  total: `trade`, `market_buy`, `market_cancel`, `mail_sale`, `mail_purchase`, `mail_refund`, `mail`. Every other
  reason is a sink. It logs `economy_gold_net` per realm for yesterday. The rollup has no level, so the
  "at level 60+" form of the first target is not measured, and neither is gold per active character.

### 13.9 Level gates and story chapters

Chapters give the progression its shape. Each chapter is a main-quest arc (§12.6) that ends at the band's top.

| Chapter | Levels | Unlocks at the end (flag `chapter_n`) |
|---|---|---|
| 1 Hearthmere and the academy | 1–10 | sorting into a house (§11.4), ring 1 zones, first dungeon, vendor tier 1, salvage and repair |
| 2 | 10–25 | ring 2 zones, crafting tier 1, sockets and gems, PK modes (level 20, §15.2), the marketplace |
| 3 | 25–45 | ring 3 zones, upgrading to +7, world tier II |
| 4 | 45–70 | far zones, crafting tier 2, raids, aspects and imprinting |
| 5 | 70–99 | the rim, the capstone dungeon → world tier III; rifts and keys |
| Endgame | 99 + mastery | tier IV, boss lairs, ladders, seasons (§14) |

- **Hard gates**: a gate to a zone with `min_level` refuses lower characters (message from the gate warden);
  dungeons need level + chapter flag (the flag of the chapter before the zone's own; in chapter 1 zones, chapter
  1's). **Soft gates**: monster levels of the zone band.
- Side quests, bounties and training spots fill each band so a player who skips side content still levels at spots.
- Story beats, names and text come from the story task; the chapter table above is the progression contract.

### 13.10 Story companion (#190)

Every class but the Tamer gets one story companion, Corvin, so solo play has company and a second gear target.

**Unlock.** The side quest `corvin_walks_with_you` (level 8, after `m2_03_through_the_keyhole`, given by
`corvin_waiting`: settle 6 inkbound, then talk to him) sets the character flag `companion_corvin`. The Tamer is
not offered the quest and the sim never gives it the companion (by class key, so another class that sketches
something keeps Corvin). His hits feed no class resource (`on_pet_hit` is for kept pets).

**When he is out.** He follows and fights while the avatar is solo. He **steps back** (leaves the field, keeping his
life fraction) while the avatar is in a party (`party != 0`, wherever its members are), in a duel from the countdown
on, or in an arena room, and returns on the first tick after. He never targets a player and player attacks pass
him by. He falls when he runs out of life or his avatar falls, and gets up 20 s later (the role's `resummon`).

**Roles** (`content/companions.json`, one row each; any time, free; the body keeps its life fraction):

| Role | Fights | Tree: root; two that need it; one that needs either of those |
|---|---|---|
| `guard` | melee, draws threat (`taunt` 2.5) | life +20 %; threat +60 %, armor +40 %; cleave 40 % |
| `archer` | ranged (8 m) | damage +15 %; haste +15 %, life +25 %; pierce 50 % |
| `mender` | mends the most hurt of the avatar and himself, else strikes | healing +20 %; life +25 %, haste +15 %; shield 50 % of a mend |

The threat node multiplies the body's `taunt`; the healing node multiplies a mend.
Tree points come with the avatar's level (1, 18, 28, 40: 4 at most). Each role keeps its own picks, and a role's
tree resets for free.

**Numbers.** Life, damage and armor are the role's `[base, per level]` at the avatar's level. Damage also takes the
avatar's main-attribute multiplier and, like a pet's hit, is a minion hit with the owner's build (#202,
`systems/minions.rs`); life takes its Vigor as a pet's does. Pet stats and bonds do not apply.

**Gear.** Two slots, fed by normal drops: a **weapon** (any weapon base, whatever the class) and a **relic** (a ring
or an amulet). The avatar's level must meet the item's required level. A held item gives
`(10 % + 5 % × rarity rank + 2 % × upgrade) × min(1, ilvl / level)`: the weapon on damage, the relic on life and
armor. Affixes, aspects, sockets and durability do nothing while he holds it; it never wears, never drops at a
death and cannot be traded, listed, salvaged or sold until it is taken back to the bag.

**Runtime.** The body is a companion of the Tamer runtime (`zone/systems/pets.rs`) with `kind` `0x100 + role`, in
its own block of the pool after the pet slots, one per avatar slot, so no pet cap counts it. What is its own is in
`zone/systems/companion.rs` (run right after the pet system). Nothing allocates after the world is made.

**Save (§4.2, §4.4).** `characters.companion` (jsonb, migration `20261201120000_characters_companion.sql`) holds
`CompanionDto {role, nodes: {role: [node]}, down_s, hp}` with content keys; unknown ones drop out and picks the tree
or the level no longer allow are dropped at load. The two held items are `items` rows of the character with `place`
4 (`Place::Companion`, slot 0 weapon, 1 relic). Both ride the full save, so the epoch and `seq` fence of §4.4, the
foreign-uid refusal and the handoff cover them. The shape check refuses another slot or an oversized record.

**Wire.** Five `InvAction`s appended (`CompanionRole`, `CompanionLearn`, `CompanionReset`, `CompanionEquip{bag}`,
`CompanionUnequip{slot}`), answered by `OpResult` like any inventory step. The `PETS` owner section ends with 11
bytes: `flags (1 unlocked, 2 stepped back) · role · picks · free points · hp · weapon % · relic % (u8 each) ·
ready tick u32` (`OWNER_STATE_MAX` 640). `OwnerGear` item slots 56 and 57 are the held items. The body is a
`ZKind::Pet` entity (`EntityInfo` `def` = `0x100 + role`). Its wire id is its avatar's first roster id: only the
Tamer fills those, and the Tamer has no story companion. The companion block is 2240..4032 since #189
(`ZONE_INSTANCE_CAP` 4 032, `RENDER_CONTRACT_VERSION` 4). `ZONE_WIRE_FINGERPRINT` …0019.

**Client.** A one-button frame under the hero plate (where a Tamer's pet frames are) opens one sheet on desktop and
phone: role, tree, the two slots and the bag items that fit. The body is drawn with Corvin's NPC look. His hits
carry `event_flags::BY_COMPANION` (the `FROM_AVATAR` bit, with `TO_MONSTER`; `actor` stays his avatar), so the
client draws them in his own pencil ([skill-effects.md](../content/skill-effects.md) §4.2). A `Damage` or `PetHurt`
event's `b` is what a barrier soaked of the hit.

---

## 14. Endgame: dungeons, rifts, bosses, world tiers, seasons

### 14.1 World tiers

| Tier | Unlock | Monsters | Loot and xp |
|---|---|---|---|
| I Adventurer | start | zone band | base |
| II Veteran | chapter 3 done | + 20 % hp and damage, more elites | + 20 % xp, rarity weights × 1.25 |
| III Nightmare | campaign done (capstone, level 70+) | level max(band, 75), elite affixes × 2 | + 100 % xp, **sacred** items, greater affixes, aspects × 2 |
| IV Torment | level 99 + capstone on tier III | level 99+, bosses' extra phase | + 200 % xp to mastery, **ancestral** items, uniques × 2 |

Every zone room runs the reference's Normal difficulty and the tier's multipliers (`content/tiers.json`) apply on top;
III uses the reference Nightmare's HP and damage factors. A character changes tier at a town statue (only in a safe area); the change is a transfer to the
same zone on that tier (§7). Party members must share a tier to share an instance.

### 14.2 Dungeons and keys

- Dungeons are the reference `dungeon.js` crypts and caves, generated from the instance seed, scaled to the
  party's tier and the dungeon's band; each ends in a boss (§14.4); first clear per chapter dungeon is part of the
  story.
- **Keys** (tier III+): dropped by elites and bosses; a key names a dungeon and 1–3 **key affixes** (content:
  monster buffs and hazards, e.g. "burning ground", "vengeful elites") that raise loot quality. Key affixes are
  stored on the instance (`zone_instances.key_affixes`).

### 14.3 Rifts

- A **rift** is a timed, procedurally generated dungeon run (Diablo greater rift): a random theme and layout from the
  dungeon generator, monster density from content, a 15-minute timer, a progress bar filled by kills (elites more),
  and a **rift guardian** boss at 100 %. Open with a **rift key** (normal rift: rewards, gems) or a **keystone**
  (rift level 1–150, monster hp and damage × 1.17^level).
- A keystone goes down one level (never below 1) when it opens a rift. Success in time: the keystone becomes the
  rift's level + up to 5 (by time left), plus gem upgrade attempts and a legendary chance by level; fail: half
  rewards, no level up. Each run writes `rift_runs` and updates the rift ladders (§14.6) through
  the zone's `Audit`-style effect → queue job `rift.result`.
- Rift instances are mode `rift` (§6.1), party ≤ 5, closed 60 s after the run.

### 14.4 Bosses

| Kind | Where | Rules |
|---|---|---|
| Dungeon boss | end of each dungeon and rift | reference boss rank + 2–3 phases from content (`bosses.json`: hp thresholds, specials per phase from the reference set — leap, charge, cloud, shot, slam, guard — plus adds, enrage timer, arena hazards) |
| World boss | a world event on a schedule per zone (§12.6), 20 min warning on `mmo:world` | every channel of the zone gets one; everyone with contribution ≥ 1 % gets their own loot roll (M9) once per day per boss; hp scales with players around it |
| Raid boss | raid instances (§5.2) | phases with role checks (tank threat, spread, soak), raid-only uniques |
| Lair boss ("uber") | boss lair, summoned with materials from tier III/IV | fixed hard fights, the chase uniques and the season's top cosmetics |

Boss mechanics are data (phase list of behaviour ids with parameters) over the closed behaviour enum (M4).

### 14.5 Seasons

- A **season** lasts ≈ 3 months (`seasons` row). It opens a new realm (M16): players create **seasonal characters**
  that start at level 1 with an empty seasonal stash; eternal characters keep playing in realm 0.
- Each season has a **theme** (one seasonal mechanic: a content feature flag, e.g. a new affix family, a seasonal
  world event, a boss) and a **season journey** (a quest list with cosmetic rewards and a free stash tab).
- Seasonal ladders (§14.6) and the house cup reset each season.
- **Season end** (worker job `season.merge`, idempotent): seasonal characters get `realm = 0`; their stash items move to
  realm-0 mail in batches (the eternal stash may be full); open seasonal listings are cancelled and returned by mail;
  ladders are frozen and rewards (titles and optional soulbound unique mount items from `ladder[].item`, attached to
  the same mail with an `ItemIn` `character_ledger` row in the same transaction as `season_rewards`) are granted by
  mail. Characters online at the merge are kicked
  first (`mmo:kick:*`) so no zone holds a seasonal lease during the move.
- **Writes that race the merge** read the realm under a lock. A journey claim and a GM gift lock the character: they
  land before the merge, which moves their mail, or after it, where the claim is refused (`SEASON_ENDED`) and the gift
  is mailed in realm 0. A seasonal create share-locks the season's row until it commits: it is refused (`NO_SEASON`)
  once the season has merged, and the close takes the same row, then looks again for anything left in the realm.
- Item uids are global, so merged items keep their identity.

### 14.6 Ladders

Boards in `ladder_entries`: level race (first to 99 per class), rift solo per class and rift party (level, then time),
arena per bracket (rating), house cup (sum of house points), mastery. Written by worker jobs from the save ledger
(`level`, `mastery`), `rift.result`, the arena result sink and house points.
`GET /v1/mmo/ladders/{board}?realm=&class=` serves the top 1 000 of one realm (cached 60 s). Ladder rewards are titles
and cosmetics only. What is built is in §14.8: the arena and house cup boards are not served here yet.

### 14.7 As built (P24)

The sim code is `zone/systems/endgame/`; the numbers are `content/{tiers,keys,bosses}.json`
([format](../../content/README.md#endgame)). Reasons are in `docs/decisions.md`.

- **Tiers.** An instance has one tier (`zone_instances.tier`); placement keeps separate channels per tier, each
  counted from 1. The tier sets monster HP, attack, level floor, elite chance, elite affix count and XP, the rules'
  loot tier (item quality, rarity weights, greater affixes, legendary and unique weights), and on IV an extra boss
  phase. Unlocks: II flag `chapter_3`; III flag `chapter_5` (the story's capstone, the Gutter, sets it) and level 70;
  IV the same flag and level 99. Tiers open in order. The "capstone on tier III" condition of IV is not checked. The
  quests that set the two flags came with P25 (§14.8).
- **Statue.** `WorldTier{tier}` anywhere in a town's safe area (the statue prop and the tier panel came with P25). It
  is a transfer to the same zone and position; the saved `world_tier` places the character. A saved `tier_unlocked` high-water mark,
  written when the statue is used, keeps a tier open.
- **Keys** (III+). Each avatar that earns an elite or boss kill rolls its tier's `key_*` and `scrap_*` chances. A key
  names a dungeon **theme** (crypt or cave), not a site, has no level and 1–3 affixes, and sits in the character's
  key ring (24 stacks of 99, saved in `journey`; a key that does not fit is lost). `UseKey` arms one; the next door
  of that theme on tier III+ spends it and carries its affixes through the transfer to
  `zone_instances.key_affixes`. A keyed door never joins an instance with other affixes or none; a party member
  without a key joins any of the party's instances on its tier. Every dungeon behind a site door, keyed or not,
  fills 3 s after the first player: 4 monsters in each hall (`monster_rules.delves`, the first one an elite half the
  time) and the theme's boss, unless a boss is already in (a quest's own). Its monsters take the `band` of the
  content zone the door stands in (the node reads it from the `dg:<zx>:<zz>:…` key): trash rolls inside the band,
  an elite leader and the boss stand at its top, and the tier's `level_floor` still lifts them; a door of a zone
  without a band uses its players' highest level. Rifts fill themselves (§14.3); the jail, arenas and event
  instances are not filled. A keyed dungeon's affixes add monster HP and elite
  affixes, death patches, a grudge among elites, floor bursts or less healing, and `loot_bonus` raises magic find.
  The key is spent when the door is used, so a transfer that fails loses it.
- **Boss phases** are monster data (P23). `bosses.json` says which monsters are world or lair bosses. A boss kill in
  a dungeon now raises `ClearDungeon` with the tier and the number of key affixes; it names no site, so an objective
  that asks for one does not count it.
- **World bosses.** The boss spawned by its event starts at one player's HP and grows by `hp_per_player` for each
  player of its level range within 40 units, up to `max_players`; it never shrinks. A player who dealt
  `contribution` of its final max HP gets loot, once per UTC day per boss (saved in `journey`); healing counts for
  nothing. Every channel's zone runs the schedule, so each gets its own boss. `warn_min` before a scheduled start the
  zone sends `BOSS_WARN` to everyone in it; the web client shows it as a sign (P25). **Not built:** the warning on
  `mmo:world` (that topic carries chat text only, so a server-wide notice needs its own message type). A boss
  spawned for one player's quest is a plain boss. Levels follow the authored monsters (Inkwell 10, Grandmother Blot
  22).
- **Lairs.** `Summon{boss}` in town, on `tier_min` or higher, at the boss's level and with its materials (the
  summoner pays). The summoner and up to 19 party members within 30 units who are in town too and meet the level go to
  `lr:<zx>:<zz>:<boss>:<nonce>` (`zone_instances.kind` 6, mode 7, owned by the party): a dungeon terrain with the
  boss alone. A minute after it dies everyone alive is sent to the overworld waystone, as `/enter` does for a
  character saved inside. Each eligible player also rolls `unique_chance` for one more unique.
- **Not authored or built:** the story's per-Study scrap kinds and sources (one `study_scrap` serves all four; the
  Pumice takes four `sealed_corner`s of any Study and no Fair Hand's Nail), the named chase uniques and dyes, the
  key affixes Bleed-Through, Fold and Ghost-Line, Damp's slow (Tide Line is a plain floor burst), and raid-boss role
  checks.

### 14.8 As built (P25)

The sim code is `zone/systems/rift.rs`; the numbers are `content/rifts.json`
([format](../../content/README.md#endgame)). Reasons are in `docs/decisions.md`.

- **Opening.** `OpenRift{how}` anywhere in a town's safe area, on a character whose open tiers reach III
  (`unlock_tier`). A normal rift spends one `rift_key`; a keystone rift spends nothing and lowers the keystone by one
  level (not below 1) at once. Ready party members within 30 units go too, five in all. The instance is
  `rf:<zx>:<zz>:<level>:<nonce>` (`zone_instances.kind` 5, mode 11, `rift_level` set, owned by the party). Its crypt
  or cave layout follows from the instance seed. Placement files every rift under tier 3, so one party meets in one
  instance whatever tiers its members play; the node runs it on `rifts.json` `tier`.
- **The run.** 3 s after the first player arrives, each hall fills with `hall_pack` monsters of the theme and the
  15-minute clock starts. A keystone level multiplies monster HP and attack by 1.17^level. A kill adds 1 point and an
  elite 4; the bar is full at 75 % of the points that were placed. The theme's boss then comes to the boss room.
- **Clear and close.** The guardian's death pays every avatar in the instance: gold, two first-grade gems, up to three
  gem upgrades and a legendary roll that grows with the level. Over the time limit: half the gold, one gem, no
  upgrades, half the legendary chance, no keystone. In time, a normal rift gives keystone 1 and a keystone rift gives
  its level + 1..5 (180, 300, 420 and 540 s left give 2, 3, 4 and 5), up to 150. A better keystone replaces the held
  one; a clear never lowers it. The rift closes 60 s after the clear, or 30 minutes after the clock started, and sends
  those still inside to the overworld waystone.
- **Keys and keystone.** Elites and bosses on tier III or higher drop `rift_key` (2 % and 25 %). The keystone is one
  number in the character's saved `journey`.
- **Result.** The room keeps the characters that ever entered (at most 8) and who is there at the guardian's death.
  It sends one `ZoneEffect::RiftResult` per instance, also when the room closes on a started run that never cleared;
  the host queues job `rift.result` for `bins/worker`. `rb_mod_characters` records `rift_runs` (a repeated job
  changes nothing) and, for a keystone cleared in time, one `ladder_entries` row for each member present. The run is
  solo when only one character ever entered it, else party. A member keeps one best row per board: higher level,
  then shorter time. Normal and late runs rank nowhere.
- **Ladders.** `GET /v1/mmo/ladders/{board}?realm=&class=` (signed-in member) serves `level-race` (first to level 99),
  `rift-solo`, `rift-party` and `mastery`, ordered by score, then time, then when it was set; `class` filters and
  ranks from 1. The save job writes the level race and mastery rows. Each API process caches a page for 60 s.
- **Capstone quests.** `m4_11_odette_on_the_step` (level 25, from Odette; the Pourer at the Tidestones cairn) sets
  `chapter_2`, which opens the dungeons of the chapter 3 zones and re-inking to +7. `m6_09_not_him` (level 40, the
  Overdraw) sets `chapter_3`, which opens tier II.
  `m8_02_the_gutter` (needs `chapter_3` and level 70, the Margin) sets `chapter_4` and `chapter_5`, which open III at
  level 70 and IV at 99. `chapters.json` now names `dog_ears_done` as the done flag of the 70–99 chapter, so
  `chapter_5` means only the capstone. No quest sets that new flag yet.
- **Town and web.** Each town has a tier statue and a rift obelisk (`PropId` 33 and 34, in the Rust terrain and the
  pencil renderer). Clicking one opens its panel. The web client also has the ladder panel, the rift bar and clock,
  and the world boss warning sign, all through `t()` in English and Vietnamese. The panels read `ENDGAME`; the client
  repeats `unlock_tier` and the tier requirements only to word its hints, and the server decides.
- **Not built:** the arena and house cup ladders on this route and a `rift_runs` read API. Rift key affixes, ladder
  rewards and the seasonal freeze came in P26 (§14.9).

### 14.8a Weekly rift (#198)

The numbers are `content/rifts.json` `weekly` ([format](../../content/README.md#endgame)); the reasons are in
`docs/decisions.md`.

- **One rift a week.** The week is the sim's `week_of` (Monday 00:00 UTC, the reset of weekly counters).
  `rift::weekly(world seed, week)` hashes the two into the dungeon seed, the theme and `weekly.affixes` key affixes; the
  level is `weekly.level` (20). Every party that opens it that week runs the same layout, theme, level and affixes; the
  next week another. A sim test holds this.
- **Opening.** `OpenRift{how: 2}` at a town obelisk, with the same tier rule as any rift. It costs nothing and
  never touches the keystone. Party members go along. The instance key is `wr:<zx>:<zz>:<week>:<level>:<nonce>`
  (kind 5, mode 11, under tier 3 like every rift), built by the host from `rift::weekly` instead of the key hash.
  The owner message's `rift_state` carries `WEEKLY` (0x40) so the HUD names it.
- **Clear.** No rift rewards and no keystone. The first clear of the week pays the chest (`weekly.gold` and
  `weekly.gems` first-grade gems), rolls a torn page as a rift chest (§13.4) and sets the weekly counter
  `weekly.counter`; later clears that week pay nothing. A weekly clear raises no `RiftCleared` quest event.
  The own `RIFT` quest event's `other` carries bit 0 in time, bit 1 weekly, bit 2 the chest paid now.
- **Ladder.** `rift.result` carries the `week`. A run cleared in time by one character (solo) puts a row on board
  `10000 + week` of `ladder_entries`, ranked by time (the level is the same for all); a party clear ranks
  nowhere, and nothing reaches the keystone boards. A result that arrives over 40 minutes after the week's end (a rift lasts at most 30) is
  recorded but ranks no more. `GET /v1/mmo/ladders/weekly?realm=&class=&week=` serves the board (`week` defaults to
  the current one, never a future one), overall or per class.
- **Rewards.** Job `rift.weekly-rewards` (every 5 minutes on the worker) looks at the last four closed weeks. For each
  realm with a row, the top `weekly.top` (10) of the overall board get the title `weekly.title` by mail, once
  (`season_rewards` `weekly:<week>`, the realm in `season`). A realm's week with any such row is skipped by later
  runs, so the winners are fixed when it is first paid.
- **Web.** The obelisk panel has the weekly button and its rules, the ladder panel a `weekly` board (this week), the
  rift bar says "Weekly rift", and the clear toast names the chest.

### 14.9 As built (P26)

The code is `rb_mod_characters` (`app/season.rs`, `infra/season.rs`); the seasons are content
(`content/seasons.json`, [format](../../content/README.md#seasons)), mirrored for the API in
`domain/season.rs`. Reasons are in `docs/decisions.md`.

- **Seasons.** Realm 0 is eternal; realm `n` is season `n`, and `seasons.id` is that number. Job `season.merge`
  (worker, every 5 minutes) writes the content seasons into `seasons` first; a frozen or merged row is not rewritten.
  Season 1 is `season_embers` (2027-01-04 to 2027-04-05). `GET /v1/mmo/seasons/current` (signed-in member) serves
  the season that has started and not ended, or `null`.
- **Seasonal characters.** `POST /v1/mmo/characters` with `seasonal: true` creates the character in the live
  season's realm (`NO_SEASON` between seasons). The title screen's Seasonal card opens when a season is live.
- **Realms never mix.** A seasonal character and an eternal one are in different realms, and every shared space
  checks it. Placement files instances per realm (from the character row). A party invite or accept across realms
  is `REALM_MISMATCH`. A trade pair across realms is refused by the save (`realm_mismatch`, a flag) and the items
  given come back by refund mail. The market buys and escrows only inside the character's realm.
- **Journey.** Each season lists goals (`level`, `world_tier`, `mastery`, `keystone`, with a target, gold and an
  optional title); text `season.<season>.goal.<id>`. `GET /v1/mmo/characters/{id}/season` shows a seasonal
  character's goals with its progress. `POST …/season/claim {goal}` mails the reward once (a `season_rewards` row):
  the gold, and the title through the mail reference `title:<key>`, granted when the mail is taken. A goal not
  reached is `NOT_REACHED`, a second claim `ALREADY_CLAIMED`, an ended season `SEASON_ENDED`. The title screen has a
  Journey card for each seasonal hero.
- **Season end.** From `ends_at`, a seasonal character's lease is refused (`SEASON_ENDED`) until it is merged, and
  `put_ladder` writes nothing more for that realm. The job then runs, once per ended season and safe to repeat:
  1. **Freeze** (once, `seasons.frozen_at`): the top of each rewarded board (season 1: the level race, the solo rift
     board per class, the party rift board and mastery) gets the board's title by mail in the season's realm, recorded in `season_rewards` (one per board and character).
  2. **Kick:** a seasonal character online is kicked (`mmo:kick:*`, reason `season_ended`; the node closes it with
     `MatchEnded`), and its account waits for the next run.
  3. **Merge**, after a 10-minute grace for the kicked saves, per account (at most 500 a run), in one transaction:
     the open listings of the realm are cancelled and their items returned by mail; the characters, their items and
     their mail move to realm 0 (new epoch); the seasonal stash comes by realm-0 mail, 8 items a mail, to the oldest
     live seasonal character (else the oldest eternal one).
  4. **Close** (once, `seasons.merged_at`), when nothing of the season is left: the house cup closes. The houses'
     points go to `house_cup_seasons` (with their rank), the points reset to 0, and each character of the winning
     house that scored gets the cup title (`ember_cup`) by mail.
- **Rift key affixes.** A keystone rift runs 1, 2 or 3 `keys.json` affixes from level 5, 10 and 20
  (`rifts.json` `affix_levels`). They are picked from the rift's key, so a rebuilt room runs the same ones. They are
  applied in the room build, like a dungeon key's affixes, and are not written to `zone_instances.key_affixes`.
- **Item uids** are stored as their 64 bits (`bigint` reinterpreted), so blocks from 2^23 round-trip
  (`20261129000500_characters_item_uids.sql`).
- **Not built:** the theme's seasonal mechanic (season 1's theme is text only); a free stash tab and cosmetic
  rewards; the cup XP buff; a journey panel in the game HUD (it is on the title screen). After a merge, an account can hold more than 8
  eternal characters.

### 14.10 Nemeses (issue 197)

An elite that kills a player in the open world comes back for that player. The code is
`rb_sim_world::zone::systems::nemesis`; the numbers are content (`content/nemesis.json`,
[format](../../content/README.md#endgame)).

- **Made.** When an elite (not a normal monster, not a boss, not a personal quest monster) kills an avatar in PvE in
  an overworld zone (no rift, no dungeon), the character gets a nemesis record: the monster row, its level +
  `levels` (2), its elite affixes plus `extra_affixes` (1) more, two name halves (`nemesis.first.<n>` and
  `nemesis.second.<n>`, picked by the zone's spawn RNG), the zone, and an end time `days` (7) after the kill.
  The elite that killed stays an ordinary elite; the nemesis itself first appears `respawn_s` (90 s) later.
- **Stored per character.** The records are in the quest log (`QuestLog.nemeses`, at most `max_active` = 3, at most
  3 by code) and saved in `journey.nemeses` (`JourneyDto`, JSON, no migration). A fourth kill replaces the record
  that ends first. A record whose monster or zone no longer exists in the content is dropped on load and kept in the
  save as it was.
- **Hunts.** While the character is in the zone of the record, the nemesis appears out of sight (`near` to `far`
  metres, 34 to 52) as a shared elite and walks to the character, which becomes its target; its home follows the
  character, so the leash never pulls it back. It is not a personal monster: every other player sees and may fight
  an ordinary elite. It leaves (and comes back after `respawn_s`) when its owner dies, goes out of reach or leaves.
- **Kills again.** If it kills its owner again it gains `levels` once more, stays in the world as an ordinary roaming
  elite, and the nemesis comes back `respawn_s` later.
- **Slain.** Slain with the owner's kill credit (`combat::earns_kill`), the record is cleared and the owner gets an
  item of `reward_rarity` (rare; legendary with `legendary_chance` 25 %) at the nemesis's level, owned by the owner,
  plus `gold` (250); the character counter `nemeses_slain` goes up by one, and at `title_at` (3) the title
  `nemesis_bane` is granted. Slain without the owner's credit, it drops what an elite drops and comes back after
  `respawn_s`.
- **Expires.** After `days` the record is cleared; a hunter still in the world becomes an ordinary roaming elite.
- **Only the owner knows.** Quest events `NEMESIS` (code 27; `other` born 0, stronger 1, slain 2, gone 3; `a` the
  entry; `b` the monster row) go to the owner. The owner state's `ENDGAME` section carries the three entries
  (`monster u16 · level u8 · first u8 · second u8 · wire id u16`, wire id `0xFFFF` while it is away). The owner's
  client names the nemesis on its target frame, rings it in crimson on the minimap (kind 9) and shows a toast for
  each event.
- **Not built:** a nemesis panel (the list with its zone and days left); a world map mark for a nemesis out of
  view; a nameplate over the figure (the target frame has the name); a nemesis in a dungeon or a rift.

### 14.11 Ink flood (issue 196)

A timed takeover of one overworld zone of each level band: a dense farming loop that brings players of a band to the
same place. The code is `rb_sim_world::zone::systems::flood`; the numbers are content (`content/ink_flood.json`,
[format](../../content/README.md#endgame)).

- **Schedule.** It runs on the world event scheduler (§12.6: the same `every` schedule, checked once a second). Each
  band has its own offset, and occurrence `n` floods zone `n mod len` of the band's list. Four bands, every 180
  minutes at offsets 15, 60, 105 and 150 (UTC), for 30 minutes; no two floods run at once. Which zone floods and where
  its chests stand follow from the clock, the content and the terrain alone, so every channel and world tier of the
  zone agrees, and a room made during a flood takes it up.
- **Announcement.** 10 minutes before each flood, **every** zone room tells its players, so the whole world hears it
  (the audience of `mmo:world`, §11.1): a `INK_WARN` quest event (code 28; `other` the zone, `a` the band, `b` the
  minutes). The client shows a toast and a line in the chat log. Nothing is published on the social bus. A player who
  joins after that minute gets no announcement.
- **Where.** The open world only: not a rift, a dungeon or an event instance.
- **Denser.** While flooded, the ambient cap per avatar is × 1.5 and each ambient pack has 1 more monster; each
  training spot keeps 2 more packs of 2 more monsters; the chance a pack is led by an elite is + 15 points. The
  monster pool (768) and the spots' `channel_cap` (320) are unchanged and still bound it. Packs already out stay as
  they are, and what the flood added goes the usual way after it (cleared or deserted).
- **Ink drops** are a number on the character, never a bag item or a drop on the ground. A monster pays every hero
  who shares its kill (`combat::earns_kill`, as xp and loot): normal 1, elite (and champion) 6, boss 30. A quest's
  personal monster pays nothing.
- **Ink chests.** 6 per flood, around the training spots (1 to 4 spot radii from a spot's centre, on open ground, at
  least 40 m apart). A hero within 4 m pays 60 ink drops and picks a slot (every item slot but the mount): the chest
  drops that hero an item for it, usable by the class, at the hero's level held inside the zone band, on the
  instance's world tier: legendary 12 %, rare 48 %, else magic. Each hero opens each chest **once per flood**. Refused,
  with nothing taken: not enough ink, out of reach, already opened, no flood or no such chest.
- **Reset.** The ink drops and the opened chests end with the flood, and the player is told so (on the flood plate, on
  the start and on the end). They are saved with the character (`journey.inkFlood`: the flood's start minute, the ink
  and the opened bits; JSON, no migration), so a zone change or a relog during the flood keeps them. Ink saved from
  another flood counts for nothing.
- **Wire.** `Action::InkChest { chest, slot }`; the `ENDGAME` owner section ends with the flood here (end tick, ink,
  opened bits, chest count and 6 positions in half metres; `OWNER_STATE_MAX` 640). Quest events `INK` (code 29;
  `other`: 0 started and 1 ended, to the whole zone; to the asker 2 opened, 3 not enough ink, 4 far, 5 already
  opened, 6 nothing).
- **Client.** A plate with the time left, the ink drops, the unopened chests and the reset warning; beside a chest, a
  sheet with the slot buttons; the chests as figures in the world; on the minimap an ink wash and a ringed ink blip
  per unopened chest; on the zone map a wash over the zone and a mark per unopened chest.
- **Not built:** a world map or a list of the floods to come; the announcement for a player who joins inside the
  warning window; a flood in a zone's dungeons.

### 14.12 Golden hour

A daily peak hour that brings players online together. The code is `rb_sim_world::zone::systems::golden_hour`; the
schedule, duration, multiplier and boss times are content (`content/golden_hour.json`,
[format](../../content/README.md#endgame)).

- **Schedule.** Daily 13:00–14:00 UTC (20:00–21:00 Vietnam time), driven by `content/golden_hour.json` (`schedule`,
  `duration_s`, `warn_min`, `xp_mul`, `bosses`). `active_at` and `xp_mul_at` are pure functions of the UTC clock and
  content, so every room, channel and world tier agrees and a room created in the middle of the hour takes it up
  immediately without a late start notice.
- **Kill XP and rested bonus.** While active, monster kills pay `xp_mul` (1.5×) to every avatar at every level
  (including mastery XP at level 99). Quest XP, gold, drop rates, discovery XP and meditation XP do not change. When
  combined with `rested_xp` (§13.1), the bonuses are additive on base kill XP (`round(base × 1.5) + min(base, rested)`
  = 2.5× total), and `rested_xp` drains 1:1 against base XP rather than 1.5× faster.
- **World boss.** Inside the hour, `the_inkwell` (`content/events.json`, `content/bosses.json`, open normal-PK zone
  `larkmeadow` reachable by road or waystone from level 10) is scheduled via `events::minute_due` twice daily at 13:15
  and 13:40 UTC (`start_scheduled`, once per scheduled minute). Existing event schedules (including `the_inkwell`'s
  4-hour 14:00 UTC run, the ink floods and Sunday 13:00 UTC `the_hanging`) are unchanged.
- **Notices & wire.** Every room emits `quest_code::GOLDEN_HOUR` (code 30) 10 minutes before start (`WARN`), at start
  (`STARTED`), at end (`ENDED`) and when a golden hour boss spawns (`BOSS`, naming event and zone). `OwnerEndgame`
  carries `golden_hour_end` (end tick, 0 outside the hour) to `ZONE_OWNER.GOLDEN_HOUR_END_TICK`.
- **Client.** A small, non-interactive plate under the minimap (`GoldenHourSign`; on the minimap's foot on `body.touch`)
  shows the multiplier and time left; notices show times in the player's local time zone;
  the Character sheet lists the active golden hour kill XP bonus; the Journal's Repeatable tab and the site guide list
  the daily schedule.

---

## 15. PvP and PK

Switchable PK modes in the spirit of classic Vietnamese wuxia MMOs, with our own rules. All checks are
server-side in `zone::systems::pvp`; the client only shows colours and the mode button.

### 15.1 Modes

| Mode | Can damage players who are … | Notes |
|---|---|---|
| **Peace** (training) | nobody | default; can still be attacked by Free-kill players and vendetta hunters outside safe areas (that attack is unlawful, §15.3) |
| **Party** | not in my party and not in Peace | |
| **Guild** | not in my guild (and, if my guild has a faction, not of my faction) and not in Peace | |
| **Faction** (house) | of another academy house and not in Peace | needs a house (§11.4) |
| **Free-kill** (massacre) | anyone except my party, wanderers (§11.7) included | name turns orange while in this mode; every kill of a non-hostile is unlawful |
| **Vendetta** (targeted) | one named character for 30 min, whatever their mode | an action, not a mode: costs gold, 3 per day, needs level ≥ 30, lasts until the kill or the timer; shown to the target |

`can_damage(att, def, area)` order: area policy (§15.4) → level protection (§15.2) → duel/arena pairing → vendetta
pair → attacker mode vs defender (table) → aggressor flag on the defender (anyone not in Peace may hit an aggressor:
self-defence). The same check gates area skills, so splash never hits a protected player.

**Mode switching.** Peace → any combat mode takes effect after 10 s (a channel bar, cancelled by taking damage).
Any combat mode → Peace needs 60 s with no PvP action and no aggressor flag. Other switches: 10 s cooldown. Changing
mode inside a safe area is instant. The current mode and its since-tick are saved.

### 15.2 Protection

- Characters below level 20 cannot enter a combat mode and cannot be damaged by players (arena and duel excepted). The
  client never picks one by itself, and a blow aimed at one shows a line that says why nothing happens
  (`pk.belowLevel`, at most every 6 s).
- Respawn protection: 5 s invulnerable and untargetable by players after a respawn, cancelled by attacking.
- Level gap: outside war zones, a lawful kill of a target 20+ levels lower gives no rewards and counts for the
  kill-farming detector (§16.4).

### 15.3 Lawful and unlawful kills, PK points, names

- A kill is **lawful** when the victim was hostile to the killer under the victim's own mode, or was an aggressor,
  or was a vendetta target of the killer, or it happened in a war, arena or duel context. Otherwise it is
  **unlawful**: `pk_points += 1` (Free-kill on a Peace player: +2).
- **Aggressor flag** (orange, 60 s): set when you damage a player who was not hostile to you. It makes you a
  lawful target for anyone not in Peace.
- **Name colours** (`EntityInfo` + the `ZEntity` red flag): white 0 points, orange aggressor, red 1–4, dark red ≥ 5.
- **Decay**: −1 point per 2 h *online* outside jail (`pk_decay_s` counter, saved), or through penance quests.

### 15.4 Area and zone flags

`content/zones.json` and area data set a PvP policy per area: `safe` (towns, markets, waystone rings, quest hubs: no
player damage, guards present), `normal` (modes apply), `war` (faction territory during a war: other factions are
always hostile, no PK points), `pve` (dungeons and raids: no player damage), `arena` (arena instances: teams only),
`duel` (a duel ground, area kind `duel`: only accepted duels hurt, §15.12).
Entering a safe area while flagged keeps the flag; red names (≥ 3) are refused by waystones, town vendors and the market clerk.

### 15.5 Death penalties

| Victim state | Penalty |
|---|---|
| any, killed by a monster | reference rule: drop part of the carried gold as a satchel at the death point (personal), respawn at the last waystone |
| white, killed by a player | gold satchel only (personal); no xp loss |
| red (1–4) | lose `pk_points × 1 %` of the level's xp (never below the level), 10 % × points chance per equipped non-bound item to drop it as loot, the killer's for 30 s and then **public**, lasting at least 10 min (max 2 items) |
| dark red (≥ 5) | as red with 50 % max chance and up to 4 items; plus jail (§15.6) when killed by a guard |

Bound items (`items.bound`) never drop. A dropped item keeps its uid; its owner changes on pickup (ledger `pk-loot`).

**An item that changes hands on the ground** (this gear, and what a player throws out, M9). The drop remembers the
character that had it. When another one picks it up, that avatar's record gets a `pk-loot` row (the uid, when, who had
it) and saves in the same tick; the row lets the save move the uid from the giver's rows (§16.3) and travels once, so
every later save of the lease waits for that one (§4.4). An avatar holds at most 16 rows no save took; past that the
item waits on the ground. The queue may bring the two characters' saves in any order: the giver's newer save first
deletes the row and the taker's inserts it; an older save of the giver that still lists the item leaves it with the
taker, or wherever it went from there (a trade, the market), and applies the rest; of two pick-ups the newer one owns
it, and a pick-up after a trade beats the trade's save, which still pays. An item sold or listed before the save of its
pick-up goes to the taker first. The ground itself is never saved: an item that lies
there when the node dies or the room closes is gone once its thrower's next save is in, as any drop is.

### 15.6 Guards, jail, penance

- Town guards (NPC role `guard`, behaviour `guard`) attack red names ≥ 3 on sight inside safe areas and hit hard.
- Killed by a guard at ≥ 5 points → transfer to the **jail** zone (`zone_key jail`), sentence = 10 min × points of
  online time; points decay faster there (−1 per 10 min). Leaving early: a jail penance quest chain
  (`kind: pk`, gather and deliver) that removes points.
- Penance shrines outside towns offer daily `pk` quests (−1 point each) to anyone red.

### 15.7 House wars and territory

- Some zones are **territories** (`zones.json` `territory: {window, hooks}`): a level window of their own and up
  to three capture points. The owner house is stored in `zone_state` under the key `territory`
  (`owner`, summed `score`, the war that decided it).
- A weekly **war** world event (`events.json` `war`) runs in every territory at once: its members (a house, a level
  inside the window) fight under `war` policy across the whole territory, everyone else keeps the zone's own rules.
  Capture points (`Interact` + hold), points held and kills score for the member's house; members also earn personal
  `EventScore` tiers. The highest summed score takes the territory; a tie at the top goes to the holder when it is
  one of the tied, and otherwise nobody takes it. The owner house gets a buff in that zone, house points for the cup
  (§11.4) and a share of the zone's vendor and market tax (taken out of circulation otherwise, §13.8; **not built**:
  §15.11).
- Wars run on every channel of the zone; scores are summed by the API. Each channel reports **its totals so far**
  (not deltas, so a lost or repeated job changes nothing) with the job `zones.war-score`; after the war a scheduled
  worker job sums them, writes the owner and publishes it on `mmo:world`.

### 15.8 Duels and arena

- **Duel**: `DuelInvite{target}` / answer, both within 10 units, outside safe areas or both in a duel ground; 3 s
  countdown, ring of 20 units (leaving it loses), ends at 1 hp (no death, no penalty, no PK points).
- **Arena**: matchmaking modes `arena1` (1v1), `arena2`, `arena3` in `rb_mod_matchmaking::domain::mode::MODES`
  (and the other mode tables). The match runs in an arena `ZoneRoom` (mode 8–10) with gear normalised to the
  arena's item level (`progression.json`); result → `arena.result` job → `arena_ratings` per team size (Elo,
  K = 32). A matched player takes a character in with `POST /v1/mmo/arena/enter {characterId, matchId}`; the room
  saves nothing, so `/enter` afterwards finds the character where it left.

### 15.9 Persistence of PK data

Saved with the character: `pk_mode`, `pk_points`, `pk_decay_s`, aggressor flag (not saved: it expires), active
vendettas (`pk_vendettas`), PvP tally. Every player kill is a `PkKill` effect → `pk_kills` row (killer, victim,
zone, lawful, reason) through the save job (§4.4).

### 15.10 As built (P27)

- **One module.** `zone::systems::pvp` holds the per-avatar `PvpSlot` (mode, pending mode and channel, cooldown,
  idle, aggressor, protect, decay ticks, save key, guild, vendettas, duel, guard timers, jail flag) sized in
  `ZoneWorld::new`; the step runs after statuses. Points stay in `QuestLog::pk_points` (penance rewards write them).
  Every player hit goes through `pvp::hit_avatar`, which calls `can_damage` first, so area skills and missiles obey it.
  Statuses on players: §15.13.
- **Policy where the avatar stands:** a dungeon, raid or the jail is `pve`; `life.safe` (a town site's ring, a
  waystone ring, a `safe` content area) is `safe`; then a running event's area, a content area's `pvp`, the content
  zone's `pvp`; else `normal`. Hearthmere (`ow:0:0`) is `safe` (among players: a Scraper hunts there outside the town, §11.9); Hoarwood's `standing_stones` area is `war`.
- **War:** two players of different houses can always hurt each other, Peace included, and their kills give no
  points and no death penalty. Arena matches pair the two sides (P28, §15.11).
- **Faction mode** needs a house (`QuestLog::house`); the guild table uses the guild id the ticket gives
  (`guild_house` is the guild's declared house since P28).
- **Mode switches:** in a safe area every switch is instant and skips the cooldown. Peace → combat channels 10 s
  (`PkMode` event flags 1; taking damage cancels it, flags 2); combat → Peace is refused (`ENGAGED`) inside 60 s of
  the last PvP hit or while flagged. Below level 20 a saved combat mode loads as Peace.
- **Kills:** unlawful +1, Free-kill on Peace +2; lawful reasons `HOSTILE`, `AGGRESSOR`, `VENDETTA`, `WAR`, `ARENA`.
  A lawful kill outside the level gap sends a `PvpKill` quest event (`b` 1 when the houses differ). Up to
  `MAX_KILLS` (32) kills per tick are recorded; a save carries the last 8 (`PK_KILLS_KEPT`) as `pk_kills` rows.
- **Death penalties** (§15.5) run on any player or guard kill of a red name: `points %` of the level's xp, and
  `10 % × points` per equipped non-bound item (cap 100 % and 2 items when red, 50 % and 4 items when dark red),
  dropped as loot for the player killer alone for `PK_PRIORITY` (30 s), then public (at once for a guard; at once
  too if the killer leaves), lasting at least `PK_LIFE` (10 min). Monster kills keep the reference rule.
- **Guards:** a content NPC of role `guard` or a site `warden` within 14 units of an outlaw (≥ 3 points) standing in
  a safe ring strikes after 2 s in sight, then every 1 s, for 20 % of max life. Killed by a guard at ≥ 5 points →
  `TransferOut` to `ZoneTarget::Jail` on the first alive tick after the respawn.
- **Jail:** content zone `lockup` (`jail: true`) on the `jail` zone key, `zone_instances.kind` 4, a dungeon room
  (mode 6) on one fixed crypt layout. `pvp` is `pve`; points decay every 10 online minutes; the exit refuses
  (`SENTENCE`) while points > 0. Penance: warden Mottram's `jail_sheet` quest (survive at the desk, then talk) and the
  daily `penance` quest (−1 point) of Bram, Hearthmere's warden (the content has no shrine NPC yet).
- **Outlaws** (≥ 3 points) are refused by waystones (`TransferRefused` `OUTLAW`) and vendors in a safe ring (an `OpResult` event, code `Outlaw`),
  and by the market clerk and the mailbox (P21).
- **Duels:** invite within 10 units outside safe and pve areas; a 30 s invite; 3 s countdown; a 20-unit ring around
  the midpoint (leaving it loses); a hit that would kill stops at 1 hp and ends the duel (`WON`); no points, flags or
  penalties.
- **Vendettas:** level 30, 500 gold, at most 3 live and 3 declared per UTC day (the day count is not saved: a relog
  resets it), 30 min of wall clock (`set_clock`), keyed by the target's character key so they survive a relog of
  either side. Saved in `pk_vendettas` (`VendettaDto`), restored through `PvpRestore`.
- **Auto-target (client).** In PK the client's pickers (Attack, the skill keys, Tab) take hostile players as well as
  monsters, the duel opponent first (client.md §9.5): from the zone flags (`AGGRESSOR`, `SAFE`, `PARTY`), the hero's
  PK mode, the duel and the vendettas the hero declared this page (the vendetta event, kept 30 min; a reload forgets
  them). The server is unchanged and still decides every hit.
- **Heal gate (P7):** a recompile that raises max life adds the difference to hp only when the avatar is not engaged
  (aggressor, a PvP hit in the last 60 s, or a duel fight), so a gear swap is no free heal in PvP.

### 15.11 As built (P28)

- **Content (format 10).** `zones.json` `territory {window [min, max], hooks [[x, z] from the zone centre]}` on the
  story's 15 territories; one `events.json` row `the_hanging` (`war`, Sunday 13:00 UTC, one hour, all 15 places,
  each on a zone-shaped `wall_<zone>` area); `houses.json` `holding` (a status per house); `progression.json` `cup`
  (points per quest, event tier, rift, war kill) and `arena` (item level, wait, countdown, fight).
- **War (`zone::systems::quests::war`).** It is the P23 run of a `war` event. A channel made while the war is on
  starts it at its scheduled minute, so every channel has the same war key. A capture is `Quest(Use {object:
  banner})` within `radius` of a point, then `capture_s` standing there; any hit breaks it. A capture scores
  `capture_pts` only when the point was unheld or held `retake_s`, and at most once per `cooldown_s`; a point held a
  full minute scores `hold_pts`; a kill of another house scores `kill_pts` unless that victim scored within
  `victim_s`; all points at the end score `full_pts`. Personal tiers use the event's `scoring`. Quest events
  `CAPTURE` (21) and `CAPTURED` (22) report the steps.
- **Policy** is by membership, not place: `pvp::policy` is `war` for a member of a running war (outside safe
  spots), so P27's rules apply to them alone.
- **Reports.** A room sends `ZoneEffect::WarScore` at most every 10 s, when the war ends and when it closes. The
  node queues `zones.war-score` (`territory_wars`, `territory_war_scores`, one row per room, replaced by a higher
  `seq`). `zones.war-settle` (every 30 s) settles wars 90 s after their end in one transaction: the `zone_state`
  `territory` row (fenced by the war's minute) and the cup award (`house_cup_awards`, once per war). Then it writes
  `mmo:territory:<realm>:<zone_key>` and publishes the same `TerritoryDto` on `mmo:world`. A report that arrives
  after settlement is dropped.
- **Owner in the rooms.** A node subscribed to `mmo:world` passes a new owner to its rooms
  (`SocialCtl::Territory`); each join also reads the cache key, which placement rewrites from the database. In the
  territory, members of the owner house carry its `holding` status (Sepia 5 % less damage taken, Graphite +3 %
  critical chance, Chalk +5 % move speed). Status ids above 15 are not on the entity wire, so others do not see an
  icon. `GET /v1/mmo/territories?realm=` lists the holders.
- **House cup.** A finished quest, an event tier, a cleared rift and a scoring war kill add to the character's own
  points: the save carries `cup_points`, applied to `character_houses.points`. Standings add the war awards. A rise
  of reputation still adds its amount (P23).
- **Guild house.** The lease carries the guild's declared house (`CharacterDto.guild_house`), so §15.1's Guild mode
  clause is in force.
- **Arena.** Matchmaking writes a zone spec (`ar:<players per side>`, kind 3) for a formed match; roster slot `i`
  plays on side `i % 2`. The room (`ZoneConfig::arena`, a dungeon layout) admits only the roster, and nobody anew
  once the fight is on. It waits 30 s (a side missing then: no match, no rating), counts down 5 s, and fights until a
  side has nobody standing or 300 s pass (then more standing, then more life, else a draw). One life; no doors; worn
  items at item level 60 without upgrades. **Nothing is saved**: no save, trade pair or handoff leaves the room. A
  rated result is queued as `arena.result` (idempotent by match id); a side is rated at its mean.
  `/mmo/arena/enter` asks for level 20.
- **Not built:** the vendor and market tax share (the market's tax is a realm-wide sink with no house treasury, and
  vendors levy none: it needs a design); the cup XP buff (the season-end cup reward and reset are P26, §14.9);
  arena and war UI, and a war
  score on screen (a later UI task: `ZoneWorld::war_report` and `war_points` are not on the wire); the story's
  Keeper, war channels with a `pve` channel for the rest, respawn outside the zone, the winner's extra reputation
  and title, per-Studio holding flavours (spawns, repair, ghost-shops) and Circle emblems.

### 15.12 Duel grounds and refusal reasons

- **Content (format 19).** Area kind `duel` and PvP policy `duel` go together (the validator refuses one without
  the other). A duel ground is a circle of radius 6 to 24 that overlaps no other placed area or spot of its zone.
  A zone whose own policy is `safe` must have one, so a level 1 player can always duel; `duel` is never a zone's or
  an event's policy. Hearthmere's is `hearthmere_duel_ground` at (-36, -64), radius 10: south-west of the square, 30
  units off the road and clear of every story spot. Other zones are `normal` outside their towns and need none.
- **Inside** (`pvp::can_damage`): when either side stands in a `duel` area, a hit lands only when both do and they
  are in a running duel with each other. Open PK, vendettas, aggressor flags, PK points and area skills on anyone
  else do nothing there; mode switches are instant, as in a safe area. Duels keep their own rules (§15.10): no level
  floor, they stop at 1 hp, no points or penalties.
- **Invite and accept** both need inviter and invitee inside the same kind of place: both in a duel ground, or both
  outside safe and `pve` areas. A refused accept keeps the invite open, so the invitee can step in and accept again.
- **Leaving loses.** A duel accepted in a duel ground (`Duel::ground`) ends the moment either duellist stands outside
  a `duel` area: the one who left loses (`end_duel`, a `WON` event for the other), as with leaving the 20-unit ring.
- **No spawns.** `spawner::clear` refuses any point within 6 units of a duel ground, so no monster spawns or respawns
  inside; a monster can still chase someone in.
- **Drawn** (`features/mmo/duel-grounds.ts`): a dashed chalk circle on the edge (`story_mark` `chalkDash`), eight
  posts just outside (`story_object` `duelPost`) and a sign towards the town (`duelSign`); a paper blip on the
  minimap (`PencilScene.grounds`); on the zone map a teal ring with crossed blades, its name and "Duels only".
- **Refusal reasons.** A refused PK or duel action sends `PvpRefused` with a reason in its flags, and the client
  says where to go instead (`pk.refused.*`). New codes (no wire change, the field is the same `u8`):

  | Code | Name | Where the player stands |
  |---|---|---|
  | 8 | `SAFE_ZONE` | a zone whose policy is `safe` (Hearthmere), outside its duel ground |
  | 9 | `TOWN` | a town, market or waystone ring of another zone (`life.safe`, or a `safe` area of those kinds) |
  | 10 | `DUNGEON` | a dungeon or raid |
  | 11 | `JAIL` | the jail |
  | 12 | `GROUND` | one side in a duel ground, the other not |
  | 13 | `VENDETTA_LEVEL` | a vendetta below level 30 (was `LEVEL`) |

  `LEVEL` (open PK below level 20) now says where a duel is possible instead. `SAFE` stays for any other safe area.

### 15.13 Player riders (issue 403)

A hit on a player is damage only, unless the skill's row has **`players: true`** (content format 40). Of
the shipped skills the Warden's, the Emberwright's, the Strider's, the Glossator's and some of the Tamer's have it. `zone::systems::riders` is the whole rule; every step goes through `pvp::can_damage`.

| On a player | Rule |
|---|---|
| Slow (`slow`, `chill`, a patch's slow) | 30 % at most. A Chill lands as a slow. One entry whoever it is from: the stronger holds, an equal one renews it, so players' slows never add up |
| Root, stun | 0.6 s at most, after the target's own control reduction, then 8 s in which no player roots or stuns it. A root stops walking and evading, not casting or a movement skill |
| Damage over time (`burn`, `bleed`, `poison`) | `content/pvp.json` `dot` (0.5) of what it deals to a monster, before resistance. Each source, and a monster, has its own entry |
| Marks (`vuln`, `marked`, `annotated`: a debuff without stats, effects or control) | as on a monster, one entry per source |
| Payouts (`consumeDot`, `consumeMarkedPoison`, `riders::payout`) | `pvp.json` `payout` (0.5) of the unscaled rest; only the caster's own. After the blow landed, not before it as on a monster |
| One blow, or one payout, of a skill with `players` | at most 40 % of the target's full life (`riders::BLOW_MAX`), after everything else; the cuts a focused swing (`openFocus`) puts on one player share it. Skills without `players` have no such limit yet |
| One blow of a roster companion of a class with branches | at most 40 % too (`riders::companion_max`); sketch soldiers of other classes and the story companion as before |
| Freeze, taunt, knock, pull, carry, mirage | never |
| Branch shares (format 47) | `branches.json` `pvp`: what a hero of a main branch lands on a player (blows, ticks, payouts, companions) is scaled by `dealt` (0.25 to 2) before the caps above; what it takes from a player by `taken` (0.5 to 1) after them. Monsters never see either |
| A missile's reach | `pvp.json` `reach` (2 paces): a player's missile also hits a player it passes that much wider than their body and its own `radius`, where it passes nearest, so that it takes nothing from whatever stands before. A cast at a player is a point the server aims at once, and nobody can lead it. The client draws the missile as before |

- **What reaches players:** every hit that does today, and with `players` also a `dash` on its way, an armed `trap` (a
  `snare` takes the nearest foe, monster or player) and a `mark` (the player nearest the aim when no monster is aimed
  at; with a `radius` all within it), and a `beam` along its line. `chain` still meets monsters only, so the validator
  refuses `players` there. Of the build's on-hit rules only those that name the skill apply; triggers do not.
- **Credit.** The status keeps its source. A tick is a blow of the source (`pvp::land`): the aggressor flag, lawful or
  unlawful by the same table, PK points, vendetta, quest event, death penalties, and a duel that stops at 1 life. Putting
  a status on is a PvP act too, without damage as well.
- **When the gate shuts, the status ends.** Every 0.5 s `can_damage(source, target)` is asked for each status a player
  put on. If it says no, nothing is dealt and all that source put on that target ends: the source died, went to Peace or
  is on its way to another zone, the target is protected, on safe ground or in the source's party. A source that leaves
  the zone or logs out takes its statuses along at once, so whoever gets its slot is credited with nothing. The end of a
  duel (a winner) takes at once what the two put on each other.
- **Slots.** A player's status takes a free one of the eight and never pushes another out; a full list refuses it. The
  victim's own status, or a monster's, takes a player's place when the list is full.
- **Healing switch.** `pvp.json` `halve_healing` (**off**): healing skills, potions, life on hit and Rewind give half
  to an avatar `pvp::engaged` (a PvP act in the last 60 s, an aggressor flag, a duel). Not regeneration, not Barrier.
- **Wire:** unchanged. The entity's status bits and the owner's status list carried avatars already; a root sets `HELD`,
  which the prediction reads. Numbers of a tick show as damage over time to the source. As for monsters, the client
  draws no status icon.

### 15.14 Class branch mechanics (issue 403)

What the Warden's branches need beside parameters ([class-branches.md](../content/class-branches.md), P3, P4 and P6), built
for the other classes too. The parameters are in [content/README.md](../../content/README.md) (format 42). The
Warden's skills use them; the tests of the rules run on a fixture (`branch_mechanic_tests.rs`).

**Owned tally** (`systems/tally.rs`): per avatar a fixed array of 6 entries: the foe (monster or player), a count, 3 kind bits,
when it lapses. Two writers on one foe do not mix.

- *Write:* a blow adds points, up to the writer's cap. With 6 foes written on, a seventh gets nothing. *Keep:* any direct blow of
  the writer renews the time; it grows by 1 each `tallyGrow` with a blow in it. *Copy* takes the higher count, never a sum.
- *Cash:* before the blow, so that a death does not pass the debt on first. On a monster the payout lands like damage over time
  (past its resistance, not its armor, no crit), at the strength of the collector's damage stats. On a player it lands after the blow
  through `riders::payout`.
- *Move:* when a foe dies its entry goes to the nearest foe of the writer within the `tallyMove` stat, from a player also to another
  player the writer may hurt. Without the stat it is gone. The writer's death or leaving ends all.
- *Players* only with `players` in the skill's row. The gate (`pvp::can_damage`) is asked every 0.5 s; shut, the entry ends.

**Corrections** (the Red-Pen) are the tally's kind bits without points. A blow writes `tallyKind`, or with `kindMissing` the
first kind the foe lacks; a kind that is new on the foe pays the writer `kindGen` resource (`kindGenMax` a cast).

- *Finisher* (`kindClear`): read before the blow. A foe with `kindAt` kinds (1) or more takes `kindMul1`, `kindMul2` or
  `kindMul3` times the blow, twice with `kindTwice` on a full set, and its kinds are spent when the cast's last blow has
  landed. `kindKeep` leaves the one written last; `kindStays` honours the `kindStay` of the cast that wrote one. A foe a
  finisher spent is not written on by it.
- *Move:* `tallyCopy` (also from a `blast` with `targets` 1), `tallyPull` the other way (`pullNone` more damage with nothing
  to take), `tallyShed` takes the first foe's own.
- *Last strikes* (`finals` on a `melee`): after the sweep, every foe within `finalReach` that holds a kind is struck for
  `coefFinal` as a finisher; `finalOne` puts them all on the foe with most kinds; `finalHeal` a foe struck.
- *Set pieces:* `kindReady` gives the cooldown back when a blow completes a set (once a foe in that long), `setHaste` haste for
  it, `kindTrim` takes that off the other writers' cooldowns on a foe that held two, `strokeJump` sends a swing's second cut
  to another foe without that kind, `kindFirstLess` weakens a blow on a foe without any.
- Beside them: `selfRing` (a second circle round the caster), a `melee` with `lineDur` lands as a point mark (`lineStand`
  bursts who stands on it), `formationHaste`, and a `command` that draws a soldier over a kill names its `pet`.

**Placed marks** (`systems/placed.rs`): segments and points with an owner, 4 an avatar in arrays of their own, so nobody fills
another's and the 128 lingering areas stay free. They never block walking.

- 5 times a second each foe's way since the last look is tried against the marks near it: a grid of 8 m cells, rebuilt when a mark
  comes or goes, a quarter of the foes each tick. A foe that stepped into a mark or passed over it takes the burst; one that stands in
  it does not, until it has left. A mark remembers 32 foes for its `crossEvery`. A way over 30 m is a teleport.
- A drag (`haul`) tries its own way at once, so every line passed counts. Players cross only with `players`.
- *Take up* (`pickUp`) puts marks out; laying past the limit takes the oldest. The relay between points (the Storm-Nib) is §15.15.

**Soak memory and brace** (`systems/soak.rs`): a ring of 3.2 s of what a Barrier and a brace kept off, read by `soakMore`, and the
resource rule `on_soak`. A brace takes `less` off blows from the front (the attacker's place decides; damage over time and clouds
are not blows), stops monster missiles and drains the resource. It ends in its shove when its time or the resource is over, on a second
tap once its free time is over or used, and on another cast or an evade. A stun or death ends it without one. Basic attacks wait
while it holds. Walking is free, and turning turns the front. Players get the shove's own damage, never what was soaked.

**Casting while running** (`systems/run_cast.rs`, P5): a skill's `cast_run`, or that of a status the caster holds, is the share of the run
speed the stick walk keeps during the wind-up, in place of 20 %. The share and the number of slowed ticks are fixed when the cast
starts; an evade or another cast ends them. How it is predicted: §9.3. The caster faces its aim for the whole cast and may run
any way. The client draws the legs along the way it runs
(client-side only: [skill-effects.md §4.13](../content/skill-effects.md)).
Every missile that leaves just ahead of its owner also reaches, on its first step, what stands between the owner's spot and
its start. A missile of such a cast leaves from where the caster is then, toward the point the cast aimed at (`aim_again`). A
branch rule `basic_run` does the same for the main branch's basics, which then give no resource.

**Strides** (`systems/stride.rs`): a status may pay by the metre walked on foot while it is held, with a free shot or a stack of another
status. Two such statuses run at once at most. A free shot is no cast: no resource, cooldown or triggers of one. Nothing is sent for it.

**Tethers** (`systems/tether.rs`, P7; parameters in [content/README.md](../../content/README.md), format 45): per avatar up to 5
lines to foes and one shared line to its own companion, in fixed arrays. A line ends when it is stretched too far, after its time,
when its drain cannot be paid, and when either end dies, leaves, changes zone, gets up again, or the monster gives up and walks
home; a line to a player also when `pvp::can_damage` shuts.

- *Hooking:* a monster only when the caster or their party is its target or on its threat table, never an idle one; in range and
  in clear line. A player only with `players` in the row.
- *Drag:* a monster farther than the line is long is pulled after the holder, elites at half speed, round walls and never past its
  leash. Bosses and Stonehide are not moved. A player is only slowed, through the riders.
- *Share:* a blow (not damage over time or a cloud tick) on the caster or the companion gives its part to the other, after the
  receiver's defences and past them for the other.
- *The blow that pays:* the resource rule `on_tether_hit` is for the basic attack on a held monster; its `tetherGen` adds
  to it. A skill's `heldMore` is that share more damage on a held monster.
- *Turn:* `miraged`, and the foe drops its swing and walks to the neighbour it was set on (within 6 m), whoever it fought. As any
  Miraged monster it harms others only with basic attacks.

**The wire** (`ZONE_WIRE_FINGERPRINT` …0020, no new message):

| What | To whom | Bytes |
|---|---|---|
| Tally | its writer, and the highest 4 entries on a player to that player: at the end of the `PURSUIT` section of `OwnerState` | 1 when nothing is written, and 3 an entry (wire id 13 bits, kinds 3, count 7, fading 1), so 29 more at most. Sent when one changes. The time is not sent: `fading` is set under 2 s |
| Mark | every client within 64 m of its start, whoever the owner is: event 50 `Placed` | 22 (28 when it is the tick's only event) when laid or taken up, and again every 2 s while it lies (11 B/s), for who comes near and for a lost frame |

| Running cast | its caster: after the tally in `PURSUIT` | 1 when none runs, 2 while one does (`percent u8 · ticks left u8`). The section is sent when a cast starts whose share or end is new, 15 bytes with the header (`ZONE_WIRE_FINGERPRINT` …0021) |

| Line (P7) | every client within 64 m of its holder: event 51 `Tether` (`ZONE_WIRE_FINGERPRINT` …0023) | 22 when laid or cut, and again every 2 s while it holds (11 B/s a line). Nothing else |

A `Tether` event names both ends, the line's number (0 to 4, 5 the shared one), its rule, the break distance, the skill and the
ticks left (65535: no end). One not told again for 4 s may be dropped. Nobody predicts a line.

A `Placed` event has both ends, the skill, the owner's mark number, the element, the half width and the ticks left, so a mark that burns out or is
replaced needs no message. Nobody predicts a mark: the client draws it from the event. The brace needs nothing: the cast is an
event, and a row may name a status that holds with it.

**Resource switches on the wire** (`ZONE_WIRE_FINGERPRINT` …0027). The owner of an Overheat that holds, of an element count or of
vented points is told them, after the running cast in `PURSUIT`: bit 7 of the running cast's percent byte (a share is at most 100)
says a 6-byte block follows: `hot casts u8 · count | target << 4 · beat element | vent element << 4 (each 0 none, else the element's
number and 1) · window ticks left u8 · freeze lockout ticks left u8 · vented points u8`. Hot casts is 0 without a held Overheat, else
the casts that burned in it and 1. Without any of them: 0 bytes. The section is sent when one of them changes or a timer's end moves.
`OWNER_STATE_MAX` 696. The page gets it as four owner words (`ZONE_OWNER.SWITCHES`); nobody predicts it, and other players are not
told.

### 15.15 Rods, cords, what is laid again, waiting doses and the bursting Barrier (issue 403)

The Bramble's rows use the cords, laying again and waiting doses. Cords count against `reserve_trap`: a spent cord gives
back what a sprung trap does, a cord that stays with `crossBack` at its first crossing, and what a blast with `springHeld`
springs gives back only what it held.

The rest of P4 and P6 ([class-branches.md](../content/class-branches.md)), for the Frost-Ink, Storm-Nib, Kiln and Bramble, with the
upgrade forks of their skills that a parameter covers. Parameters: [content/README.md](../../content/README.md) (format 44). No
shipped skill uses them; the tests run on a fixture (`placed_rule_tests.rs`). All of it is in fixed arrays: nothing allocates in the
tick.

**Rods** (`systems/rods.rs`) are point marks with `rod`, in the owner's 4 slots.

- *Relay:* a chain jumps from its foe through the nearest unused rod that leads on to a foe (by itself, or by one more rod), else
  straight on. A rod is used once a cast and the falloff starts again after it. No foe is struck twice (but see `rodRestrike`),
  so no cast loops.
- A dash flies to the farther rod and pulls it up; a zone cast beside one stays there; a blast's first circles fall on them.
- *Triangle:* when the resource reaches its max, lightning runs once along the sides between the caster and the two newest rods that
  carry `coefTriangle`. Each foe on a side is hit once.

**Lines and cords** are marks. A dash of the owner across a line with `ownCross` is noted per avatar (tick, element of the dash,
skill of the line): the hook for the rules that count it. A cord runs from the aim to the caster's feet, bursts the first `crossMax`
foes once each, and then springs as a trap does. A `crossbar` is two marks that remember, count and go out as one.

**Laid again** (`systems/laid.rs`): for `layAgain` seconds each trap that springs and each mark that spends its `crossMax` is laid
again, `layAgainMax` times in all: with the row's arm time, 0.5 s at least, and its full time. The caster's death ends it.

**Waiting doses:** points of the owned tally with `coefStep` never tick. All of a writer's points on a foe land as a payout when the
foe is caught by a trap of the writer, crosses a mark of theirs, or steps into a zone of theirs with `laid` (from outside: who stood
there when it was dropped or dosed did not step). They land before the blow of what caught the foe. What a point is worth is set by
the writer's latest cast with `coefStep` (the weapon's middle, with that cast's damage stats). A cash pops them as any tally.
On a player the payout goes through `riders::payout` and its caps.

**A Barrier that bursts** (`systems/shell.rs`): a skill with `coefBreak` arms the Barrier it raises. Broken by damage, the caster's own
burn included (a Barrier takes it before life), it bursts around the caster. A Barrier that is spent, runs out, or is raised again from
nothing is disarmed.

**Players** are never moved, pulled or turned; a snap line stuns them in place of the freeze (0.6 s at most, then immune). What a
fork sets off does not set off the same fork again: a fork of lightning does not fork, and what a pull drags over another snag cord
is caught by it but pulled no further.

**The wire:** nothing new, 0 bytes. Rods and cords are `Placed` events (50); a crossbar is two of them in two slots; a rod that moves
is the same slot told again; relayed jumps, the triangle, links and forks are `Chain` events (`other` none between rods).

### 15.16 Footwork and openings (issue 403)

For the Needle, the Wind-Bow and the Storm-Nib; parameters in
[content/README.md](../../content/README.md#footwork-and-openings). The server alone decides them:

- Only walked metres feed the `run` rule and a `loadRun` shot. A cast reads stillness when it is made.
- Openings are one record a monster slot and one an avatar, stamped with ticks; nothing runs per tick for them. Smoke
  (`veilDur`) and the fork timers are walked once a tick, one fixed record an avatar.
- A returning missile stays in the missile pool while it waits.
- **Wire:** bit 3 of the tally's counts byte (§15.14) says an openings block ends the section: `u8` (bit 7 a loaded shot, bits
  0–3 a count) and a wire id `u16` for each foe the owner could take an opening on, the nearest 8 within 24 m. 0 bytes
  without either, at most 17. Event kind 52 (`TurnedBack`, 22 bytes to whoever holds the caster) tells a returning
  missile turning: `x, z` where, `a, b` where to, `value` the flight in ms, `other` the skill, `flags` the element.

**What the player sees.** The block reaches the page as nine owner words (`ZONE_OWNER.OPENINGS`). Each foe in it wears a
mustard seam held by three stitches at its middle, facing the camera, put again every frame like a rank ring. The plate
shows their number beside the resource bar (on the bar itself on a touch page) and an arrow on the string while a shot
is loaded; an avatar that reads no opening is sent none and sees nothing. A missile on its way back is drawn from the
event: the Folded Arrow as its paper arrow ([skill-effects.md §4.13](../content/skill-effects.md)), any other as an
arrow with its head first, which needs none of the skill's own art. Other players see a dash through a foe
as any dash (interpolated) and a loaded shot as the shot it is.

### 15.17 Companion orders (issue 403)

P8 for the Pack and the Great Beast ([class-branches.md](../content/class-branches.md)), with the upgrade forks of Fan Out and
Ram. Parameters: [content/README.md](../../content/README.md) (format 46). The Tamer's rows use them; the tests of the rules
run on a fixture (`order_tests.rs`). Code: `systems/pets/orders.rs`, `rpg/sketch.rs`. One order record and at most one ram an avatar,
in arrays made with the pool: nothing allocates in the tick.

**Fan out, close in** is a stance of the owner: free (as before), fanned or closed. It ends when its skill leaves the bar, and
with the owner's death; it is not saved. A Point with `callIn` closes a fanned-out pack once that much resource is held.

- *Fanned:* a companion keeps its foe while none ahead of it in the pool holds it, else takes the nearest foe of the owner
  within reach that nobody holds, and Taunts it. With fewer foes than companions they double up. Under Guard the reach is 6 m
  at most. Companion hits generate as the resource rules say.
- *Closed:* the Pointed foe comes first, companion hits are `closeMore` harder, nothing from a cast, a hit or a companion fills
  the resource, and it drains. Without enough for a tick they go out again; nor can they be closed in then.

**Places.** A roster has 2 entries and `petSlots` opens the third; `petMost` caps them. An entry past the places is not
let go: it **waits on the bench**, kept in the save, and comes back with the place (a refund, a branch with fewer). The
great beast is the one exception, below. `When::BesideBeast` holds within 4 m of the great beast.

**One life bar** (`sharedLife`): the live companions of the roster stand at one fraction of the sum of their lives. A blow comes
off the sum once for each companion it reached (three at most; a companion's own Barrier first), heals are spread, and a
companion sketched anew joins at the fraction. At zero all fall together and nothing draws any of them for the stat's seconds:
not the Sketch button, a revive or a return from town. Sketch soldiers and guests are no part of it.

**The great beast** (`greatBeast`): the roster is one companion, of a kind whose summon skill has `greatSize`; others are let
go. With `beastInstead` a blow (not damage over time) that would take the owner's last life, after Barrier and undying, fells
the beast: the owner loses nothing of it, and nothing draws a companion for that long (`When::PetsGone`).

**Ram:** the companion runs the lane over several ticks, stopping at walls. Monsters are knocked down under the rules of
knockback (not a boss, a guard, Stonehide or one in a special). A player in the lane takes a companion's hit (`pvp.json`
`pet`); with `players` in the row the blow is capped and the knock-down goes through `riders::afflict`. Nobody but the caster
is moved. The chase of a fork does not follow from a death its own choice made, until the caster Points again.

**Sketch button:** skills with `sketchButton` share one bar slot (putting a second one there moves the button). A cast keeps the
companions whose kind is in the roster, lets the others go, sketches those down or missing, and with none missing re-sketches the
weakest. A pick counts only with its skill learned, within the kind's cap, the open entries, and for a lent skill within the
second branch's slots. The roster is `journey.pets.picks`, the wait for a fallen pack `journey.pets.gone_s`.

**The wire** (`ZONE_WIRE_FINGERPRINT` …0024):

| What | To whom | Bytes |
|---|---|---|
| Stance | the owner: bits 2-3 of the order byte of the `PETS` owner section | 0 more |
| Great beast | all: `zflags::GREAT` (the `ELITE` bit, which only monsters set) on the pet entity | 0 more |
| Roster | the owner: 3 bytes at the end of the progress section of `OwnerGear` (`PET_KEYS` rows, 0xFF none) | 3, when that section is sent |
| Choosing it | `ProgressAction::SetRoster { roster: [u8; 3] }` | a `Progress` action |

A ram needs nothing: the companion's entity moves with the `DASH` action. A companion down for `gone` shows the time in its
roster entry as any fallen one.

**The HUD** (`ZONE_WIRE_FINGERPRINT` …0026, no layout change): bits 4-6 of the order byte tell the owner that the roster
shares one life bar, is a great beast, and may not be drawn (`pet_bits`).

- *Stance:* a badge on the Fan Out button (out, in) and a line over the companion frames; closed in, about how many seconds
  the resource still pays for (resource over the skill's `drain`, with its learned nodes; regeneration is not counted).
- *One life:* the frames become one with one bar and the companions' names; fallen, the seconds until they are back.
- *Great beast:* drawn `1 + greatSize` as large (the `GREAT` flag), with its name and life over it for everyone near; its
  frame alone, and after it took a blow for its owner it says so beside the wait.
- *Ram:* from the cast, a lane from the actor's first companion toward the target, `length` long, until the hit point, then
  run with it. Friendly lanes are drawn dashed with chevrons (`allylane`); one of a rival who may hurt the viewer is a
  telegraph.
- *Sketch button:* one name and icon for its skills on the bar and in the bar's pickers, and a badge of how many of the
  roster are out.

**The signs** (`ZONE_WIRE_FINGERPRINT` …0028, no layout change). What the Tamer's drawing needs and no other message
carries (the entity's status bits end at 15, and a Damage event has no flag left) comes as event kind 53 `PackSign`, to
whoever holds the caster or `other` in interest: `actor` the Tamer, `x, z` where, `a` seconds, `value` the kind in bits
0-7.

| Kind | `other` | Also | When |
|---|---|---|---|
| 0 `POINT` | the Pointed monster | `a` the seconds left | a foe is newly Pointed, and again on a renewal half a second or more after the last telling |
| 1 `TANDEM` | the monster | | a Tandem blow lands (also a ram's `stopFirst`, a held foe's of Bonded Hand and a lone boss's from Set Them On), before its Damage event |
| 2 `TURN` | the turned monster | `a` the seconds; bits 8-23 of `value` the monster it goes for, `NO_WIRE` for none | a line turns a foe |
| 3 `INSTEAD` | the companion | | `beastInstead` fells it in its owner's place, before its `PetFell` |
| 4 `STANCE` | none | bits 8-15 of `value` the stance (0 free, 1 out, 2 in) | the pack's stance changes |

No rule reads a sign, and the sim keeps no state for one but the tick a Point was last told (not hashed).

---

## 16. Saves and anti-cheat

### 16.1 When the server saves

Every 30 s of play; at once (a "priority save", next tick) on: level up, a legendary or unique drop or pickup,
quest completion with rewards, vendor sale above 1 000 gold, a craft or upgrade above 1 000 gold, every market
list, buy or cancel and mail claim (§13.7), trade commit, PK death penalty, guild creation, house change, leave,
transfer (handoff), drain. Each save carries the **ledger** of changes since the previous one (gold deltas with
reasons, items in and out, xp, PK events), built by the sim in a fixed ring per avatar (`[LedgerEntry; 128]`,
overflow forces a save).

### 16.2 Economy safety

- Gold and items change only inside the zone sim (drops, vendors, crafting, quests, trades, PK loot) or through
  mail (§13.7: market, season merge, GM). The API never edits a live character (it would race the sim); it refuses
  writes while `mmo:online:<id>` is live and sends mail instead.
- **Trade** (phase P20, `zone/systems/trade.rs`): both avatars in one zone room, both within 6 units; `Open{with}`
  from both sides → `Offer{bag}` (≤ 8 items) / `Gold` → `Lock` (both) → `Confirm` (both) → commit inside one tick →
  `characters.save-pair` (§4.4). Bound items cannot be offered. Any offer change unlocks both sides. At the commit
  every offered item must still be in its bag slot exactly as it was offered (same uid, upgrade, sockets, gems and
  affixes; only the "new" mark may differ), purses must cover the gold and bags must have room, or the trade is
  cancelled whole; walking out of range, dying or leaving cancels it. Op codes `0x0300..`.
  With items on the table the commit waits a tick or two for a save that holds them (§4.4, "A save before a trade").
  The room queues both saves back to back before any other save of either character; the side runtime joins them
  by trade id into one job.
- Sinks and the weekly sink target: §13.8.

### 16.3 Server authority and validation

- The client sends intents only (`Input`, `Action`). The server moves the avatar from input (speed from the
  avatar's `derived.move_speed`, collision grid), so speed and teleport hacks have nothing to send. It never corrects
  a fast runner: there is no position from the client to check.
- Every `Action` is checked: rate (cast rate ≤ attack speed and cooldowns, potion cooldown, `evade` cooldown),
  range (target within skill range + 0.5, NPC within 4 units, drop within 2 units), line of sight for ranged casts,
  ownership (own drop, own items, item in the bag slot claimed), state (alive, not casting, not stunned), mode rules
  (§15). A failed check answers `ActionResult{reason}` and counts `zone_action_rejected_total{reason}`.
- Content and rules versions must match (`Hello` fingerprint).
- Duplicate protection: item uids are unique in Postgres; a save that would put an existing uid under another owner
  without a trade or PK-loot ledger entry is rejected and the character is flagged (a `character_flags` row, the admin list of P31).
- Input floods: the reader task's rate limiter (exists) plus per-action buckets.

### 16.4 Detection (offline)

The worker computes per character per hour: xp/h, gold/h, items/h, kills/h, PvP kills per victim pair, gold
received from trades. Thresholds (per level band) raise admin flags; `pk_kills` pairs that repeat ≥ 5 times in 24 h
with alternating winners mark kill trading (flagged for an admin; nothing is withheld automatically). The audit log
(`rb_infra_audit`) gets GM actions, legendary drops, trades above a value, sanctions.

### 16.5 Bots and automation

Out of scope for detection beyond rate limits and the hourly stats; captcha-like checks are not planned.

**As built (P31, rate buckets and flags).** `crates/game/room/src/zone/guard.rs` keeps one GCRA bucket per action
class and avatar slot, counted in ticks and kept across a reconnect (rate per second / burst): cast 10/15, evade 3/5,
potion 3/5, pick up 10/15, move-target-stop 12/24, interact (and any other op) 6/12, items (inventory, vendor, craft,
progression, mail) 10/30, social (trade, PK, market) 6/18. The cap of 4 actions a tick stays. These bound how often
a client may ask; cooldowns, range and ownership stay in the sim. `zone_action_rejected_total{shard,reason}` has
`rate_cast`, `rate_evade`, `rate_potion`, `rate_pickup`, `rate_move`, `rate_interact`, `rate_items`, `rate_social`,
`rate_tick`, `invalid`, `unsupported`, `input_flood` (inputs more than 60 ticks ahead, one per packet, or more than a
tick drains) and `refused` (a sim `OpResult` other than ok; the sim's silent refusals, such as a cast on cooldown, are
not counted). In one 60 s window, 30 refused actions raise `action_spam` and 100 refused inputs raise `input_flood`,
each once a window; `refused` never counts toward a flag. The room sends the flag as job `characters.flag`.

**As built (P31, hourly stats).** `apply_save` adds each save's gains to `character_hourly` (migration
`20261129000400_characters_anticheat.sql`) in the save's transaction, by the hour of `saved_unix_ms`: xp and mastery
xp (across a level up only the new level's xp, so a lower bound; levels are counted beside it), levels, gold without
trade and mail gold, new item uids, kills, PvP kills and gold received in trades. Job `characters.hourly-review`
(cron `10 * * * *`) checks finished hours (limits in `domain/review.rs`; xp, levels and gold by level band 1–19,
20–39, 40+), flags `hourly_{xp,levels,gold,items,kills,pvp,trade_gold}`, flags both sides `kill_trading` (once a day
per pair) and deletes rows older than 30 days. PvP kills per victim pair come from `pk_kills`, in the kill-trading
check. Legendary drops (`character.legendary`) and saves with ≥ 10 000 trade gold (`character.trade_high`) are
audit rows without an actor.

**As built (P31, admin and GM).** Under `/v1/admin/characters` (`UserRead` to read, `AdminWrite` to change):
`GET /flagged`, `GET /{id}/flags`, `POST /{id}/flags/review {upToId}`, `POST /{id}/gm/give {gold, items:[{base,
ilvl}], reason}`, `POST /{id}/gm/teleport {x, z, reason}`, `POST /{id}/gm/kick {reason}`, `POST /{id}/gm/level {level, reason}`,
`POST /{id}/gm/zone {zone, x, z, reason}`. Every change needs a reason
(except review) and writes its audit row in the same transaction; with no audit log it is refused. Give sends one
`gm` mail with gold (≤ 10 000 000) and up to a mail's worth of common items without affixes. Teleport needs an online
character (409 `CHARACTER_OFFLINE`), moves it inside its current zone (the sim finds open ground) over pub/sub
`mmo:gm:<character_id>`, and is delivered at most once. Kick closes the session with the `Banned` kick reason and
does not block re-entry. Level and zone (added after the playtest, `docs/playtest/README.md`) edit the *saved*
character, so they need one no node holds (409 `CHARACTER_ONLINE`: kick it first). They read and write the row under
its lock and take **no save seq**: presence goes offline before the queue has applied the leave save, so such a save
may still be on its way, and then it applies after the edit and wins (the admin edits again). The audit row
(`character.gm_level`, `character.gm_zone`, before and after) commits in the same transaction, and the character loads
the change on its next entry. Level 1 to 99 resets xp to 0 and sets the stat
points the level allows (a raise adds 5 per level, a lower resets attributes); zone takes an overworld key `ow:<zx>:<zz>`
and `x`, `z` world metres inside that zone (zones are 1024 m wide, centred on `zone * 1024`; default the centre, outside is
422; the join lands on the nearest free walkable point); a dungeon or rift key is refused. Mute is the social sanction (`/admin/social/sanctions`), whose create and lift are now
audited (`social.sanction_created`, `social.sanction_lifted`). There is no admin UI.

---

## 17. Client (for orientation; the UI tasks own the details)

**As built (story objects).** In Hearthmere the client stands the objects chapter 1 uses and its cutscenes speak of
(`story-props.ts`: where, from the content areas, and when). They follow this hero's quests: the standing stone's
memory draws the town in red chalk while it plays, Odette's word scraps lie out during her puzzle, a torn line shows
how it was mended, the stain goes and the bench comes with Whiting's lesson, and Act I's plaza lines stay for those
who finished it. They are drawing only: nothing collides, and other players see their own.

**As built (story pieces).** The bounty board is a view of the warden's dialogue window (offered where the server lists
offers). `cutscene.ts` and `cutscene-ui.tsx` play a cue's beats on the `CUE` quest event: two paper bands, the line,
Space or a click for the next, Escape or Skip to end; the hero stands, the HUD and the minimap step aside, and the
camera looks at the beat's focus when it is within 30 units. The world does not pause, and a cue missed while
disconnected is not replayed. The character sheet has the two loadouts and, where allowed, meditation.

**As built (quest UI).** In `features/mmo/`: `quests.ts` holds the quest state (slots, journal, dialogue, marks,
tutorial prompt) as signals, `quest-ui.tsx` the dialogue window, HUD tracker, journal, tutorial plate and "press E"
prompt, `quest-marks.ts` the plates over the town folk and the guide arrow, `portrait.ts` the pencil portraits,
`skills-ui.tsx` the skill tree and mastery boards (K) and `character-ui.tsx` the character sheet (C). Rows the
panels need beyond the ids (quest stages, dialogue nodes, areas, tree nodes) are `content-story.ts`, written by
`rb_bin_content_gen`; every line shown comes from the content bundle or the web locale files. The HUD's menu bar is
the one way into Character, Bag, Skill tree, Journal and Menu. `E` talks to the NPC in reach or uses the thing a
quest asks for; keys 1–9 pick a dialogue choice while one is open. Tutorial prompts follow the `hint_*` cues of the
active stage, so a reload keeps them until they are put away.

**As built (skill UI).** The tree opens on a fold with a two-tap swap of the bar's skill slots, how points come back
and the two loadouts. A node's card shows its cluster path (the skill, its enhancement and its two upgrades as
buttons), the numbers before and after an enhancement or upgrade (`story.SKILLS[].enhance` / `.upgrades`), a drawing
per behaviour and the builds of `docs/content/classes.md` it belongs to. A bar slot shows its cost, dims when the
resource cannot pay it, sweeps its whole cooldown (taken from the ready tick, so gear's reduction is in it) and
flashes when ready. `ZoneHandle.procSlot` highlights a slot; the server sends no proc event, so nothing calls it.

**As built (quest guidance).** Each objective line names what, how many, and where: the area, which way it lies from
the zone's town (`dir`), the monster that drops a collected material (`foes[0]`), and the NPC's place for a talk or a
hand-in. Under the lines the tracker, the journal and the offer show the stage's hint (`quest.<quest>.hint.<stage>`,
content/README.md), if any. Every open objective with a place has a mark on the map and the minimap; a kill or collect
spread over an area also washes that area in red on both. `quest-glow.ts` picks out, for this client only, what the
open objectives ask for, within 48 m of the hero: a gold dashed ground ring and a bobbing gold star (the `quest` effect)
over each monster a kill counts (inside the objective's area if it has one) or that drops a collected material, over
each material drop the hero still needs, and at each thing to use (`interact`, puzzle elements). The flags are rebuilt
when the quests change; a frame only moves held particles, and a done objective drops its marks at once.

- `apps/web/src/features/mmo/`: character select and create (class, name, look), entering (`/v1/mmo/enter`), zone
  view, transfer page-turn, death and respawn, chat, party frames, quest log and tracker, dialogue panel, map with
  zone grid, PK mode button and name colours.
- Character select and create show the hero live beside the card (above it on a phone): the world's own figure with
  its class, look, gear, the Tamer's companion and a name plate with the typed name, idling, turning slowly
  and turned by a drag. It stands in the title's paper world (`hero-preview.ts`, loaded on first use): no second
  canvas or WebGL context. On character select it shows the first hero, then the one under the pointer or focus.
  A new hero wears its class's starter gear; a saved one wears what it wears in the world, with each piece's upgrade
  glow: `GET /v1/mmo/characters` lists each character's `worn` items (weapons and armour from its equip slots, not
  jewels or the mount, one query for the whole account), and `wornGearWords` packs them like `appearance.rs`. The
  mount is left off so the framing stays the same. One character's read and creation carry no `worn`.
- The HUD and panels are the Preact pencil UI ported from the reference `src/ui/` (separate task: "look exactly like
  that repo"), reading `OwnerState`, `ZoneEvents` and the replica through a store like the reference `ui/store.ts`.
- Text and item drawings are client-side from the content bundle (the reference draws every item in code).
- 3D only: the reference shaders (`gfx/glsl/pencil.js` etc.) are ported into `renderer-three` by the render task.

**As built (P30, PK and social).** In `features/mmo/`: `social.ts` holds the state as signals, `social-api.ts` the
REST calls, `social-ui.tsx` the HUD and `avatar-plates.ts` the name plates. The pieces use the vendored pencil sheets
(`.plate`, `.btn`, `.offer`, `#log`), with layout and the name colours in `mmo.css`. Chat tabs are All (the default:
every channel in time order, each line tagged and coloured by its channel, never an unread dot), Say (say, yell),
Party (party, raid), Guild, Whisper and World; system lines show in all. Players cannot post on the world channel, so
a line typed in World goes to the zone channel. In All a picker beside the field says where a typed line goes (Say,
Party, Guild or World; Say at first, then the last one picked on this device, localStorage `mmo.chat.send`).
`/w Name text` whispers from any tab. The server does not echo a
whisper, so the client shows its own copy. Mutes are per character in the browser's storage and only hide lines.
Clicking another player opens a card (duel, vendetta, party and guild invite, whisper, mute) and targets without
chasing. The guild panel founds a guild through the REST call that is built today (§11.3 plans the in-game path).

**As built (map, keys, fullscreen).** M opens the zone map (`features/mmo/zone-map.tsx`) and M or Esc closes it; no
game key fires while a text field has focus. The map is the vendored pencil chart (`pencil/zone-chart.ts`: biomes,
water, roads, relief) painted once per zone and kept for the page's life (three zones at most), with the places on
it: towns and markets, shrines, camps, ruins and farms, dungeon doors, rift obelisks, warfronts, hunting areas with
their level band, NPCs by role (vendor, service, quest giver, townsfolk) and the `!`/`?` of the quest log. A second
canvas is redrawn each frame with the numbered quest pins (the tracker's order and numbers), party members and the
hero's arrow, and allocates nothing. Drag pans, the wheel and +/− zoom (1×–6×), ◎ centres on the hero, and a row of
the side list centres on its place. The legend uses the minimap's colours. The Esc menu and Settings list the keys
(`key-list.tsx`). F10, the HUD button and the Settings switch toggle fullscreen on the page root
(`shared/fullscreen.ts`). Browsers need a gesture, so the saved setting enters fullscreen at the first click or key
after load, and leaving with Esc turns the setting off. The landing page's Play now does not ask for fullscreen.

---

## 18. Ops, config, notices

### 18.1 Config (new variables)

API: `MMO_WORLD_SEED`, `MMO_REGIONS`, `MMO_SOFT_CAP` (80), `MMO_HARD_CAP` (120), `MMO_TICKET_KEY` (may reuse the
matchmaking key and kid). Game node: `GAME_CONTENT_PATH`, `GAME_MMO_ENABLED` (true), `GAME_ZONE_SHARDS` (shards
reserved for zones, 0 = shared), `MMO_AFK_XP` (false, §13.2). Economy numbers (fees, tax, prices) and season dates are
content and `seasons` rows, not variables. Every new variable goes in `.env.example`, `.env.prod.example` and both prod
compose files, and `docs/deploy.md`.

### 18.2 Metrics

`zone_players{kind}`, `zone_rooms{kind}`, `zone_save_total{reason}`, `zone_save_deferred_total`,
`characters_save_stale_total` (worker), `characters_save_rejected_total{reason}`, `zone_transfer_ms` (API: token to
ticket), `zone_action_rejected_total{reason}`, `zone_pk_kills_total{lawful}`, `chat_messages_total{channel}`,
`chat_dropped_total`, `market_listings_open`, `market_settle_total{result}`, `mail_unclaimed`, `economy_gold_net`
(worker, per realm), `rift_runs_total{success}`, queue age of `characters.save`. No room or character labels.

### 18.3 Third-party notices

`THIRD_PARTY_NOTICES.md` (repo root) lists every source we port from with its licence text. It starts with
Brushwild (MIT, © 2026 kevintngo). Each ported Rust or TS file starts with a one-line header
`// Ported from Brushwild (MIT) src/game/rules/damage.ts — see THIRD_PARTY_NOTICES.md`. The phase that ports the
first file adds rows (P2), and every porting phase checks its rows.

### 18.4 Languages

The game ships **English (`en`, the source) and Vietnamese (`vi`, what a reader sees by default)**. No player-facing text is
hard-coded. Every new key needs its English line, and its Vietnamese line is expected in the same change.

| Text                                    | Where                                        | A missing `vi` line                                     |
| --------------------------------------- | -------------------------------------------- | ------------------------------------------------------- |
| Content prose (names, quests, dialogue) | `content/text/<lang>.json`, by key           | English, counted in a `pnpm check` warning              |
| Web UI                                  | `apps/web/src/shared/i18n/locales/<lang>.ts` | English, listed in a `pnpm check` warning (step `i18n`) |

- A key missing from English fails the build (the content compiler; for the web, TypeScript). A translation with a key
  English lacks, an empty line or different `{slots}` fails `pnpm check`.
- The compiler writes one bundle per language, each with exactly English's keys, so a `TextId` means the same key in
  all of them. The client loads only its language's bundle, as a lazy chunk.
- English is the **source** language: every key exists in it, and a line Vietnamese lacks shows in English.
- The client's language is `?lang=en|vi`, else the choice saved in `localStorage` (`game.lang`), else **Vietnamese**.
  The browser's languages are never read. The client sets `<html lang>`. The pickers are in Settings and on the
  `?world` title; a pick is saved. A change reloads the page, so the UI resolves its strings once and a frame never
  looks one up with parameters.
- The site pages follow the same order before they paint. English is at `/` and Vietnamese at `/vi/`: a page in
  another language than the reader's moves to its twin, keeping the query. A `?lang=` seen with nothing saved is saved,
  so the next link stays in that language. The language switch saves the choice, which the game then reads.
  `hreflang="x-default"` points to the Vietnamese page; each page's canonical URL is its own.
- A short notice of what the browser keeps shows on the site and at `/play/` until closed, with a link to the
  site's Privacy and cookies page. It is information only ([privacy](../privacy.md)).
- Servers send keys, ids and codes, not prose. The API's problem `detail` is the one English text the client shows as
  it arrives.
- Plural lines give one form per `Intl.PluralRules` category of `{count}`. Content lines have no plural forms yet.
- Names built from parts (item names from `affix.*.adj` and `rare.*`, bounty titles) are not built by a client yet.
  The one that builds them takes the order of the parts from the language: Vietnamese puts the noun first.
- Proper names of the story (Hearthmere, Larkmeadow, Hoarwood, the townsfolk, the Studios) are not translated.
- A new language: add it to `LANGS` in `bins/content_gen/src/text.rs` and `shared/i18n/core.ts`, with its two files,
  its loader in `shared/i18n/content-text.ts` and its table in `scripts/check-i18n.mjs`. Check that the fonts have its
  letters (Patrick Hand and Alegreya cover Vietnamese; Atkinson Hyperlegible does not).

---

## 19. Phase plan

Ordered; a phase starts when its deps are merged. "Model" follows the owner's rule (opus: spec, design, wiring,
auth, concurrency; sonnet: modules and screens; haiku: exact fixes and copy). Every phase ends with `pnpm check`
green and the touched crates or apps built (CLAUDE.md); slow tests only in the test phases.

| # | Deliverable | Files touched | Deps | Model / effort |
|---|---|---|---|---|
| **P0** | 3D only: run `pnpm gen renderer --keep 3d`; `THIRD_PARTY_NOTICES.md` kept up to date | `packages/renderer-pixi` (removed), web `gen:` blocks | — | haiku / low |
| **P1** | Content format and compiler: `rb_sim_content` types, `rb_bin_content_gen` (validate, `content.bin`, TS ids, text bundle), `pnpm generate` + `pnpm check` hooks, check-structure rows (done) | `crates/sim/content`, `crates/bins/content_gen`, `content/` (schema + samples), `package.json`, `tools/check_structure` | P0 | opus / high |
| **P2** | Port reference content as data: classes (4), skills, statuses, effects, boons, items (bases, affixes, aspects, uniques, rarities), monsters, looks, NPC roles | `content/*.json`, `text/en.json`, `THIRD_PARTY_NOTICES.md` | P1 | sonnet / medium |
| **P3** | Rules port: `rpg::{stats, damage, items, loot, inventory, tree, build}` with parity tests from `rules.test.ts` + golden values; attributes source for stat points (§13.3); quality and greater affixes (§13.4) | `crates/sim/world/src/rpg/` | P2 | sonnet / high |
| **P4** | Terrain port (`world/*.js` → `zone::terrain`), collision grid, wasm chunk export, native-vs-wasm parity test (done) | `crates/sim/world/src/zone/terrain/`, `crates/sim/rng`, `crates/bins/wasm`, `packages/sim-wasm`, `scripts/check-terrain-parity.mjs` | P1 | opus / high |
| **P5** | `ZoneWorld` core: SoA, config, apply/tick, movement (shared `step_avatar`), spawner, AI + specials with threat tables, combat through `rpg`, statuses, death/respawn, kill credit and party xp (done) | `crates/sim/world/src/zone/{world,systems/{movement,ai,specials,combat,status,spawner,respawn}}` | P3, P4 | opus / high |
| **P6** | Skills and behaviours port (pending-action queue, all class skills, evade, potions) (done) | `zone/systems/{skills,behaviors}` | P5 | sonnet / high |
| **P7** | Loot, drops, pickups, inventory ops, vendors (smith, alchemist, gamble, tonics, buy-back), durability and repair, discover, hazards, stakes (night) (done) | `zone/systems/{loot,vendors,discover,hazards,stakes}` | P5 | sonnet / medium |
| **P8** | Persistence: every migration of §4.2 (realm and tier columns included), `rb_mod_characters` (CRUD, names, starter kit, `apply_save` with fencing and ledger, data export, purge), `rb_game_ticket::mmo` DTOs | `migrations/*`, `crates/modules/characters{,_port}`, `crates/game/ticket`, `crates/app` wiring, `bins/worker` jobs | P1 | opus / high |
| **P9** | Zone rooms: `ZoneRoom`, `RoomSlot` enum, `SavePipe`, ticket v2, host ports (`CharacterSource`, `SaveSink`, `HandoffStore`, `Presence`), zone modes in all mode tables, `rb_mod_zones` (enter with handoff apply, placement by zone/realm/tier, instances, ticket mint) | `crates/game/{room,shard,host,app,ticket}`, `crates/modules/zones`, `crates/sim/netcode/src/lib.rs`, `bins/loadbot/src/args.rs`, `apps/web/.../lobby.ts`, check-structure (`MODULE_GAME_EDGES.zones`) (done) | P5, P8 | opus / high |
| **P10** | Zone netcode: messages (§9.1), `ZEntity` codec, interest config (§10), `EntityInfo`/`ZoneEvents`/`OwnerState`, client replica + own prediction, wasm `zone_*`, engine `NetClient` zone mode, render contract zone kinds (+ version bump) (done) | `crates/sim/netcode/src/zone/`, `crates/game/room/src/zone/{net,room}.rs`, `crates/bins/wasm`, `packages/{engine,contract,renderer-three}` | P9 | opus / high |
| **P11** | MMO client shell: character select/create, enter, zone view wiring, transfer page-turn, death/respawn, basic HUD bindings (the pencil HUD port is the UI task) | `apps/web/src/features/mmo/`, `apps/web/src/features/mmo/mmo-api.ts` | P10 (+ UI task) | sonnet / medium |
| **P12** | Zone transfer, gates and level gates, dungeon and raid instances, waystones across zones, drain handoff | `zone/systems/zones.rs`, `crates/game/{room,host}`, `rb_mod_zones` (`/transfer`), web transfer flow | P9, P10 | opus / high |
| **P13** | `rb_mod_social`: parties, guilds, academy houses (sorting, house change, reputation), reports, sanctions, chat archive job, REST | `crates/modules/social{,_port}`, migrations, `crates/app` | P8 | sonnet / medium |
| **P14** | Social bus on game nodes: pubsub in `GAME_SAFE_API`, subscriptions per party/guild/whisper/kick/mail, session social queue, local chat in the room, `SocialCtl` | `crates/game/{host,net,app,room}`, check-structure | P9, P13 | opus / medium |
| **P15** | Quest engine in the sim: defs, listener index, conditions, actions, dialogue, visibility, escorts, puzzles, events buffer; `OwnerState` quest diffs (done: also world event runs, the bounty board, daily pools, counters, quest log saves) | `zone/systems/quests/`, `rb_sim_content` quest types, content validator rules | P5, P10 | opus / high |
| **P16** | Quest content: tutorial chain, bounty templates (port `bounties.ts`), Long Walk, chapter 1 main arc with the sorting quest, side chains (story task supplies the premises) | `content/quests/`, `content/dialogue/`, `text/en.json` | P15 | sonnet / medium; copy polish haiku / low |
| **P17** | Progression systems: level-up points, stat allocation, respec, loadouts, mastery levels and board, rested xp, optional AFK meditation (`MMO_AFK_XP`) | `zone/systems/progression.rs`, `rb_sim_content` (mastery boards), `rb_mod_characters` DTO fields | P6, P8 | sonnet / medium |
| **P18** | Progression content: `xp_scale.json`, training spots per zone, zone bands and `min_level`, the chapter table (§13.9), vendor stock tiers per town (done; the spot spawner of §13.2 came after it) | `content/{zones,spots,xp_scale,vendors,chapters,flags}.json`, `rb_sim_content`, `rb_bin_content_gen`, `zone/systems/{spawner,vendors}.rs` | P7, P15 | sonnet / medium |
| **P19** | Crafting: salvage to materials and codex, recipes, imprint, reroll, upgrade +0..+10 with ward scrolls, sockets, gems and combine | `zone/systems/crafting.rs`, `content/{recipes,gems}.json` | P7 | sonnet / high |
| **P20** | Direct trade (in-zone, `save_pair`), item saves (`ItemDto` ⇄ `ItemInstance`, buy-back, vendor marks, journey, satchel) (done) | `zone/systems/trade.rs`, `rb_mod_characters` job, `crates/game/host/src/zone/convert.rs` | P9 | opus / medium |
| **P21** | Mail and marketplace (done): sim `market` and `mail` systems, ledger settlement in `apply_save` (list, buy, cancel, claim), browse REST, expiry job, `mmo:mail:*` delivery | `zone/systems/{market,mail}.rs`, `crates/modules/characters` (`app/market`, `http/market`), `bins/worker`, `crates/game/host` | P8, P9, P14 | opus / high |
| **P22** | Economy rollup (done: §13.8): `economy_daily` job, sink metrics, the economy table in `docs/performance.md` | `bins/worker`, `crates/modules/characters`, `docs/performance.md` | P21 | sonnet / low |
| **P23** | World events, dailies/weeklies, co-op and raid quests (done: §12.6c) | `zone/systems/quests/events.rs`, content | P12, P15 | sonnet / high |
| **P24** | Endgame I: world tiers (statue, channels per tier, tier loot rules), dungeon keys and key affixes, boss phases as data, world bosses, boss lairs | `zone/systems/{zones,loot}.rs`, `content/{bosses,keys,tiers}.json`, `rb_mod_zones` | P19, P23 | sonnet / high |
| **P25** | Rifts and ladders: rift instances, timer, progress, guardian, keystones, `rift.result` job, `ladder_entries`, ladder REST (done: §14.8) | `zone/systems/rift.rs`, `crates/modules/{zones,characters}`, `bins/worker` | P24 | sonnet / high |
| **P26** | Seasons: realm checks in placement, party, trade and market; seasonal character creation; season journey; `season.merge` job; ladder freeze and rewards by mail | `crates/modules/{characters,zones,social}`, `bins/worker`, content | P21, P25 | opus / high |
| **P27** | PK system: modes, `can_damage`, aggressor flags, PK points and decay, name colours, safe/war/pve areas, death penalties, guards, jail zone, penance quests, vendettas, duels (done) | `zone/systems/pvp.rs`, content (`zones.json` policies, jail, guards), `rb_mod_characters` (`pk_kills`, `pk_vendettas`) | P12, P15 | opus / high |
| **P28** | House wars and territory (event, score aggregation, ownership), house cup, arena modes through matchmaking + ratings | `zone/systems/quests/events.rs`, `rb_mod_matchmaking` mode tables (all five, CLAUDE.md), `rb_mod_zones`, worker job | P13, P23, P27 | sonnet / high |
| **P29** | Progression and economy UI: inventory with sockets and upgrade levels, vendor and crafting panels, stat allocation, mastery board, market browse, mail, tier statue, ladders | `apps/web/src/features/mmo/` (done; spot marks came with the P29 follow-ups, ladders and the tier statue with P25) | P11, P17, P19, P21, UI task | sonnet / medium |
| **P30** | PK and social UI: mode button and timers, name colours, vendetta and duel dialogs, chat tabs, party frames, house panel | `apps/web/src/features/mmo/` (done) | P14, P27, UI task | sonnet / medium |
| **P31** | Anti-cheat and ops: per-action buckets, rejection metrics, worker hourly stats and flags, admin list of flagged characters, GM commands (teleport, give by mail, mute, kick) with audit | `zone/systems/*` checks, `crates/modules/{characters,admin}`, `bins/worker` | P9, P20, P21 | sonnet / medium |
| **T1** | Test tickets: zone sim alloc test, rules parity, quest validator fuzz, save fencing tests (stale, reorder, crash, handoff apply), market and mail settlement under crash and replay, season merge, transfer end-to-end on the local stack | tests only | P12, P15, P21, P26 | sonnet / high |
| **T2** | Load: `bins/loadbot` zone scenario (100 avatars wandering, fighting, chatting per instance; transfers; market traffic), budgets in `docs/performance.md` with machine and method | `crates/bins/loadbot`, `docs/performance.md` | P12, P14, P21 | opus / high |

Parallel lanes once P1 lands: {P2 → P3}, {P4}, {P8 → P13}. P5 joins the rules and terrain; P9 joins the sim and
persistence. After P10 the work splits into lanes: transfer and endgame (P12, P23–P26), social (P13, P14), quests
and progression (P15–P18), items and economy (P19–P22), PK (P27, P28), UI (P11, P29, P30).

---

## 20. Owner answers (2026-11-28)

The owner accepted every recommendation:

1. **Cyborg class**: not creatable at launch; later an end-game unlock.
2. **Academy houses**: the three studios of story A (Sepia, Graphite, Chalk); names and crests come from the story.
3. **Account-wide stash**: yes (M8).
4. **Free-kill against Peace players**: allowed outside safe areas, as §15.1 has it, and unlawful (§15.3). Wanderers too
   since 2026-12-05 (§11.7).
5. **PK item drops**: red names drop items publicly on death (§15.5). Since 2026-12-04 the items monsters drop are
   public too, and whoever picks one up owns it (M9).
6. **Regions**: one region at launch.
7. **Monetisation**: cosmetics only, if any; not designed yet.
8. **AFK meditation**: off.
9. **Upgrade failure**: never destroys an item; a failure at +7 and above drops one level.
10. **Seasons**: about 3 months; seasonal characters cannot trade with eternal ones (M16).
11. **Market**: 8 % tax and 2 % listing fee as starting values.
