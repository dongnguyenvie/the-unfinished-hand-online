# e2e flow `wanderers`: passed

Wanderers: none with the switch off; with it on they come near a new player, fight, chat and log off; a reset.

Run 2026-11-29T19:45:45.166Z, 356 s, by `pnpm e2e wanderers` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | The switch off: a Vietnamese player comes in and nobody else does | ok | after 25 s Ariawdmia sees no other avatar; no wanderer character in the database ([01](01-aria-switch-off-alone.jpg)) |
| 2 | The switch on: one or two wanderers come in near the player | ok | 2 in view: PhieuBat, KhachQuaDuong (levels PhieuBat 1, KhachQuaDuong 1; the player is level 1) ([02](02-aria-wanderers-in-view.jpg)) |
| 3 | World says a wanderer came online, and the online list shows them | ok | "PhieuBat (cấp 1) vừa vào game"; the list: KhachQuaDuong, PhieuBat ([03](03-aria-login-line.jpg) [04](04-aria-online-list.jpg)) |
| 4 | A wanderer fights: it kills monsters out of town, the player beside it | ok | PhieuBat killed at 11,23 (from town at 0,0); the picture: PhieuBat beside bristlehog; 35 kills in the log so far; places PhieuBat 22,53 → PhieuBat 30,51 ([05](05-aria-wanderer-fighting.jpg) [06](06-aria-wanderer-moving.jpg)) |
| 5 | A wanderer says a line (Say or World), from the pool | ok | PhieuBat: "chao buoi toi" (channel 0); 6 lines said in all so far ([07](07-aria-wanderer-chat.jpg)) |
| 6 | A whisper to a wanderer: a short answer, or none | ok | KhachQuaDuong did not answer (allowed: about one in three do not) ([08](08-aria-whisper.jpg)) |
| 7 | The switch off again: the wanderers log off and are gone | ok | 2 wanderers logged off; none in view 10 s later ([09](09-aria-switch-off-again.jpg)) |
| 8 | The reset on a 90 s period: the old characters are deleted, new names come | ok | before: KhachQuaDuong, PhieuBat; 2 account resets; now: NuocMia, PhapSuGa (in view: NuocMia, PhapSuGa) ([10](10-aria-after-reset.jpg)) |

## Screenshots

![01-aria-switch-off-alone.jpg](01-aria-switch-off-alone.jpg)

![02-aria-wanderers-in-view.jpg](02-aria-wanderers-in-view.jpg)

![03-aria-login-line.jpg](03-aria-login-line.jpg)

![04-aria-online-list.jpg](04-aria-online-list.jpg)

![05-aria-wanderer-fighting.jpg](05-aria-wanderer-fighting.jpg)

![06-aria-wanderer-moving.jpg](06-aria-wanderer-moving.jpg)

![07-aria-wanderer-chat.jpg](07-aria-wanderer-chat.jpg)

![08-aria-whisper.jpg](08-aria-whisper.jpg)

![09-aria-switch-off-again.jpg](09-aria-switch-off-again.jpg)

![10-aria-after-reset.jpg](10-aria-after-reset.jpg)


Ports: web 53622, api 53619, game 53620.

