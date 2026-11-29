# e2e flow `mobile`: passed

Touch mode: the phone HUD, the stick, Attack, skills, taps on people and objects; key 1 and Tab on a PC.

Run 2026-11-29T21:39:27.168Z, 156 s, by `pnpm e2e mobile` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A phone turns touch mode on by itself; held upright it asks to be turned | ok | body.touch with no ?touch, rotate hint in portrait ([01](01-phone-title-landscape.jpg) [02](02-phone-portrait-rotate.jpg)) |
| 2 | The game installs: its manifest, no installability error, cross-origin isolated | ok | manifest The Unfinished Hand (Unfinished Hand), start /play/, display fullscreen (fullscreen → standalone), landscape, icons 192x192, 512x512, 512x512 maskable, any; installability errors: none (Chrome lists in-incognito: the test browser is incognito); crossOriginIsolated true, SharedArrayBuffer function |
| 3 | The install hint (iOS page): beside the title card, gone when installed or closed | ok | shown beside the card at 844x390 and 844x300, none from the home screen (navigator.standalone), none after ✕ (mmo.install_hint = 1) ([03](03-ios-install-hint-ios.jpg) [04](04-ios-install-hint-ios-844x300.jpg)) |
| 4 | The touch HUD in Vietnamese at 844x300, 844x390, 932x430, 1180x820, 874x286 and 667x375 | ok | 844x300 no overlap; 844x390 no overlap; 932x430 no overlap; 1180x820 no overlap; 874x286 no overlap; 667x375 no overlap ([05](05-aria-hud-844x300.jpg) [06](06-aria-hud-844x390.jpg) [07](07-aria-hud-932x430.jpg) [08](08-aria-hud-1180x820.jpg) [09](09-aria-hud-874x286.jpg) [10](10-aria-hud-667x375.jpg)) |
| 5 | At 844x300 the menu holds Social, House, PK mode and Ladders; their bar is gone | ok | no social bar on the HUD; menu rows shown; Social opened from the menu ([11](11-aria-menu-844x300.jpg) [12](12-aria-social-from-menu.jpg)) |
| 6 | The stick walks the hero | ok | walked 10.3 units ([13](13-aria-stick.jpg)) |
| 7 | Tap Bram from afar: the hero walks up and the talk opens | ok | tapped from 10.4, talk opened, closed with the big button ([14](14-aria-bram-talk.jpg)) |
| 8 | Tap the notice board from afar: the hero walks up and reads it (m1_05 take) | ok | tapped from 8.5, stage 'do' at 2.5 from the board ([15](15-aria-board-before.jpg) [16](16-aria-board-read.jpg)) |
| 9 | Attack with no target picks the nearest monster and fights it | ok | picked sproutling (slot 166, 4.0 away), hp 1 → 0.941 ([17](17-aria-attack.jpg)) |
| 10 | A tap on a skill slot casts it at the target | ok | Chém Quét (slot 2) cast: skill:cleave (the auto-attack: skill:strike) ([18](18-aria-skill.jpg)) |
| 11 | Quick taps on Attack and a skill, and a pinch on the HUD, never zoom the page | ok | 6 quick taps on Attack and on skill 2, a pinch on the menu row: scale 1; gesturestart, gesturechange, dblclick cancelled ([19](19-aria-no-zoom.jpg)) |
| 12 | The bag opens as a full-screen sheet; the chat and the tracker fold | ok | bag sheet 832x378 of 844x390 ([20](20-aria-bag.jpg) [21](21-aria-chat-open.jpg) [22](22-aria-tracker-folded.jpg) [23](23-aria-tracker-open.jpg)) |
| 13 | The map is a full-screen sheet at every size: nothing cut off or covered, small zoom buttons, labels apart | ok | 844x300: panel 6,6,838,294, map 546x255, buttons 3.1 %, 8 labels; 844x390: panel 6,6,838,384, map 546x345, buttons 2.3 %, 9 labels; 932x430: panel 6,6,926,424, map 605x385, buttons 1.9 %, 9 labels; 1180x820: panel 6,6,1174,814, map 774x775, buttons 0.7 %, 9 labels; 844x300: pinch 25 → 59 px (page scale 1), drag 64 px, pin choice inside the map, Walk there → walk ([24](24-aria-map-844x300.jpg) [25](25-aria-map-844x390.jpg) [26](26-aria-map-932x430.jpg) [27](27-aria-map-1180x820.jpg) [28](28-aria-map-pinched.jpg) [29](29-aria-map-pin.jpg)) |
| 14 | PC: the desktop HUD is the mouse one | ok | no body.touch, no stick or Attack button ([30](30-bo-desktop-1280x720.jpg)) |
| 15 | PC: key 1 with no target hits the nearest monster, never the player beside | ok | picked sproutling slot 161 (the nearest of 39 was 132), hp 1 → 0.992, a player 1.4 away ([31](31-bo-key1.jpg)) |
| 16 | PC: Tab cycles the monsters on screen by distance, Shift+Tab goes back | ok | targets 161 → 132 → 157 → 132 ([32](32-bo-tab.jpg)) |

## Screenshots

![01-phone-title-landscape.jpg](01-phone-title-landscape.jpg)

![02-phone-portrait-rotate.jpg](02-phone-portrait-rotate.jpg)

![03-ios-install-hint-ios.jpg](03-ios-install-hint-ios.jpg)

![04-ios-install-hint-ios-844x300.jpg](04-ios-install-hint-ios-844x300.jpg)

![05-aria-hud-844x300.jpg](05-aria-hud-844x300.jpg)

![06-aria-hud-844x390.jpg](06-aria-hud-844x390.jpg)

![07-aria-hud-932x430.jpg](07-aria-hud-932x430.jpg)

![08-aria-hud-1180x820.jpg](08-aria-hud-1180x820.jpg)

![09-aria-hud-874x286.jpg](09-aria-hud-874x286.jpg)

![10-aria-hud-667x375.jpg](10-aria-hud-667x375.jpg)

![11-aria-menu-844x300.jpg](11-aria-menu-844x300.jpg)

![12-aria-social-from-menu.jpg](12-aria-social-from-menu.jpg)

![13-aria-stick.jpg](13-aria-stick.jpg)

![14-aria-bram-talk.jpg](14-aria-bram-talk.jpg)

![15-aria-board-before.jpg](15-aria-board-before.jpg)

![16-aria-board-read.jpg](16-aria-board-read.jpg)

![17-aria-attack.jpg](17-aria-attack.jpg)

![18-aria-skill.jpg](18-aria-skill.jpg)

![19-aria-no-zoom.jpg](19-aria-no-zoom.jpg)

![20-aria-bag.jpg](20-aria-bag.jpg)

![21-aria-chat-open.jpg](21-aria-chat-open.jpg)

![22-aria-tracker-folded.jpg](22-aria-tracker-folded.jpg)

![23-aria-tracker-open.jpg](23-aria-tracker-open.jpg)

![24-aria-map-844x300.jpg](24-aria-map-844x300.jpg)

![25-aria-map-844x390.jpg](25-aria-map-844x390.jpg)

![26-aria-map-932x430.jpg](26-aria-map-932x430.jpg)

![27-aria-map-1180x820.jpg](27-aria-map-1180x820.jpg)

![28-aria-map-pinched.jpg](28-aria-map-pinched.jpg)

![29-aria-map-pin.jpg](29-aria-map-pin.jpg)

![30-bo-desktop-1280x720.jpg](30-bo-desktop-1280x720.jpg)

![31-bo-key1.jpg](31-bo-key1.jpg)

![32-bo-tab.jpg](32-bo-tab.jpg)


Ports: web 53177, api 53174, game 53175.

