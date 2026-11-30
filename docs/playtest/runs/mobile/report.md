# e2e flow `mobile`: passed

Touch mode: the phone HUD, sheets and banners, the stick, Attack, skills, taps on people and objects; key 1 and Tab on a PC.

Run 2026-11-30T05:20:29.566Z, 365 s, by `pnpm e2e mobile` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A phone turns touch mode on by itself; held upright it asks to be turned | ok | body.touch with no ?touch, rotate hint in portrait with the rotation-lock card (Android steps) in view ([01](01-phone-title-landscape.jpg) [02](02-phone-portrait-rotate.jpg)) |
| 2 | Inside an app’s browser (Facebook, Threads, Instagram, an unnamed WKWebView) the rotate hint offers Safari or Chrome, a copy of the link and Chơi luôn; in Safari the lock card brings up Chơi luôn after 4 s | ok | fb-ios: facebook, “Trình duyệt trong Facebook không xoay ngang được”, x-safari-http link, copy ok; fb-android: facebook, “Trình duyệt trong Facebook không xoay ngang được”, intent link, copy ok; threads-ios: threads, “Trình duyệt trong Threads không xoay ngang được”, x-safari-http link, copy ok; instagram-android: instagram, “Trình duyệt trong Instagram không xoay ngang được”, intent link, copy ok; wkwebview-ios: webview, “Trình duyệt trong ứng dụng này không xoay ngang được”, x-safari-http link, copy ok; home-screen-ios: the rotation-lock card, Sao chép link (ok) and Chơi luôn after 4 s (again after a turn); safari-ios: the rotation-lock card, Sao chép link (ok) and Chơi luôn after 4 s (again after a turn) ([03](03-fb-ios-in-app-fb-ios-390x844.jpg) [04](04-fb-ios-in-app-fb-ios-copied-390x844.jpg) [05](05-fb-android-in-app-fb-android-390x844.jpg) [06](06-threads-ios-in-app-threads-ios-390x844.jpg) [07](07-instagram-android-in-app-instagram-android-390x844.jpg) [08](08-wkwebview-ios-in-app-wkwebview-ios-390x844.jpg) [09](09-home-screen-ios-in-app-home-screen-ios-lock-card-play-390x844.jpg) [10](10-safari-ios-in-app-safari-ios-lock-card-play-390x844.jpg)) |
| 3 | The game installs: its manifest, no installability error, cross-origin isolated | ok | manifest The Unfinished Hand (Unfinished Hand), start /play/, display fullscreen (fullscreen → standalone), landscape, icons 192x192, 512x512, 512x512 maskable, any; installability errors: none (Chrome lists in-incognito: the test browser is incognito); crossOriginIsolated true, SharedArrayBuffer function |
| 4 | The install guide (iPhone): opens once by itself, readable at 390x844 and 844x390, over the rotate hint | ok | iOS guide first (navigator.standalone), 4 steps with 4 pictures, 19 px print, inside and on top at 390x844 (over the rotate hint) and 844x390; the Android tab; none after Đã hiểu and a reload (mmo.install_hint = 1) ([11](11-ios-install-guide-ios-390x844.jpg) [12](12-ios-install-guide-ios-390x844-end.jpg) [13](13-ios-install-guide-ios-844x390.jpg) [14](14-ios-install-guide-android-tab-844x390.jpg)) |
| 5 | The install guide (Android): Chrome’s Install button where it offers one, the ⋮ steps otherwise | ok | Android guide first off iOS, the ⋮ steps; a beforeinstallprompt adds Cài đặt, which calls prompt() once and closes the guide ([15](15-android-install-guide-android-390x844.jpg) [16](16-android-install-guide-android-button-390x844.jpg)) |
| 6 | The install guide: “Mở bằng Safari” first inside Zalo; never in the app opened from the Home Screen | ok | the in-app note with its picture for a Zalo user agent; no guide with navigator.standalone true ([17](17-zalo-install-guide-zalo-390x844.jpg)) |
| 7 | The site’s “Play on your phone” section, linked from the hero, at 390 and 1280 px in Vietnamese and English | ok | /vi/ at 390 px: 2 guides, 8 pictures, no sideways scroll; /vi/ at 1280 px: 2 guides, 8 pictures, no sideways scroll; / at 390 px: 2 guides, 8 pictures, no sideways scroll; / at 1280 px: 2 guides, 8 pictures, no sideways scroll ([18](18-site-vi-site-phone-vi-390.jpg) [19](19-site-vi-site-phone-vi-390-more.jpg) [20](20-site-vi-site-phone-vi-1280.jpg) [21](21-site-vi-site-phone-vi-1280-more.jpg) [22](22-site-en-site-phone-en-390.jpg) [23](23-site-en-site-phone-en-390-more.jpg) [24](24-site-en-site-phone-en-1280.jpg) [25](25-site-en-site-phone-en-1280-more.jpg)) |
| 8 | The touch HUD in Vietnamese at 667x290, 690x300, 844x300, 844x390, 932x430, 1180x820, 874x286 and 667x375 | ok | 667x290 no overlap, HUD 12.8 %; 690x300 no overlap, HUD 12 %; 844x300 no overlap, HUD 9.8 %; 844x390 no overlap, HUD 7.5 %; 932x430 no overlap, HUD 6.2 %; 1180x820 no overlap, HUD 2.6 %; 874x286 no overlap, HUD 9.9 %; 667x375 no overlap, HUD 9.9 % ([26](26-aria-hud-667x290.jpg) [27](27-aria-hud-690x300.jpg) [28](28-aria-hud-844x300.jpg) [29](29-aria-hud-844x390.jpg) [30](30-aria-hud-932x430.jpg) [31](31-aria-hud-1180x820.jpg) [32](32-aria-hud-874x286.jpg) [33](33-aria-hud-667x375.jpg)) |
| 9 | Touch settings: a compact HUD (on by default) and a hidden player frame, kept on this device only | ok | compact: 667x290 12.8 %, 844x390 7.5 %; compact, no frame: 667x290 9.4 %, 844x390 5.5 %; full: 667x290 31 %, 844x390 21.5 %; full, no frame: 667x290 21.2 %, 844x390 15.5 %; stored as mmo.touch.v1 = {"compactHud":true,"hideFrame":false,"camera":{"preset":"free","lockYaw":false,"zoom":{"default":0,"top":0,"free":0},"tilt":0}} ([34](34-aria-settings-touch-667x290.jpg) [35](35-aria-hud-compact-667x290.jpg) [36](36-aria-hud-compact-844x390.jpg) [37](37-aria-hud-compact-no-frame-667x290.jpg) [38](38-aria-hud-compact-no-frame-844x390.jpg) [39](39-aria-hud-full-667x290.jpg) [40](40-aria-hud-full-844x390.jpg) [41](41-aria-hud-full-no-frame-667x290.jpg) [42](42-aria-hud-full-no-frame-844x390.jpg)) |
| 10 | The install guide opens again from the touch settings and from the menu | ok | Settings → Thêm vào Màn hình chính → Xem hướng dẫn, and Menu → Thêm vào Màn hình chính, each open the guide ([43](43-aria-settings-install-row-844x390.jpg) [44](44-aria-install-guide-from-settings-844x390.jpg) [45](45-aria-install-guide-from-menu-844x390.jpg)) |
| 11 | Camera view: Mặc định, Trên cao and Tự do, with and without Khóa xoay, at 667x290 and 844x390; kept after a reload | ok | fresh phone: Tự do + Khóa xoay off, pitch 0.80, 15.5 m, a drag turned 0.96 rad; default-locked: pitch 0.80, 15.5 m, drag turned 0.00 rad; default-turned: pitch 0.80, 15.5 m, drag turned 0.96 rad; top-locked: pitch 1.15, 20.0 m, drag turned 0.00 rad; top-turned: pitch 1.15, 20.0 m, drag turned 0.96 rad; free-locked: pitch 0.80, 15.5 m, drag turned 0.00 rad; free-turned: pitch 0.80, 15.5 m, drag turned 0.96 rad; Tự do tilted to 0.54 and pinched to 7.0 m, the same after a reload (0.54, 7.0 m); stored as mmo.touch.v1 = {"compactHud":true,"hideFrame":false,"camera":{"preset":"free","lockYaw":true,"zoom":{"default":0,"top":0,"free":7},"tilt":0.538}}; no mmo.camera.v1; back to Tự do unlocked: pitch 0.80, 15.5 m, a drag turned 0.96 rad ([46](46-aria-camera-fresh-phone-844x390.jpg) [47](47-aria-settings-camera-fresh-phone-844x390.jpg) [48](48-aria-camera-default-locked-667x290.jpg) [49](49-aria-camera-default-locked-844x390.jpg) [50](50-aria-camera-default-turned-667x290.jpg) [51](51-aria-camera-default-turned-844x390.jpg) [52](52-aria-camera-top-locked-667x290.jpg) [53](53-aria-camera-top-locked-844x390.jpg) [54](54-aria-camera-top-turned-667x290.jpg) [55](55-aria-camera-top-turned-844x390.jpg) [56](56-aria-camera-free-locked-667x290.jpg) [57](57-aria-camera-free-locked-844x390.jpg) [58](58-aria-camera-free-turned-667x290.jpg) [59](59-aria-camera-free-turned-844x390.jpg) [60](60-aria-camera-free-kept-after-reload-844x390.jpg) [61](61-aria-settings-camera-667x290.jpg)) |
| 12 | At 844x300 the menu holds Social, House, PK mode and Ladders; their bar is gone | ok | no social bar on the HUD; menu rows shown; Social opened from the menu ([62](62-aria-menu-844x300.jpg) [63](63-aria-social-from-menu.jpg)) |
| 13 | The stick walks the hero | ok | walked 10.3 units ([64](64-aria-stick.jpg)) |
| 14 | Tap Bram from afar: the hero walks up and the talk opens | ok | tapped from 10.3, talk opened, closed with the big button ([65](65-aria-bram-talk.jpg)) |
| 15 | Tap the notice board from afar: the hero walks up and reads it (m1_05 take) | ok | tapped from 8.5 (spot 1), stage 'do' at 2.5 from the board ([66](66-aria-board-before.jpg) [67](67-aria-board-read.jpg)) |
| 16 | Attack with no target picks the nearest monster and fights it | ok | picked sproutling (slot 132, 4.0 away), hp 1 → 0.953 ([68](68-aria-attack.jpg)) |
| 17 | A tap on a skill slot casts it at the target | ok | Chém Quét (slot 2) cast: skill:cleave, heard, fury 36 before the tap (cost 30) (the auto-attack: skill:strike) ([69](69-aria-skill.jpg)) |
| 18 | Quick taps on Attack and a skill, and a pinch on the HUD, never zoom the page | ok | 6 quick taps on Attack and on skill 2, a pinch on the menu row: scale 1; gesturestart, gesturechange, dblclick cancelled ([70](70-aria-no-zoom.jpg)) |
| 19 | The bag opens as a full-screen sheet; the chat folds | ok | bag sheet 836x382 of 844x390 ([71](71-aria-bag.jpg) [72](72-aria-chat-open.jpg)) |
| 20 | The chat sheet at 844x390 and 667x290: lines left-aligned, the log filling the sheet, the tabs on one row | ok | 2 login line(s) and 5 player lines; 844x390: sheet 4,4,444,386, 7 lines left-aligned, tabs on 1 row; 667x290: sheet 4,4,444,286, 7 lines left-aligned, scrolling, tabs on 1 row ([73](73-aria-chat-sheet-844x390.jpg) [74](74-aria-chat-sheet-667x290.jpg) [75](75-cam-chat-desktop.jpg)) |
| 21 | A tap on the tracker opens the quest sheet; Đi tới walks and closes it | ok | 667x290: sheet 4,4,663,286, 2 × Đi tới; 844x390: sheet 4,4,840,386, 2 × Đi tới; the tracker never clipped; Đi tới → walk walk, sheet closed ([76](76-aria-tracker-667x290.jpg) [77](77-aria-quest-sheet-667x290.jpg) [78](78-aria-tracker-844x390.jpg) [79](79-aria-quest-sheet-844x390.jpg) [80](80-aria-quest-sheet-walk.jpg)) |
| 22 | Every panel and dialog is a full-screen sheet at 667x290: inside the screen, scrolling, no HUD over it | ok | character 4,4,663,286 ✕40; bag 4,4,663,286 ✕40; skills 4,4,663,286 ✕40; journal 4,4,663,286 ✕40; menu 4,4,663,286; settings 4,4,663,286 ✕40; social 4,4,663,286 ✕40; house 4,4,663,286 ✕40; pk 4,4,663,286 ✕40; shop 4,4,663,286 ✕40; market 4,4,663,286 ✕40; tier 4,4,663,286 ✕40; rift 4,4,663,286 ✕40; ladder 4,4,663,286 ✕40; craft 4,4,663,286 ✕40; mail 4,4,663,286 ✕40; dialogue 4,4,663,286 ✕40; board 4,4,663,286 ✕40; confirm 236,78,431,212 ([81](81-aria-sheet-character-667x290.jpg) [82](82-aria-sheet-character-844x390.jpg) [83](83-aria-sheet-character-932x430.jpg) [84](84-aria-sheet-character-1180x820.jpg) [85](85-aria-sheet-bag-667x290.jpg) [86](86-aria-sheet-bag-844x390.jpg) [87](87-aria-sheet-bag-932x430.jpg) [88](88-aria-sheet-bag-1180x820.jpg) [89](89-aria-sheet-skills-667x290.jpg) [90](90-aria-sheet-skills-844x390.jpg) [91](91-aria-sheet-journal-667x290.jpg) [92](92-aria-sheet-journal-844x390.jpg) [93](93-aria-sheet-journal-932x430.jpg) [94](94-aria-sheet-journal-1180x820.jpg) [95](95-aria-sheet-menu-667x290.jpg) [96](96-aria-sheet-menu-844x390.jpg) [97](97-aria-sheet-settings-667x290.jpg) [98](98-aria-sheet-settings-844x390.jpg) [99](99-aria-sheet-settings-932x430.jpg) [10](100-aria-sheet-settings-1180x820.jpg) [10](101-aria-sheet-social-667x290.jpg) [10](102-aria-sheet-social-844x390.jpg) [10](103-aria-sheet-house-667x290.jpg) [10](104-aria-sheet-house-844x390.jpg) [10](105-aria-sheet-pk-667x290.jpg) [10](106-aria-sheet-pk-844x390.jpg) [10](107-aria-sheet-shop-667x290.jpg) [10](108-aria-sheet-shop-844x390.jpg) [10](109-aria-sheet-market-667x290.jpg) [11](110-aria-sheet-market-844x390.jpg) [11](111-aria-sheet-tier-667x290.jpg) [11](112-aria-sheet-tier-844x390.jpg) [11](113-aria-sheet-rift-667x290.jpg) [11](114-aria-sheet-rift-844x390.jpg) [11](115-aria-sheet-ladder-667x290.jpg) [11](116-aria-sheet-ladder-844x390.jpg) [11](117-aria-sheet-craft-667x290.jpg) [11](118-aria-sheet-craft-844x390.jpg) [11](119-aria-sheet-mail-667x290.jpg) [12](120-aria-sheet-mail-844x390.jpg) [12](121-aria-sheet-dialogue-667x290.jpg) [12](122-aria-sheet-dialogue-844x390.jpg) [12](123-aria-sheet-board-667x290.jpg) [12](124-aria-sheet-board-844x390.jpg) [12](125-aria-sheet-confirm-667x290.jpg) [12](126-aria-sheet-confirm-844x390.jpg)) |
| 23 | The map is a full-screen sheet at every size: nothing cut off or covered, small zoom buttons, labels apart | ok | 844x300: panel 4,4,840,296, map 548x259, buttons 3.0 %, 8 labels; 844x390: panel 4,4,840,386, map 548x349, buttons 2.3 %, 8 labels; 932x430: panel 4,4,928,426, map 608x389, buttons 1.8 %, 8 labels; 1180x820: panel 4,4,1176,816, map 777x779, buttons 0.7 %, 10 labels; 844x300: pinch 25 → 60 px (page scale 1), drag 64 px, pin choice inside the map, Walk there → walk ([12](127-aria-map-844x300.jpg) [12](128-aria-map-844x390.jpg) [12](129-aria-map-932x430.jpg) [13](130-aria-map-1180x820.jpg) [13](131-aria-map-pinched.jpg) [13](132-aria-map-pin.jpg)) |
| 24 | Banners (the auto-walk, an invite, the guide) sit in the top-centre slot, clear of the controls and the tracker | ok | 667x290: target[228,4,468,51] mmo-invite[220,54,475,120] mmo-walk[224,123,471,166]; 690x300: target[239,4,479,51] mmo-invite[232,54,486,120] mmo-walk[235,123,483,166]; 844x300: target[316,4,556,51] mmo-invite[309,54,563,120] mmo-walk[312,123,560,166]; 844x390: target[316,4,556,51] mmo-invite[309,54,563,120] mmo-walk[312,123,560,166]; 932x430: target[360,4,600,51] mmo-invite[353,54,607,120] mmo-walk[356,123,604,166] ([13](133-aria-banners-667x290.jpg) [13](134-aria-banners-690x300.jpg) [13](135-aria-banners-844x300.jpg) [13](136-aria-banners-844x390.jpg) [13](137-aria-banners-932x430.jpg)) |
| 25 | Death: the respawn card fits a 667x290 screen and brings the hero back | ok | 667x290 card 208,78,459,212; 844x390 card 297,128,547,262; respawned ([13](138-aria-respawn-667x290.jpg) [13](139-aria-respawn-844x390.jpg)) |
| 26 | PC: the desktop HUD and panels are the mouse ones, with no touch settings | ok | no body.touch, no stick or Attack button, no touch settings; character and journal as before ([14](140-bo-desktop-1280x720.jpg) [14](141-bo-desktop-character-1280x720.jpg) [14](142-bo-desktop-journal-1280x720.jpg)) |
| 27 | PC: the camera view is Tự do by default, has its own rows and its own key | ok | Tự do by default: pitch 0.80, 15.5 m, unlocked, no key stored; Trên cao + Khóa xoay: pitch 1.15, 20.0 m, yaw 0, a right-drag held; back to Tự do 0.80, 15.5 m; mmo.camera.v1 = {"preset":"free","lockYaw":false,"zoom":{"default":0,"top":0,"free":0},"tilt":0}, no mmo.touch.v1 ([14](143-bo-settings-camera-desktop-1280x720.jpg) [14](144-bo-camera-top-locked-1280x720.jpg)) |
| 28 | PC: key 1 with no target hits the nearest monster, never the player beside | ok | picked sproutling slot 132 (the nearest of 37 was 132), hp 1 → 0.953, a player 1.4 away ([14](145-bo-key1.jpg)) |
| 29 | PC: Tab cycles the monsters on screen by distance, Shift+Tab goes back | ok | targets 132 → 173 → 159 → 173 ([14](146-bo-tab.jpg)) |
| 30 | Phone: the player menu is a full sheet at 844x390 and 667x290, every button shown, the HUD under it | ok | 844x390: 7 buttons in 4,4,840,386; 667x290: 7 buttons in 4,4,663,286 ([14](147-aria-player-sheet-844x390.jpg) [14](148-aria-player-sheet-667x290.jpg)) |
| 31 | Phone: the target frame's ✕ drops the target (a mouse has no ✕; Esc and a click are as before) | ok | the ✕ shows on the phone only; a tap on it leaves no target and no frame ([14](149-aria-target-with-clear.jpg) [15](150-aria-target-dropped.jpg)) |
| 32 | Phone: the party frame fits its box at 844x390, 667x290 and 932x430, alone and with three, compact and full HUD | ok | alone: 844x390 [6,88,190,169] head 34, rows -, 84 px above the stick, 667x290 [6,88,190,167] head 32, rows -, 21 px above the stick, 932x430 [6,88,190,169] head 34, rows -, 110 px above the stick; three: 844x390 [6,88,190,208] head 34, rows 34/34, 45 px above the stick, 667x290 [6,88,190,182] head 32, rows 30/30, 6 px above the stick, 932x430 [6,88,190,208] head 34, rows 34/34, 71 px above the stick; three, full HUD: 844x390 [10,146,236,247] head 34, rows 34/34, 6 px above the stick, 667x290 [10,138,236,182] head 32, rows 30/30, 6 px above the stick, 932x430 [10,146,236,266] head 34, rows 34/34, 13 px above the stick; folds on the header, the ⋯ sheet has panel,invite,leave ([15](151-aria-party-one-844x390.jpg) [15](152-aria-party-one-667x290.jpg) [15](153-aria-party-one-932x430.jpg) [15](154-aria-party-three-844x390.jpg) [15](155-aria-party-three-667x290.jpg) [15](156-aria-party-three-932x430.jpg) [15](157-aria-party-three-full-844x390.jpg) [15](158-aria-party-three-full-667x290.jpg) [15](159-aria-party-three-full-932x430.jpg) [16](160-aria-party-three-folded-844x390.jpg) [16](161-aria-party-self-sheet-844x390.jpg)) |

## Notes

- Browser errors (first 2): Aria: console: Failed to load resource: the server responded with a status of 409 (Conflict) | Aria: console: Failed to load resource: the server responded with a status of 409 (Conflict)

## Screenshots

![01-phone-title-landscape.jpg](01-phone-title-landscape.jpg)

![02-phone-portrait-rotate.jpg](02-phone-portrait-rotate.jpg)

![03-fb-ios-in-app-fb-ios-390x844.jpg](03-fb-ios-in-app-fb-ios-390x844.jpg)

![04-fb-ios-in-app-fb-ios-copied-390x844.jpg](04-fb-ios-in-app-fb-ios-copied-390x844.jpg)

![05-fb-android-in-app-fb-android-390x844.jpg](05-fb-android-in-app-fb-android-390x844.jpg)

![06-threads-ios-in-app-threads-ios-390x844.jpg](06-threads-ios-in-app-threads-ios-390x844.jpg)

![07-instagram-android-in-app-instagram-android-390x844.jpg](07-instagram-android-in-app-instagram-android-390x844.jpg)

![08-wkwebview-ios-in-app-wkwebview-ios-390x844.jpg](08-wkwebview-ios-in-app-wkwebview-ios-390x844.jpg)

![09-home-screen-ios-in-app-home-screen-ios-lock-card-play-390x844.jpg](09-home-screen-ios-in-app-home-screen-ios-lock-card-play-390x844.jpg)

![10-safari-ios-in-app-safari-ios-lock-card-play-390x844.jpg](10-safari-ios-in-app-safari-ios-lock-card-play-390x844.jpg)

![11-ios-install-guide-ios-390x844.jpg](11-ios-install-guide-ios-390x844.jpg)

![12-ios-install-guide-ios-390x844-end.jpg](12-ios-install-guide-ios-390x844-end.jpg)

![13-ios-install-guide-ios-844x390.jpg](13-ios-install-guide-ios-844x390.jpg)

![14-ios-install-guide-android-tab-844x390.jpg](14-ios-install-guide-android-tab-844x390.jpg)

![15-android-install-guide-android-390x844.jpg](15-android-install-guide-android-390x844.jpg)

![16-android-install-guide-android-button-390x844.jpg](16-android-install-guide-android-button-390x844.jpg)

![17-zalo-install-guide-zalo-390x844.jpg](17-zalo-install-guide-zalo-390x844.jpg)

![18-site-vi-site-phone-vi-390.jpg](18-site-vi-site-phone-vi-390.jpg)

![19-site-vi-site-phone-vi-390-more.jpg](19-site-vi-site-phone-vi-390-more.jpg)

![20-site-vi-site-phone-vi-1280.jpg](20-site-vi-site-phone-vi-1280.jpg)

![21-site-vi-site-phone-vi-1280-more.jpg](21-site-vi-site-phone-vi-1280-more.jpg)

![22-site-en-site-phone-en-390.jpg](22-site-en-site-phone-en-390.jpg)

![23-site-en-site-phone-en-390-more.jpg](23-site-en-site-phone-en-390-more.jpg)

![24-site-en-site-phone-en-1280.jpg](24-site-en-site-phone-en-1280.jpg)

![25-site-en-site-phone-en-1280-more.jpg](25-site-en-site-phone-en-1280-more.jpg)

![26-aria-hud-667x290.jpg](26-aria-hud-667x290.jpg)

![27-aria-hud-690x300.jpg](27-aria-hud-690x300.jpg)

![28-aria-hud-844x300.jpg](28-aria-hud-844x300.jpg)

![29-aria-hud-844x390.jpg](29-aria-hud-844x390.jpg)

![30-aria-hud-932x430.jpg](30-aria-hud-932x430.jpg)

![31-aria-hud-1180x820.jpg](31-aria-hud-1180x820.jpg)

![32-aria-hud-874x286.jpg](32-aria-hud-874x286.jpg)

![33-aria-hud-667x375.jpg](33-aria-hud-667x375.jpg)

![34-aria-settings-touch-667x290.jpg](34-aria-settings-touch-667x290.jpg)

![35-aria-hud-compact-667x290.jpg](35-aria-hud-compact-667x290.jpg)

![36-aria-hud-compact-844x390.jpg](36-aria-hud-compact-844x390.jpg)

![37-aria-hud-compact-no-frame-667x290.jpg](37-aria-hud-compact-no-frame-667x290.jpg)

![38-aria-hud-compact-no-frame-844x390.jpg](38-aria-hud-compact-no-frame-844x390.jpg)

![39-aria-hud-full-667x290.jpg](39-aria-hud-full-667x290.jpg)

![40-aria-hud-full-844x390.jpg](40-aria-hud-full-844x390.jpg)

![41-aria-hud-full-no-frame-667x290.jpg](41-aria-hud-full-no-frame-667x290.jpg)

![42-aria-hud-full-no-frame-844x390.jpg](42-aria-hud-full-no-frame-844x390.jpg)

![43-aria-settings-install-row-844x390.jpg](43-aria-settings-install-row-844x390.jpg)

![44-aria-install-guide-from-settings-844x390.jpg](44-aria-install-guide-from-settings-844x390.jpg)

![45-aria-install-guide-from-menu-844x390.jpg](45-aria-install-guide-from-menu-844x390.jpg)

![46-aria-camera-fresh-phone-844x390.jpg](46-aria-camera-fresh-phone-844x390.jpg)

![47-aria-settings-camera-fresh-phone-844x390.jpg](47-aria-settings-camera-fresh-phone-844x390.jpg)

![48-aria-camera-default-locked-667x290.jpg](48-aria-camera-default-locked-667x290.jpg)

![49-aria-camera-default-locked-844x390.jpg](49-aria-camera-default-locked-844x390.jpg)

![50-aria-camera-default-turned-667x290.jpg](50-aria-camera-default-turned-667x290.jpg)

![51-aria-camera-default-turned-844x390.jpg](51-aria-camera-default-turned-844x390.jpg)

![52-aria-camera-top-locked-667x290.jpg](52-aria-camera-top-locked-667x290.jpg)

![53-aria-camera-top-locked-844x390.jpg](53-aria-camera-top-locked-844x390.jpg)

![54-aria-camera-top-turned-667x290.jpg](54-aria-camera-top-turned-667x290.jpg)

![55-aria-camera-top-turned-844x390.jpg](55-aria-camera-top-turned-844x390.jpg)

![56-aria-camera-free-locked-667x290.jpg](56-aria-camera-free-locked-667x290.jpg)

![57-aria-camera-free-locked-844x390.jpg](57-aria-camera-free-locked-844x390.jpg)

![58-aria-camera-free-turned-667x290.jpg](58-aria-camera-free-turned-667x290.jpg)

![59-aria-camera-free-turned-844x390.jpg](59-aria-camera-free-turned-844x390.jpg)

![60-aria-camera-free-kept-after-reload-844x390.jpg](60-aria-camera-free-kept-after-reload-844x390.jpg)

![61-aria-settings-camera-667x290.jpg](61-aria-settings-camera-667x290.jpg)

![62-aria-menu-844x300.jpg](62-aria-menu-844x300.jpg)

![63-aria-social-from-menu.jpg](63-aria-social-from-menu.jpg)

![64-aria-stick.jpg](64-aria-stick.jpg)

![65-aria-bram-talk.jpg](65-aria-bram-talk.jpg)

![66-aria-board-before.jpg](66-aria-board-before.jpg)

![67-aria-board-read.jpg](67-aria-board-read.jpg)

![68-aria-attack.jpg](68-aria-attack.jpg)

![69-aria-skill.jpg](69-aria-skill.jpg)

![70-aria-no-zoom.jpg](70-aria-no-zoom.jpg)

![71-aria-bag.jpg](71-aria-bag.jpg)

![72-aria-chat-open.jpg](72-aria-chat-open.jpg)

![73-aria-chat-sheet-844x390.jpg](73-aria-chat-sheet-844x390.jpg)

![74-aria-chat-sheet-667x290.jpg](74-aria-chat-sheet-667x290.jpg)

![75-cam-chat-desktop.jpg](75-cam-chat-desktop.jpg)

![76-aria-tracker-667x290.jpg](76-aria-tracker-667x290.jpg)

![77-aria-quest-sheet-667x290.jpg](77-aria-quest-sheet-667x290.jpg)

![78-aria-tracker-844x390.jpg](78-aria-tracker-844x390.jpg)

![79-aria-quest-sheet-844x390.jpg](79-aria-quest-sheet-844x390.jpg)

![80-aria-quest-sheet-walk.jpg](80-aria-quest-sheet-walk.jpg)

![81-aria-sheet-character-667x290.jpg](81-aria-sheet-character-667x290.jpg)

![82-aria-sheet-character-844x390.jpg](82-aria-sheet-character-844x390.jpg)

![83-aria-sheet-character-932x430.jpg](83-aria-sheet-character-932x430.jpg)

![84-aria-sheet-character-1180x820.jpg](84-aria-sheet-character-1180x820.jpg)

![85-aria-sheet-bag-667x290.jpg](85-aria-sheet-bag-667x290.jpg)

![86-aria-sheet-bag-844x390.jpg](86-aria-sheet-bag-844x390.jpg)

![87-aria-sheet-bag-932x430.jpg](87-aria-sheet-bag-932x430.jpg)

![88-aria-sheet-bag-1180x820.jpg](88-aria-sheet-bag-1180x820.jpg)

![89-aria-sheet-skills-667x290.jpg](89-aria-sheet-skills-667x290.jpg)

![90-aria-sheet-skills-844x390.jpg](90-aria-sheet-skills-844x390.jpg)

![91-aria-sheet-journal-667x290.jpg](91-aria-sheet-journal-667x290.jpg)

![92-aria-sheet-journal-844x390.jpg](92-aria-sheet-journal-844x390.jpg)

![93-aria-sheet-journal-932x430.jpg](93-aria-sheet-journal-932x430.jpg)

![94-aria-sheet-journal-1180x820.jpg](94-aria-sheet-journal-1180x820.jpg)

![95-aria-sheet-menu-667x290.jpg](95-aria-sheet-menu-667x290.jpg)

![96-aria-sheet-menu-844x390.jpg](96-aria-sheet-menu-844x390.jpg)

![97-aria-sheet-settings-667x290.jpg](97-aria-sheet-settings-667x290.jpg)

![98-aria-sheet-settings-844x390.jpg](98-aria-sheet-settings-844x390.jpg)

![99-aria-sheet-settings-932x430.jpg](99-aria-sheet-settings-932x430.jpg)

![100-aria-sheet-settings-1180x820.jpg](100-aria-sheet-settings-1180x820.jpg)

![101-aria-sheet-social-667x290.jpg](101-aria-sheet-social-667x290.jpg)

![102-aria-sheet-social-844x390.jpg](102-aria-sheet-social-844x390.jpg)

![103-aria-sheet-house-667x290.jpg](103-aria-sheet-house-667x290.jpg)

![104-aria-sheet-house-844x390.jpg](104-aria-sheet-house-844x390.jpg)

![105-aria-sheet-pk-667x290.jpg](105-aria-sheet-pk-667x290.jpg)

![106-aria-sheet-pk-844x390.jpg](106-aria-sheet-pk-844x390.jpg)

![107-aria-sheet-shop-667x290.jpg](107-aria-sheet-shop-667x290.jpg)

![108-aria-sheet-shop-844x390.jpg](108-aria-sheet-shop-844x390.jpg)

![109-aria-sheet-market-667x290.jpg](109-aria-sheet-market-667x290.jpg)

![110-aria-sheet-market-844x390.jpg](110-aria-sheet-market-844x390.jpg)

![111-aria-sheet-tier-667x290.jpg](111-aria-sheet-tier-667x290.jpg)

![112-aria-sheet-tier-844x390.jpg](112-aria-sheet-tier-844x390.jpg)

![113-aria-sheet-rift-667x290.jpg](113-aria-sheet-rift-667x290.jpg)

![114-aria-sheet-rift-844x390.jpg](114-aria-sheet-rift-844x390.jpg)

![115-aria-sheet-ladder-667x290.jpg](115-aria-sheet-ladder-667x290.jpg)

![116-aria-sheet-ladder-844x390.jpg](116-aria-sheet-ladder-844x390.jpg)

![117-aria-sheet-craft-667x290.jpg](117-aria-sheet-craft-667x290.jpg)

![118-aria-sheet-craft-844x390.jpg](118-aria-sheet-craft-844x390.jpg)

![119-aria-sheet-mail-667x290.jpg](119-aria-sheet-mail-667x290.jpg)

![120-aria-sheet-mail-844x390.jpg](120-aria-sheet-mail-844x390.jpg)

![121-aria-sheet-dialogue-667x290.jpg](121-aria-sheet-dialogue-667x290.jpg)

![122-aria-sheet-dialogue-844x390.jpg](122-aria-sheet-dialogue-844x390.jpg)

![123-aria-sheet-board-667x290.jpg](123-aria-sheet-board-667x290.jpg)

![124-aria-sheet-board-844x390.jpg](124-aria-sheet-board-844x390.jpg)

![125-aria-sheet-confirm-667x290.jpg](125-aria-sheet-confirm-667x290.jpg)

![126-aria-sheet-confirm-844x390.jpg](126-aria-sheet-confirm-844x390.jpg)

![127-aria-map-844x300.jpg](127-aria-map-844x300.jpg)

![128-aria-map-844x390.jpg](128-aria-map-844x390.jpg)

![129-aria-map-932x430.jpg](129-aria-map-932x430.jpg)

![130-aria-map-1180x820.jpg](130-aria-map-1180x820.jpg)

![131-aria-map-pinched.jpg](131-aria-map-pinched.jpg)

![132-aria-map-pin.jpg](132-aria-map-pin.jpg)

![133-aria-banners-667x290.jpg](133-aria-banners-667x290.jpg)

![134-aria-banners-690x300.jpg](134-aria-banners-690x300.jpg)

![135-aria-banners-844x300.jpg](135-aria-banners-844x300.jpg)

![136-aria-banners-844x390.jpg](136-aria-banners-844x390.jpg)

![137-aria-banners-932x430.jpg](137-aria-banners-932x430.jpg)

![138-aria-respawn-667x290.jpg](138-aria-respawn-667x290.jpg)

![139-aria-respawn-844x390.jpg](139-aria-respawn-844x390.jpg)

![140-bo-desktop-1280x720.jpg](140-bo-desktop-1280x720.jpg)

![141-bo-desktop-character-1280x720.jpg](141-bo-desktop-character-1280x720.jpg)

![142-bo-desktop-journal-1280x720.jpg](142-bo-desktop-journal-1280x720.jpg)

![143-bo-settings-camera-desktop-1280x720.jpg](143-bo-settings-camera-desktop-1280x720.jpg)

![144-bo-camera-top-locked-1280x720.jpg](144-bo-camera-top-locked-1280x720.jpg)

![145-bo-key1.jpg](145-bo-key1.jpg)

![146-bo-tab.jpg](146-bo-tab.jpg)

![147-aria-player-sheet-844x390.jpg](147-aria-player-sheet-844x390.jpg)

![148-aria-player-sheet-667x290.jpg](148-aria-player-sheet-667x290.jpg)

![149-aria-target-with-clear.jpg](149-aria-target-with-clear.jpg)

![150-aria-target-dropped.jpg](150-aria-target-dropped.jpg)

![151-aria-party-one-844x390.jpg](151-aria-party-one-844x390.jpg)

![152-aria-party-one-667x290.jpg](152-aria-party-one-667x290.jpg)

![153-aria-party-one-932x430.jpg](153-aria-party-one-932x430.jpg)

![154-aria-party-three-844x390.jpg](154-aria-party-three-844x390.jpg)

![155-aria-party-three-667x290.jpg](155-aria-party-three-667x290.jpg)

![156-aria-party-three-932x430.jpg](156-aria-party-three-932x430.jpg)

![157-aria-party-three-full-844x390.jpg](157-aria-party-three-full-844x390.jpg)

![158-aria-party-three-full-667x290.jpg](158-aria-party-three-full-667x290.jpg)

![159-aria-party-three-full-932x430.jpg](159-aria-party-three-full-932x430.jpg)

![160-aria-party-three-folded-844x390.jpg](160-aria-party-three-folded-844x390.jpg)

![161-aria-party-self-sheet-844x390.jpg](161-aria-party-self-sheet-844x390.jpg)


Ports: web 51776, api 51773, game 51774.

