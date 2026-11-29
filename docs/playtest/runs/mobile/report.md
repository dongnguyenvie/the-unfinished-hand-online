# e2e flow `mobile`: passed

Touch mode: the phone HUD, the stick, Attack, skills, taps on people and objects; key 1 and Tab on a PC.

Run 2026-11-29T21:13:02.163Z, 149 s, by `pnpm e2e mobile` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A phone turns touch mode on by itself; held upright it asks to be turned | ok | body.touch with no ?touch, rotate hint in portrait ([01](01-phone-title-landscape.jpg) [02](02-phone-portrait-rotate.jpg)) |
| 2 | The game installs: its manifest, no installability error, cross-origin isolated | ok | manifest The Unfinished Hand (Unfinished Hand), start /play/, display fullscreen (fullscreen → standalone), landscape, icons 192x192, 512x512, 512x512 maskable, any; installability errors: none (Chrome lists in-incognito: the test browser is incognito); crossOriginIsolated true, SharedArrayBuffer function |
| 3 | The install hint (iOS page): beside the title card, gone when installed or closed | ok | shown beside the card at 844x390 and 844x300, none from the home screen (navigator.standalone), none after ✕ (mmo.install_hint = 1) ([03](03-ios-install-hint-ios.jpg) [04](04-ios-install-hint-ios-844x300.jpg)) |
| 4 | The touch HUD in Vietnamese at 844x300, 844x390, 932x430, 1180x820, 874x286 and 667x375 | ok | 844x300 no overlap; 844x390 no overlap; 932x430 no overlap; 1180x820 no overlap; 874x286 no overlap; 667x375 no overlap ([05](05-aria-hud-844x300.jpg) [06](06-aria-hud-844x390.jpg) [07](07-aria-hud-932x430.jpg) [08](08-aria-hud-1180x820.jpg) [09](09-aria-hud-874x286.jpg) [10](10-aria-hud-667x375.jpg)) |
| 5 | At 844x300 the menu holds Social, House, PK mode and Ladders; their bar is gone | ok | no social bar on the HUD; menu rows shown; Social opened from the menu ([11](11-aria-menu-844x300.jpg) [12](12-aria-social-from-menu.jpg)) |
| 6 | The stick walks the hero | ok | walked 10.5 units ([13](13-aria-stick.jpg)) |
| 7 | Tap Bram from afar: the hero walks up and the talk opens | ok | tapped from 10.4, talk opened, closed with the big button ([14](14-aria-bram-talk.jpg)) |
| 8 | Tap the notice board from afar: the hero walks up and reads it (m1_05 take) | ok | tapped from 8.5, stage 'do' at 2.5 from the board ([15](15-aria-board-before.jpg) [16](16-aria-board-read.jpg)) |
| 9 | Attack with no target picks the nearest monster and fights it | ok | picked sproutling (slot 166, 3.9 away), hp 1 → 0.957 ([17](17-aria-attack.jpg)) |
| 10 | A tap on a skill slot casts it at the target | ok | Chém Quét (slot 2) cast: skill:cleave (the auto-attack: skill:strike) ([18](18-aria-skill.jpg)) |
| 11 | Quick taps on Attack and a skill, and a pinch on the HUD, never zoom the page | ok | 6 quick taps on Attack and on skill 2, a pinch on the menu row: scale 1; gesturestart, gesturechange, dblclick cancelled ([19](19-aria-no-zoom.jpg)) |
| 12 | The bag opens as a full-screen sheet; the chat and the tracker fold | ok | bag sheet 832x378 of 844x390 ([20](20-aria-bag.jpg) [21](21-aria-chat-open.jpg) [22](22-aria-tracker-folded.jpg) [23](23-aria-tracker-open.jpg)) |
| 13 | PC: the desktop HUD is the mouse one | ok | no body.touch, no stick or Attack button ([24](24-bo-desktop-1280x720.jpg)) |
| 14 | PC: key 1 with no target hits the nearest monster, never the player beside | ok | picked sproutling slot 151 (the nearest of 38 was 151), hp 1 → 0.992, a player 1.4 away ([25](25-bo-key1.jpg)) |
| 15 | PC: Tab cycles the monsters on screen by distance, Shift+Tab goes back | ok | targets 151 → 150 → 141 → 150 ([26](26-bo-tab.jpg)) |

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

![24-bo-desktop-1280x720.jpg](24-bo-desktop-1280x720.jpg)

![25-bo-key1.jpg](25-bo-key1.jpg)

![26-bo-tab.jpg](26-bo-tab.jpg)


Ports: web 60494, api 60491, game 60492.


## Added by hand

Not written by the flow (a re-run removes them; keep them when committing a new run):

- Before this change, from the same flow on `main`: [844x300](before-aria-hud-844x300.jpg),
  [844x390](before-aria-hud-844x390.jpg), [desktop 1280x720](before-bo-desktop-1280x720.jpg) (compare
  [05](05-aria-hud-844x300.jpg), [06](06-aria-hud-844x390.jpg), [24](24-bo-desktop-1280x720.jpg)).
- iOS 26.3 Simulator (iPhone 17 Pro), Safari on the local stack: [Add to Home Screen](ios-1-add-to-home-screen.jpg)
  with the icon and "Open as Web App", [the icon on the home screen](ios-2-home-screen-icon.jpg), and
  [the home-screen app](ios-3-standalone-isolated.jpg) with a line written in by Web Inspector:
  `navigator.standalone=true`, `display-mode fullscreen=true`, `crossOriginIsolated=true`,
  `SharedArrayBuffer=function`. The game itself stops there with `Render target incomplete: 0x8cdd`: the Simulator's
  WebGL has no float render targets (docs/decisions.md).
- Double-tap zoom in the same Simulator, Safari landscape, `/play/`, a double tap (`axe tap --count 2`) read with Web
  Inspector: before `app/no-page-zoom.ts` and `touch-action: manipulation`, one double tap zoomed the page to
  `visualViewport.scale` 1.6 ([the zoomed page](ios-4-double-tap-zoom-before.jpg)); after, three double taps leave
  it at 1, and `gesturestart`, `gesturechange` and `dblclick` come back `defaultPrevented`. The Simulator refuses a
  synthetic pinch (`axe gesture pinch`), so the pinch is checked by the flow's step above (CDP touches) and by the
  cancelled `gesture*` events.
