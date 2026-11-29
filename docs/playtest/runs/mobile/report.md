# e2e flow `mobile`: passed

Touch mode: the phone HUD, the stick, Attack, skills, taps on people and objects; key 1 and Tab on a PC.

Run 2026-11-29T20:20:46.951Z, 124 s, by `pnpm e2e mobile` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A phone turns touch mode on by itself; held upright it asks to be turned | ok | body.touch with no ?touch, rotate hint in portrait ([01](01-phone-title-landscape.jpg) [02](02-phone-portrait-rotate.jpg)) |
| 2 | The touch HUD in Vietnamese at 844x390, 932x430 and 1180x820 | ok | 844x390 no overlap; 932x430 no overlap; 1180x820 no overlap ([03](03-aria-hud-844x390.jpg) [04](04-aria-hud-932x430.jpg) [05](05-aria-hud-1180x820.jpg)) |
| 3 | The stick walks the hero | ok | walked 10.5 units ([06](06-aria-stick.jpg)) |
| 4 | Tap Bram from afar: the hero walks up and the talk opens | ok | tapped from 10.4, talk opened, closed with the big button ([07](07-aria-bram-talk.jpg)) |
| 5 | Tap the notice board from afar: the hero walks up and reads it (m1_05 take) | ok | tapped from 9.4, stage 'do' at 2.4 from the board ([08](08-aria-board-before.jpg) [09](09-aria-board-read.jpg)) |
| 6 | Attack with no target picks the nearest monster and fights it | ok | picked sproutling (slot 165, 4.0 away), hp 1 → 0.953 ([10](10-aria-attack.jpg)) |
| 7 | A tap on a skill slot casts it at the target | ok | Chém Quét (slot 2) cast: skill:cleave (the auto-attack: skill:strike) ([11](11-aria-skill.jpg)) |
| 8 | The bag opens as a full-screen sheet; the chat and the tracker fold | ok | bag sheet 832x378 of 844x390 ([12](12-aria-bag.jpg) [13](13-aria-chat-open.jpg) [14](14-aria-tracker-folded.jpg)) |
| 9 | PC: the desktop HUD is the mouse one | ok | no body.touch, no stick or Attack button ([15](15-bo-desktop-1280x720.jpg)) |
| 10 | PC: key 1 with no target hits the nearest monster, never the player beside | ok | picked sproutling slot 130 (the nearest of 41 was 130), hp 1 → 0.992, a player 1.4 away ([16](16-bo-key1.jpg)) |
| 11 | PC: Tab cycles the monsters on screen by distance, Shift+Tab goes back | ok | targets 130 → 144 → 147 → 144 ([17](17-bo-tab.jpg)) |

## Screenshots

![01-phone-title-landscape.jpg](01-phone-title-landscape.jpg)

![02-phone-portrait-rotate.jpg](02-phone-portrait-rotate.jpg)

![03-aria-hud-844x390.jpg](03-aria-hud-844x390.jpg)

![04-aria-hud-932x430.jpg](04-aria-hud-932x430.jpg)

![05-aria-hud-1180x820.jpg](05-aria-hud-1180x820.jpg)

![06-aria-stick.jpg](06-aria-stick.jpg)

![07-aria-bram-talk.jpg](07-aria-bram-talk.jpg)

![08-aria-board-before.jpg](08-aria-board-before.jpg)

![09-aria-board-read.jpg](09-aria-board-read.jpg)

![10-aria-attack.jpg](10-aria-attack.jpg)

![11-aria-skill.jpg](11-aria-skill.jpg)

![12-aria-bag.jpg](12-aria-bag.jpg)

![13-aria-chat-open.jpg](13-aria-chat-open.jpg)

![14-aria-tracker-folded.jpg](14-aria-tracker-folded.jpg)

![15-bo-desktop-1280x720.jpg](15-bo-desktop-1280x720.jpg)

![16-bo-key1.jpg](16-bo-key1.jpg)

![17-bo-tab.jpg](17-bo-tab.jpg)


Ports: web 49877, api 49874, game 49875.

