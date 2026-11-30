# e2e flow `mobile`: passed

Touch mode: the phone HUD, sheets and banners, the stick, Attack, skills, taps on people and objects; key 1 and Tab on a PC.

Run 2026-11-30T08:51:50.543Z, 601 s, by `pnpm e2e mobile` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A phone turns touch mode on by itself; held upright it asks to be turned | ok | body.touch with no ?touch, rotate hint in portrait with the rotation-lock card (Android steps) in view ([01](01-phone-title-landscape.jpg) [02](02-phone-portrait-rotate.jpg)) |
| 2 | Inside an app’s browser (Facebook, Threads, Instagram, an unnamed WKWebView) the rotate hint offers Safari or Chrome, a copy of the link, Xoay ngang and Chơi dọc; in Safari the lock card shows both at once | ok | fb-ios: facebook, “Trình duyệt trong Facebook không xoay ngang được”, x-safari-http link, copy ok, Xoay ngang: rotated mode; fb-android: facebook, “Trình duyệt trong Facebook không xoay ngang được”, intent link, copy ok, Xoay ngang: rotated mode; threads-ios: threads, “Trình duyệt trong Threads không xoay ngang được”, x-safari-http link, copy ok, Chơi dọc: upright; instagram-android: instagram, “Trình duyệt trong Instagram không xoay ngang được”, intent link, copy ok, Chơi dọc: upright; wkwebview-ios: webview, “Trình duyệt trong ứng dụng này không xoay ngang được”, x-safari-http link, copy ok, Xoay ngang: rotated mode; home-screen-ios: the rotation-lock card, Xoay ngang / Chơi dọc and Sao chép link (ok) at once (390x844, 375x667 and 320x568 unscrolled, again after a turn), Chơi dọc: upright; safari-ios: the rotation-lock card, Xoay ngang / Chơi dọc and Sao chép link (ok) at once (390x844, 375x667 and 320x568 unscrolled, again after a turn), Xoay ngang: rotated mode ([03](03-fb-ios-in-app-fb-ios-390x844.jpg) [04](04-fb-ios-in-app-fb-ios-copied-390x844.jpg) [05](05-fb-android-in-app-fb-android-390x844.jpg) [06](06-fb-android-in-app-fb-android-375x667.jpg) [07](07-threads-ios-in-app-threads-ios-390x844.jpg) [08](08-threads-ios-in-app-threads-ios-375x667.jpg) [09](09-instagram-android-in-app-instagram-android-390x844.jpg) [10](10-wkwebview-ios-in-app-wkwebview-ios-390x844.jpg) [11](11-home-screen-ios-in-app-home-screen-ios-lock-card-play-390x844.jpg) [12](12-home-screen-ios-in-app-home-screen-ios-lock-card-play-320x568.jpg) [13](13-safari-ios-in-app-safari-ios-lock-card-play-390x844.jpg) [14](14-safari-ios-in-app-safari-ios-lock-card-play-375x667.jpg) [15](15-safari-ios-in-app-safari-ios-lock-card-play-320x568.jpg)) |
| 3 | Rotated mode: Xoay ngang turns the game inside an upright 390x844 page; stick, tap to target, a skill, chat, a sheet | ok | frame 844x390 turned in 390x844, isolated, hint shown; stick walked 8.4; tapped sproutling at game (551, 307) = page (82.64694617659319, 550.5586321014689): target 173; skill:cleave cast from its slot; chat typed and sent; bag sheet 4,4,840,386 inside the frame, its list scrolls; map pin: choice 19,18,179,197 in the frame, Tự đi tới đó → walk; hint dismissed; landscape: frame flat 844x390, zone running ([16](16-rota-rotated-0-lock-card-play.jpg) [17](17-rota-rotated-1-in-zone-390x844.jpg) [18](18-rota-rotated-2-stick.jpg) [19](19-rota-rotated-3-target.jpg) [20](20-rota-rotated-4-skill.jpg) [21](21-rota-rotated-5-chat.jpg) [22](22-rota-rotated-6-bag-sheet.jpg) [23](23-rota-rotated-6b-map-pin-390x844.jpg) [24](24-rota-rotated-7-landscape-844x390.jpg)) |
| 4 | Rotated mode turns off: the hint’s Tắt, and the Chế độ xoay ngang switch in Settings, bring back the upright page | ok | the hint’s Tắt: the rotate hint again, no frame, mmo.rotated cleared; Settings: Chế độ xoay ngang reads Bật in the frame, Tắt reloads the top page upright and clears it; Xoay ngang turns it back on ([25](25-rotaoff-rotated-off-0-hint-390x844.jpg) [26](26-rotaoff-rotated-off-1-upright-390x844.jpg) [27](27-rotaoff-rotated-off-2-settings-390x844.jpg)) |
| 5 | The game installs: its manifest, no installability error, cross-origin isolated | ok | manifest The Unfinished Hand (Unfinished Hand), start /play/, display fullscreen (fullscreen → standalone), landscape, icons 192x192, 512x512, 512x512 maskable, any; installability errors: none (Chrome lists in-incognito: the test browser is incognito); crossOriginIsolated true, SharedArrayBuffer function |
| 6 | The install guide (iPhone): opens once by itself, readable at 390x844 and 844x390, over the rotate hint | ok | iOS guide first (navigator.standalone), 4 steps with 4 pictures, 19 px print, inside and on top at 390x844 (over the rotate hint) and 844x390; the Android tab; none after Đã hiểu and a reload (mmo.install_hint = 1) ([28](28-ios-install-guide-ios-390x844.jpg) [29](29-ios-install-guide-ios-390x844-end.jpg) [30](30-ios-install-guide-ios-844x390.jpg) [31](31-ios-install-guide-android-tab-844x390.jpg)) |
| 7 | The install guide (Android): Chrome’s Install button where it offers one, the ⋮ steps otherwise | ok | Android guide first off iOS, the ⋮ steps; a beforeinstallprompt adds Cài đặt, which calls prompt() once and closes the guide ([32](32-android-install-guide-android-390x844.jpg) [33](33-android-install-guide-android-button-390x844.jpg)) |
| 8 | The install guide: “Mở bằng Safari” first inside Zalo; never in the app opened from the Home Screen | ok | the in-app note with its picture for a Zalo user agent; no guide with navigator.standalone true ([34](34-zalo-install-guide-zalo-390x844.jpg)) |
| 9 | The site’s “Play on your phone” section, linked from the hero, at 390 and 1280 px in Vietnamese and English | ok | /vi/ at 390 px: 2 guides, 8 pictures, no sideways scroll; /vi/ at 1280 px: 2 guides, 8 pictures, no sideways scroll; / at 390 px: 2 guides, 8 pictures, no sideways scroll; / at 1280 px: 2 guides, 8 pictures, no sideways scroll ([35](35-site-vi-site-phone-vi-390.jpg) [36](36-site-vi-site-phone-vi-390-more.jpg) [37](37-site-vi-site-phone-vi-1280.jpg) [38](38-site-vi-site-phone-vi-1280-more.jpg) [39](39-site-en-site-phone-en-390.jpg) [40](40-site-en-site-phone-en-390-more.jpg) [41](41-site-en-site-phone-en-1280.jpg) [42](42-site-en-site-phone-en-1280-more.jpg)) |
| 10 | The touch HUD in Vietnamese at 667x290, 690x300, 844x300, 844x390, 932x430, 1180x820, 874x286 and 667x375 | ok | 667x290 no overlap, HUD 12.8 %; 690x300 no overlap, HUD 12 %; 844x300 no overlap, HUD 9.8 %; 844x390 no overlap, HUD 7.5 %; 932x430 no overlap, HUD 6.2 %; 1180x820 no overlap, HUD 2.6 %; 874x286 no overlap, HUD 9.9 %; 667x375 no overlap, HUD 9.9 % ([43](43-aria-hud-667x290.jpg) [44](44-aria-hud-690x300.jpg) [45](45-aria-hud-844x300.jpg) [46](46-aria-hud-844x390.jpg) [47](47-aria-hud-932x430.jpg) [48](48-aria-hud-1180x820.jpg) [49](49-aria-hud-874x286.jpg) [50](50-aria-hud-667x375.jpg)) |
| 11 | Touch settings: a compact HUD (on by default) and a hidden player frame, kept on this device only | ok | compact: 667x290 12.8 %, 844x390 7.5 %; compact, no frame: 667x290 9.4 %, 844x390 5.5 %; full: 667x290 27.2 %, 844x390 18.2 %; full, no frame: 667x290 17.4 %, 844x390 12.2 %; stored as mmo.touch.v1 = {"compactHud":true,"hideFrame":false,"camera":{"preset":"free","lockYaw":false,"zoom":{"default":0,"top":0,"free":0},"tilt":0}} ([51](51-aria-settings-touch-667x290.jpg) [52](52-aria-hud-compact-667x290.jpg) [53](53-aria-hud-compact-844x390.jpg) [54](54-aria-hud-compact-no-frame-667x290.jpg) [55](55-aria-hud-compact-no-frame-844x390.jpg) [56](56-aria-hud-full-667x290.jpg) [57](57-aria-hud-full-844x390.jpg) [58](58-aria-hud-full-no-frame-667x290.jpg) [59](59-aria-hud-full-no-frame-844x390.jpg)) |
| 12 | Upright (Chơi dọc from Threads on an iPhone): the view fills the screen and the HUD floats over it with nothing overlapping at 390x844, 375x667 and 430x932, the first-steps card, the talk prompt, the sheets and the dialogue; held sideways the landscape HUD is unchanged | ok | the in-app card, Chơi dọc: upright; 390x844: no overlap (guide, prompt), bag, map and chat sheets fit; 375x667: no overlap (guide, prompt), bag, map and chat sheets fit; 430x932: no overlap (guide, prompt), bag, map and chat sheets fit; 390x844: choice 20,125,318,218 in the map and the screen, clear of the buttons and the pin; ✕ kept the pin, the list's row asked again, Tự đi tới đó → walk; 375x667: choice 20,114,303,207 in the map and the screen, clear of the buttons and the pin; map closed and opened, a tap on the pin asked again, Chỉ đường thôi → guide; by Bram: the prompt over the controls and the dialogue sheet at the three sizes; 844x390 again: landscape HUD, no overlap, strip at {"top":4,"left":6,"w":184}; 844x390: choice 19,18,179,197 in the map and the screen, clear of the buttons and the pin; Tự đi tới đó → walk ([60](60-uma-upright-0-landscape-before-844x390.jpg) [61](61-uma-upright-390x844-1-field-tutorial.jpg) [62](62-uma-upright-390x844-2-sheet-bag.jpg) [63](63-uma-upright-390x844-3-sheet-map.jpg) [64](64-uma-upright-390x844-4-sheet-chat.jpg) [65](65-uma-upright-375x667-1-field-tutorial.jpg) [66](66-uma-upright-375x667-2-sheet-bag.jpg) [67](67-uma-upright-375x667-3-sheet-map.jpg) [68](68-uma-upright-375x667-4-sheet-chat.jpg) [69](69-uma-upright-430x932-1-field-tutorial.jpg) [70](70-uma-upright-430x932-2-sheet-bag.jpg) [71](71-uma-upright-430x932-3-sheet-map.jpg) [72](72-uma-upright-430x932-4-sheet-chat.jpg) [73](73-uma-pin-choice-390x844.jpg) [74](74-uma-pin-choice-390x844-closed.jpg) [75](75-uma-pin-choice-375x667.jpg) [76](76-uma-pin-choice-375x667-asked-again.jpg) [77](77-uma-upright-390x844-5-talk-prompt.jpg) [78](78-uma-upright-390x844-6-dialogue.jpg) [79](79-uma-upright-375x667-5-talk-prompt.jpg) [80](80-uma-upright-375x667-6-dialogue.jpg) [81](81-uma-upright-430x932-5-talk-prompt.jpg) [82](82-uma-upright-430x932-6-dialogue.jpg) [83](83-uma-upright-7-landscape-after-844x390.jpg) [84](84-uma-pin-choice-844x390.jpg)) |
| 13 | Upright sheets (client.md §9.5 "Sheets"): every panel fits 390x844 and 375x667 with a one-row header; the skill tree has its title whole, the tabs and points on one row, the tree on top and the chosen skill under it with its buttons and bar slots on one line; held sideways its card stays beside the tree | ok | 844x390 skills: card beside the tree (505,50,839,385); 390x844 skills: header 89 px in 2 rows, tree 1,154,389,634, card 1,634,389,844; 390x844: character, bag, journal, menu, settings, social, house, pk, shop, market, tier, rift, ladder, craft, mail, friends, online fit with a one-row header; 375x667 skills: header 89 px in 2 rows, tree 1,143,374,437, card 1,437,374,667; 375x667: character, bag, journal, menu, settings, social, house, pk, shop, market, tier, rift, ladder, craft, mail, friends, online fit with a one-row header ([85](85-vy-upright-sheets-0-landscape-skills-844x390.jpg) [86](86-vy-upright-sheets-character-390x844.jpg) [87](87-vy-upright-sheets-bag-390x844.jpg) [88](88-vy-upright-sheets-skills-390x844.jpg) [89](89-vy-upright-sheets-journal-390x844.jpg) [90](90-vy-upright-sheets-menu-390x844.jpg) [91](91-vy-upright-sheets-settings-390x844.jpg) [92](92-vy-upright-sheets-social-390x844.jpg) [93](93-vy-upright-sheets-house-390x844.jpg) [94](94-vy-upright-sheets-pk-390x844.jpg) [95](95-vy-upright-sheets-shop-390x844.jpg) [96](96-vy-upright-sheets-market-390x844.jpg) [97](97-vy-upright-sheets-tier-390x844.jpg) [98](98-vy-upright-sheets-rift-390x844.jpg) [99](99-vy-upright-sheets-ladder-390x844.jpg) [10](100-vy-upright-sheets-craft-390x844.jpg) [10](101-vy-upright-sheets-mail-390x844.jpg) [10](102-vy-upright-sheets-friends-390x844.jpg) [10](103-vy-upright-sheets-online-390x844.jpg) [10](104-vy-upright-sheets-skills-375x667.jpg)) |
| 14 | The title cards on a phone (Chơi dọc from Threads on an iPhone): Chọn nhân vật and Tạo nhân vật fit 390x844, 375x667, 360x740, 844x390 and 667x290 with Vào game and the create button in view, the title one line; at 1280x720 the create card is laid out as before | ok | Chọn nhân vật: 390x844 card 8,652,382,836, button 232,721,314,761, header 40px; 375x667 card 8,446,367,659, button 217,544,299,584, header 68px; 360x740 card 8,519,352,732, button 202,617,284,657, header 68px; 844x390 card 8,103,548,287, button 398,172,480,212, header 40px; 667x290 card 8,53,435,237, button 285,122,367,162, header 40px; Tạo nhân vật: 390x844 card 16,262,374,836, button 31,777,359,821, header 40px, choices scroll; 375x667 card 16,205,359,659, button 31,600,344,644, header 40px, choices scroll; 360x740 card 16,229,344,732, button 31,673,329,717, header 40px, choices scroll; 844x390 card 8,8,548,382, button 282,323,533,367, header 40px, choices scroll; 667x290 card 8,8,435,282, button 225,223,420,267, header 40px, choices scroll; 1280x720: the select card as before, the create card the same boxes as without the choices block ([10](105-tess-title-390x844-select.jpg) [10](106-tess-title-375x667-select.jpg) [10](107-tess-title-360x740-select.jpg) [10](108-tess-title-844x390-select.jpg) [10](109-tess-title-667x290-select.jpg) [11](110-tess-title-390x844-create.jpg) [11](111-tess-title-390x844-create-scrolled.jpg) [11](112-tess-title-375x667-create.jpg) [11](113-tess-title-375x667-create-scrolled.jpg) [11](114-tess-title-360x740-create.jpg) [11](115-tess-title-360x740-create-scrolled.jpg) [11](116-tess-title-844x390-create.jpg) [11](117-tess-title-844x390-create-scrolled.jpg) [11](118-tess-title-667x290-create.jpg) [11](119-tess-title-667x290-create-scrolled.jpg) [12](120-tesspc-title-1280x720-select.jpg) [12](121-tesspc-title-1280x720-create.jpg)) |
| 15 | The install guide opens again from the touch settings and from the menu | ok | Settings → Thêm vào Màn hình chính → Xem hướng dẫn, and Menu → Thêm vào Màn hình chính, each open the guide ([12](122-aria-settings-install-row-844x390.jpg) [12](123-aria-install-guide-from-settings-844x390.jpg) [12](124-aria-install-guide-from-menu-844x390.jpg)) |
| 16 | Camera view: Mặc định, Trên cao and Tự do, with and without Khóa xoay, at 667x290 and 844x390; kept after a reload | ok | fresh phone: Tự do + Khóa xoay off, pitch 0.80, 15.5 m, a drag turned 0.96 rad; default-locked: pitch 0.80, 15.5 m, drag turned 0.00 rad; default-turned: pitch 0.80, 15.5 m, drag turned 0.96 rad; top-locked: pitch 1.15, 20.0 m, drag turned 0.00 rad; top-turned: pitch 1.15, 20.0 m, drag turned 0.96 rad; free-locked: pitch 0.80, 15.5 m, drag turned 0.00 rad; free-turned: pitch 0.80, 15.5 m, drag turned 0.96 rad; Tự do tilted to 0.54 and pinched to 7.0 m, the same after a reload (0.54, 7.0 m); stored as mmo.touch.v1 = {"compactHud":true,"hideFrame":false,"camera":{"preset":"free","lockYaw":true,"zoom":{"default":0,"top":0,"free":7},"tilt":0.538}}; no mmo.camera.v1; back to Tự do unlocked: pitch 0.80, 15.5 m, a drag turned 0.96 rad ([12](125-aria-camera-fresh-phone-844x390.jpg) [12](126-aria-settings-camera-fresh-phone-844x390.jpg) [12](127-aria-camera-default-locked-667x290.jpg) [12](128-aria-camera-default-locked-844x390.jpg) [12](129-aria-camera-default-turned-667x290.jpg) [13](130-aria-camera-default-turned-844x390.jpg) [13](131-aria-camera-top-locked-667x290.jpg) [13](132-aria-camera-top-locked-844x390.jpg) [13](133-aria-camera-top-turned-667x290.jpg) [13](134-aria-camera-top-turned-844x390.jpg) [13](135-aria-camera-free-locked-667x290.jpg) [13](136-aria-camera-free-locked-844x390.jpg) [13](137-aria-camera-free-turned-667x290.jpg) [13](138-aria-camera-free-turned-844x390.jpg) [13](139-aria-camera-free-kept-after-reload-844x390.jpg) [14](140-aria-settings-camera-667x290.jpg)) |
| 17 | At 844x300 the menu holds Social, House, PK mode and Ladders; their bar is gone | ok | no social bar on the HUD; menu rows shown; Social opened from the menu ([14](141-aria-menu-844x300.jpg) [14](142-aria-social-from-menu.jpg)) |
| 18 | The stick walks the hero | ok | walked 11.3 units ([14](143-aria-stick.jpg)) |
| 19 | Tap Bram from afar: the hero walks up and the talk opens | ok | tapped from 10.3, talk opened, closed with the big button ([14](144-aria-bram-talk.jpg)) |
| 20 | Tap the notice board from afar: the hero walks up and reads it (m1_05 take) | ok | tapped from 8.5 (spot 1), stage 'do' at 2.5 from the board ([14](145-aria-board-before.jpg) [14](146-aria-board-read.jpg)) |
| 21 | Attack with no target picks the nearest monster and fights it | ok | picked sproutling (slot 200, 4.0 away), hp 1 → 0.929 ([14](147-aria-attack.jpg)) |
| 22 | A tap on a skill slot casts it at the target | ok | Chém Quét (slot 2) cast: skill:cleave, heard, fury 36 before the tap (cost 30) (the auto-attack: skill:strike) ([14](148-aria-skill.jpg)) |
| 23 | Quick taps on Attack and a skill, and a pinch on the HUD, never zoom the page | ok | 6 quick taps on Attack and on skill 2, a pinch on the menu row: scale 1; gesturestart, gesturechange, dblclick cancelled ([14](149-aria-no-zoom.jpg)) |
| 24 | The bag opens as a full-screen sheet; the chat folds | ok | bag sheet 836x382 of 844x390 ([15](150-aria-bag.jpg) [15](151-aria-chat-open.jpg)) |
| 25 | The chat sheet at 844x390 and 667x290: lines left-aligned, the log filling the sheet, the tabs on one row | ok | 5 login line(s) and 5 player lines; 844x390: sheet 4,4,444,386, 10 lines left-aligned, scrolling, tabs on 1 row; 667x290: sheet 4,4,444,286, 10 lines left-aligned, scrolling, tabs on 1 row ([15](152-aria-chat-sheet-844x390.jpg) [15](153-aria-chat-sheet-667x290.jpg) [15](154-cam-chat-desktop.jpg)) |
| 26 | The chat preview: the last 3 lines stay on a plate with the sheet closed, fold to one, open the sheet on Tất cả | ok | empty 844x390: [153,242,453,294]; empty 667x290: [125,166,366,194]; bright 844x390: [153,229,453,294]; bright 667x290: [125,167,366,194]; dark 844x390: [153,229,453,294]; dark 667x290: [125,167,366,194]; all 3 lines still there 11 s after the last; folds to the newest line and back, kept on the device; upright empty 390x844: [6,140,279,192]; upright empty 375x667: [6,140,269,192]; upright 390x844: [6,140,279,205]; upright 375x667: [6,140,269,205]; a tap opens 'Tất cả' (from Gần; All has zone, whisper, say), hidden with the sheet open, back after it with "+3" after 6 new lines ([15](155-aria-chat-preview-empty-844x390.jpg) [15](156-aria-chat-preview-empty-667x290.jpg) [15](157-aria-chat-preview-bright-844x390.jpg) [15](158-aria-chat-preview-bright-667x290.jpg) [15](159-aria-chat-preview-dark-844x390.jpg) [16](160-aria-chat-preview-dark-667x290.jpg) [16](161-aria-chat-preview-11s-844x390.jpg) [16](162-aria-chat-preview-folded-844x390.jpg) [16](163-aria-chat-preview-folded-667x290.jpg) [16](164-aria-chat-preview-empty-upright-390x844.jpg) [16](165-aria-chat-preview-empty-upright-375x667.jpg) [16](166-aria-chat-preview-upright-390x844.jpg) [16](167-aria-chat-preview-upright-375x667.jpg) [16](168-aria-chat-all-sheet-844x390.jpg) [16](169-aria-chat-all-sheet-667x290.jpg) [17](170-aria-chat-preview-more-844x390.jpg)) |
| 27 | A tap on the tracker opens the quest sheet; Đi tới walks and closes it | ok | 667x290: sheet 4,4,663,286, 2 × Đi tới; 844x390: sheet 4,4,840,386, 2 × Đi tới; the tracker never clipped; Đi tới → walk walk, sheet closed ([17](171-aria-tracker-667x290.jpg) [17](172-aria-quest-sheet-667x290.jpg) [17](173-aria-tracker-844x390.jpg) [17](174-aria-quest-sheet-844x390.jpg) [17](175-aria-quest-sheet-walk.jpg)) |
| 28 | Every panel and dialog is a full-screen sheet at 667x290: inside the screen, scrolling, no HUD over it | ok | character 4,4,663,286 ✕40; bag 4,4,663,286 ✕40; skills 4,4,663,286 ✕40; journal 4,4,663,286 ✕40; menu 4,4,663,286; settings 4,4,663,286 ✕40; social 4,4,663,286 ✕40; house 4,4,663,286 ✕40; pk 4,4,663,286 ✕40; shop 4,4,663,286 ✕40; market 4,4,663,286 ✕40; tier 4,4,663,286 ✕40; rift 4,4,663,286 ✕40; ladder 4,4,663,286 ✕40; craft 4,4,663,286 ✕40; mail 4,4,663,286 ✕40; dialogue 4,4,663,286 ✕40; board 4,4,663,286 ✕40; confirm 236,78,431,212 ([17](176-aria-sheet-character-667x290.jpg) [17](177-aria-sheet-character-844x390.jpg) [17](178-aria-sheet-character-932x430.jpg) [17](179-aria-sheet-character-1180x820.jpg) [18](180-aria-sheet-bag-667x290.jpg) [18](181-aria-sheet-bag-844x390.jpg) [18](182-aria-sheet-bag-932x430.jpg) [18](183-aria-sheet-bag-1180x820.jpg) [18](184-aria-sheet-skills-667x290.jpg) [18](185-aria-sheet-skills-844x390.jpg) [18](186-aria-sheet-journal-667x290.jpg) [18](187-aria-sheet-journal-844x390.jpg) [18](188-aria-sheet-journal-932x430.jpg) [18](189-aria-sheet-journal-1180x820.jpg) [19](190-aria-sheet-menu-667x290.jpg) [19](191-aria-sheet-menu-844x390.jpg) [19](192-aria-sheet-settings-667x290.jpg) [19](193-aria-sheet-settings-844x390.jpg) [19](194-aria-sheet-settings-932x430.jpg) [19](195-aria-sheet-settings-1180x820.jpg) [19](196-aria-sheet-social-667x290.jpg) [19](197-aria-sheet-social-844x390.jpg) [19](198-aria-sheet-house-667x290.jpg) [19](199-aria-sheet-house-844x390.jpg) [20](200-aria-sheet-pk-667x290.jpg) [20](201-aria-sheet-pk-844x390.jpg) [20](202-aria-sheet-shop-667x290.jpg) [20](203-aria-sheet-shop-844x390.jpg) [20](204-aria-sheet-market-667x290.jpg) [20](205-aria-sheet-market-844x390.jpg) [20](206-aria-sheet-tier-667x290.jpg) [20](207-aria-sheet-tier-844x390.jpg) [20](208-aria-sheet-rift-667x290.jpg) [20](209-aria-sheet-rift-844x390.jpg) [21](210-aria-sheet-ladder-667x290.jpg) [21](211-aria-sheet-ladder-844x390.jpg) [21](212-aria-sheet-craft-667x290.jpg) [21](213-aria-sheet-craft-844x390.jpg) [21](214-aria-sheet-mail-667x290.jpg) [21](215-aria-sheet-mail-844x390.jpg) [21](216-aria-sheet-dialogue-667x290.jpg) [21](217-aria-sheet-dialogue-844x390.jpg) [21](218-aria-sheet-board-667x290.jpg) [21](219-aria-sheet-board-844x390.jpg) [22](220-aria-sheet-confirm-667x290.jpg) [22](221-aria-sheet-confirm-844x390.jpg)) |
| 29 | The map is a full-screen sheet at every size: nothing cut off or covered, small zoom buttons, labels apart | ok | 844x300: panel 4,4,840,296, map 548x259, buttons 3.0 %, 8 labels; 844x390: panel 4,4,840,386, map 548x349, buttons 2.3 %, 8 labels; 932x430: panel 4,4,928,426, map 608x389, buttons 1.8 %, 8 labels; 1180x820: panel 4,4,1176,816, map 777x779, buttons 0.7 %, 10 labels; 844x300: pinch 25 → 60 px (page scale 1), drag 64 px, pin choice inside the map, Walk there → walk ([22](222-aria-map-844x300.jpg) [22](223-aria-map-844x390.jpg) [22](224-aria-map-932x430.jpg) [22](225-aria-map-1180x820.jpg) [22](226-aria-map-pinched.jpg) [22](227-aria-map-pin.jpg)) |
| 30 | Banners (the auto-walk, an invite, the guide) sit in the top-centre slot, clear of the controls and the tracker | ok | 667x290: target[228,4,468,51] mmo-invite[220,54,475,120] mmo-walk[224,123,471,166]; 690x300: target[239,4,479,51] mmo-invite[232,54,486,120] mmo-walk[235,123,483,166]; 844x300: target[316,4,556,51] mmo-invite[309,54,563,120] mmo-walk[312,123,560,166]; 844x390: target[316,4,556,51] mmo-invite[309,54,563,120] mmo-walk[312,123,560,166]; 932x430: target[360,4,600,51] mmo-invite[353,54,607,120] mmo-walk[356,123,604,166] ([22](228-aria-banners-667x290.jpg) [22](229-aria-banners-690x300.jpg) [23](230-aria-banners-844x300.jpg) [23](231-aria-banners-844x390.jpg) [23](232-aria-banners-932x430.jpg)) |
| 31 | Death: the respawn card fits a 667x290 screen and brings the hero back | ok | 667x290 card 208,78,459,212; 844x390 card 297,128,547,262; respawned ([23](233-aria-respawn-667x290.jpg) [23](234-aria-respawn-844x390.jpg)) |
| 32 | PC: the desktop HUD and panels are the mouse ones, with no touch settings | ok | no body.touch, no stick or Attack button, no touch settings; character and journal as before ([23](235-bo-desktop-1280x720.jpg) [23](236-bo-desktop-character-1280x720.jpg) [23](237-bo-desktop-journal-1280x720.jpg)) |
| 33 | PC: the camera view is Tự do by default, has its own rows and its own key | ok | Tự do by default: pitch 0.80, 15.5 m, unlocked, no key stored; Trên cao + Khóa xoay: pitch 1.15, 20.0 m, yaw 0, a right-drag held; back to Tự do 0.80, 15.5 m; mmo.camera.v1 = {"preset":"free","lockYaw":false,"zoom":{"default":0,"top":0,"free":0},"tilt":0}, no mmo.touch.v1 ([23](238-bo-settings-camera-desktop-1280x720.jpg) [23](239-bo-camera-top-locked-1280x720.jpg)) |
| 34 | PC: key 1 with no target hits the nearest monster, never the player beside | ok | picked sproutling slot 200 (the nearest of 57 was 200), hp 1 → 0.953, a player 1.4 away ([24](240-bo-key1.jpg)) |
| 35 | PC: Tab cycles the monsters on screen by distance, Shift+Tab goes back | ok | targets 200 → 209 → 208 → 209 ([24](241-bo-tab.jpg)) |
| 36 | Phone: the player menu is a full sheet at 844x390 and 667x290, every button shown, the HUD under it | ok | 844x390: 7 buttons in 4,4,840,386; 667x290: 7 buttons in 4,4,663,286 ([24](242-aria-player-sheet-844x390.jpg) [24](243-aria-player-sheet-667x290.jpg)) |
| 37 | Phone: the target frame's ✕ drops the target (a mouse has no ✕; Esc and a click are as before) | ok | the ✕ shows on the phone only; a tap on it leaves no target and no frame ([24](244-aria-target-with-clear.jpg) [24](245-aria-target-dropped.jpg)) |
| 38 | Phone: the party frame fits its box at 844x390, 667x290 and 932x430, alone and with three, compact and full HUD | ok | alone: 844x390 [6,88,190,169] head 34, rows -, 84 px above the stick, 667x290 [6,88,190,167] head 32, rows -, 21 px above the stick, 932x430 [6,88,190,169] head 34, rows -, 110 px above the stick; three: 844x390 [6,88,190,208] head 34, rows 34/34, 45 px above the stick, 667x290 [6,88,190,182] head 32, rows 30/30, 6 px above the stick, 932x430 [6,88,190,208] head 34, rows 34/34, 71 px above the stick; three, full HUD: 844x390 [10,146,236,247] head 34, rows 34/34, 6 px above the stick, 667x290 [10,138,236,182] head 32, rows 30/30, 6 px above the stick, 932x430 [10,146,236,266] head 34, rows 34/34, 13 px above the stick; folds on the header, the ⋯ sheet has panel,invite,leave ([24](246-aria-party-one-844x390.jpg) [24](247-aria-party-one-667x290.jpg) [24](248-aria-party-one-932x430.jpg) [24](249-aria-party-three-844x390.jpg) [25](250-aria-party-three-667x290.jpg) [25](251-aria-party-three-932x430.jpg) [25](252-aria-party-three-full-844x390.jpg) [25](253-aria-party-three-full-667x290.jpg) [25](254-aria-party-three-full-932x430.jpg) [25](255-aria-party-three-folded-844x390.jpg) [25](256-aria-party-self-sheet-844x390.jpg)) |
| 39 | The tamer pet strip on a phone (client.md §9.5 "Pet strip"): at 844x390, 390x844 and 375x667, alone and under the pill of a party of three, at most 80 px tall, the frame width, clear of the stick, the skills, the chat button and the party frame; the orders still work; at 1280x720 the mouse frame is as before | ok | 844x390 184x57 at [6,88,190,145]; Chó Ngao Vết Mực: Phòng thủ then Tấn công by taps; 390x844 upright 226x57 at [6,94,232,151], plate 273x65 at [6,158,279,223] under 151; 375x667 upright 226x57 at [6,94,232,151], plate 263x65 at [6,158,269,223] under 151; upright: Gọi về (then Phòng thủ) and Tấn công by taps; 1280x720 mouse frame 330x119, words Tấn công / Phòng thủ / Gọi về, no icons; 390x844 upright, party of three 226x57 at [6,140,232,197], plate 273x65 at [6,204,279,269] under 197; 375x667 upright, party of three 226x57 at [6,140,232,197], plate 263x65 at [6,204,269,269] under 197; 375x667 upright, party of three open [6,94,232,214] head 34 rows 34/34: plate 263x65 at [6,218,269,283] under 214; 390x844 upright, party of three open [6,94,232,214] head 34 rows 34/34: plate 273x65 at [6,218,279,283] under 214; 844x390 party of three 184x57 at [6,134,190,191]; party unfolded: the strip steps aside ([25](257-tali-pet-844x390.jpg) [25](258-tali-pet-844x390-guard.jpg) [25](259-tali-pet-upright-390x844.jpg) [26](260-tali-pet-upright-375x667.jpg) [26](261-taro-pet-desktop-1280x720.jpg) [26](262-tali-pet-upright-390x844-party3.jpg) [26](263-tali-pet-upright-375x667-party3.jpg) [26](264-tali-pet-upright-375x667-party3-open.jpg) [26](265-tali-pet-upright-390x844-party3-open.jpg) [26](266-tali-pet-844x390-party3.jpg)) |

## Notes

- Browser errors (first 4): Aria: console: Failed to load resource: the server responded with a status of 409 (Conflict) | Aria: console: Failed to load resource: the server responded with a status of 409 (Conflict) | Vy: console: Failed to load resource: the server responded with a status of 409 (Conflict) | Vy: console: Failed to load resource: the server responded with a status of 409 (Conflict)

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

![85-vy-upright-sheets-0-landscape-skills-844x390.jpg](85-vy-upright-sheets-0-landscape-skills-844x390.jpg)

![86-vy-upright-sheets-character-390x844.jpg](86-vy-upright-sheets-character-390x844.jpg)

![87-vy-upright-sheets-bag-390x844.jpg](87-vy-upright-sheets-bag-390x844.jpg)

![88-vy-upright-sheets-skills-390x844.jpg](88-vy-upright-sheets-skills-390x844.jpg)

![89-vy-upright-sheets-journal-390x844.jpg](89-vy-upright-sheets-journal-390x844.jpg)

![90-vy-upright-sheets-menu-390x844.jpg](90-vy-upright-sheets-menu-390x844.jpg)

![91-vy-upright-sheets-settings-390x844.jpg](91-vy-upright-sheets-settings-390x844.jpg)

![92-vy-upright-sheets-social-390x844.jpg](92-vy-upright-sheets-social-390x844.jpg)

![93-vy-upright-sheets-house-390x844.jpg](93-vy-upright-sheets-house-390x844.jpg)

![94-vy-upright-sheets-pk-390x844.jpg](94-vy-upright-sheets-pk-390x844.jpg)

![95-vy-upright-sheets-shop-390x844.jpg](95-vy-upright-sheets-shop-390x844.jpg)

![96-vy-upright-sheets-market-390x844.jpg](96-vy-upright-sheets-market-390x844.jpg)

![97-vy-upright-sheets-tier-390x844.jpg](97-vy-upright-sheets-tier-390x844.jpg)

![98-vy-upright-sheets-rift-390x844.jpg](98-vy-upright-sheets-rift-390x844.jpg)

![99-vy-upright-sheets-ladder-390x844.jpg](99-vy-upright-sheets-ladder-390x844.jpg)

![100-vy-upright-sheets-craft-390x844.jpg](100-vy-upright-sheets-craft-390x844.jpg)

![101-vy-upright-sheets-mail-390x844.jpg](101-vy-upright-sheets-mail-390x844.jpg)

![102-vy-upright-sheets-friends-390x844.jpg](102-vy-upright-sheets-friends-390x844.jpg)

![103-vy-upright-sheets-online-390x844.jpg](103-vy-upright-sheets-online-390x844.jpg)

![104-vy-upright-sheets-skills-375x667.jpg](104-vy-upright-sheets-skills-375x667.jpg)

![105-tess-title-390x844-select.jpg](105-tess-title-390x844-select.jpg)

![106-tess-title-375x667-select.jpg](106-tess-title-375x667-select.jpg)

![107-tess-title-360x740-select.jpg](107-tess-title-360x740-select.jpg)

![108-tess-title-844x390-select.jpg](108-tess-title-844x390-select.jpg)

![109-tess-title-667x290-select.jpg](109-tess-title-667x290-select.jpg)

![110-tess-title-390x844-create.jpg](110-tess-title-390x844-create.jpg)

![111-tess-title-390x844-create-scrolled.jpg](111-tess-title-390x844-create-scrolled.jpg)

![112-tess-title-375x667-create.jpg](112-tess-title-375x667-create.jpg)

![113-tess-title-375x667-create-scrolled.jpg](113-tess-title-375x667-create-scrolled.jpg)

![114-tess-title-360x740-create.jpg](114-tess-title-360x740-create.jpg)

![115-tess-title-360x740-create-scrolled.jpg](115-tess-title-360x740-create-scrolled.jpg)

![116-tess-title-844x390-create.jpg](116-tess-title-844x390-create.jpg)

![117-tess-title-844x390-create-scrolled.jpg](117-tess-title-844x390-create-scrolled.jpg)

![118-tess-title-667x290-create.jpg](118-tess-title-667x290-create.jpg)

![119-tess-title-667x290-create-scrolled.jpg](119-tess-title-667x290-create-scrolled.jpg)

![120-tesspc-title-1280x720-select.jpg](120-tesspc-title-1280x720-select.jpg)

![121-tesspc-title-1280x720-create.jpg](121-tesspc-title-1280x720-create.jpg)

![122-aria-settings-install-row-844x390.jpg](122-aria-settings-install-row-844x390.jpg)

![123-aria-install-guide-from-settings-844x390.jpg](123-aria-install-guide-from-settings-844x390.jpg)

![124-aria-install-guide-from-menu-844x390.jpg](124-aria-install-guide-from-menu-844x390.jpg)

![125-aria-camera-fresh-phone-844x390.jpg](125-aria-camera-fresh-phone-844x390.jpg)

![126-aria-settings-camera-fresh-phone-844x390.jpg](126-aria-settings-camera-fresh-phone-844x390.jpg)

![127-aria-camera-default-locked-667x290.jpg](127-aria-camera-default-locked-667x290.jpg)

![128-aria-camera-default-locked-844x390.jpg](128-aria-camera-default-locked-844x390.jpg)

![129-aria-camera-default-turned-667x290.jpg](129-aria-camera-default-turned-667x290.jpg)

![130-aria-camera-default-turned-844x390.jpg](130-aria-camera-default-turned-844x390.jpg)

![131-aria-camera-top-locked-667x290.jpg](131-aria-camera-top-locked-667x290.jpg)

![132-aria-camera-top-locked-844x390.jpg](132-aria-camera-top-locked-844x390.jpg)

![133-aria-camera-top-turned-667x290.jpg](133-aria-camera-top-turned-667x290.jpg)

![134-aria-camera-top-turned-844x390.jpg](134-aria-camera-top-turned-844x390.jpg)

![135-aria-camera-free-locked-667x290.jpg](135-aria-camera-free-locked-667x290.jpg)

![136-aria-camera-free-locked-844x390.jpg](136-aria-camera-free-locked-844x390.jpg)

![137-aria-camera-free-turned-667x290.jpg](137-aria-camera-free-turned-667x290.jpg)

![138-aria-camera-free-turned-844x390.jpg](138-aria-camera-free-turned-844x390.jpg)

![139-aria-camera-free-kept-after-reload-844x390.jpg](139-aria-camera-free-kept-after-reload-844x390.jpg)

![140-aria-settings-camera-667x290.jpg](140-aria-settings-camera-667x290.jpg)

![141-aria-menu-844x300.jpg](141-aria-menu-844x300.jpg)

![142-aria-social-from-menu.jpg](142-aria-social-from-menu.jpg)

![143-aria-stick.jpg](143-aria-stick.jpg)

![144-aria-bram-talk.jpg](144-aria-bram-talk.jpg)

![145-aria-board-before.jpg](145-aria-board-before.jpg)

![146-aria-board-read.jpg](146-aria-board-read.jpg)

![147-aria-attack.jpg](147-aria-attack.jpg)

![148-aria-skill.jpg](148-aria-skill.jpg)

![149-aria-no-zoom.jpg](149-aria-no-zoom.jpg)

![150-aria-bag.jpg](150-aria-bag.jpg)

![151-aria-chat-open.jpg](151-aria-chat-open.jpg)

![152-aria-chat-sheet-844x390.jpg](152-aria-chat-sheet-844x390.jpg)

![153-aria-chat-sheet-667x290.jpg](153-aria-chat-sheet-667x290.jpg)

![154-cam-chat-desktop.jpg](154-cam-chat-desktop.jpg)

![155-aria-chat-preview-empty-844x390.jpg](155-aria-chat-preview-empty-844x390.jpg)

![156-aria-chat-preview-empty-667x290.jpg](156-aria-chat-preview-empty-667x290.jpg)

![157-aria-chat-preview-bright-844x390.jpg](157-aria-chat-preview-bright-844x390.jpg)

![158-aria-chat-preview-bright-667x290.jpg](158-aria-chat-preview-bright-667x290.jpg)

![159-aria-chat-preview-dark-844x390.jpg](159-aria-chat-preview-dark-844x390.jpg)

![160-aria-chat-preview-dark-667x290.jpg](160-aria-chat-preview-dark-667x290.jpg)

![161-aria-chat-preview-11s-844x390.jpg](161-aria-chat-preview-11s-844x390.jpg)

![162-aria-chat-preview-folded-844x390.jpg](162-aria-chat-preview-folded-844x390.jpg)

![163-aria-chat-preview-folded-667x290.jpg](163-aria-chat-preview-folded-667x290.jpg)

![164-aria-chat-preview-empty-upright-390x844.jpg](164-aria-chat-preview-empty-upright-390x844.jpg)

![165-aria-chat-preview-empty-upright-375x667.jpg](165-aria-chat-preview-empty-upright-375x667.jpg)

![166-aria-chat-preview-upright-390x844.jpg](166-aria-chat-preview-upright-390x844.jpg)

![167-aria-chat-preview-upright-375x667.jpg](167-aria-chat-preview-upright-375x667.jpg)

![168-aria-chat-all-sheet-844x390.jpg](168-aria-chat-all-sheet-844x390.jpg)

![169-aria-chat-all-sheet-667x290.jpg](169-aria-chat-all-sheet-667x290.jpg)

![170-aria-chat-preview-more-844x390.jpg](170-aria-chat-preview-more-844x390.jpg)

![171-aria-tracker-667x290.jpg](171-aria-tracker-667x290.jpg)

![172-aria-quest-sheet-667x290.jpg](172-aria-quest-sheet-667x290.jpg)

![173-aria-tracker-844x390.jpg](173-aria-tracker-844x390.jpg)

![174-aria-quest-sheet-844x390.jpg](174-aria-quest-sheet-844x390.jpg)

![175-aria-quest-sheet-walk.jpg](175-aria-quest-sheet-walk.jpg)

![176-aria-sheet-character-667x290.jpg](176-aria-sheet-character-667x290.jpg)

![177-aria-sheet-character-844x390.jpg](177-aria-sheet-character-844x390.jpg)

![178-aria-sheet-character-932x430.jpg](178-aria-sheet-character-932x430.jpg)

![179-aria-sheet-character-1180x820.jpg](179-aria-sheet-character-1180x820.jpg)

![180-aria-sheet-bag-667x290.jpg](180-aria-sheet-bag-667x290.jpg)

![181-aria-sheet-bag-844x390.jpg](181-aria-sheet-bag-844x390.jpg)

![182-aria-sheet-bag-932x430.jpg](182-aria-sheet-bag-932x430.jpg)

![183-aria-sheet-bag-1180x820.jpg](183-aria-sheet-bag-1180x820.jpg)

![184-aria-sheet-skills-667x290.jpg](184-aria-sheet-skills-667x290.jpg)

![185-aria-sheet-skills-844x390.jpg](185-aria-sheet-skills-844x390.jpg)

![186-aria-sheet-journal-667x290.jpg](186-aria-sheet-journal-667x290.jpg)

![187-aria-sheet-journal-844x390.jpg](187-aria-sheet-journal-844x390.jpg)

![188-aria-sheet-journal-932x430.jpg](188-aria-sheet-journal-932x430.jpg)

![189-aria-sheet-journal-1180x820.jpg](189-aria-sheet-journal-1180x820.jpg)

![190-aria-sheet-menu-667x290.jpg](190-aria-sheet-menu-667x290.jpg)

![191-aria-sheet-menu-844x390.jpg](191-aria-sheet-menu-844x390.jpg)

![192-aria-sheet-settings-667x290.jpg](192-aria-sheet-settings-667x290.jpg)

![193-aria-sheet-settings-844x390.jpg](193-aria-sheet-settings-844x390.jpg)

![194-aria-sheet-settings-932x430.jpg](194-aria-sheet-settings-932x430.jpg)

![195-aria-sheet-settings-1180x820.jpg](195-aria-sheet-settings-1180x820.jpg)

![196-aria-sheet-social-667x290.jpg](196-aria-sheet-social-667x290.jpg)

![197-aria-sheet-social-844x390.jpg](197-aria-sheet-social-844x390.jpg)

![198-aria-sheet-house-667x290.jpg](198-aria-sheet-house-667x290.jpg)

![199-aria-sheet-house-844x390.jpg](199-aria-sheet-house-844x390.jpg)

![200-aria-sheet-pk-667x290.jpg](200-aria-sheet-pk-667x290.jpg)

![201-aria-sheet-pk-844x390.jpg](201-aria-sheet-pk-844x390.jpg)

![202-aria-sheet-shop-667x290.jpg](202-aria-sheet-shop-667x290.jpg)

![203-aria-sheet-shop-844x390.jpg](203-aria-sheet-shop-844x390.jpg)

![204-aria-sheet-market-667x290.jpg](204-aria-sheet-market-667x290.jpg)

![205-aria-sheet-market-844x390.jpg](205-aria-sheet-market-844x390.jpg)

![206-aria-sheet-tier-667x290.jpg](206-aria-sheet-tier-667x290.jpg)

![207-aria-sheet-tier-844x390.jpg](207-aria-sheet-tier-844x390.jpg)

![208-aria-sheet-rift-667x290.jpg](208-aria-sheet-rift-667x290.jpg)

![209-aria-sheet-rift-844x390.jpg](209-aria-sheet-rift-844x390.jpg)

![210-aria-sheet-ladder-667x290.jpg](210-aria-sheet-ladder-667x290.jpg)

![211-aria-sheet-ladder-844x390.jpg](211-aria-sheet-ladder-844x390.jpg)

![212-aria-sheet-craft-667x290.jpg](212-aria-sheet-craft-667x290.jpg)

![213-aria-sheet-craft-844x390.jpg](213-aria-sheet-craft-844x390.jpg)

![214-aria-sheet-mail-667x290.jpg](214-aria-sheet-mail-667x290.jpg)

![215-aria-sheet-mail-844x390.jpg](215-aria-sheet-mail-844x390.jpg)

![216-aria-sheet-dialogue-667x290.jpg](216-aria-sheet-dialogue-667x290.jpg)

![217-aria-sheet-dialogue-844x390.jpg](217-aria-sheet-dialogue-844x390.jpg)

![218-aria-sheet-board-667x290.jpg](218-aria-sheet-board-667x290.jpg)

![219-aria-sheet-board-844x390.jpg](219-aria-sheet-board-844x390.jpg)

![220-aria-sheet-confirm-667x290.jpg](220-aria-sheet-confirm-667x290.jpg)

![221-aria-sheet-confirm-844x390.jpg](221-aria-sheet-confirm-844x390.jpg)

![222-aria-map-844x300.jpg](222-aria-map-844x300.jpg)

![223-aria-map-844x390.jpg](223-aria-map-844x390.jpg)

![224-aria-map-932x430.jpg](224-aria-map-932x430.jpg)

![225-aria-map-1180x820.jpg](225-aria-map-1180x820.jpg)

![226-aria-map-pinched.jpg](226-aria-map-pinched.jpg)

![227-aria-map-pin.jpg](227-aria-map-pin.jpg)

![228-aria-banners-667x290.jpg](228-aria-banners-667x290.jpg)

![229-aria-banners-690x300.jpg](229-aria-banners-690x300.jpg)

![230-aria-banners-844x300.jpg](230-aria-banners-844x300.jpg)

![231-aria-banners-844x390.jpg](231-aria-banners-844x390.jpg)

![232-aria-banners-932x430.jpg](232-aria-banners-932x430.jpg)

![233-aria-respawn-667x290.jpg](233-aria-respawn-667x290.jpg)

![234-aria-respawn-844x390.jpg](234-aria-respawn-844x390.jpg)

![235-bo-desktop-1280x720.jpg](235-bo-desktop-1280x720.jpg)

![236-bo-desktop-character-1280x720.jpg](236-bo-desktop-character-1280x720.jpg)

![237-bo-desktop-journal-1280x720.jpg](237-bo-desktop-journal-1280x720.jpg)

![238-bo-settings-camera-desktop-1280x720.jpg](238-bo-settings-camera-desktop-1280x720.jpg)

![239-bo-camera-top-locked-1280x720.jpg](239-bo-camera-top-locked-1280x720.jpg)

![240-bo-key1.jpg](240-bo-key1.jpg)

![241-bo-tab.jpg](241-bo-tab.jpg)

![242-aria-player-sheet-844x390.jpg](242-aria-player-sheet-844x390.jpg)

![243-aria-player-sheet-667x290.jpg](243-aria-player-sheet-667x290.jpg)

![244-aria-target-with-clear.jpg](244-aria-target-with-clear.jpg)

![245-aria-target-dropped.jpg](245-aria-target-dropped.jpg)

![246-aria-party-one-844x390.jpg](246-aria-party-one-844x390.jpg)

![247-aria-party-one-667x290.jpg](247-aria-party-one-667x290.jpg)

![248-aria-party-one-932x430.jpg](248-aria-party-one-932x430.jpg)

![249-aria-party-three-844x390.jpg](249-aria-party-three-844x390.jpg)

![250-aria-party-three-667x290.jpg](250-aria-party-three-667x290.jpg)

![251-aria-party-three-932x430.jpg](251-aria-party-three-932x430.jpg)

![252-aria-party-three-full-844x390.jpg](252-aria-party-three-full-844x390.jpg)

![253-aria-party-three-full-667x290.jpg](253-aria-party-three-full-667x290.jpg)

![254-aria-party-three-full-932x430.jpg](254-aria-party-three-full-932x430.jpg)

![255-aria-party-three-folded-844x390.jpg](255-aria-party-three-folded-844x390.jpg)

![256-aria-party-self-sheet-844x390.jpg](256-aria-party-self-sheet-844x390.jpg)

![257-tali-pet-844x390.jpg](257-tali-pet-844x390.jpg)

![258-tali-pet-844x390-guard.jpg](258-tali-pet-844x390-guard.jpg)

![259-tali-pet-upright-390x844.jpg](259-tali-pet-upright-390x844.jpg)

![260-tali-pet-upright-375x667.jpg](260-tali-pet-upright-375x667.jpg)

![261-taro-pet-desktop-1280x720.jpg](261-taro-pet-desktop-1280x720.jpg)

![262-tali-pet-upright-390x844-party3.jpg](262-tali-pet-upright-390x844-party3.jpg)

![263-tali-pet-upright-375x667-party3.jpg](263-tali-pet-upright-375x667-party3.jpg)

![264-tali-pet-upright-375x667-party3-open.jpg](264-tali-pet-upright-375x667-party3-open.jpg)

![265-tali-pet-upright-390x844-party3-open.jpg](265-tali-pet-upright-390x844-party3-open.jpg)

![266-tali-pet-844x390-party3.jpg](266-tali-pet-844x390-party3.jpg)


Ports: web 53426, api 53423, game 53424.

