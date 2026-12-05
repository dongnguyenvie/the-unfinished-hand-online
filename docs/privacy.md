# What is stored, and where

The audit behind the site's Privacy and cookies page (`/privacy/`, `/vi/privacy/`). Change this file, the page
(`apps/web/src/site/render/privacy.ts` and `site/text/<lang>.ts`) together when the app stores or sends something new.
`pnpm --filter web test:site` fails when the web client uses a storage key the page does not list.

## Browser

All of it is `localStorage` on the site's own origin. Nothing expires by itself.

| Key                        | Written by                      | Purpose                                              | Removed                  |
| -------------------------- | ------------------------------- | ---------------------------------------------------- | ------------------------ |
| `game.lang`                | `shared/i18n`, site pages       | the chosen language                                  | never                    |
| `game.cookieNotice`        | `shared/cookie-notice.ts`       | the notice was closed                                | never                    |
| `mmo.accessToken`          | `features/mmo/mmo-auth.ts`      | sign-in session (bearer token)                       | sign out, failed refresh |
| `mmo.refreshToken`         | `mmo-auth.ts`                   | renews the session                                   | sign out, failed refresh |
| `mmo.userId`               | `mmo-auth.ts`                   | account id, for per-account settings                 | sign out, failed refresh |
| `mmo.email`                | `mmo-auth.ts`                   | the last e-mail used, to fill the sign-in field      | username sign-up         |
| `mmo.deviceId`             | `mmo-auth.ts`                   | random id of this browser; one session per device    | never                    |
| `mmo.settings.v1`          | `features/mmo/mmo-settings.ts`  | sound, graphics, hero style, fullscreen, for this browser        | never                    |
| `mmo.settings.acct.<user>` | `mmo-settings.ts`               | the same, per account                                | never                    |
| `mmo.hints.<character>`    | `features/mmo/quest-hints.ts`   | hints put away                                       | never                    |
| `mmo.tracked.<character>`  | `features/mmo/quests.ts`        | the tracked quest                                    | never                    |
| `mmo.muted.<character>`    | `features/mmo/social.ts`        | muted players                                        | never                    |
| `mmo.mended.<character>`   | `features/mmo/story-props.ts`   | which story line the hero mended                     | never                    |
| `respec-hint:<character>`  | `features/mmo/sage-rules.ts`    | the hero was told once that free resets end soon     | never                    |
| `mmo.hint.player-menu`     | `features/mmo/social.ts`        | the player-menu hint was shown                       | never                    |
| `mmo.install_hint`         | `features/mmo/install-guide.tsx` | the install guide was closed or the game installed, this device only | never |
| `mmo.touch.v1`             | `features/mmo/mmo-settings.ts`  | touch settings of this device (HUD, skill buttons, big button, camera view, minimap orientation and zoom), never synced | never |
| `mmo.camera.v1`            | `features/mmo/mmo-settings.ts`  | the mouse camera view, minimap orientation and zoom of this device, never synced | never |
| `mmo.loot.v1`              | `features/mmo/loot-filter.ts`   | the drop label filter, how long labels show (auto, always, on demand) and the class mark of this device, never synced | never |
| `mmo.hunt.v1`              | `features/mmo/hunt-settings.ts` | the auto hunt's settings (range, tonics, skills, loot, monsters left alone, when it stops, after a death) of this device, never synced | never |
| `mmo.chat.send`            | `features/mmo/social.ts`        | the chat channel last written in, this device        | never                    |
| `mmo.chat.fold`            | `features/mmo/chat-preview.tsx` | the phone chat preview folded, this device           | never                    |
| `mmo.perfReports.v1`       | `features/mmo/perf-report.ts`   | anonymous performance reports turned on or off on this device, never synced | never |
| `mmo.gfxWarmed`            | `features/mmo/mmo-boot.tsx`     | ANGLE D3D11 (Windows): the figures were prepared once, so the loading screen's first-time line is not shown again | never |
| `mmo.mesh_figures`         | `features/mmo/mesh-figures.ts`  | whether this device draws figures as baked meshes (`?meshfigs=1` or `0`), never synced | never |

`mmo.versionReload` is the one `sessionStorage` key (`features/mmo/version-watch.ts`): the build id this tab
reloaded to during a release (client.md §9.8), so it reloads once per build. It goes with the tab.

`mmo.cyborg_unlocked` is read by `mmo-boot.tsx` and never written by the app.

- **No cookies.** Neither the web client nor the API sets one. The API takes the token in the `Authorization` header.
- **No IndexedDB, Cache API or service worker.** Files are only in the browser's HTTP cache.
- **No third-party requests, analytics scripts or ads.** Fonts are bundled (`@fontsource`), and the pages load code and
  pictures from their own origin; requests go to the game's own API and WebSocket (`VITE_API_URL` and the ticket's
  URL). The Google and Apple buttons (shown only with a client id) load no provider script yet. Links to GitHub and the
  maker's e-mail are followed only on a click. A host that injects something of its own (for example a CDN's
  analytics switch) would make this wrong: do not turn one on without updating this page.

## The notice

A first visit shows a short notice with one button, on every site page and at `/play/`. It only informs: pressing the
button sets `game.cookieNotice`, and nothing else reads it. There is no optional storage to accept or refuse. Adding
analytics or any other non-essential storage needs a real consent choice first.

## Server

| What                                              | Notes                                                              |
| ------------------------------------------------- | ------------------------------------------------------------------ |
| account: e-mail or username, locale               | username accounts get a synthetic address that is never mailed     |
| password                                          | Argon2id hash, only if one was set                                 |
| sessions (`sessions`)                             | device id, platform, IP address, user agent, hashed refresh token  |
| acceptance of terms (`consents`)                  | document, version, IP address, user agent, platform                |
| rate limits and one-time codes (Redis)            | keyed by address or IP; codes last 10 minutes                      |
| game data                                         | characters, items, friends, guilds, market, mail, reports          |
| chat (`chat_log`)                                 | kept 14 days, for abuse reports; a shared location (issue 305) is part of its line: zone cell and point, once |
| chat history (Redis `mmo:chat:hist:*`)            | last 50 zone, party, guild and login lines; 7 days idle; no whisper |
| online roster (Redis `mmo:roster:<server>`)      | name, level, class, zone, party/guild, position; 6 s TTL (below)   |
| admin audit (`admin_audit_events`)                | admin actions; IP and user agent hashed                            |
| performance reports (`perf_reports`)              | anonymous, 30 days; random id per page load, no account, IP or UA (below) |

Performance reports (issue 172, server.md §5.12, client.md §12.4) are on by default and turned off per device in
Settings. After 3 minutes of play and again when the tab hides or closes, the client posts frame-time numbers, how often
the picture, the hero, the touch stick, the link or the client's clock hitched and whether the page had to fall back to
Graphics Low (counts by cause, no times or places), the
Graphics and Frame rate settings, the WebGL renderer string, browser and OS family, touch mode, window size and DPR,
load times and the zone key, with a random id made per page load. The server stores no account, character, e-mail, IP
or user agent with them; the IP is used only hashed, as a rate-limit key in Redis. Rows are kept 30 days (`perf.prune`).
They are not analytics of a person: nothing ties two visits or a report to an account.

The online roster is rewritten by each game server every 2 s and expires 6 s after the last write. Signed-in players
of the same realm see name, level, class, zone and party/guild marks in the online list (`GET
/v1/mmo/characters/{id}/online`); the position is returned only to a caller in the same zone instance, who already
sees the hero there.

Friends (mmo.md §11.8; `friend_requests`, `friends`) are kept per character until either side removes the other or
the character is deleted, which removes both rows of each friendship and its waiting requests. A friend sees the
character's name, level, class, online flag (presence) and the zone of its last save (`GET
/v1/mmo/characters/{id}/friends`); the target of a request sees the sender's name and level. Sending a request is
rate-limited per character in Redis (`rl:social.friendRequest:char:<id>`, 10 minutes).

The wanderers service (computer-played heroes, mmo.md §11.7) reads, every 20 s, the realm, level, zone and position
of the characters online that saved in the last 2 minutes (`GET /v1/internal/wanderers/demand`, behind
`WANDERERS_KEY`), with no character id, name or account, and keeps none of it. Its own accounts (`wanderer.<slot>`,
no e-mail or password) and characters (`characters.wanderer`) are deleted and made again every few days.

The e-mail provider receives the address and the code it delivers. The static host and the server host see requests.
