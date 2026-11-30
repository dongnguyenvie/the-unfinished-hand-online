# e2e flow `mobile`: passed

Touch mode: the phone HUD, sheets and banners, the stick, Attack, skills, taps on people and objects; key 1 and Tab on a PC.

Run 2026-11-30T00:50:38.218Z, 300 s, by `pnpm e2e mobile` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A phone turns touch mode on by itself; held upright it asks to be turned | ok | body.touch with no ?touch, rotate hint in portrait ([01](01-phone-title-landscape.jpg) [02](02-phone-portrait-rotate.jpg)) |
| 2 | The game installs: its manifest, no installability error, cross-origin isolated | ok | manifest The Unfinished Hand (Unfinished Hand), start /play/, display fullscreen (fullscreen → standalone), landscape, icons 192x192, 512x512, 512x512 maskable, any; installability errors: none (Chrome lists in-incognito: the test browser is incognito); crossOriginIsolated true, SharedArrayBuffer function |
| 3 | The install hint (iOS page): beside the title card, gone when installed or closed | ok | shown beside the card at 844x390 and 844x300, none from the home screen (navigator.standalone), none after ✕ (mmo.install_hint = 1) ([03](03-ios-install-hint-ios.jpg) [04](04-ios-install-hint-ios-844x300.jpg)) |
| 4 | The touch HUD in Vietnamese at 667x290, 690x300, 844x300, 844x390, 932x430, 1180x820, 874x286 and 667x375 | ok | 667x290 no overlap, HUD 12.8 %; 690x300 no overlap, HUD 12 %; 844x300 no overlap, HUD 9.8 %; 844x390 no overlap, HUD 7.5 %; 932x430 no overlap, HUD 6.2 %; 1180x820 no overlap, HUD 2.6 %; 874x286 no overlap, HUD 9.9 %; 667x375 no overlap, HUD 9.9 % ([05](05-aria-hud-667x290.jpg) [06](06-aria-hud-690x300.jpg) [07](07-aria-hud-844x300.jpg) [08](08-aria-hud-844x390.jpg) [09](09-aria-hud-932x430.jpg) [10](10-aria-hud-1180x820.jpg) [11](11-aria-hud-874x286.jpg) [12](12-aria-hud-667x375.jpg)) |
| 5 | Touch settings: a compact HUD (on by default) and a hidden player frame, kept on this device only | ok | compact: 667x290 12.8 %, 844x390 7.5 %; compact, no frame: 667x290 9.4 %, 844x390 5.5 %; full: 667x290 31 %, 844x390 21.5 %; full, no frame: 667x290 21.2 %, 844x390 15.5 %; stored as mmo.touch.v1 = {"compactHud":true,"hideFrame":false,"camera":{"preset":"free","lockYaw":false,"zoom":{"default":0,"top":0,"free":0},"tilt":0}} ([13](13-aria-settings-touch-667x290.jpg) [14](14-aria-hud-compact-667x290.jpg) [15](15-aria-hud-compact-844x390.jpg) [16](16-aria-hud-compact-no-frame-667x290.jpg) [17](17-aria-hud-compact-no-frame-844x390.jpg) [18](18-aria-hud-full-667x290.jpg) [19](19-aria-hud-full-844x390.jpg) [20](20-aria-hud-full-no-frame-667x290.jpg) [21](21-aria-hud-full-no-frame-844x390.jpg)) |
| 6 | Camera view: Mặc định, Trên cao and Tự do, with and without Khóa xoay, at 667x290 and 844x390; kept after a reload | ok | fresh phone: Tự do + Khóa xoay off, pitch 0.80, 15.5 m, a drag turned 0.96 rad; default-locked: pitch 0.80, 15.5 m, drag turned 0.00 rad; default-turned: pitch 0.80, 15.5 m, drag turned 0.96 rad; top-locked: pitch 1.15, 20.0 m, drag turned 0.00 rad; top-turned: pitch 1.15, 20.0 m, drag turned 0.96 rad; free-locked: pitch 0.80, 15.5 m, drag turned 0.00 rad; free-turned: pitch 0.80, 15.5 m, drag turned 0.96 rad; Tự do tilted to 0.54 and pinched to 7.0 m, the same after a reload (0.54, 7.0 m); stored as mmo.touch.v1 = {"compactHud":true,"hideFrame":false,"camera":{"preset":"free","lockYaw":true,"zoom":{"default":0,"top":0,"free":7},"tilt":0.538}}; no mmo.camera.v1; back to Tự do unlocked: pitch 0.80, 15.5 m, a drag turned 0.96 rad ([22](22-aria-camera-fresh-phone-844x390.jpg) [23](23-aria-settings-camera-fresh-phone-844x390.jpg) [24](24-aria-camera-default-locked-667x290.jpg) [25](25-aria-camera-default-locked-844x390.jpg) [26](26-aria-camera-default-turned-667x290.jpg) [27](27-aria-camera-default-turned-844x390.jpg) [28](28-aria-camera-top-locked-667x290.jpg) [29](29-aria-camera-top-locked-844x390.jpg) [30](30-aria-camera-top-turned-667x290.jpg) [31](31-aria-camera-top-turned-844x390.jpg) [32](32-aria-camera-free-locked-667x290.jpg) [33](33-aria-camera-free-locked-844x390.jpg) [34](34-aria-camera-free-turned-667x290.jpg) [35](35-aria-camera-free-turned-844x390.jpg) [36](36-aria-camera-free-kept-after-reload-844x390.jpg) [37](37-aria-settings-camera-667x290.jpg)) |
| 7 | At 844x300 the menu holds Social, House, PK mode and Ladders; their bar is gone | ok | no social bar on the HUD; menu rows shown; Social opened from the menu ([38](38-aria-menu-844x300.jpg) [39](39-aria-social-from-menu.jpg)) |
| 8 | The stick walks the hero | ok | walked 10.5 units ([40](40-aria-stick.jpg)) |
| 9 | Tap Bram from afar: the hero walks up and the talk opens | ok | tapped from 10.3, talk opened, closed with the big button ([41](41-aria-bram-talk.jpg)) |
| 10 | Tap the notice board from afar: the hero walks up and reads it (m1_05 take) | ok | tapped from 8.5 (spot 1), stage 'do' at 2.5 from the board ([42](42-aria-board-before.jpg) [43](43-aria-board-read.jpg)) |
| 11 | Attack with no target picks the nearest monster and fights it | ok | picked sproutling (slot 136, 4.0 away), hp 1 → 0.957 ([44](44-aria-attack.jpg)) |
| 12 | A tap on a skill slot casts it at the target | ok | Chém Quét (slot 2) cast: skill:cleave (the auto-attack: skill:strike) ([45](45-aria-skill.jpg)) |
| 13 | Quick taps on Attack and a skill, and a pinch on the HUD, never zoom the page | ok | 6 quick taps on Attack and on skill 2, a pinch on the menu row: scale 1; gesturestart, gesturechange, dblclick cancelled ([46](46-aria-no-zoom.jpg)) |
| 14 | The bag opens as a full-screen sheet; the chat folds | ok | bag sheet 836x382 of 844x390 ([47](47-aria-bag.jpg) [48](48-aria-chat-open.jpg)) |
| 15 | A tap on the tracker opens the quest sheet; Đi tới walks and closes it | ok | 667x290: sheet 4,4,663,286, 2 × Đi tới; 844x390: sheet 4,4,840,386, 2 × Đi tới; the tracker never clipped; Đi tới → walk walk, sheet closed ([49](49-aria-tracker-667x290.jpg) [50](50-aria-quest-sheet-667x290.jpg) [51](51-aria-tracker-844x390.jpg) [52](52-aria-quest-sheet-844x390.jpg) [53](53-aria-quest-sheet-walk.jpg)) |
| 16 | Every panel and dialog is a full-screen sheet at 667x290: inside the screen, scrolling, no HUD over it | ok | character 4,4,663,286 ✕40; bag 4,4,663,286 ✕40; skills 4,4,663,286 ✕40; journal 4,4,663,286 ✕40; menu 4,4,663,286; settings 4,4,663,286 ✕40; social 4,4,663,286 ✕40; house 4,4,663,286 ✕40; pk 4,4,663,286 ✕40; shop 4,4,663,286 ✕40; market 4,4,663,286 ✕40; tier 4,4,663,286 ✕40; rift 4,4,663,286 ✕40; ladder 4,4,663,286 ✕40; craft 4,4,663,286 ✕40; mail 4,4,663,286 ✕40; dialogue 4,4,663,286 ✕40; board 4,4,663,286 ✕40; confirm 236,78,431,212 ([54](54-aria-sheet-character-667x290.jpg) [55](55-aria-sheet-character-844x390.jpg) [56](56-aria-sheet-character-932x430.jpg) [57](57-aria-sheet-character-1180x820.jpg) [58](58-aria-sheet-bag-667x290.jpg) [59](59-aria-sheet-bag-844x390.jpg) [60](60-aria-sheet-bag-932x430.jpg) [61](61-aria-sheet-bag-1180x820.jpg) [62](62-aria-sheet-skills-667x290.jpg) [63](63-aria-sheet-skills-844x390.jpg) [64](64-aria-sheet-journal-667x290.jpg) [65](65-aria-sheet-journal-844x390.jpg) [66](66-aria-sheet-journal-932x430.jpg) [67](67-aria-sheet-journal-1180x820.jpg) [68](68-aria-sheet-menu-667x290.jpg) [69](69-aria-sheet-menu-844x390.jpg) [70](70-aria-sheet-settings-667x290.jpg) [71](71-aria-sheet-settings-844x390.jpg) [72](72-aria-sheet-settings-932x430.jpg) [73](73-aria-sheet-settings-1180x820.jpg) [74](74-aria-sheet-social-667x290.jpg) [75](75-aria-sheet-social-844x390.jpg) [76](76-aria-sheet-house-667x290.jpg) [77](77-aria-sheet-house-844x390.jpg) [78](78-aria-sheet-pk-667x290.jpg) [79](79-aria-sheet-pk-844x390.jpg) [80](80-aria-sheet-shop-667x290.jpg) [81](81-aria-sheet-shop-844x390.jpg) [82](82-aria-sheet-market-667x290.jpg) [83](83-aria-sheet-market-844x390.jpg) [84](84-aria-sheet-tier-667x290.jpg) [85](85-aria-sheet-tier-844x390.jpg) [86](86-aria-sheet-rift-667x290.jpg) [87](87-aria-sheet-rift-844x390.jpg) [88](88-aria-sheet-ladder-667x290.jpg) [89](89-aria-sheet-ladder-844x390.jpg) [90](90-aria-sheet-craft-667x290.jpg) [91](91-aria-sheet-craft-844x390.jpg) [92](92-aria-sheet-mail-667x290.jpg) [93](93-aria-sheet-mail-844x390.jpg) [94](94-aria-sheet-dialogue-667x290.jpg) [95](95-aria-sheet-dialogue-844x390.jpg) [96](96-aria-sheet-board-667x290.jpg) [97](97-aria-sheet-board-844x390.jpg) [98](98-aria-sheet-confirm-667x290.jpg) [99](99-aria-sheet-confirm-844x390.jpg)) |
| 17 | The map is a full-screen sheet at every size: nothing cut off or covered, small zoom buttons, labels apart | ok | 844x300: panel 4,4,840,296, map 548x259, buttons 3.0 %, 8 labels; 844x390: panel 4,4,840,386, map 548x349, buttons 2.3 %, 8 labels; 932x430: panel 4,4,928,426, map 608x389, buttons 1.8 %, 8 labels; 1180x820: panel 4,4,1176,816, map 777x779, buttons 0.7 %, 10 labels; 844x300: pinch 25 → 60 px (page scale 1), drag 64 px, pin choice inside the map, Walk there → walk ([10](100-aria-map-844x300.jpg) [10](101-aria-map-844x390.jpg) [10](102-aria-map-932x430.jpg) [10](103-aria-map-1180x820.jpg) [10](104-aria-map-pinched.jpg) [10](105-aria-map-pin.jpg)) |
| 18 | Banners (the auto-walk, an invite, the guide) sit in the top-centre slot, clear of the controls and the tracker | ok | 667x290: target[243,4,453,51] mmo-invite[220,54,475,120] mmo-walk[224,123,471,166]; 690x300: target[254,4,464,51] mmo-invite[232,54,486,120] mmo-walk[235,123,483,166]; 844x300: target[331,4,541,51] mmo-invite[309,54,563,120] mmo-walk[312,123,560,166]; 844x390: target[331,4,541,51] mmo-invite[309,54,563,120] mmo-walk[312,123,560,166]; 932x430: target[375,4,585,51] mmo-invite[353,54,607,120] mmo-walk[356,123,604,166] ([10](106-aria-banners-667x290.jpg) [10](107-aria-banners-690x300.jpg) [10](108-aria-banners-844x300.jpg) [10](109-aria-banners-844x390.jpg) [11](110-aria-banners-932x430.jpg)) |
| 19 | Death: the respawn card fits a 667x290 screen and brings the hero back | ok | 667x290 card 208,78,459,212; 844x390 card 297,128,547,262; respawned ([11](111-aria-respawn-667x290.jpg) [11](112-aria-respawn-844x390.jpg)) |
| 20 | PC: the desktop HUD and panels are the mouse ones, with no touch settings | ok | no body.touch, no stick or Attack button, no touch settings; character and journal as before ([11](113-bo-desktop-1280x720.jpg) [11](114-bo-desktop-character-1280x720.jpg) [11](115-bo-desktop-journal-1280x720.jpg)) |
| 21 | PC: the camera view is Tự do by default, has its own rows and its own key | ok | Tự do by default: pitch 0.80, 15.5 m, unlocked, no key stored; Trên cao + Khóa xoay: pitch 1.15, 20.0 m, yaw 0, a right-drag held; back to Tự do 0.80, 15.5 m; mmo.camera.v1 = {"preset":"free","lockYaw":false,"zoom":{"default":0,"top":0,"free":0},"tilt":0}, no mmo.touch.v1 ([11](116-bo-settings-camera-desktop-1280x720.jpg) [11](117-bo-camera-top-locked-1280x720.jpg)) |
| 22 | PC: key 1 with no target hits the nearest monster, never the player beside | ok | picked bristlehog slot 144 (the nearest of 39 was 144), hp 1 → 0.992, a player 1.4 away ([11](118-bo-key1.jpg)) |
| 23 | PC: Tab cycles the monsters on screen by distance, Shift+Tab goes back | ok | targets 144 → 136 → 163 → 136 ([11](119-bo-tab.jpg)) |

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

![22-aria-camera-fresh-phone-844x390.jpg](22-aria-camera-fresh-phone-844x390.jpg)

![23-aria-settings-camera-fresh-phone-844x390.jpg](23-aria-settings-camera-fresh-phone-844x390.jpg)

![24-aria-camera-default-locked-667x290.jpg](24-aria-camera-default-locked-667x290.jpg)

![25-aria-camera-default-locked-844x390.jpg](25-aria-camera-default-locked-844x390.jpg)

![26-aria-camera-default-turned-667x290.jpg](26-aria-camera-default-turned-667x290.jpg)

![27-aria-camera-default-turned-844x390.jpg](27-aria-camera-default-turned-844x390.jpg)

![28-aria-camera-top-locked-667x290.jpg](28-aria-camera-top-locked-667x290.jpg)

![29-aria-camera-top-locked-844x390.jpg](29-aria-camera-top-locked-844x390.jpg)

![30-aria-camera-top-turned-667x290.jpg](30-aria-camera-top-turned-667x290.jpg)

![31-aria-camera-top-turned-844x390.jpg](31-aria-camera-top-turned-844x390.jpg)

![32-aria-camera-free-locked-667x290.jpg](32-aria-camera-free-locked-667x290.jpg)

![33-aria-camera-free-locked-844x390.jpg](33-aria-camera-free-locked-844x390.jpg)

![34-aria-camera-free-turned-667x290.jpg](34-aria-camera-free-turned-667x290.jpg)

![35-aria-camera-free-turned-844x390.jpg](35-aria-camera-free-turned-844x390.jpg)

![36-aria-camera-free-kept-after-reload-844x390.jpg](36-aria-camera-free-kept-after-reload-844x390.jpg)

![37-aria-settings-camera-667x290.jpg](37-aria-settings-camera-667x290.jpg)

![38-aria-menu-844x300.jpg](38-aria-menu-844x300.jpg)

![39-aria-social-from-menu.jpg](39-aria-social-from-menu.jpg)

![40-aria-stick.jpg](40-aria-stick.jpg)

![41-aria-bram-talk.jpg](41-aria-bram-talk.jpg)

![42-aria-board-before.jpg](42-aria-board-before.jpg)

![43-aria-board-read.jpg](43-aria-board-read.jpg)

![44-aria-attack.jpg](44-aria-attack.jpg)

![45-aria-skill.jpg](45-aria-skill.jpg)

![46-aria-no-zoom.jpg](46-aria-no-zoom.jpg)

![47-aria-bag.jpg](47-aria-bag.jpg)

![48-aria-chat-open.jpg](48-aria-chat-open.jpg)

![49-aria-tracker-667x290.jpg](49-aria-tracker-667x290.jpg)

![50-aria-quest-sheet-667x290.jpg](50-aria-quest-sheet-667x290.jpg)

![51-aria-tracker-844x390.jpg](51-aria-tracker-844x390.jpg)

![52-aria-quest-sheet-844x390.jpg](52-aria-quest-sheet-844x390.jpg)

![53-aria-quest-sheet-walk.jpg](53-aria-quest-sheet-walk.jpg)

![54-aria-sheet-character-667x290.jpg](54-aria-sheet-character-667x290.jpg)

![55-aria-sheet-character-844x390.jpg](55-aria-sheet-character-844x390.jpg)

![56-aria-sheet-character-932x430.jpg](56-aria-sheet-character-932x430.jpg)

![57-aria-sheet-character-1180x820.jpg](57-aria-sheet-character-1180x820.jpg)

![58-aria-sheet-bag-667x290.jpg](58-aria-sheet-bag-667x290.jpg)

![59-aria-sheet-bag-844x390.jpg](59-aria-sheet-bag-844x390.jpg)

![60-aria-sheet-bag-932x430.jpg](60-aria-sheet-bag-932x430.jpg)

![61-aria-sheet-bag-1180x820.jpg](61-aria-sheet-bag-1180x820.jpg)

![62-aria-sheet-skills-667x290.jpg](62-aria-sheet-skills-667x290.jpg)

![63-aria-sheet-skills-844x390.jpg](63-aria-sheet-skills-844x390.jpg)

![64-aria-sheet-journal-667x290.jpg](64-aria-sheet-journal-667x290.jpg)

![65-aria-sheet-journal-844x390.jpg](65-aria-sheet-journal-844x390.jpg)

![66-aria-sheet-journal-932x430.jpg](66-aria-sheet-journal-932x430.jpg)

![67-aria-sheet-journal-1180x820.jpg](67-aria-sheet-journal-1180x820.jpg)

![68-aria-sheet-menu-667x290.jpg](68-aria-sheet-menu-667x290.jpg)

![69-aria-sheet-menu-844x390.jpg](69-aria-sheet-menu-844x390.jpg)

![70-aria-sheet-settings-667x290.jpg](70-aria-sheet-settings-667x290.jpg)

![71-aria-sheet-settings-844x390.jpg](71-aria-sheet-settings-844x390.jpg)

![72-aria-sheet-settings-932x430.jpg](72-aria-sheet-settings-932x430.jpg)

![73-aria-sheet-settings-1180x820.jpg](73-aria-sheet-settings-1180x820.jpg)

![74-aria-sheet-social-667x290.jpg](74-aria-sheet-social-667x290.jpg)

![75-aria-sheet-social-844x390.jpg](75-aria-sheet-social-844x390.jpg)

![76-aria-sheet-house-667x290.jpg](76-aria-sheet-house-667x290.jpg)

![77-aria-sheet-house-844x390.jpg](77-aria-sheet-house-844x390.jpg)

![78-aria-sheet-pk-667x290.jpg](78-aria-sheet-pk-667x290.jpg)

![79-aria-sheet-pk-844x390.jpg](79-aria-sheet-pk-844x390.jpg)

![80-aria-sheet-shop-667x290.jpg](80-aria-sheet-shop-667x290.jpg)

![81-aria-sheet-shop-844x390.jpg](81-aria-sheet-shop-844x390.jpg)

![82-aria-sheet-market-667x290.jpg](82-aria-sheet-market-667x290.jpg)

![83-aria-sheet-market-844x390.jpg](83-aria-sheet-market-844x390.jpg)

![84-aria-sheet-tier-667x290.jpg](84-aria-sheet-tier-667x290.jpg)

![85-aria-sheet-tier-844x390.jpg](85-aria-sheet-tier-844x390.jpg)

![86-aria-sheet-rift-667x290.jpg](86-aria-sheet-rift-667x290.jpg)

![87-aria-sheet-rift-844x390.jpg](87-aria-sheet-rift-844x390.jpg)

![88-aria-sheet-ladder-667x290.jpg](88-aria-sheet-ladder-667x290.jpg)

![89-aria-sheet-ladder-844x390.jpg](89-aria-sheet-ladder-844x390.jpg)

![90-aria-sheet-craft-667x290.jpg](90-aria-sheet-craft-667x290.jpg)

![91-aria-sheet-craft-844x390.jpg](91-aria-sheet-craft-844x390.jpg)

![92-aria-sheet-mail-667x290.jpg](92-aria-sheet-mail-667x290.jpg)

![93-aria-sheet-mail-844x390.jpg](93-aria-sheet-mail-844x390.jpg)

![94-aria-sheet-dialogue-667x290.jpg](94-aria-sheet-dialogue-667x290.jpg)

![95-aria-sheet-dialogue-844x390.jpg](95-aria-sheet-dialogue-844x390.jpg)

![96-aria-sheet-board-667x290.jpg](96-aria-sheet-board-667x290.jpg)

![97-aria-sheet-board-844x390.jpg](97-aria-sheet-board-844x390.jpg)

![98-aria-sheet-confirm-667x290.jpg](98-aria-sheet-confirm-667x290.jpg)

![99-aria-sheet-confirm-844x390.jpg](99-aria-sheet-confirm-844x390.jpg)

![100-aria-map-844x300.jpg](100-aria-map-844x300.jpg)

![101-aria-map-844x390.jpg](101-aria-map-844x390.jpg)

![102-aria-map-932x430.jpg](102-aria-map-932x430.jpg)

![103-aria-map-1180x820.jpg](103-aria-map-1180x820.jpg)

![104-aria-map-pinched.jpg](104-aria-map-pinched.jpg)

![105-aria-map-pin.jpg](105-aria-map-pin.jpg)

![106-aria-banners-667x290.jpg](106-aria-banners-667x290.jpg)

![107-aria-banners-690x300.jpg](107-aria-banners-690x300.jpg)

![108-aria-banners-844x300.jpg](108-aria-banners-844x300.jpg)

![109-aria-banners-844x390.jpg](109-aria-banners-844x390.jpg)

![110-aria-banners-932x430.jpg](110-aria-banners-932x430.jpg)

![111-aria-respawn-667x290.jpg](111-aria-respawn-667x290.jpg)

![112-aria-respawn-844x390.jpg](112-aria-respawn-844x390.jpg)

![113-bo-desktop-1280x720.jpg](113-bo-desktop-1280x720.jpg)

![114-bo-desktop-character-1280x720.jpg](114-bo-desktop-character-1280x720.jpg)

![115-bo-desktop-journal-1280x720.jpg](115-bo-desktop-journal-1280x720.jpg)

![116-bo-settings-camera-desktop-1280x720.jpg](116-bo-settings-camera-desktop-1280x720.jpg)

![117-bo-camera-top-locked-1280x720.jpg](117-bo-camera-top-locked-1280x720.jpg)

![118-bo-key1.jpg](118-bo-key1.jpg)

![119-bo-tab.jpg](119-bo-tab.jpg)


Ports: web 52757, api 52754, game 52755.

