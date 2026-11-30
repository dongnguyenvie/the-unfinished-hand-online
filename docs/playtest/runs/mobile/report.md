# e2e flow `mobile`: passed

Touch mode: the phone HUD, sheets and banners, the stick, Attack, skills, taps on people and objects; key 1 and Tab on a PC.

Run 2026-11-30T00:00:19.338Z, 242 s, by `pnpm e2e mobile` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A phone turns touch mode on by itself; held upright it asks to be turned | ok | body.touch with no ?touch, rotate hint in portrait ([01](01-phone-title-landscape.jpg) [02](02-phone-portrait-rotate.jpg)) |
| 2 | The game installs: its manifest, no installability error, cross-origin isolated | ok | manifest The Unfinished Hand (Unfinished Hand), start /play/, display fullscreen (fullscreen → standalone), landscape, icons 192x192, 512x512, 512x512 maskable, any; installability errors: none (Chrome lists in-incognito: the test browser is incognito); crossOriginIsolated true, SharedArrayBuffer function |
| 3 | The install hint (iOS page): beside the title card, gone when installed or closed | ok | shown beside the card at 844x390 and 844x300, none from the home screen (navigator.standalone), none after ✕ (mmo.install_hint = 1) ([03](03-ios-install-hint-ios.jpg) [04](04-ios-install-hint-ios-844x300.jpg)) |
| 4 | The touch HUD in Vietnamese at 667x290, 690x300, 844x300, 844x390, 932x430, 1180x820, 874x286 and 667x375 | ok | 667x290 no overlap, HUD 12.8 %; 690x300 no overlap, HUD 12 %; 844x300 no overlap, HUD 9.8 %; 844x390 no overlap, HUD 7.5 %; 932x430 no overlap, HUD 6.2 %; 1180x820 no overlap, HUD 2.6 %; 874x286 no overlap, HUD 9.9 %; 667x375 no overlap, HUD 9.9 % ([05](05-aria-hud-667x290.jpg) [06](06-aria-hud-690x300.jpg) [07](07-aria-hud-844x300.jpg) [08](08-aria-hud-844x390.jpg) [09](09-aria-hud-932x430.jpg) [10](10-aria-hud-1180x820.jpg) [11](11-aria-hud-874x286.jpg) [12](12-aria-hud-667x375.jpg)) |
| 5 | Touch settings: a compact HUD (on by default) and a hidden player frame, kept on this device only | ok | compact: 667x290 12.8 %, 844x390 7.5 %; compact, no frame: 667x290 9.4 %, 844x390 5.5 %; full: 667x290 31 %, 844x390 21.5 %; full, no frame: 667x290 21.2 %, 844x390 15.5 %; stored as mmo.touch.v1 = {"compactHud":true,"hideFrame":false} ([13](13-aria-settings-touch-667x290.jpg) [14](14-aria-hud-compact-667x290.jpg) [15](15-aria-hud-compact-844x390.jpg) [16](16-aria-hud-compact-no-frame-667x290.jpg) [17](17-aria-hud-compact-no-frame-844x390.jpg) [18](18-aria-hud-full-667x290.jpg) [19](19-aria-hud-full-844x390.jpg) [20](20-aria-hud-full-no-frame-667x290.jpg) [21](21-aria-hud-full-no-frame-844x390.jpg)) |
| 6 | At 844x300 the menu holds Social, House, PK mode and Ladders; their bar is gone | ok | no social bar on the HUD; menu rows shown; Social opened from the menu ([22](22-aria-menu-844x300.jpg) [23](23-aria-social-from-menu.jpg)) |
| 7 | The stick walks the hero | ok | walked 10.5 units ([24](24-aria-stick.jpg)) |
| 8 | Tap Bram from afar: the hero walks up and the talk opens | ok | tapped from 10.3, talk opened, closed with the big button ([25](25-aria-bram-talk.jpg)) |
| 9 | Tap the notice board from afar: the hero walks up and reads it (m1_05 take) | ok | tapped from 8.5, stage 'do' at 2.5 from the board ([26](26-aria-board-before.jpg) [27](27-aria-board-read.jpg)) |
| 10 | Attack with no target picks the nearest monster and fights it | ok | picked sproutling (slot 135, 4.0 away), hp 1 → 0.933 ([28](28-aria-attack.jpg)) |
| 11 | A tap on a skill slot casts it at the target | ok | Chém Quét (slot 2) cast: skill:cleave (the auto-attack: skill:strike) ([29](29-aria-skill.jpg)) |
| 12 | Quick taps on Attack and a skill, and a pinch on the HUD, never zoom the page | ok | 6 quick taps on Attack and on skill 2, a pinch on the menu row: scale 1; gesturestart, gesturechange, dblclick cancelled ([30](30-aria-no-zoom.jpg)) |
| 13 | The bag opens as a full-screen sheet; the chat folds | ok | bag sheet 836x382 of 844x390 ([31](31-aria-bag.jpg) [32](32-aria-chat-open.jpg)) |
| 14 | A tap on the tracker opens the quest sheet; Đi tới walks and closes it | ok | 667x290: sheet 4,4,663,286, 2 × Đi tới; 844x390: sheet 4,4,840,386, 2 × Đi tới; the tracker never clipped; Đi tới → walk walk, sheet closed ([33](33-aria-tracker-667x290.jpg) [34](34-aria-quest-sheet-667x290.jpg) [35](35-aria-tracker-844x390.jpg) [36](36-aria-quest-sheet-844x390.jpg) [37](37-aria-quest-sheet-walk.jpg)) |
| 15 | Every panel and dialog is a full-screen sheet at 667x290: inside the screen, scrolling, no HUD over it | ok | character 4,4,663,286 ✕40; bag 4,4,663,286 ✕40; skills 4,4,663,286 ✕40; journal 4,4,663,286 ✕40; menu 4,4,663,286; settings 4,4,663,286 ✕40; social 4,4,663,286 ✕40; house 4,4,663,286 ✕40; pk 4,4,663,286 ✕40; shop 4,4,663,286 ✕40; market 4,4,663,286 ✕40; tier 4,4,663,286 ✕40; rift 4,4,663,286 ✕40; ladder 4,4,663,286 ✕40; craft 4,4,663,286 ✕40; mail 4,4,663,286 ✕40; dialogue 4,4,663,286 ✕40; board 4,4,663,286 ✕40; confirm 236,78,431,212 ([38](38-aria-sheet-character-667x290.jpg) [39](39-aria-sheet-character-844x390.jpg) [40](40-aria-sheet-character-932x430.jpg) [41](41-aria-sheet-character-1180x820.jpg) [42](42-aria-sheet-bag-667x290.jpg) [43](43-aria-sheet-bag-844x390.jpg) [44](44-aria-sheet-bag-932x430.jpg) [45](45-aria-sheet-bag-1180x820.jpg) [46](46-aria-sheet-skills-667x290.jpg) [47](47-aria-sheet-skills-844x390.jpg) [48](48-aria-sheet-journal-667x290.jpg) [49](49-aria-sheet-journal-844x390.jpg) [50](50-aria-sheet-journal-932x430.jpg) [51](51-aria-sheet-journal-1180x820.jpg) [52](52-aria-sheet-menu-667x290.jpg) [53](53-aria-sheet-menu-844x390.jpg) [54](54-aria-sheet-settings-667x290.jpg) [55](55-aria-sheet-settings-844x390.jpg) [56](56-aria-sheet-settings-932x430.jpg) [57](57-aria-sheet-settings-1180x820.jpg) [58](58-aria-sheet-social-667x290.jpg) [59](59-aria-sheet-social-844x390.jpg) [60](60-aria-sheet-house-667x290.jpg) [61](61-aria-sheet-house-844x390.jpg) [62](62-aria-sheet-pk-667x290.jpg) [63](63-aria-sheet-pk-844x390.jpg) [64](64-aria-sheet-shop-667x290.jpg) [65](65-aria-sheet-shop-844x390.jpg) [66](66-aria-sheet-market-667x290.jpg) [67](67-aria-sheet-market-844x390.jpg) [68](68-aria-sheet-tier-667x290.jpg) [69](69-aria-sheet-tier-844x390.jpg) [70](70-aria-sheet-rift-667x290.jpg) [71](71-aria-sheet-rift-844x390.jpg) [72](72-aria-sheet-ladder-667x290.jpg) [73](73-aria-sheet-ladder-844x390.jpg) [74](74-aria-sheet-craft-667x290.jpg) [75](75-aria-sheet-craft-844x390.jpg) [76](76-aria-sheet-mail-667x290.jpg) [77](77-aria-sheet-mail-844x390.jpg) [78](78-aria-sheet-dialogue-667x290.jpg) [79](79-aria-sheet-dialogue-844x390.jpg) [80](80-aria-sheet-board-667x290.jpg) [81](81-aria-sheet-board-844x390.jpg) [82](82-aria-sheet-confirm-667x290.jpg) [83](83-aria-sheet-confirm-844x390.jpg)) |
| 16 | The map is a full-screen sheet at every size: nothing cut off or covered, small zoom buttons, labels apart | ok | 844x300: panel 4,4,840,296, map 548x259, buttons 3.0 %, 8 labels; 844x390: panel 4,4,840,386, map 548x349, buttons 2.3 %, 8 labels; 932x430: panel 4,4,928,426, map 608x389, buttons 1.8 %, 8 labels; 1180x820: panel 4,4,1176,816, map 777x779, buttons 0.7 %, 10 labels; 844x300: pinch 25 → 60 px (page scale 1), drag 64 px, pin choice inside the map, Walk there → walk ([84](84-aria-map-844x300.jpg) [85](85-aria-map-844x390.jpg) [86](86-aria-map-932x430.jpg) [87](87-aria-map-1180x820.jpg) [88](88-aria-map-pinched.jpg) [89](89-aria-map-pin.jpg)) |
| 17 | Banners (the auto-walk, an invite, the guide) sit in the top-centre slot, clear of the controls and the tracker | ok | 667x290: target[243,4,453,51] mmo-invite[220,54,475,120] mmo-walk[224,123,471,166]; 690x300: target[254,4,464,51] mmo-invite[232,54,486,120] mmo-walk[235,123,483,166]; 844x300: target[331,4,541,51] mmo-invite[309,54,563,120] mmo-walk[312,123,560,166]; 844x390: target[331,4,541,51] mmo-invite[309,54,563,120] mmo-walk[312,123,560,166]; 932x430: target[375,4,585,51] mmo-invite[353,54,607,120] mmo-walk[356,123,604,166] ([90](90-aria-banners-667x290.jpg) [91](91-aria-banners-690x300.jpg) [92](92-aria-banners-844x300.jpg) [93](93-aria-banners-844x390.jpg) [94](94-aria-banners-932x430.jpg)) |
| 18 | Death: the respawn card fits a 667x290 screen and brings the hero back | ok | 667x290 card 208,78,459,212; 844x390 card 297,128,547,262; respawned ([95](95-aria-respawn-667x290.jpg) [96](96-aria-respawn-844x390.jpg)) |
| 19 | PC: the desktop HUD and panels are the mouse ones, with no touch settings | ok | no body.touch, no stick or Attack button, no touch settings; character and journal as before ([97](97-bo-desktop-1280x720.jpg) [98](98-bo-desktop-character-1280x720.jpg) [99](99-bo-desktop-journal-1280x720.jpg)) |
| 20 | PC: key 1 with no target hits the nearest monster, never the player beside | ok | picked sproutling slot 168 (the nearest of 42 was 168), hp 1 → 0.992, a player 1.4 away ([10](100-bo-key1.jpg)) |
| 21 | PC: Tab cycles the monsters on screen by distance, Shift+Tab goes back | ok | targets 168 → 166 → 179 → 166 ([10](101-bo-tab.jpg)) |

## Notes

- Browser errors (first 2): Aria: console: Failed to load resource: the server responded with a status of 409 (Conflict) | Aria: console: Failed to load resource: the server responded with a status of 409 (Conflict)

## Screenshots

![01-phone-title-landscape.jpg](01-phone-title-landscape.jpg)

![02-phone-portrait-rotate.jpg](02-phone-portrait-rotate.jpg)

![03-ios-install-hint-ios.jpg](03-ios-install-hint-ios.jpg)

![04-ios-install-hint-ios-844x300.jpg](04-ios-install-hint-ios-844x300.jpg)

![05-aria-hud-667x290.jpg](05-aria-hud-667x290.jpg)

![06-aria-hud-690x300.jpg](06-aria-hud-690x300.jpg)

![07-aria-hud-844x300.jpg](07-aria-hud-844x300.jpg)

![08-aria-hud-844x390.jpg](08-aria-hud-844x390.jpg)

![09-aria-hud-932x430.jpg](09-aria-hud-932x430.jpg)

![10-aria-hud-1180x820.jpg](10-aria-hud-1180x820.jpg)

![11-aria-hud-874x286.jpg](11-aria-hud-874x286.jpg)

![12-aria-hud-667x375.jpg](12-aria-hud-667x375.jpg)

![13-aria-settings-touch-667x290.jpg](13-aria-settings-touch-667x290.jpg)

![14-aria-hud-compact-667x290.jpg](14-aria-hud-compact-667x290.jpg)

![15-aria-hud-compact-844x390.jpg](15-aria-hud-compact-844x390.jpg)

![16-aria-hud-compact-no-frame-667x290.jpg](16-aria-hud-compact-no-frame-667x290.jpg)

![17-aria-hud-compact-no-frame-844x390.jpg](17-aria-hud-compact-no-frame-844x390.jpg)

![18-aria-hud-full-667x290.jpg](18-aria-hud-full-667x290.jpg)

![19-aria-hud-full-844x390.jpg](19-aria-hud-full-844x390.jpg)

![20-aria-hud-full-no-frame-667x290.jpg](20-aria-hud-full-no-frame-667x290.jpg)

![21-aria-hud-full-no-frame-844x390.jpg](21-aria-hud-full-no-frame-844x390.jpg)

![22-aria-menu-844x300.jpg](22-aria-menu-844x300.jpg)

![23-aria-social-from-menu.jpg](23-aria-social-from-menu.jpg)

![24-aria-stick.jpg](24-aria-stick.jpg)

![25-aria-bram-talk.jpg](25-aria-bram-talk.jpg)

![26-aria-board-before.jpg](26-aria-board-before.jpg)

![27-aria-board-read.jpg](27-aria-board-read.jpg)

![28-aria-attack.jpg](28-aria-attack.jpg)

![29-aria-skill.jpg](29-aria-skill.jpg)

![30-aria-no-zoom.jpg](30-aria-no-zoom.jpg)

![31-aria-bag.jpg](31-aria-bag.jpg)

![32-aria-chat-open.jpg](32-aria-chat-open.jpg)

![33-aria-tracker-667x290.jpg](33-aria-tracker-667x290.jpg)

![34-aria-quest-sheet-667x290.jpg](34-aria-quest-sheet-667x290.jpg)

![35-aria-tracker-844x390.jpg](35-aria-tracker-844x390.jpg)

![36-aria-quest-sheet-844x390.jpg](36-aria-quest-sheet-844x390.jpg)

![37-aria-quest-sheet-walk.jpg](37-aria-quest-sheet-walk.jpg)

![38-aria-sheet-character-667x290.jpg](38-aria-sheet-character-667x290.jpg)

![39-aria-sheet-character-844x390.jpg](39-aria-sheet-character-844x390.jpg)

![40-aria-sheet-character-932x430.jpg](40-aria-sheet-character-932x430.jpg)

![41-aria-sheet-character-1180x820.jpg](41-aria-sheet-character-1180x820.jpg)

![42-aria-sheet-bag-667x290.jpg](42-aria-sheet-bag-667x290.jpg)

![43-aria-sheet-bag-844x390.jpg](43-aria-sheet-bag-844x390.jpg)

![44-aria-sheet-bag-932x430.jpg](44-aria-sheet-bag-932x430.jpg)

![45-aria-sheet-bag-1180x820.jpg](45-aria-sheet-bag-1180x820.jpg)

![46-aria-sheet-skills-667x290.jpg](46-aria-sheet-skills-667x290.jpg)

![47-aria-sheet-skills-844x390.jpg](47-aria-sheet-skills-844x390.jpg)

![48-aria-sheet-journal-667x290.jpg](48-aria-sheet-journal-667x290.jpg)

![49-aria-sheet-journal-844x390.jpg](49-aria-sheet-journal-844x390.jpg)

![50-aria-sheet-journal-932x430.jpg](50-aria-sheet-journal-932x430.jpg)

![51-aria-sheet-journal-1180x820.jpg](51-aria-sheet-journal-1180x820.jpg)

![52-aria-sheet-menu-667x290.jpg](52-aria-sheet-menu-667x290.jpg)

![53-aria-sheet-menu-844x390.jpg](53-aria-sheet-menu-844x390.jpg)

![54-aria-sheet-settings-667x290.jpg](54-aria-sheet-settings-667x290.jpg)

![55-aria-sheet-settings-844x390.jpg](55-aria-sheet-settings-844x390.jpg)

![56-aria-sheet-settings-932x430.jpg](56-aria-sheet-settings-932x430.jpg)

![57-aria-sheet-settings-1180x820.jpg](57-aria-sheet-settings-1180x820.jpg)

![58-aria-sheet-social-667x290.jpg](58-aria-sheet-social-667x290.jpg)

![59-aria-sheet-social-844x390.jpg](59-aria-sheet-social-844x390.jpg)

![60-aria-sheet-house-667x290.jpg](60-aria-sheet-house-667x290.jpg)

![61-aria-sheet-house-844x390.jpg](61-aria-sheet-house-844x390.jpg)

![62-aria-sheet-pk-667x290.jpg](62-aria-sheet-pk-667x290.jpg)

![63-aria-sheet-pk-844x390.jpg](63-aria-sheet-pk-844x390.jpg)

![64-aria-sheet-shop-667x290.jpg](64-aria-sheet-shop-667x290.jpg)

![65-aria-sheet-shop-844x390.jpg](65-aria-sheet-shop-844x390.jpg)

![66-aria-sheet-market-667x290.jpg](66-aria-sheet-market-667x290.jpg)

![67-aria-sheet-market-844x390.jpg](67-aria-sheet-market-844x390.jpg)

![68-aria-sheet-tier-667x290.jpg](68-aria-sheet-tier-667x290.jpg)

![69-aria-sheet-tier-844x390.jpg](69-aria-sheet-tier-844x390.jpg)

![70-aria-sheet-rift-667x290.jpg](70-aria-sheet-rift-667x290.jpg)

![71-aria-sheet-rift-844x390.jpg](71-aria-sheet-rift-844x390.jpg)

![72-aria-sheet-ladder-667x290.jpg](72-aria-sheet-ladder-667x290.jpg)

![73-aria-sheet-ladder-844x390.jpg](73-aria-sheet-ladder-844x390.jpg)

![74-aria-sheet-craft-667x290.jpg](74-aria-sheet-craft-667x290.jpg)

![75-aria-sheet-craft-844x390.jpg](75-aria-sheet-craft-844x390.jpg)

![76-aria-sheet-mail-667x290.jpg](76-aria-sheet-mail-667x290.jpg)

![77-aria-sheet-mail-844x390.jpg](77-aria-sheet-mail-844x390.jpg)

![78-aria-sheet-dialogue-667x290.jpg](78-aria-sheet-dialogue-667x290.jpg)

![79-aria-sheet-dialogue-844x390.jpg](79-aria-sheet-dialogue-844x390.jpg)

![80-aria-sheet-board-667x290.jpg](80-aria-sheet-board-667x290.jpg)

![81-aria-sheet-board-844x390.jpg](81-aria-sheet-board-844x390.jpg)

![82-aria-sheet-confirm-667x290.jpg](82-aria-sheet-confirm-667x290.jpg)

![83-aria-sheet-confirm-844x390.jpg](83-aria-sheet-confirm-844x390.jpg)

![84-aria-map-844x300.jpg](84-aria-map-844x300.jpg)

![85-aria-map-844x390.jpg](85-aria-map-844x390.jpg)

![86-aria-map-932x430.jpg](86-aria-map-932x430.jpg)

![87-aria-map-1180x820.jpg](87-aria-map-1180x820.jpg)

![88-aria-map-pinched.jpg](88-aria-map-pinched.jpg)

![89-aria-map-pin.jpg](89-aria-map-pin.jpg)

![90-aria-banners-667x290.jpg](90-aria-banners-667x290.jpg)

![91-aria-banners-690x300.jpg](91-aria-banners-690x300.jpg)

![92-aria-banners-844x300.jpg](92-aria-banners-844x300.jpg)

![93-aria-banners-844x390.jpg](93-aria-banners-844x390.jpg)

![94-aria-banners-932x430.jpg](94-aria-banners-932x430.jpg)

![95-aria-respawn-667x290.jpg](95-aria-respawn-667x290.jpg)

![96-aria-respawn-844x390.jpg](96-aria-respawn-844x390.jpg)

![97-bo-desktop-1280x720.jpg](97-bo-desktop-1280x720.jpg)

![98-bo-desktop-character-1280x720.jpg](98-bo-desktop-character-1280x720.jpg)

![99-bo-desktop-journal-1280x720.jpg](99-bo-desktop-journal-1280x720.jpg)

![100-bo-key1.jpg](100-bo-key1.jpg)

![101-bo-tab.jpg](101-bo-tab.jpg)


Ports: web 52045, api 52042, game 52043.

