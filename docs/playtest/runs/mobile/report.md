# e2e flow `mobile`: passed

Touch mode: the phone HUD, sheets and banners, the stick, Attack, skills, taps on people and objects; key 1 and Tab on a PC.

Run 2026-11-30T07:42:12.352Z, 518 s, by `pnpm e2e mobile` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A phone turns touch mode on by itself; held upright it asks to be turned | ok | body.touch with no ?touch, rotate hint in portrait with the rotation-lock card (Android steps) in view ([01](01-phone-title-landscape.jpg) [02](02-phone-portrait-rotate.jpg)) |
| 2 | Inside an app’s browser (Facebook, Threads, Instagram, an unnamed WKWebView) the rotate hint offers Safari or Chrome, a copy of the link, Xoay ngang and Chơi dọc; in Safari the lock card shows both at once | ok | fb-ios: facebook, “Trình duyệt trong Facebook không xoay ngang được”, x-safari-http link, copy ok, Xoay ngang: rotated mode; fb-android: facebook, “Trình duyệt trong Facebook không xoay ngang được”, intent link, copy ok, Xoay ngang: rotated mode; threads-ios: threads, “Trình duyệt trong Threads không xoay ngang được”, x-safari-http link, copy ok, Chơi dọc: upright; instagram-android: instagram, “Trình duyệt trong Instagram không xoay ngang được”, intent link, copy ok, Chơi dọc: upright; wkwebview-ios: webview, “Trình duyệt trong ứng dụng này không xoay ngang được”, x-safari-http link, copy ok, Xoay ngang: rotated mode; home-screen-ios: the rotation-lock card, Xoay ngang / Chơi dọc and Sao chép link (ok) at once (390x844, 375x667 and 320x568 unscrolled, again after a turn), Chơi dọc: upright; safari-ios: the rotation-lock card, Xoay ngang / Chơi dọc and Sao chép link (ok) at once (390x844, 375x667 and 320x568 unscrolled, again after a turn), Xoay ngang: rotated mode ([03](03-fb-ios-in-app-fb-ios-390x844.jpg) [04](04-fb-ios-in-app-fb-ios-copied-390x844.jpg) [05](05-fb-android-in-app-fb-android-390x844.jpg) [06](06-fb-android-in-app-fb-android-375x667.jpg) [07](07-threads-ios-in-app-threads-ios-390x844.jpg) [08](08-threads-ios-in-app-threads-ios-375x667.jpg) [09](09-instagram-android-in-app-instagram-android-390x844.jpg) [10](10-wkwebview-ios-in-app-wkwebview-ios-390x844.jpg) [11](11-home-screen-ios-in-app-home-screen-ios-lock-card-play-390x844.jpg) [12](12-home-screen-ios-in-app-home-screen-ios-lock-card-play-320x568.jpg) [13](13-safari-ios-in-app-safari-ios-lock-card-play-390x844.jpg) [14](14-safari-ios-in-app-safari-ios-lock-card-play-375x667.jpg) [15](15-safari-ios-in-app-safari-ios-lock-card-play-320x568.jpg)) |
| 3 | Rotated mode: Xoay ngang turns the game inside an upright 390x844 page; stick, tap to target, a skill, chat, a sheet | ok | frame 844x390 turned in 390x844, isolated, hint shown; stick walked 7.6; tapped sproutling at game (550, 307) = page (82.5491715509325, 550.2907589979454): target 172; skill:cleave cast from its slot; chat typed and sent; bag sheet 4,4,840,386 inside the frame, its list scrolls; map pin: choice 19,18,179,197 in the frame, Tự đi tới đó → walk; hint dismissed; landscape: frame flat 844x390, zone running ([16](16-rota-rotated-0-lock-card-play.jpg) [17](17-rota-rotated-1-in-zone-390x844.jpg) [18](18-rota-rotated-2-stick.jpg) [19](19-rota-rotated-3-target.jpg) [20](20-rota-rotated-4-skill.jpg) [21](21-rota-rotated-5-chat.jpg) [22](22-rota-rotated-6-bag-sheet.jpg) [23](23-rota-rotated-6b-map-pin-390x844.jpg) [24](24-rota-rotated-7-landscape-844x390.jpg)) |
| 4 | Rotated mode turns off: the hint’s Tắt, and the Chế độ xoay ngang switch in Settings, bring back the upright page | ok | the hint’s Tắt: the rotate hint again, no frame, mmo.rotated cleared; Settings: Chế độ xoay ngang reads Bật in the frame, Tắt reloads the top page upright and clears it; Xoay ngang turns it back on ([25](25-rotaoff-rotated-off-0-hint-390x844.jpg) [26](26-rotaoff-rotated-off-1-upright-390x844.jpg) [27](27-rotaoff-rotated-off-2-settings-390x844.jpg)) |
| 5 | The game installs: its manifest, no installability error, cross-origin isolated | ok | manifest The Unfinished Hand (Unfinished Hand), start /play/, display fullscreen (fullscreen → standalone), landscape, icons 192x192, 512x512, 512x512 maskable, any; installability errors: none (Chrome lists in-incognito: the test browser is incognito); crossOriginIsolated true, SharedArrayBuffer function |
| 6 | The install guide (iPhone): opens once by itself, readable at 390x844 and 844x390, over the rotate hint | ok | iOS guide first (navigator.standalone), 4 steps with 4 pictures, 19 px print, inside and on top at 390x844 (over the rotate hint) and 844x390; the Android tab; none after Đã hiểu and a reload (mmo.install_hint = 1) ([28](28-ios-install-guide-ios-390x844.jpg) [29](29-ios-install-guide-ios-390x844-end.jpg) [30](30-ios-install-guide-ios-844x390.jpg) [31](31-ios-install-guide-android-tab-844x390.jpg)) |
| 7 | The install guide (Android): Chrome’s Install button where it offers one, the ⋮ steps otherwise | ok | Android guide first off iOS, the ⋮ steps; a beforeinstallprompt adds Cài đặt, which calls prompt() once and closes the guide ([32](32-android-install-guide-android-390x844.jpg) [33](33-android-install-guide-android-button-390x844.jpg)) |
| 8 | The install guide: “Mở bằng Safari” first inside Zalo; never in the app opened from the Home Screen | ok | the in-app note with its picture for a Zalo user agent; no guide with navigator.standalone true ([34](34-zalo-install-guide-zalo-390x844.jpg)) |
| 9 | The site’s “Play on your phone” section, linked from the hero, at 390 and 1280 px in Vietnamese and English | ok | /vi/ at 390 px: 2 guides, 8 pictures, no sideways scroll; /vi/ at 1280 px: 2 guides, 8 pictures, no sideways scroll; / at 390 px: 2 guides, 8 pictures, no sideways scroll; / at 1280 px: 2 guides, 8 pictures, no sideways scroll ([35](35-site-vi-site-phone-vi-390.jpg) [36](36-site-vi-site-phone-vi-390-more.jpg) [37](37-site-vi-site-phone-vi-1280.jpg) [38](38-site-vi-site-phone-vi-1280-more.jpg) [39](39-site-en-site-phone-en-390.jpg) [40](40-site-en-site-phone-en-390-more.jpg) [41](41-site-en-site-phone-en-1280.jpg) [42](42-site-en-site-phone-en-1280-more.jpg)) |
| 10 | The touch HUD in Vietnamese at 667x290, 690x300, 844x300, 844x390, 932x430, 1180x820, 874x286 and 667x375 | ok | 667x290 no overlap, HUD 12.8 %; 690x300 no overlap, HUD 12 %; 844x300 no overlap, HUD 9.8 %; 844x390 no overlap, HUD 7.5 %; 932x430 no overlap, HUD 6.2 %; 1180x820 no overlap, HUD 2.6 %; 874x286 no overlap, HUD 9.9 %; 667x375 no overlap, HUD 9.9 % ([43](43-aria-hud-667x290.jpg) [44](44-aria-hud-690x300.jpg) [45](45-aria-hud-844x300.jpg) [46](46-aria-hud-844x390.jpg) [47](47-aria-hud-932x430.jpg) [48](48-aria-hud-1180x820.jpg) [49](49-aria-hud-874x286.jpg) [50](50-aria-hud-667x375.jpg)) |
| 11 | Touch settings: a compact HUD (on by default) and a hidden player frame, kept on this device only | ok | compact: 667x290 12.8 %, 844x390 7.5 %; compact, no frame: 667x290 9.4 %, 844x390 5.5 %; full: 667x290 27.2 %, 844x390 18.2 %; full, no frame: 667x290 17.4 %, 844x390 12.2 %; stored as mmo.touch.v1 = {"compactHud":true,"hideFrame":false,"camera":{"preset":"free","lockYaw":false,"zoom":{"default":0,"top":0,"free":0},"tilt":0}} ([51](51-aria-settings-touch-667x290.jpg) [52](52-aria-hud-compact-667x290.jpg) [53](53-aria-hud-compact-844x390.jpg) [54](54-aria-hud-compact-no-frame-667x290.jpg) [55](55-aria-hud-compact-no-frame-844x390.jpg) [56](56-aria-hud-full-667x290.jpg) [57](57-aria-hud-full-844x390.jpg) [58](58-aria-hud-full-no-frame-667x290.jpg) [59](59-aria-hud-full-no-frame-844x390.jpg)) |
| 12 | Upright (Chơi dọc from Threads on an iPhone): the view fills the screen and the HUD floats over it with nothing overlapping at 390x844, 375x667 and 430x932, the first-steps card, the talk prompt, the sheets and the dialogue; held sideways the landscape HUD is unchanged | ok | the in-app card, Chơi dọc: upright; 390x844: no overlap (guide, prompt), bag, map and chat sheets fit; 375x667: no overlap (guide, prompt), bag, map and chat sheets fit; 430x932: no overlap (guide, prompt), bag, map and chat sheets fit; 390x844: choice 20,125,318,218 in the map and the screen, clear of the buttons and the pin; ✕ kept the pin, the list's row asked again, Tự đi tới đó → walk; 375x667: choice 20,114,303,207 in the map and the screen, clear of the buttons and the pin; map closed and opened, a tap on the pin asked again, Chỉ đường thôi → guide; by Bram: the prompt over the controls and the dialogue sheet at the three sizes; 844x390 again: landscape HUD, no overlap, strip at {"top":4,"left":6,"w":184}; 844x390: choice 19,18,179,197 in the map and the screen, clear of the buttons and the pin; Tự đi tới đó → walk ([60](60-uma-upright-0-landscape-before-844x390.jpg) [61](61-uma-upright-390x844-1-field-tutorial.jpg) [62](62-uma-upright-390x844-2-sheet-bag.jpg) [63](63-uma-upright-390x844-3-sheet-map.jpg) [64](64-uma-upright-390x844-4-sheet-chat.jpg) [65](65-uma-upright-375x667-1-field-tutorial.jpg) [66](66-uma-upright-375x667-2-sheet-bag.jpg) [67](67-uma-upright-375x667-3-sheet-map.jpg) [68](68-uma-upright-375x667-4-sheet-chat.jpg) [69](69-uma-upright-430x932-1-field-tutorial.jpg) [70](70-uma-upright-430x932-2-sheet-bag.jpg) [71](71-uma-upright-430x932-3-sheet-map.jpg) [72](72-uma-upright-430x932-4-sheet-chat.jpg) [73](73-uma-pin-choice-390x844.jpg) [74](74-uma-pin-choice-390x844-closed.jpg) [75](75-uma-pin-choice-375x667.jpg) [76](76-uma-pin-choice-375x667-asked-again.jpg) [77](77-uma-upright-390x844-5-talk-prompt.jpg) [78](78-uma-upright-390x844-6-dialogue.jpg) [79](79-uma-upright-375x667-5-talk-prompt.jpg) [80](80-uma-upright-375x667-6-dialogue.jpg) [81](81-uma-upright-430x932-5-talk-prompt.jpg) [82](82-uma-upright-430x932-6-dialogue.jpg) [83](83-uma-upright-7-landscape-after-844x390.jpg) [84](84-uma-pin-choice-844x390.jpg)) |
| 13 | The title cards on a phone (Chơi dọc from Threads on an iPhone): Chọn nhân vật and Tạo nhân vật fit 390x844, 375x667, 360x740, 844x390 and 667x290 with Vào game and the create button in view, the title one line; at 1280x720 the create card is laid out as before | ok | Chọn nhân vật: 390x844 card 8,652,382,836, button 232,721,314,761, header 40px; 375x667 card 8,446,367,659, button 217,544,299,584, header 68px; 360x740 card 8,519,352,732, button 202,617,284,657, header 68px; 844x390 card 8,103,548,287, button 398,172,480,212, header 40px; 667x290 card 8,53,435,237, button 285,122,367,162, header 40px; Tạo nhân vật: 390x844 card 16,262,374,836, button 31,777,359,821, header 40px, choices scroll; 375x667 card 16,205,359,659, button 31,600,344,644, header 40px, choices scroll; 360x740 card 16,229,344,732, button 31,673,329,717, header 40px, choices scroll; 844x390 card 8,8,548,382, button 282,323,533,367, header 40px, choices scroll; 667x290 card 8,8,435,282, button 225,223,420,267, header 40px, choices scroll; 1280x720: the select card as before, the create card the same boxes as without the choices block ([85](85-tess-title-390x844-select.jpg) [86](86-tess-title-375x667-select.jpg) [87](87-tess-title-360x740-select.jpg) [88](88-tess-title-844x390-select.jpg) [89](89-tess-title-667x290-select.jpg) [90](90-tess-title-390x844-create.jpg) [91](91-tess-title-390x844-create-scrolled.jpg) [92](92-tess-title-375x667-create.jpg) [93](93-tess-title-375x667-create-scrolled.jpg) [94](94-tess-title-360x740-create.jpg) [95](95-tess-title-360x740-create-scrolled.jpg) [96](96-tess-title-844x390-create.jpg) [97](97-tess-title-844x390-create-scrolled.jpg) [98](98-tess-title-667x290-create.jpg) [99](99-tess-title-667x290-create-scrolled.jpg) [10](100-tesspc-title-1280x720-select.jpg) [10](101-tesspc-title-1280x720-create.jpg)) |
| 14 | The install guide opens again from the touch settings and from the menu | ok | Settings → Thêm vào Màn hình chính → Xem hướng dẫn, and Menu → Thêm vào Màn hình chính, each open the guide ([10](102-aria-settings-install-row-844x390.jpg) [10](103-aria-install-guide-from-settings-844x390.jpg) [10](104-aria-install-guide-from-menu-844x390.jpg)) |
| 15 | Camera view: Mặc định, Trên cao and Tự do, with and without Khóa xoay, at 667x290 and 844x390; kept after a reload | ok | fresh phone: Tự do + Khóa xoay off, pitch 0.80, 15.5 m, a drag turned 0.96 rad; default-locked: pitch 0.80, 15.5 m, drag turned 0.00 rad; default-turned: pitch 0.80, 15.5 m, drag turned 0.96 rad; top-locked: pitch 1.15, 20.0 m, drag turned 0.00 rad; top-turned: pitch 1.15, 20.0 m, drag turned 0.96 rad; free-locked: pitch 0.80, 15.5 m, drag turned 0.00 rad; free-turned: pitch 0.80, 15.5 m, drag turned 0.96 rad; Tự do tilted to 0.54 and pinched to 7.0 m, the same after a reload (0.54, 7.0 m); stored as mmo.touch.v1 = {"compactHud":true,"hideFrame":false,"camera":{"preset":"free","lockYaw":true,"zoom":{"default":0,"top":0,"free":7},"tilt":0.538}}; no mmo.camera.v1; back to Tự do unlocked: pitch 0.80, 15.5 m, a drag turned 0.96 rad ([10](105-aria-camera-fresh-phone-844x390.jpg) [10](106-aria-settings-camera-fresh-phone-844x390.jpg) [10](107-aria-camera-default-locked-667x290.jpg) [10](108-aria-camera-default-locked-844x390.jpg) [10](109-aria-camera-default-turned-667x290.jpg) [11](110-aria-camera-default-turned-844x390.jpg) [11](111-aria-camera-top-locked-667x290.jpg) [11](112-aria-camera-top-locked-844x390.jpg) [11](113-aria-camera-top-turned-667x290.jpg) [11](114-aria-camera-top-turned-844x390.jpg) [11](115-aria-camera-free-locked-667x290.jpg) [11](116-aria-camera-free-locked-844x390.jpg) [11](117-aria-camera-free-turned-667x290.jpg) [11](118-aria-camera-free-turned-844x390.jpg) [11](119-aria-camera-free-kept-after-reload-844x390.jpg) [12](120-aria-settings-camera-667x290.jpg)) |
| 16 | At 844x300 the menu holds Social, House, PK mode and Ladders; their bar is gone | ok | no social bar on the HUD; menu rows shown; Social opened from the menu ([12](121-aria-menu-844x300.jpg) [12](122-aria-social-from-menu.jpg)) |
| 17 | The stick walks the hero | ok | walked 11.9 units ([12](123-aria-stick.jpg)) |
| 18 | Tap Bram from afar: the hero walks up and the talk opens | ok | tapped from 10.3, talk opened, closed with the big button ([12](124-aria-bram-talk.jpg)) |
| 19 | Tap the notice board from afar: the hero walks up and reads it (m1_05 take) | ok | tapped from 8.5 (spot 1), stage 'do' at 2.5 from the board ([12](125-aria-board-before.jpg) [12](126-aria-board-read.jpg)) |
| 20 | Attack with no target picks the nearest monster and fights it | ok | picked sproutling (slot 204, 4.0 away), hp 1 → 0.957 ([12](127-aria-attack.jpg)) |
| 21 | A tap on a skill slot casts it at the target | ok | Chém Quét (slot 2) cast: skill:cleave, heard, fury 36 before the tap (cost 30) (the auto-attack: skill:strike) ([12](128-aria-skill.jpg)) |
| 22 | Quick taps on Attack and a skill, and a pinch on the HUD, never zoom the page | ok | 6 quick taps on Attack and on skill 2, a pinch on the menu row: scale 1; gesturestart, gesturechange, dblclick cancelled ([12](129-aria-no-zoom.jpg)) |
| 23 | The bag opens as a full-screen sheet; the chat folds | ok | bag sheet 836x382 of 844x390 ([13](130-aria-bag.jpg) [13](131-aria-chat-open.jpg)) |
| 24 | The chat sheet at 844x390 and 667x290: lines left-aligned, the log filling the sheet, the tabs on one row | ok | 4 login line(s) and 5 player lines; 844x390: sheet 4,4,444,386, 9 lines left-aligned, scrolling, tabs on 1 row; 667x290: sheet 4,4,444,286, 9 lines left-aligned, scrolling, tabs on 1 row ([13](132-aria-chat-sheet-844x390.jpg) [13](133-aria-chat-sheet-667x290.jpg) [13](134-cam-chat-desktop.jpg)) |
| 25 | The chat feed: new lines float over the game with the sheet closed, hidden with it open, then fade | ok | bright 844x390: 3 lines (zone/whisper/say) in 153,230,453,294; bright 667x290: 3 lines (zone/whisper/say) in 125,171,366,194; dark 844x390: 4 lines (say/zone/whisper/say) in 153,229,453,294; dark 667x290: 4 lines (say/zone/whisper/say) in 125,171,366,194; upright 390x844: 4 lines in 6,140,256,244; hidden with the sheet open (All tab: zone, whisper, say); faded out after 13 s ([13](135-aria-chat-feed-bright-844x390.jpg) [13](136-aria-chat-feed-bright-667x290.jpg) [13](137-aria-chat-feed-dark-844x390.jpg) [13](138-aria-chat-feed-dark-667x290.jpg) [13](139-aria-chat-feed-upright-390x844.jpg) [14](140-aria-chat-all-sheet-844x390.jpg) [14](141-aria-chat-all-sheet-667x290.jpg)) |
| 26 | A tap on the tracker opens the quest sheet; Đi tới walks and closes it | ok | 667x290: sheet 4,4,663,286, 3 × Đi tới; 844x390: sheet 4,4,840,386, 3 × Đi tới; the tracker never clipped; Đi tới → walk walk, sheet closed ([14](142-aria-tracker-667x290.jpg) [14](143-aria-quest-sheet-667x290.jpg) [14](144-aria-tracker-844x390.jpg) [14](145-aria-quest-sheet-844x390.jpg) [14](146-aria-quest-sheet-walk.jpg)) |
| 27 | Every panel and dialog is a full-screen sheet at 667x290: inside the screen, scrolling, no HUD over it | ok | character 4,4,663,286 ✕40; bag 4,4,663,286 ✕40; skills 4,4,663,286 ✕40; journal 4,4,663,286 ✕40; menu 4,4,663,286; settings 4,4,663,286 ✕40; social 4,4,663,286 ✕40; house 4,4,663,286 ✕40; pk 4,4,663,286 ✕40; shop 4,4,663,286 ✕40; market 4,4,663,286 ✕40; tier 4,4,663,286 ✕40; rift 4,4,663,286 ✕40; ladder 4,4,663,286 ✕40; craft 4,4,663,286 ✕40; mail 4,4,663,286 ✕40; dialogue 4,4,663,286 ✕40; board 4,4,663,286 ✕40; confirm 236,78,431,212 ([14](147-aria-sheet-character-667x290.jpg) [14](148-aria-sheet-character-844x390.jpg) [14](149-aria-sheet-character-932x430.jpg) [15](150-aria-sheet-character-1180x820.jpg) [15](151-aria-sheet-bag-667x290.jpg) [15](152-aria-sheet-bag-844x390.jpg) [15](153-aria-sheet-bag-932x430.jpg) [15](154-aria-sheet-bag-1180x820.jpg) [15](155-aria-sheet-skills-667x290.jpg) [15](156-aria-sheet-skills-844x390.jpg) [15](157-aria-sheet-journal-667x290.jpg) [15](158-aria-sheet-journal-844x390.jpg) [15](159-aria-sheet-journal-932x430.jpg) [16](160-aria-sheet-journal-1180x820.jpg) [16](161-aria-sheet-menu-667x290.jpg) [16](162-aria-sheet-menu-844x390.jpg) [16](163-aria-sheet-settings-667x290.jpg) [16](164-aria-sheet-settings-844x390.jpg) [16](165-aria-sheet-settings-932x430.jpg) [16](166-aria-sheet-settings-1180x820.jpg) [16](167-aria-sheet-social-667x290.jpg) [16](168-aria-sheet-social-844x390.jpg) [16](169-aria-sheet-house-667x290.jpg) [17](170-aria-sheet-house-844x390.jpg) [17](171-aria-sheet-pk-667x290.jpg) [17](172-aria-sheet-pk-844x390.jpg) [17](173-aria-sheet-shop-667x290.jpg) [17](174-aria-sheet-shop-844x390.jpg) [17](175-aria-sheet-market-667x290.jpg) [17](176-aria-sheet-market-844x390.jpg) [17](177-aria-sheet-tier-667x290.jpg) [17](178-aria-sheet-tier-844x390.jpg) [17](179-aria-sheet-rift-667x290.jpg) [18](180-aria-sheet-rift-844x390.jpg) [18](181-aria-sheet-ladder-667x290.jpg) [18](182-aria-sheet-ladder-844x390.jpg) [18](183-aria-sheet-craft-667x290.jpg) [18](184-aria-sheet-craft-844x390.jpg) [18](185-aria-sheet-mail-667x290.jpg) [18](186-aria-sheet-mail-844x390.jpg) [18](187-aria-sheet-dialogue-667x290.jpg) [18](188-aria-sheet-dialogue-844x390.jpg) [18](189-aria-sheet-board-667x290.jpg) [19](190-aria-sheet-board-844x390.jpg) [19](191-aria-sheet-confirm-667x290.jpg) [19](192-aria-sheet-confirm-844x390.jpg)) |
| 28 | The map is a full-screen sheet at every size: nothing cut off or covered, small zoom buttons, labels apart | ok | 844x300: panel 4,4,840,296, map 548x259, buttons 3.0 %, 8 labels; 844x390: panel 4,4,840,386, map 548x349, buttons 2.3 %, 8 labels; 932x430: panel 4,4,928,426, map 608x389, buttons 1.8 %, 8 labels; 1180x820: panel 4,4,1176,816, map 777x779, buttons 0.7 %, 10 labels; 844x300: pinch 25 → 60 px (page scale 1), drag 64 px, pin choice inside the map, Walk there → walk ([19](193-aria-map-844x300.jpg) [19](194-aria-map-844x390.jpg) [19](195-aria-map-932x430.jpg) [19](196-aria-map-1180x820.jpg) [19](197-aria-map-pinched.jpg) [19](198-aria-map-pin.jpg)) |
| 29 | Banners (the auto-walk, an invite, the guide) sit in the top-centre slot, clear of the controls and the tracker | ok | 667x290: target[228,4,468,51] mmo-invite[220,54,475,120] mmo-walk[224,123,471,166]; 690x300: target[239,4,479,51] mmo-invite[232,54,486,120] mmo-walk[235,123,483,166]; 844x300: target[316,4,556,51] mmo-invite[309,54,563,120] mmo-walk[312,123,560,166]; 844x390: target[316,4,556,51] mmo-invite[309,54,563,120] mmo-walk[312,123,560,166]; 932x430: target[360,4,600,51] mmo-invite[353,54,607,120] mmo-walk[356,123,604,166] ([19](199-aria-banners-667x290.jpg) [20](200-aria-banners-690x300.jpg) [20](201-aria-banners-844x300.jpg) [20](202-aria-banners-844x390.jpg) [20](203-aria-banners-932x430.jpg)) |
| 30 | Death: the respawn card fits a 667x290 screen and brings the hero back | ok | 667x290 card 208,78,459,212; 844x390 card 297,128,547,262; respawned ([20](204-aria-respawn-667x290.jpg) [20](205-aria-respawn-844x390.jpg)) |
| 31 | PC: the desktop HUD and panels are the mouse ones, with no touch settings | ok | no body.touch, no stick or Attack button, no touch settings; character and journal as before ([20](206-bo-desktop-1280x720.jpg) [20](207-bo-desktop-character-1280x720.jpg) [20](208-bo-desktop-journal-1280x720.jpg)) |
| 32 | PC: the camera view is Tự do by default, has its own rows and its own key | ok | Tự do by default: pitch 0.80, 15.5 m, unlocked, no key stored; Trên cao + Khóa xoay: pitch 1.15, 20.0 m, yaw 0, a right-drag held; back to Tự do 0.80, 15.5 m; mmo.camera.v1 = {"preset":"free","lockYaw":false,"zoom":{"default":0,"top":0,"free":0},"tilt":0}, no mmo.touch.v1 ([20](209-bo-settings-camera-desktop-1280x720.jpg) [21](210-bo-camera-top-locked-1280x720.jpg)) |
| 33 | PC: key 1 with no target hits the nearest monster, never the player beside | ok | picked bristlehog slot 200 (the nearest of 63 was 200), hp 1 → 0.988, a player 1.4 away ([21](211-bo-key1.jpg)) |
| 34 | PC: Tab cycles the monsters on screen by distance, Shift+Tab goes back | ok | targets 200 → 156 → 201 → 156 ([21](212-bo-tab.jpg)) |
| 35 | Phone: the player menu is a full sheet at 844x390 and 667x290, every button shown, the HUD under it | ok | 844x390: 7 buttons in 4,4,840,386; 667x290: 7 buttons in 4,4,663,286 ([21](213-aria-player-sheet-844x390.jpg) [21](214-aria-player-sheet-667x290.jpg)) |
| 36 | Phone: the target frame's ✕ drops the target (a mouse has no ✕; Esc and a click are as before) | ok | the ✕ shows on the phone only; a tap on it leaves no target and no frame ([21](215-aria-target-with-clear.jpg) [21](216-aria-target-dropped.jpg)) |
| 37 | Phone: the party frame fits its box at 844x390, 667x290 and 932x430, alone and with three, compact and full HUD | ok | alone: 844x390 [6,88,190,169] head 34, rows -, 84 px above the stick, 667x290 [6,88,190,167] head 32, rows -, 21 px above the stick, 932x430 [6,88,190,169] head 34, rows -, 110 px above the stick; three: 844x390 [6,88,190,208] head 34, rows 34/34, 45 px above the stick, 667x290 [6,88,190,182] head 32, rows 30/30, 6 px above the stick, 932x430 [6,88,190,208] head 34, rows 34/34, 71 px above the stick; three, full HUD: 844x390 [10,146,236,247] head 34, rows 34/34, 6 px above the stick, 667x290 [10,138,236,182] head 32, rows 30/30, 6 px above the stick, 932x430 [10,146,236,266] head 34, rows 34/34, 13 px above the stick; folds on the header, the ⋯ sheet has panel,invite,leave ([21](217-aria-party-one-844x390.jpg) [21](218-aria-party-one-667x290.jpg) [21](219-aria-party-one-932x430.jpg) [22](220-aria-party-three-844x390.jpg) [22](221-aria-party-three-667x290.jpg) [22](222-aria-party-three-932x430.jpg) [22](223-aria-party-three-full-844x390.jpg) [22](224-aria-party-three-full-667x290.jpg) [22](225-aria-party-three-full-932x430.jpg) [22](226-aria-party-three-folded-844x390.jpg) [22](227-aria-party-self-sheet-844x390.jpg)) |

## Notes

- Browser errors (first 2): Aria: console: Failed to load resource: the server responded with a status of 409 (Conflict) | Aria: console: Failed to load resource: the server responded with a status of 409 (Conflict)

## Screenshots

![01-phone-title-landscape.jpg](01-phone-title-landscape.jpg)

![02-phone-portrait-rotate.jpg](02-phone-portrait-rotate.jpg)

![03-fb-ios-in-app-fb-ios-390x844.jpg](03-fb-ios-in-app-fb-ios-390x844.jpg)

![04-fb-ios-in-app-fb-ios-copied-390x844.jpg](04-fb-ios-in-app-fb-ios-copied-390x844.jpg)

![05-fb-android-in-app-fb-android-390x844.jpg](05-fb-android-in-app-fb-android-390x844.jpg)

![06-fb-android-in-app-fb-android-375x667.jpg](06-fb-android-in-app-fb-android-375x667.jpg)

![07-threads-ios-in-app-threads-ios-390x844.jpg](07-threads-ios-in-app-threads-ios-390x844.jpg)

![08-threads-ios-in-app-threads-ios-375x667.jpg](08-threads-ios-in-app-threads-ios-375x667.jpg)

![09-instagram-android-in-app-instagram-android-390x844.jpg](09-instagram-android-in-app-instagram-android-390x844.jpg)

![10-wkwebview-ios-in-app-wkwebview-ios-390x844.jpg](10-wkwebview-ios-in-app-wkwebview-ios-390x844.jpg)

![11-home-screen-ios-in-app-home-screen-ios-lock-card-play-390x844.jpg](11-home-screen-ios-in-app-home-screen-ios-lock-card-play-390x844.jpg)

![12-home-screen-ios-in-app-home-screen-ios-lock-card-play-320x568.jpg](12-home-screen-ios-in-app-home-screen-ios-lock-card-play-320x568.jpg)

![13-safari-ios-in-app-safari-ios-lock-card-play-390x844.jpg](13-safari-ios-in-app-safari-ios-lock-card-play-390x844.jpg)

![14-safari-ios-in-app-safari-ios-lock-card-play-375x667.jpg](14-safari-ios-in-app-safari-ios-lock-card-play-375x667.jpg)

![15-safari-ios-in-app-safari-ios-lock-card-play-320x568.jpg](15-safari-ios-in-app-safari-ios-lock-card-play-320x568.jpg)

![16-rota-rotated-0-lock-card-play.jpg](16-rota-rotated-0-lock-card-play.jpg)

![17-rota-rotated-1-in-zone-390x844.jpg](17-rota-rotated-1-in-zone-390x844.jpg)

![18-rota-rotated-2-stick.jpg](18-rota-rotated-2-stick.jpg)

![19-rota-rotated-3-target.jpg](19-rota-rotated-3-target.jpg)

![20-rota-rotated-4-skill.jpg](20-rota-rotated-4-skill.jpg)

![21-rota-rotated-5-chat.jpg](21-rota-rotated-5-chat.jpg)

![22-rota-rotated-6-bag-sheet.jpg](22-rota-rotated-6-bag-sheet.jpg)

![23-rota-rotated-6b-map-pin-390x844.jpg](23-rota-rotated-6b-map-pin-390x844.jpg)

![24-rota-rotated-7-landscape-844x390.jpg](24-rota-rotated-7-landscape-844x390.jpg)

![25-rotaoff-rotated-off-0-hint-390x844.jpg](25-rotaoff-rotated-off-0-hint-390x844.jpg)

![26-rotaoff-rotated-off-1-upright-390x844.jpg](26-rotaoff-rotated-off-1-upright-390x844.jpg)

![27-rotaoff-rotated-off-2-settings-390x844.jpg](27-rotaoff-rotated-off-2-settings-390x844.jpg)

![28-ios-install-guide-ios-390x844.jpg](28-ios-install-guide-ios-390x844.jpg)

![29-ios-install-guide-ios-390x844-end.jpg](29-ios-install-guide-ios-390x844-end.jpg)

![30-ios-install-guide-ios-844x390.jpg](30-ios-install-guide-ios-844x390.jpg)

![31-ios-install-guide-android-tab-844x390.jpg](31-ios-install-guide-android-tab-844x390.jpg)

![32-android-install-guide-android-390x844.jpg](32-android-install-guide-android-390x844.jpg)

![33-android-install-guide-android-button-390x844.jpg](33-android-install-guide-android-button-390x844.jpg)

![34-zalo-install-guide-zalo-390x844.jpg](34-zalo-install-guide-zalo-390x844.jpg)

![35-site-vi-site-phone-vi-390.jpg](35-site-vi-site-phone-vi-390.jpg)

![36-site-vi-site-phone-vi-390-more.jpg](36-site-vi-site-phone-vi-390-more.jpg)

![37-site-vi-site-phone-vi-1280.jpg](37-site-vi-site-phone-vi-1280.jpg)

![38-site-vi-site-phone-vi-1280-more.jpg](38-site-vi-site-phone-vi-1280-more.jpg)

![39-site-en-site-phone-en-390.jpg](39-site-en-site-phone-en-390.jpg)

![40-site-en-site-phone-en-390-more.jpg](40-site-en-site-phone-en-390-more.jpg)

![41-site-en-site-phone-en-1280.jpg](41-site-en-site-phone-en-1280.jpg)

![42-site-en-site-phone-en-1280-more.jpg](42-site-en-site-phone-en-1280-more.jpg)

![43-aria-hud-667x290.jpg](43-aria-hud-667x290.jpg)

![44-aria-hud-690x300.jpg](44-aria-hud-690x300.jpg)

![45-aria-hud-844x300.jpg](45-aria-hud-844x300.jpg)

![46-aria-hud-844x390.jpg](46-aria-hud-844x390.jpg)

![47-aria-hud-932x430.jpg](47-aria-hud-932x430.jpg)

![48-aria-hud-1180x820.jpg](48-aria-hud-1180x820.jpg)

![49-aria-hud-874x286.jpg](49-aria-hud-874x286.jpg)

![50-aria-hud-667x375.jpg](50-aria-hud-667x375.jpg)

![51-aria-settings-touch-667x290.jpg](51-aria-settings-touch-667x290.jpg)

![52-aria-hud-compact-667x290.jpg](52-aria-hud-compact-667x290.jpg)

![53-aria-hud-compact-844x390.jpg](53-aria-hud-compact-844x390.jpg)

![54-aria-hud-compact-no-frame-667x290.jpg](54-aria-hud-compact-no-frame-667x290.jpg)

![55-aria-hud-compact-no-frame-844x390.jpg](55-aria-hud-compact-no-frame-844x390.jpg)

![56-aria-hud-full-667x290.jpg](56-aria-hud-full-667x290.jpg)

![57-aria-hud-full-844x390.jpg](57-aria-hud-full-844x390.jpg)

![58-aria-hud-full-no-frame-667x290.jpg](58-aria-hud-full-no-frame-667x290.jpg)

![59-aria-hud-full-no-frame-844x390.jpg](59-aria-hud-full-no-frame-844x390.jpg)

![60-uma-upright-0-landscape-before-844x390.jpg](60-uma-upright-0-landscape-before-844x390.jpg)

![61-uma-upright-390x844-1-field-tutorial.jpg](61-uma-upright-390x844-1-field-tutorial.jpg)

![62-uma-upright-390x844-2-sheet-bag.jpg](62-uma-upright-390x844-2-sheet-bag.jpg)

![63-uma-upright-390x844-3-sheet-map.jpg](63-uma-upright-390x844-3-sheet-map.jpg)

![64-uma-upright-390x844-4-sheet-chat.jpg](64-uma-upright-390x844-4-sheet-chat.jpg)

![65-uma-upright-375x667-1-field-tutorial.jpg](65-uma-upright-375x667-1-field-tutorial.jpg)

![66-uma-upright-375x667-2-sheet-bag.jpg](66-uma-upright-375x667-2-sheet-bag.jpg)

![67-uma-upright-375x667-3-sheet-map.jpg](67-uma-upright-375x667-3-sheet-map.jpg)

![68-uma-upright-375x667-4-sheet-chat.jpg](68-uma-upright-375x667-4-sheet-chat.jpg)

![69-uma-upright-430x932-1-field-tutorial.jpg](69-uma-upright-430x932-1-field-tutorial.jpg)

![70-uma-upright-430x932-2-sheet-bag.jpg](70-uma-upright-430x932-2-sheet-bag.jpg)

![71-uma-upright-430x932-3-sheet-map.jpg](71-uma-upright-430x932-3-sheet-map.jpg)

![72-uma-upright-430x932-4-sheet-chat.jpg](72-uma-upright-430x932-4-sheet-chat.jpg)

![73-uma-pin-choice-390x844.jpg](73-uma-pin-choice-390x844.jpg)

![74-uma-pin-choice-390x844-closed.jpg](74-uma-pin-choice-390x844-closed.jpg)

![75-uma-pin-choice-375x667.jpg](75-uma-pin-choice-375x667.jpg)

![76-uma-pin-choice-375x667-asked-again.jpg](76-uma-pin-choice-375x667-asked-again.jpg)

![77-uma-upright-390x844-5-talk-prompt.jpg](77-uma-upright-390x844-5-talk-prompt.jpg)

![78-uma-upright-390x844-6-dialogue.jpg](78-uma-upright-390x844-6-dialogue.jpg)

![79-uma-upright-375x667-5-talk-prompt.jpg](79-uma-upright-375x667-5-talk-prompt.jpg)

![80-uma-upright-375x667-6-dialogue.jpg](80-uma-upright-375x667-6-dialogue.jpg)

![81-uma-upright-430x932-5-talk-prompt.jpg](81-uma-upright-430x932-5-talk-prompt.jpg)

![82-uma-upright-430x932-6-dialogue.jpg](82-uma-upright-430x932-6-dialogue.jpg)

![83-uma-upright-7-landscape-after-844x390.jpg](83-uma-upright-7-landscape-after-844x390.jpg)

![84-uma-pin-choice-844x390.jpg](84-uma-pin-choice-844x390.jpg)

![85-tess-title-390x844-select.jpg](85-tess-title-390x844-select.jpg)

![86-tess-title-375x667-select.jpg](86-tess-title-375x667-select.jpg)

![87-tess-title-360x740-select.jpg](87-tess-title-360x740-select.jpg)

![88-tess-title-844x390-select.jpg](88-tess-title-844x390-select.jpg)

![89-tess-title-667x290-select.jpg](89-tess-title-667x290-select.jpg)

![90-tess-title-390x844-create.jpg](90-tess-title-390x844-create.jpg)

![91-tess-title-390x844-create-scrolled.jpg](91-tess-title-390x844-create-scrolled.jpg)

![92-tess-title-375x667-create.jpg](92-tess-title-375x667-create.jpg)

![93-tess-title-375x667-create-scrolled.jpg](93-tess-title-375x667-create-scrolled.jpg)

![94-tess-title-360x740-create.jpg](94-tess-title-360x740-create.jpg)

![95-tess-title-360x740-create-scrolled.jpg](95-tess-title-360x740-create-scrolled.jpg)

![96-tess-title-844x390-create.jpg](96-tess-title-844x390-create.jpg)

![97-tess-title-844x390-create-scrolled.jpg](97-tess-title-844x390-create-scrolled.jpg)

![98-tess-title-667x290-create.jpg](98-tess-title-667x290-create.jpg)

![99-tess-title-667x290-create-scrolled.jpg](99-tess-title-667x290-create-scrolled.jpg)

![100-tesspc-title-1280x720-select.jpg](100-tesspc-title-1280x720-select.jpg)

![101-tesspc-title-1280x720-create.jpg](101-tesspc-title-1280x720-create.jpg)

![102-aria-settings-install-row-844x390.jpg](102-aria-settings-install-row-844x390.jpg)

![103-aria-install-guide-from-settings-844x390.jpg](103-aria-install-guide-from-settings-844x390.jpg)

![104-aria-install-guide-from-menu-844x390.jpg](104-aria-install-guide-from-menu-844x390.jpg)

![105-aria-camera-fresh-phone-844x390.jpg](105-aria-camera-fresh-phone-844x390.jpg)

![106-aria-settings-camera-fresh-phone-844x390.jpg](106-aria-settings-camera-fresh-phone-844x390.jpg)

![107-aria-camera-default-locked-667x290.jpg](107-aria-camera-default-locked-667x290.jpg)

![108-aria-camera-default-locked-844x390.jpg](108-aria-camera-default-locked-844x390.jpg)

![109-aria-camera-default-turned-667x290.jpg](109-aria-camera-default-turned-667x290.jpg)

![110-aria-camera-default-turned-844x390.jpg](110-aria-camera-default-turned-844x390.jpg)

![111-aria-camera-top-locked-667x290.jpg](111-aria-camera-top-locked-667x290.jpg)

![112-aria-camera-top-locked-844x390.jpg](112-aria-camera-top-locked-844x390.jpg)

![113-aria-camera-top-turned-667x290.jpg](113-aria-camera-top-turned-667x290.jpg)

![114-aria-camera-top-turned-844x390.jpg](114-aria-camera-top-turned-844x390.jpg)

![115-aria-camera-free-locked-667x290.jpg](115-aria-camera-free-locked-667x290.jpg)

![116-aria-camera-free-locked-844x390.jpg](116-aria-camera-free-locked-844x390.jpg)

![117-aria-camera-free-turned-667x290.jpg](117-aria-camera-free-turned-667x290.jpg)

![118-aria-camera-free-turned-844x390.jpg](118-aria-camera-free-turned-844x390.jpg)

![119-aria-camera-free-kept-after-reload-844x390.jpg](119-aria-camera-free-kept-after-reload-844x390.jpg)

![120-aria-settings-camera-667x290.jpg](120-aria-settings-camera-667x290.jpg)

![121-aria-menu-844x300.jpg](121-aria-menu-844x300.jpg)

![122-aria-social-from-menu.jpg](122-aria-social-from-menu.jpg)

![123-aria-stick.jpg](123-aria-stick.jpg)

![124-aria-bram-talk.jpg](124-aria-bram-talk.jpg)

![125-aria-board-before.jpg](125-aria-board-before.jpg)

![126-aria-board-read.jpg](126-aria-board-read.jpg)

![127-aria-attack.jpg](127-aria-attack.jpg)

![128-aria-skill.jpg](128-aria-skill.jpg)

![129-aria-no-zoom.jpg](129-aria-no-zoom.jpg)

![130-aria-bag.jpg](130-aria-bag.jpg)

![131-aria-chat-open.jpg](131-aria-chat-open.jpg)

![132-aria-chat-sheet-844x390.jpg](132-aria-chat-sheet-844x390.jpg)

![133-aria-chat-sheet-667x290.jpg](133-aria-chat-sheet-667x290.jpg)

![134-cam-chat-desktop.jpg](134-cam-chat-desktop.jpg)

![135-aria-chat-feed-bright-844x390.jpg](135-aria-chat-feed-bright-844x390.jpg)

![136-aria-chat-feed-bright-667x290.jpg](136-aria-chat-feed-bright-667x290.jpg)

![137-aria-chat-feed-dark-844x390.jpg](137-aria-chat-feed-dark-844x390.jpg)

![138-aria-chat-feed-dark-667x290.jpg](138-aria-chat-feed-dark-667x290.jpg)

![139-aria-chat-feed-upright-390x844.jpg](139-aria-chat-feed-upright-390x844.jpg)

![140-aria-chat-all-sheet-844x390.jpg](140-aria-chat-all-sheet-844x390.jpg)

![141-aria-chat-all-sheet-667x290.jpg](141-aria-chat-all-sheet-667x290.jpg)

![142-aria-tracker-667x290.jpg](142-aria-tracker-667x290.jpg)

![143-aria-quest-sheet-667x290.jpg](143-aria-quest-sheet-667x290.jpg)

![144-aria-tracker-844x390.jpg](144-aria-tracker-844x390.jpg)

![145-aria-quest-sheet-844x390.jpg](145-aria-quest-sheet-844x390.jpg)

![146-aria-quest-sheet-walk.jpg](146-aria-quest-sheet-walk.jpg)

![147-aria-sheet-character-667x290.jpg](147-aria-sheet-character-667x290.jpg)

![148-aria-sheet-character-844x390.jpg](148-aria-sheet-character-844x390.jpg)

![149-aria-sheet-character-932x430.jpg](149-aria-sheet-character-932x430.jpg)

![150-aria-sheet-character-1180x820.jpg](150-aria-sheet-character-1180x820.jpg)

![151-aria-sheet-bag-667x290.jpg](151-aria-sheet-bag-667x290.jpg)

![152-aria-sheet-bag-844x390.jpg](152-aria-sheet-bag-844x390.jpg)

![153-aria-sheet-bag-932x430.jpg](153-aria-sheet-bag-932x430.jpg)

![154-aria-sheet-bag-1180x820.jpg](154-aria-sheet-bag-1180x820.jpg)

![155-aria-sheet-skills-667x290.jpg](155-aria-sheet-skills-667x290.jpg)

![156-aria-sheet-skills-844x390.jpg](156-aria-sheet-skills-844x390.jpg)

![157-aria-sheet-journal-667x290.jpg](157-aria-sheet-journal-667x290.jpg)

![158-aria-sheet-journal-844x390.jpg](158-aria-sheet-journal-844x390.jpg)

![159-aria-sheet-journal-932x430.jpg](159-aria-sheet-journal-932x430.jpg)

![160-aria-sheet-journal-1180x820.jpg](160-aria-sheet-journal-1180x820.jpg)

![161-aria-sheet-menu-667x290.jpg](161-aria-sheet-menu-667x290.jpg)

![162-aria-sheet-menu-844x390.jpg](162-aria-sheet-menu-844x390.jpg)

![163-aria-sheet-settings-667x290.jpg](163-aria-sheet-settings-667x290.jpg)

![164-aria-sheet-settings-844x390.jpg](164-aria-sheet-settings-844x390.jpg)

![165-aria-sheet-settings-932x430.jpg](165-aria-sheet-settings-932x430.jpg)

![166-aria-sheet-settings-1180x820.jpg](166-aria-sheet-settings-1180x820.jpg)

![167-aria-sheet-social-667x290.jpg](167-aria-sheet-social-667x290.jpg)

![168-aria-sheet-social-844x390.jpg](168-aria-sheet-social-844x390.jpg)

![169-aria-sheet-house-667x290.jpg](169-aria-sheet-house-667x290.jpg)

![170-aria-sheet-house-844x390.jpg](170-aria-sheet-house-844x390.jpg)

![171-aria-sheet-pk-667x290.jpg](171-aria-sheet-pk-667x290.jpg)

![172-aria-sheet-pk-844x390.jpg](172-aria-sheet-pk-844x390.jpg)

![173-aria-sheet-shop-667x290.jpg](173-aria-sheet-shop-667x290.jpg)

![174-aria-sheet-shop-844x390.jpg](174-aria-sheet-shop-844x390.jpg)

![175-aria-sheet-market-667x290.jpg](175-aria-sheet-market-667x290.jpg)

![176-aria-sheet-market-844x390.jpg](176-aria-sheet-market-844x390.jpg)

![177-aria-sheet-tier-667x290.jpg](177-aria-sheet-tier-667x290.jpg)

![178-aria-sheet-tier-844x390.jpg](178-aria-sheet-tier-844x390.jpg)

![179-aria-sheet-rift-667x290.jpg](179-aria-sheet-rift-667x290.jpg)

![180-aria-sheet-rift-844x390.jpg](180-aria-sheet-rift-844x390.jpg)

![181-aria-sheet-ladder-667x290.jpg](181-aria-sheet-ladder-667x290.jpg)

![182-aria-sheet-ladder-844x390.jpg](182-aria-sheet-ladder-844x390.jpg)

![183-aria-sheet-craft-667x290.jpg](183-aria-sheet-craft-667x290.jpg)

![184-aria-sheet-craft-844x390.jpg](184-aria-sheet-craft-844x390.jpg)

![185-aria-sheet-mail-667x290.jpg](185-aria-sheet-mail-667x290.jpg)

![186-aria-sheet-mail-844x390.jpg](186-aria-sheet-mail-844x390.jpg)

![187-aria-sheet-dialogue-667x290.jpg](187-aria-sheet-dialogue-667x290.jpg)

![188-aria-sheet-dialogue-844x390.jpg](188-aria-sheet-dialogue-844x390.jpg)

![189-aria-sheet-board-667x290.jpg](189-aria-sheet-board-667x290.jpg)

![190-aria-sheet-board-844x390.jpg](190-aria-sheet-board-844x390.jpg)

![191-aria-sheet-confirm-667x290.jpg](191-aria-sheet-confirm-667x290.jpg)

![192-aria-sheet-confirm-844x390.jpg](192-aria-sheet-confirm-844x390.jpg)

![193-aria-map-844x300.jpg](193-aria-map-844x300.jpg)

![194-aria-map-844x390.jpg](194-aria-map-844x390.jpg)

![195-aria-map-932x430.jpg](195-aria-map-932x430.jpg)

![196-aria-map-1180x820.jpg](196-aria-map-1180x820.jpg)

![197-aria-map-pinched.jpg](197-aria-map-pinched.jpg)

![198-aria-map-pin.jpg](198-aria-map-pin.jpg)

![199-aria-banners-667x290.jpg](199-aria-banners-667x290.jpg)

![200-aria-banners-690x300.jpg](200-aria-banners-690x300.jpg)

![201-aria-banners-844x300.jpg](201-aria-banners-844x300.jpg)

![202-aria-banners-844x390.jpg](202-aria-banners-844x390.jpg)

![203-aria-banners-932x430.jpg](203-aria-banners-932x430.jpg)

![204-aria-respawn-667x290.jpg](204-aria-respawn-667x290.jpg)

![205-aria-respawn-844x390.jpg](205-aria-respawn-844x390.jpg)

![206-bo-desktop-1280x720.jpg](206-bo-desktop-1280x720.jpg)

![207-bo-desktop-character-1280x720.jpg](207-bo-desktop-character-1280x720.jpg)

![208-bo-desktop-journal-1280x720.jpg](208-bo-desktop-journal-1280x720.jpg)

![209-bo-settings-camera-desktop-1280x720.jpg](209-bo-settings-camera-desktop-1280x720.jpg)

![210-bo-camera-top-locked-1280x720.jpg](210-bo-camera-top-locked-1280x720.jpg)

![211-bo-key1.jpg](211-bo-key1.jpg)

![212-bo-tab.jpg](212-bo-tab.jpg)

![213-aria-player-sheet-844x390.jpg](213-aria-player-sheet-844x390.jpg)

![214-aria-player-sheet-667x290.jpg](214-aria-player-sheet-667x290.jpg)

![215-aria-target-with-clear.jpg](215-aria-target-with-clear.jpg)

![216-aria-target-dropped.jpg](216-aria-target-dropped.jpg)

![217-aria-party-one-844x390.jpg](217-aria-party-one-844x390.jpg)

![218-aria-party-one-667x290.jpg](218-aria-party-one-667x290.jpg)

![219-aria-party-one-932x430.jpg](219-aria-party-one-932x430.jpg)

![220-aria-party-three-844x390.jpg](220-aria-party-three-844x390.jpg)

![221-aria-party-three-667x290.jpg](221-aria-party-three-667x290.jpg)

![222-aria-party-three-932x430.jpg](222-aria-party-three-932x430.jpg)

![223-aria-party-three-full-844x390.jpg](223-aria-party-three-full-844x390.jpg)

![224-aria-party-three-full-667x290.jpg](224-aria-party-three-full-667x290.jpg)

![225-aria-party-three-full-932x430.jpg](225-aria-party-three-full-932x430.jpg)

![226-aria-party-three-folded-844x390.jpg](226-aria-party-three-folded-844x390.jpg)

![227-aria-party-self-sheet-844x390.jpg](227-aria-party-self-sheet-844x390.jpg)


Ports: web 57297, api 57294, game 57295.

