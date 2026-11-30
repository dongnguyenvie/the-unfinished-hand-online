# e2e flow `mobile`: passed

Touch mode: the phone HUD, sheets and banners, the stick, Attack, skills, taps on people and objects; key 1 and Tab on a PC.

Run 2026-11-30T05:35:06.275Z, 401 s, by `pnpm e2e mobile` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A phone turns touch mode on by itself; held upright it asks to be turned | ok | body.touch with no ?touch, rotate hint in portrait with the rotation-lock card (Android steps) in view ([01](01-phone-title-landscape.jpg) [02](02-phone-portrait-rotate.jpg)) |
| 2 | Inside an app’s browser (Facebook, Threads, Instagram, an unnamed WKWebView) the rotate hint offers Safari or Chrome, a copy of the link, Xoay ngang and Chơi dọc; in Safari the lock card brings up both after 4 s | ok | fb-ios: facebook, “Trình duyệt trong Facebook không xoay ngang được”, x-safari-http link, copy ok, Xoay ngang: rotated mode; fb-android: facebook, “Trình duyệt trong Facebook không xoay ngang được”, intent link, copy ok, Xoay ngang: rotated mode; threads-ios: threads, “Trình duyệt trong Threads không xoay ngang được”, x-safari-http link, copy ok, Chơi dọc: upright; instagram-android: instagram, “Trình duyệt trong Instagram không xoay ngang được”, intent link, copy ok, Chơi dọc: upright; wkwebview-ios: webview, “Trình duyệt trong ứng dụng này không xoay ngang được”, x-safari-http link, copy ok, Xoay ngang: rotated mode; home-screen-ios: the rotation-lock card, Xoay ngang / Chơi dọc and Sao chép link (ok) after 4 s (again after a turn), Chơi dọc: upright; safari-ios: the rotation-lock card, Xoay ngang / Chơi dọc and Sao chép link (ok) after 4 s (again after a turn), Xoay ngang: rotated mode ([03](03-fb-ios-in-app-fb-ios-390x844.jpg) [04](04-fb-ios-in-app-fb-ios-copied-390x844.jpg) [05](05-fb-android-in-app-fb-android-390x844.jpg) [06](06-threads-ios-in-app-threads-ios-390x844.jpg) [07](07-instagram-android-in-app-instagram-android-390x844.jpg) [08](08-wkwebview-ios-in-app-wkwebview-ios-390x844.jpg) [09](09-home-screen-ios-in-app-home-screen-ios-lock-card-play-390x844.jpg) [10](10-safari-ios-in-app-safari-ios-lock-card-play-390x844.jpg)) |
| 3 | Rotated mode: Xoay ngang turns the game inside an upright 390x844 page; stick, tap to target, a skill, chat, a sheet | ok | frame 844x390 turned in 390x844, isolated, hint shown; stick walked 7.8; tapped sproutling at game (550, 307) = page (82.77249923155512, 550.4895899823254): target 149; skill:cleave cast from its slot; chat typed and sent; bag sheet 4,4,840,386 inside the frame, its list scrolls; hint dismissed; landscape: frame flat 844x390, zone running ([11](11-rota-rotated-0-lock-card-play.jpg) [12](12-rota-rotated-1-in-zone-390x844.jpg) [13](13-rota-rotated-2-stick.jpg) [14](14-rota-rotated-3-target.jpg) [15](15-rota-rotated-4-skill.jpg) [16](16-rota-rotated-5-chat.jpg) [17](17-rota-rotated-6-bag-sheet.jpg) [18](18-rota-rotated-7-landscape-844x390.jpg)) |
| 4 | The game installs: its manifest, no installability error, cross-origin isolated | ok | manifest The Unfinished Hand (Unfinished Hand), start /play/, display fullscreen (fullscreen → standalone), landscape, icons 192x192, 512x512, 512x512 maskable, any; installability errors: none (Chrome lists in-incognito: the test browser is incognito); crossOriginIsolated true, SharedArrayBuffer function |
| 5 | The install guide (iPhone): opens once by itself, readable at 390x844 and 844x390, over the rotate hint | ok | iOS guide first (navigator.standalone), 4 steps with 4 pictures, 19 px print, inside and on top at 390x844 (over the rotate hint) and 844x390; the Android tab; none after Đã hiểu and a reload (mmo.install_hint = 1) ([19](19-ios-install-guide-ios-390x844.jpg) [20](20-ios-install-guide-ios-390x844-end.jpg) [21](21-ios-install-guide-ios-844x390.jpg) [22](22-ios-install-guide-android-tab-844x390.jpg)) |
| 6 | The install guide (Android): Chrome’s Install button where it offers one, the ⋮ steps otherwise | ok | Android guide first off iOS, the ⋮ steps; a beforeinstallprompt adds Cài đặt, which calls prompt() once and closes the guide ([23](23-android-install-guide-android-390x844.jpg) [24](24-android-install-guide-android-button-390x844.jpg)) |
| 7 | The install guide: “Mở bằng Safari” first inside Zalo; never in the app opened from the Home Screen | ok | the in-app note with its picture for a Zalo user agent; no guide with navigator.standalone true ([25](25-zalo-install-guide-zalo-390x844.jpg)) |
| 8 | The site’s “Play on your phone” section, linked from the hero, at 390 and 1280 px in Vietnamese and English | ok | /vi/ at 390 px: 2 guides, 8 pictures, no sideways scroll; /vi/ at 1280 px: 2 guides, 8 pictures, no sideways scroll; / at 390 px: 2 guides, 8 pictures, no sideways scroll; / at 1280 px: 2 guides, 8 pictures, no sideways scroll ([26](26-site-vi-site-phone-vi-390.jpg) [27](27-site-vi-site-phone-vi-390-more.jpg) [28](28-site-vi-site-phone-vi-1280.jpg) [29](29-site-vi-site-phone-vi-1280-more.jpg) [30](30-site-en-site-phone-en-390.jpg) [31](31-site-en-site-phone-en-390-more.jpg) [32](32-site-en-site-phone-en-1280.jpg) [33](33-site-en-site-phone-en-1280-more.jpg)) |
| 9 | The touch HUD in Vietnamese at 667x290, 690x300, 844x300, 844x390, 932x430, 1180x820, 874x286 and 667x375 | ok | 667x290 no overlap, HUD 12.8 %; 690x300 no overlap, HUD 12 %; 844x300 no overlap, HUD 9.8 %; 844x390 no overlap, HUD 7.5 %; 932x430 no overlap, HUD 6.2 %; 1180x820 no overlap, HUD 2.6 %; 874x286 no overlap, HUD 9.9 %; 667x375 no overlap, HUD 9.9 % ([34](34-aria-hud-667x290.jpg) [35](35-aria-hud-690x300.jpg) [36](36-aria-hud-844x300.jpg) [37](37-aria-hud-844x390.jpg) [38](38-aria-hud-932x430.jpg) [39](39-aria-hud-1180x820.jpg) [40](40-aria-hud-874x286.jpg) [41](41-aria-hud-667x375.jpg)) |
| 10 | Touch settings: a compact HUD (on by default) and a hidden player frame, kept on this device only | ok | compact: 667x290 12.8 %, 844x390 7.5 %; compact, no frame: 667x290 9.4 %, 844x390 5.5 %; full: 667x290 31 %, 844x390 21.5 %; full, no frame: 667x290 21.2 %, 844x390 15.5 %; stored as mmo.touch.v1 = {"compactHud":true,"hideFrame":false,"camera":{"preset":"free","lockYaw":false,"zoom":{"default":0,"top":0,"free":0},"tilt":0}} ([42](42-aria-settings-touch-667x290.jpg) [43](43-aria-hud-compact-667x290.jpg) [44](44-aria-hud-compact-844x390.jpg) [45](45-aria-hud-compact-no-frame-667x290.jpg) [46](46-aria-hud-compact-no-frame-844x390.jpg) [47](47-aria-hud-full-667x290.jpg) [48](48-aria-hud-full-844x390.jpg) [49](49-aria-hud-full-no-frame-667x290.jpg) [50](50-aria-hud-full-no-frame-844x390.jpg)) |
| 11 | The install guide opens again from the touch settings and from the menu | ok | Settings → Thêm vào Màn hình chính → Xem hướng dẫn, and Menu → Thêm vào Màn hình chính, each open the guide ([51](51-aria-settings-install-row-844x390.jpg) [52](52-aria-install-guide-from-settings-844x390.jpg) [53](53-aria-install-guide-from-menu-844x390.jpg)) |
| 12 | Camera view: Mặc định, Trên cao and Tự do, with and without Khóa xoay, at 667x290 and 844x390; kept after a reload | ok | fresh phone: Tự do + Khóa xoay off, pitch 0.80, 15.5 m, a drag turned 0.96 rad; default-locked: pitch 0.80, 15.5 m, drag turned 0.00 rad; default-turned: pitch 0.80, 15.5 m, drag turned 0.96 rad; top-locked: pitch 1.15, 20.0 m, drag turned 0.00 rad; top-turned: pitch 1.15, 20.0 m, drag turned 0.96 rad; free-locked: pitch 0.80, 15.5 m, drag turned 0.00 rad; free-turned: pitch 0.80, 15.5 m, drag turned 0.96 rad; Tự do tilted to 0.54 and pinched to 7.0 m, the same after a reload (0.54, 7.0 m); stored as mmo.touch.v1 = {"compactHud":true,"hideFrame":false,"camera":{"preset":"free","lockYaw":true,"zoom":{"default":0,"top":0,"free":7},"tilt":0.538}}; no mmo.camera.v1; back to Tự do unlocked: pitch 0.80, 15.5 m, a drag turned 0.96 rad ([54](54-aria-camera-fresh-phone-844x390.jpg) [55](55-aria-settings-camera-fresh-phone-844x390.jpg) [56](56-aria-camera-default-locked-667x290.jpg) [57](57-aria-camera-default-locked-844x390.jpg) [58](58-aria-camera-default-turned-667x290.jpg) [59](59-aria-camera-default-turned-844x390.jpg) [60](60-aria-camera-top-locked-667x290.jpg) [61](61-aria-camera-top-locked-844x390.jpg) [62](62-aria-camera-top-turned-667x290.jpg) [63](63-aria-camera-top-turned-844x390.jpg) [64](64-aria-camera-free-locked-667x290.jpg) [65](65-aria-camera-free-locked-844x390.jpg) [66](66-aria-camera-free-turned-667x290.jpg) [67](67-aria-camera-free-turned-844x390.jpg) [68](68-aria-camera-free-kept-after-reload-844x390.jpg) [69](69-aria-settings-camera-667x290.jpg)) |
| 13 | At 844x300 the menu holds Social, House, PK mode and Ladders; their bar is gone | ok | no social bar on the HUD; menu rows shown; Social opened from the menu ([70](70-aria-menu-844x300.jpg) [71](71-aria-social-from-menu.jpg)) |
| 14 | The stick walks the hero | ok | walked 10.3 units ([72](72-aria-stick.jpg)) |
| 15 | Tap Bram from afar: the hero walks up and the talk opens | ok | tapped from 10.3, talk opened, closed with the big button ([73](73-aria-bram-talk.jpg)) |
| 16 | Tap the notice board from afar: the hero walks up and reads it (m1_05 take) | ok | tapped from 8.5 (spot 1), stage 'do' at 2.5 from the board ([74](74-aria-board-before.jpg) [75](75-aria-board-read.jpg)) |
| 17 | Attack with no target picks the nearest monster and fights it | ok | picked sproutling (slot 206, 4.0 away), hp 1 → 0.957 ([76](76-aria-attack.jpg)) |
| 18 | A tap on a skill slot casts it at the target | ok | Chém Quét (slot 2) cast: skill:cleave, heard, fury 36 before the tap (cost 30) (the auto-attack: skill:strike) ([77](77-aria-skill.jpg)) |
| 19 | Quick taps on Attack and a skill, and a pinch on the HUD, never zoom the page | ok | 6 quick taps on Attack and on skill 2, a pinch on the menu row: scale 1; gesturestart, gesturechange, dblclick cancelled ([78](78-aria-no-zoom.jpg)) |
| 20 | The bag opens as a full-screen sheet; the chat folds | ok | bag sheet 836x382 of 844x390 ([79](79-aria-bag.jpg) [80](80-aria-chat-open.jpg)) |
| 21 | The chat sheet at 844x390 and 667x290: lines left-aligned, the log filling the sheet, the tabs on one row | ok | 3 login line(s) and 5 player lines; 844x390: sheet 4,4,444,386, 8 lines left-aligned, tabs on 1 row; 667x290: sheet 4,4,444,286, 8 lines left-aligned, scrolling, tabs on 1 row ([81](81-aria-chat-sheet-844x390.jpg) [82](82-aria-chat-sheet-667x290.jpg) [83](83-cam-chat-desktop.jpg)) |
| 22 | A tap on the tracker opens the quest sheet; Đi tới walks and closes it | ok | 667x290: sheet 4,4,663,286, 3 × Đi tới; 844x390: sheet 4,4,840,386, 3 × Đi tới; the tracker never clipped; Đi tới → walk walk, sheet closed ([84](84-aria-tracker-667x290.jpg) [85](85-aria-quest-sheet-667x290.jpg) [86](86-aria-tracker-844x390.jpg) [87](87-aria-quest-sheet-844x390.jpg) [88](88-aria-quest-sheet-walk.jpg)) |
| 23 | Every panel and dialog is a full-screen sheet at 667x290: inside the screen, scrolling, no HUD over it | ok | character 4,4,663,286 ✕40; bag 4,4,663,286 ✕40; skills 4,4,663,286 ✕40; journal 4,4,663,286 ✕40; menu 4,4,663,286; settings 4,4,663,286 ✕40; social 4,4,663,286 ✕40; house 4,4,663,286 ✕40; pk 4,4,663,286 ✕40; shop 4,4,663,286 ✕40; market 4,4,663,286 ✕40; tier 4,4,663,286 ✕40; rift 4,4,663,286 ✕40; ladder 4,4,663,286 ✕40; craft 4,4,663,286 ✕40; mail 4,4,663,286 ✕40; dialogue 4,4,663,286 ✕40; board 4,4,663,286 ✕40; confirm 236,78,431,212 ([89](89-aria-sheet-character-667x290.jpg) [90](90-aria-sheet-character-844x390.jpg) [91](91-aria-sheet-character-932x430.jpg) [92](92-aria-sheet-character-1180x820.jpg) [93](93-aria-sheet-bag-667x290.jpg) [94](94-aria-sheet-bag-844x390.jpg) [95](95-aria-sheet-bag-932x430.jpg) [96](96-aria-sheet-bag-1180x820.jpg) [97](97-aria-sheet-skills-667x290.jpg) [98](98-aria-sheet-skills-844x390.jpg) [99](99-aria-sheet-journal-667x290.jpg) [10](100-aria-sheet-journal-844x390.jpg) [10](101-aria-sheet-journal-932x430.jpg) [10](102-aria-sheet-journal-1180x820.jpg) [10](103-aria-sheet-menu-667x290.jpg) [10](104-aria-sheet-menu-844x390.jpg) [10](105-aria-sheet-settings-667x290.jpg) [10](106-aria-sheet-settings-844x390.jpg) [10](107-aria-sheet-settings-932x430.jpg) [10](108-aria-sheet-settings-1180x820.jpg) [10](109-aria-sheet-social-667x290.jpg) [11](110-aria-sheet-social-844x390.jpg) [11](111-aria-sheet-house-667x290.jpg) [11](112-aria-sheet-house-844x390.jpg) [11](113-aria-sheet-pk-667x290.jpg) [11](114-aria-sheet-pk-844x390.jpg) [11](115-aria-sheet-shop-667x290.jpg) [11](116-aria-sheet-shop-844x390.jpg) [11](117-aria-sheet-market-667x290.jpg) [11](118-aria-sheet-market-844x390.jpg) [11](119-aria-sheet-tier-667x290.jpg) [12](120-aria-sheet-tier-844x390.jpg) [12](121-aria-sheet-rift-667x290.jpg) [12](122-aria-sheet-rift-844x390.jpg) [12](123-aria-sheet-ladder-667x290.jpg) [12](124-aria-sheet-ladder-844x390.jpg) [12](125-aria-sheet-craft-667x290.jpg) [12](126-aria-sheet-craft-844x390.jpg) [12](127-aria-sheet-mail-667x290.jpg) [12](128-aria-sheet-mail-844x390.jpg) [12](129-aria-sheet-dialogue-667x290.jpg) [13](130-aria-sheet-dialogue-844x390.jpg) [13](131-aria-sheet-board-667x290.jpg) [13](132-aria-sheet-board-844x390.jpg) [13](133-aria-sheet-confirm-667x290.jpg) [13](134-aria-sheet-confirm-844x390.jpg)) |
| 24 | The map is a full-screen sheet at every size: nothing cut off or covered, small zoom buttons, labels apart | ok | 844x300: panel 4,4,840,296, map 548x259, buttons 3.0 %, 8 labels; 844x390: panel 4,4,840,386, map 548x349, buttons 2.3 %, 8 labels; 932x430: panel 4,4,928,426, map 608x389, buttons 1.8 %, 8 labels; 1180x820: panel 4,4,1176,816, map 777x779, buttons 0.7 %, 10 labels; 844x300: pinch 25 → 60 px (page scale 1), drag 64 px, pin choice inside the map, Walk there → walk ([13](135-aria-map-844x300.jpg) [13](136-aria-map-844x390.jpg) [13](137-aria-map-932x430.jpg) [13](138-aria-map-1180x820.jpg) [13](139-aria-map-pinched.jpg) [14](140-aria-map-pin.jpg)) |
| 25 | Banners (the auto-walk, an invite, the guide) sit in the top-centre slot, clear of the controls and the tracker | ok | 667x290: target[228,4,468,51] mmo-invite[220,54,475,120] mmo-walk[224,123,471,166]; 690x300: target[239,4,479,51] mmo-invite[232,54,486,120] mmo-walk[235,123,483,166]; 844x300: target[316,4,556,51] mmo-invite[309,54,563,120] mmo-walk[312,123,560,166]; 844x390: target[316,4,556,51] mmo-invite[309,54,563,120] mmo-walk[312,123,560,166]; 932x430: target[360,4,600,51] mmo-invite[353,54,607,120] mmo-walk[356,123,604,166] ([14](141-aria-banners-667x290.jpg) [14](142-aria-banners-690x300.jpg) [14](143-aria-banners-844x300.jpg) [14](144-aria-banners-844x390.jpg) [14](145-aria-banners-932x430.jpg)) |
| 26 | Death: the respawn card fits a 667x290 screen and brings the hero back | ok | 667x290 card 208,78,459,212; 844x390 card 297,128,547,262; respawned ([14](146-aria-respawn-667x290.jpg) [14](147-aria-respawn-844x390.jpg)) |
| 27 | PC: the desktop HUD and panels are the mouse ones, with no touch settings | ok | no body.touch, no stick or Attack button, no touch settings; character and journal as before ([14](148-bo-desktop-1280x720.jpg) [14](149-bo-desktop-character-1280x720.jpg) [15](150-bo-desktop-journal-1280x720.jpg)) |
| 28 | PC: the camera view is Tự do by default, has its own rows and its own key | ok | Tự do by default: pitch 0.80, 15.5 m, unlocked, no key stored; Trên cao + Khóa xoay: pitch 1.15, 20.0 m, yaw 0, a right-drag held; back to Tự do 0.80, 15.5 m; mmo.camera.v1 = {"preset":"free","lockYaw":false,"zoom":{"default":0,"top":0,"free":0},"tilt":0}, no mmo.touch.v1 ([15](151-bo-settings-camera-desktop-1280x720.jpg) [15](152-bo-camera-top-locked-1280x720.jpg)) |
| 29 | PC: key 1 with no target hits the nearest monster, never the player beside | ok | picked sproutling slot 211 (the nearest of 57 was 209), hp 1 → 0.992, a player 1.4 away ([15](153-bo-key1.jpg)) |
| 30 | PC: Tab cycles the monsters on screen by distance, Shift+Tab goes back | ok | targets 211 → 206 → 212 → 206 ([15](154-bo-tab.jpg)) |
| 31 | Phone: the player menu is a full sheet at 844x390 and 667x290, every button shown, the HUD under it | ok | 844x390: 7 buttons in 4,4,840,386; 667x290: 7 buttons in 4,4,663,286 ([15](155-aria-player-sheet-844x390.jpg) [15](156-aria-player-sheet-667x290.jpg)) |
| 32 | Phone: the target frame's ✕ drops the target (a mouse has no ✕; Esc and a click are as before) | ok | the ✕ shows on the phone only; a tap on it leaves no target and no frame ([15](157-aria-target-with-clear.jpg) [15](158-aria-target-dropped.jpg)) |
| 33 | Phone: the party frame fits its box at 844x390, 667x290 and 932x430, alone and with three, compact and full HUD | ok | alone: 844x390 [6,88,190,169] head 34, rows -, 84 px above the stick, 667x290 [6,88,190,167] head 32, rows -, 21 px above the stick, 932x430 [6,88,190,169] head 34, rows -, 110 px above the stick; three: 844x390 [6,88,190,208] head 34, rows 34/34, 45 px above the stick, 667x290 [6,88,190,182] head 32, rows 30/30, 6 px above the stick, 932x430 [6,88,190,208] head 34, rows 34/34, 71 px above the stick; three, full HUD: 844x390 [10,146,236,247] head 34, rows 34/34, 6 px above the stick, 667x290 [10,138,236,182] head 32, rows 30/30, 6 px above the stick, 932x430 [10,146,236,266] head 34, rows 34/34, 13 px above the stick; folds on the header, the ⋯ sheet has panel,invite,leave ([15](159-aria-party-one-844x390.jpg) [16](160-aria-party-one-667x290.jpg) [16](161-aria-party-one-932x430.jpg) [16](162-aria-party-three-844x390.jpg) [16](163-aria-party-three-667x290.jpg) [16](164-aria-party-three-932x430.jpg) [16](165-aria-party-three-full-844x390.jpg) [16](166-aria-party-three-full-667x290.jpg) [16](167-aria-party-three-full-932x430.jpg) [16](168-aria-party-three-folded-844x390.jpg) [16](169-aria-party-self-sheet-844x390.jpg)) |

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

![11-rota-rotated-0-lock-card-play.jpg](11-rota-rotated-0-lock-card-play.jpg)

![12-rota-rotated-1-in-zone-390x844.jpg](12-rota-rotated-1-in-zone-390x844.jpg)

![13-rota-rotated-2-stick.jpg](13-rota-rotated-2-stick.jpg)

![14-rota-rotated-3-target.jpg](14-rota-rotated-3-target.jpg)

![15-rota-rotated-4-skill.jpg](15-rota-rotated-4-skill.jpg)

![16-rota-rotated-5-chat.jpg](16-rota-rotated-5-chat.jpg)

![17-rota-rotated-6-bag-sheet.jpg](17-rota-rotated-6-bag-sheet.jpg)

![18-rota-rotated-7-landscape-844x390.jpg](18-rota-rotated-7-landscape-844x390.jpg)

![19-ios-install-guide-ios-390x844.jpg](19-ios-install-guide-ios-390x844.jpg)

![20-ios-install-guide-ios-390x844-end.jpg](20-ios-install-guide-ios-390x844-end.jpg)

![21-ios-install-guide-ios-844x390.jpg](21-ios-install-guide-ios-844x390.jpg)

![22-ios-install-guide-android-tab-844x390.jpg](22-ios-install-guide-android-tab-844x390.jpg)

![23-android-install-guide-android-390x844.jpg](23-android-install-guide-android-390x844.jpg)

![24-android-install-guide-android-button-390x844.jpg](24-android-install-guide-android-button-390x844.jpg)

![25-zalo-install-guide-zalo-390x844.jpg](25-zalo-install-guide-zalo-390x844.jpg)

![26-site-vi-site-phone-vi-390.jpg](26-site-vi-site-phone-vi-390.jpg)

![27-site-vi-site-phone-vi-390-more.jpg](27-site-vi-site-phone-vi-390-more.jpg)

![28-site-vi-site-phone-vi-1280.jpg](28-site-vi-site-phone-vi-1280.jpg)

![29-site-vi-site-phone-vi-1280-more.jpg](29-site-vi-site-phone-vi-1280-more.jpg)

![30-site-en-site-phone-en-390.jpg](30-site-en-site-phone-en-390.jpg)

![31-site-en-site-phone-en-390-more.jpg](31-site-en-site-phone-en-390-more.jpg)

![32-site-en-site-phone-en-1280.jpg](32-site-en-site-phone-en-1280.jpg)

![33-site-en-site-phone-en-1280-more.jpg](33-site-en-site-phone-en-1280-more.jpg)

![34-aria-hud-667x290.jpg](34-aria-hud-667x290.jpg)

![35-aria-hud-690x300.jpg](35-aria-hud-690x300.jpg)

![36-aria-hud-844x300.jpg](36-aria-hud-844x300.jpg)

![37-aria-hud-844x390.jpg](37-aria-hud-844x390.jpg)

![38-aria-hud-932x430.jpg](38-aria-hud-932x430.jpg)

![39-aria-hud-1180x820.jpg](39-aria-hud-1180x820.jpg)

![40-aria-hud-874x286.jpg](40-aria-hud-874x286.jpg)

![41-aria-hud-667x375.jpg](41-aria-hud-667x375.jpg)

![42-aria-settings-touch-667x290.jpg](42-aria-settings-touch-667x290.jpg)

![43-aria-hud-compact-667x290.jpg](43-aria-hud-compact-667x290.jpg)

![44-aria-hud-compact-844x390.jpg](44-aria-hud-compact-844x390.jpg)

![45-aria-hud-compact-no-frame-667x290.jpg](45-aria-hud-compact-no-frame-667x290.jpg)

![46-aria-hud-compact-no-frame-844x390.jpg](46-aria-hud-compact-no-frame-844x390.jpg)

![47-aria-hud-full-667x290.jpg](47-aria-hud-full-667x290.jpg)

![48-aria-hud-full-844x390.jpg](48-aria-hud-full-844x390.jpg)

![49-aria-hud-full-no-frame-667x290.jpg](49-aria-hud-full-no-frame-667x290.jpg)

![50-aria-hud-full-no-frame-844x390.jpg](50-aria-hud-full-no-frame-844x390.jpg)

![51-aria-settings-install-row-844x390.jpg](51-aria-settings-install-row-844x390.jpg)

![52-aria-install-guide-from-settings-844x390.jpg](52-aria-install-guide-from-settings-844x390.jpg)

![53-aria-install-guide-from-menu-844x390.jpg](53-aria-install-guide-from-menu-844x390.jpg)

![54-aria-camera-fresh-phone-844x390.jpg](54-aria-camera-fresh-phone-844x390.jpg)

![55-aria-settings-camera-fresh-phone-844x390.jpg](55-aria-settings-camera-fresh-phone-844x390.jpg)

![56-aria-camera-default-locked-667x290.jpg](56-aria-camera-default-locked-667x290.jpg)

![57-aria-camera-default-locked-844x390.jpg](57-aria-camera-default-locked-844x390.jpg)

![58-aria-camera-default-turned-667x290.jpg](58-aria-camera-default-turned-667x290.jpg)

![59-aria-camera-default-turned-844x390.jpg](59-aria-camera-default-turned-844x390.jpg)

![60-aria-camera-top-locked-667x290.jpg](60-aria-camera-top-locked-667x290.jpg)

![61-aria-camera-top-locked-844x390.jpg](61-aria-camera-top-locked-844x390.jpg)

![62-aria-camera-top-turned-667x290.jpg](62-aria-camera-top-turned-667x290.jpg)

![63-aria-camera-top-turned-844x390.jpg](63-aria-camera-top-turned-844x390.jpg)

![64-aria-camera-free-locked-667x290.jpg](64-aria-camera-free-locked-667x290.jpg)

![65-aria-camera-free-locked-844x390.jpg](65-aria-camera-free-locked-844x390.jpg)

![66-aria-camera-free-turned-667x290.jpg](66-aria-camera-free-turned-667x290.jpg)

![67-aria-camera-free-turned-844x390.jpg](67-aria-camera-free-turned-844x390.jpg)

![68-aria-camera-free-kept-after-reload-844x390.jpg](68-aria-camera-free-kept-after-reload-844x390.jpg)

![69-aria-settings-camera-667x290.jpg](69-aria-settings-camera-667x290.jpg)

![70-aria-menu-844x300.jpg](70-aria-menu-844x300.jpg)

![71-aria-social-from-menu.jpg](71-aria-social-from-menu.jpg)

![72-aria-stick.jpg](72-aria-stick.jpg)

![73-aria-bram-talk.jpg](73-aria-bram-talk.jpg)

![74-aria-board-before.jpg](74-aria-board-before.jpg)

![75-aria-board-read.jpg](75-aria-board-read.jpg)

![76-aria-attack.jpg](76-aria-attack.jpg)

![77-aria-skill.jpg](77-aria-skill.jpg)

![78-aria-no-zoom.jpg](78-aria-no-zoom.jpg)

![79-aria-bag.jpg](79-aria-bag.jpg)

![80-aria-chat-open.jpg](80-aria-chat-open.jpg)

![81-aria-chat-sheet-844x390.jpg](81-aria-chat-sheet-844x390.jpg)

![82-aria-chat-sheet-667x290.jpg](82-aria-chat-sheet-667x290.jpg)

![83-cam-chat-desktop.jpg](83-cam-chat-desktop.jpg)

![84-aria-tracker-667x290.jpg](84-aria-tracker-667x290.jpg)

![85-aria-quest-sheet-667x290.jpg](85-aria-quest-sheet-667x290.jpg)

![86-aria-tracker-844x390.jpg](86-aria-tracker-844x390.jpg)

![87-aria-quest-sheet-844x390.jpg](87-aria-quest-sheet-844x390.jpg)

![88-aria-quest-sheet-walk.jpg](88-aria-quest-sheet-walk.jpg)

![89-aria-sheet-character-667x290.jpg](89-aria-sheet-character-667x290.jpg)

![90-aria-sheet-character-844x390.jpg](90-aria-sheet-character-844x390.jpg)

![91-aria-sheet-character-932x430.jpg](91-aria-sheet-character-932x430.jpg)

![92-aria-sheet-character-1180x820.jpg](92-aria-sheet-character-1180x820.jpg)

![93-aria-sheet-bag-667x290.jpg](93-aria-sheet-bag-667x290.jpg)

![94-aria-sheet-bag-844x390.jpg](94-aria-sheet-bag-844x390.jpg)

![95-aria-sheet-bag-932x430.jpg](95-aria-sheet-bag-932x430.jpg)

![96-aria-sheet-bag-1180x820.jpg](96-aria-sheet-bag-1180x820.jpg)

![97-aria-sheet-skills-667x290.jpg](97-aria-sheet-skills-667x290.jpg)

![98-aria-sheet-skills-844x390.jpg](98-aria-sheet-skills-844x390.jpg)

![99-aria-sheet-journal-667x290.jpg](99-aria-sheet-journal-667x290.jpg)

![100-aria-sheet-journal-844x390.jpg](100-aria-sheet-journal-844x390.jpg)

![101-aria-sheet-journal-932x430.jpg](101-aria-sheet-journal-932x430.jpg)

![102-aria-sheet-journal-1180x820.jpg](102-aria-sheet-journal-1180x820.jpg)

![103-aria-sheet-menu-667x290.jpg](103-aria-sheet-menu-667x290.jpg)

![104-aria-sheet-menu-844x390.jpg](104-aria-sheet-menu-844x390.jpg)

![105-aria-sheet-settings-667x290.jpg](105-aria-sheet-settings-667x290.jpg)

![106-aria-sheet-settings-844x390.jpg](106-aria-sheet-settings-844x390.jpg)

![107-aria-sheet-settings-932x430.jpg](107-aria-sheet-settings-932x430.jpg)

![108-aria-sheet-settings-1180x820.jpg](108-aria-sheet-settings-1180x820.jpg)

![109-aria-sheet-social-667x290.jpg](109-aria-sheet-social-667x290.jpg)

![110-aria-sheet-social-844x390.jpg](110-aria-sheet-social-844x390.jpg)

![111-aria-sheet-house-667x290.jpg](111-aria-sheet-house-667x290.jpg)

![112-aria-sheet-house-844x390.jpg](112-aria-sheet-house-844x390.jpg)

![113-aria-sheet-pk-667x290.jpg](113-aria-sheet-pk-667x290.jpg)

![114-aria-sheet-pk-844x390.jpg](114-aria-sheet-pk-844x390.jpg)

![115-aria-sheet-shop-667x290.jpg](115-aria-sheet-shop-667x290.jpg)

![116-aria-sheet-shop-844x390.jpg](116-aria-sheet-shop-844x390.jpg)

![117-aria-sheet-market-667x290.jpg](117-aria-sheet-market-667x290.jpg)

![118-aria-sheet-market-844x390.jpg](118-aria-sheet-market-844x390.jpg)

![119-aria-sheet-tier-667x290.jpg](119-aria-sheet-tier-667x290.jpg)

![120-aria-sheet-tier-844x390.jpg](120-aria-sheet-tier-844x390.jpg)

![121-aria-sheet-rift-667x290.jpg](121-aria-sheet-rift-667x290.jpg)

![122-aria-sheet-rift-844x390.jpg](122-aria-sheet-rift-844x390.jpg)

![123-aria-sheet-ladder-667x290.jpg](123-aria-sheet-ladder-667x290.jpg)

![124-aria-sheet-ladder-844x390.jpg](124-aria-sheet-ladder-844x390.jpg)

![125-aria-sheet-craft-667x290.jpg](125-aria-sheet-craft-667x290.jpg)

![126-aria-sheet-craft-844x390.jpg](126-aria-sheet-craft-844x390.jpg)

![127-aria-sheet-mail-667x290.jpg](127-aria-sheet-mail-667x290.jpg)

![128-aria-sheet-mail-844x390.jpg](128-aria-sheet-mail-844x390.jpg)

![129-aria-sheet-dialogue-667x290.jpg](129-aria-sheet-dialogue-667x290.jpg)

![130-aria-sheet-dialogue-844x390.jpg](130-aria-sheet-dialogue-844x390.jpg)

![131-aria-sheet-board-667x290.jpg](131-aria-sheet-board-667x290.jpg)

![132-aria-sheet-board-844x390.jpg](132-aria-sheet-board-844x390.jpg)

![133-aria-sheet-confirm-667x290.jpg](133-aria-sheet-confirm-667x290.jpg)

![134-aria-sheet-confirm-844x390.jpg](134-aria-sheet-confirm-844x390.jpg)

![135-aria-map-844x300.jpg](135-aria-map-844x300.jpg)

![136-aria-map-844x390.jpg](136-aria-map-844x390.jpg)

![137-aria-map-932x430.jpg](137-aria-map-932x430.jpg)

![138-aria-map-1180x820.jpg](138-aria-map-1180x820.jpg)

![139-aria-map-pinched.jpg](139-aria-map-pinched.jpg)

![140-aria-map-pin.jpg](140-aria-map-pin.jpg)

![141-aria-banners-667x290.jpg](141-aria-banners-667x290.jpg)

![142-aria-banners-690x300.jpg](142-aria-banners-690x300.jpg)

![143-aria-banners-844x300.jpg](143-aria-banners-844x300.jpg)

![144-aria-banners-844x390.jpg](144-aria-banners-844x390.jpg)

![145-aria-banners-932x430.jpg](145-aria-banners-932x430.jpg)

![146-aria-respawn-667x290.jpg](146-aria-respawn-667x290.jpg)

![147-aria-respawn-844x390.jpg](147-aria-respawn-844x390.jpg)

![148-bo-desktop-1280x720.jpg](148-bo-desktop-1280x720.jpg)

![149-bo-desktop-character-1280x720.jpg](149-bo-desktop-character-1280x720.jpg)

![150-bo-desktop-journal-1280x720.jpg](150-bo-desktop-journal-1280x720.jpg)

![151-bo-settings-camera-desktop-1280x720.jpg](151-bo-settings-camera-desktop-1280x720.jpg)

![152-bo-camera-top-locked-1280x720.jpg](152-bo-camera-top-locked-1280x720.jpg)

![153-bo-key1.jpg](153-bo-key1.jpg)

![154-bo-tab.jpg](154-bo-tab.jpg)

![155-aria-player-sheet-844x390.jpg](155-aria-player-sheet-844x390.jpg)

![156-aria-player-sheet-667x290.jpg](156-aria-player-sheet-667x290.jpg)

![157-aria-target-with-clear.jpg](157-aria-target-with-clear.jpg)

![158-aria-target-dropped.jpg](158-aria-target-dropped.jpg)

![159-aria-party-one-844x390.jpg](159-aria-party-one-844x390.jpg)

![160-aria-party-one-667x290.jpg](160-aria-party-one-667x290.jpg)

![161-aria-party-one-932x430.jpg](161-aria-party-one-932x430.jpg)

![162-aria-party-three-844x390.jpg](162-aria-party-three-844x390.jpg)

![163-aria-party-three-667x290.jpg](163-aria-party-three-667x290.jpg)

![164-aria-party-three-932x430.jpg](164-aria-party-three-932x430.jpg)

![165-aria-party-three-full-844x390.jpg](165-aria-party-three-full-844x390.jpg)

![166-aria-party-three-full-667x290.jpg](166-aria-party-three-full-667x290.jpg)

![167-aria-party-three-full-932x430.jpg](167-aria-party-three-full-932x430.jpg)

![168-aria-party-three-folded-844x390.jpg](168-aria-party-three-folded-844x390.jpg)

![169-aria-party-self-sheet-844x390.jpg](169-aria-party-self-sheet-844x390.jpg)


Ports: web 57357, api 57354, game 57355.

