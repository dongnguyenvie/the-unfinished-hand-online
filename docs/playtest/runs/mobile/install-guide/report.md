# e2e flow `mobile`: FAILED

> **Where this run lives.** This is the `pnpm e2e mobile` run for the install guide and the site's "Play on your phone"
> section (production build). Steps 1 to 15 pass, including every install-guide and site step (3 to 6 and 9). Step 16,
> the skill-slot tap, fails the same way on `origin/main` (3bc984d): a reduced copy of the flow, without the new steps,
> run against main's `apps/web`, timed out on "skill 2 cast" too. So the failure was there before this change and
> the steps after 16 did not run. The run is kept in this folder so that `../` keeps the last full run's pictures.

Touch mode: the phone HUD, sheets and banners, the stick, Attack, skills, taps on people and objects; key 1 and Tab on a PC.

Run 2026-11-30T01:10:01.216Z, 271 s, by `pnpm e2e mobile` ([docs/debug-kit.md](../../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A phone turns touch mode on by itself; held upright it asks to be turned | ok | body.touch with no ?touch, rotate hint in portrait ([01](01-phone-title-landscape.jpg) [02](02-phone-portrait-rotate.jpg)) |
| 2 | The game installs: its manifest, no installability error, cross-origin isolated | ok | manifest The Unfinished Hand (Unfinished Hand), start /play/, display fullscreen (fullscreen → standalone), landscape, icons 192x192, 512x512, 512x512 maskable, any; installability errors: none (Chrome lists in-incognito: the test browser is incognito); crossOriginIsolated true, SharedArrayBuffer function |
| 3 | The install guide (iPhone): opens once by itself, readable at 390x844 and 844x390, over the rotate hint | ok | iOS guide first (navigator.standalone), 4 steps with 4 pictures, 19 px print, inside and on top at 390x844 (over the rotate hint) and 844x390; the Android tab; none after Đã hiểu and a reload (mmo.install_hint = 1) ([03](03-ios-install-guide-ios-390x844.jpg) [04](04-ios-install-guide-ios-390x844-end.jpg) [05](05-ios-install-guide-ios-844x390.jpg) [06](06-ios-install-guide-android-tab-844x390.jpg)) |
| 4 | The install guide (Android): Chrome’s Install button where it offers one, the ⋮ steps otherwise | ok | Android guide first off iOS, the ⋮ steps; a beforeinstallprompt adds Cài đặt, which calls prompt() once and closes the guide ([07](07-android-install-guide-android-390x844.jpg) [08](08-android-install-guide-android-button-390x844.jpg)) |
| 5 | The install guide: “Mở bằng Safari” first inside Zalo; never in the app opened from the Home Screen | ok | the in-app note with its picture for a Zalo user agent; no guide with navigator.standalone true ([09](09-zalo-install-guide-zalo-390x844.jpg)) |
| 6 | The site’s “Play on your phone” section, linked from the hero, at 390 and 1280 px in Vietnamese and English | ok | /vi/ at 390 px: 2 guides, 8 pictures, no sideways scroll; /vi/ at 1280 px: 2 guides, 8 pictures, no sideways scroll; / at 390 px: 2 guides, 8 pictures, no sideways scroll; / at 1280 px: 2 guides, 8 pictures, no sideways scroll ([10](10-site-vi-site-phone-vi-390.jpg) [11](11-site-vi-site-phone-vi-390-more.jpg) [12](12-site-vi-site-phone-vi-1280.jpg) [13](13-site-vi-site-phone-vi-1280-more.jpg) [14](14-site-en-site-phone-en-390.jpg) [15](15-site-en-site-phone-en-390-more.jpg) [16](16-site-en-site-phone-en-1280.jpg) [17](17-site-en-site-phone-en-1280-more.jpg)) |
| 7 | The touch HUD in Vietnamese at 667x290, 690x300, 844x300, 844x390, 932x430, 1180x820, 874x286 and 667x375 | ok | 667x290 no overlap, HUD 12.8 %; 690x300 no overlap, HUD 12 %; 844x300 no overlap, HUD 9.8 %; 844x390 no overlap, HUD 7.5 %; 932x430 no overlap, HUD 6.2 %; 1180x820 no overlap, HUD 2.6 %; 874x286 no overlap, HUD 9.9 %; 667x375 no overlap, HUD 9.9 % ([18](18-aria-hud-667x290.jpg) [19](19-aria-hud-690x300.jpg) [20](20-aria-hud-844x300.jpg) [21](21-aria-hud-844x390.jpg) [22](22-aria-hud-932x430.jpg) [23](23-aria-hud-1180x820.jpg) [24](24-aria-hud-874x286.jpg) [25](25-aria-hud-667x375.jpg)) |
| 8 | Touch settings: a compact HUD (on by default) and a hidden player frame, kept on this device only | ok | compact: 667x290 12.8 %, 844x390 7.5 %; compact, no frame: 667x290 9.4 %, 844x390 5.5 %; full: 667x290 31 %, 844x390 21.5 %; full, no frame: 667x290 21.2 %, 844x390 15.5 %; stored as mmo.touch.v1 = {"compactHud":true,"hideFrame":false,"camera":{"preset":"top","lockYaw":true,"zoom":{"default":0,"top":0,"free":0},"tilt":0}} ([26](26-aria-settings-touch-667x290.jpg) [27](27-aria-hud-compact-667x290.jpg) [28](28-aria-hud-compact-844x390.jpg) [29](29-aria-hud-compact-no-frame-667x290.jpg) [30](30-aria-hud-compact-no-frame-844x390.jpg) [31](31-aria-hud-full-667x290.jpg) [32](32-aria-hud-full-844x390.jpg) [33](33-aria-hud-full-no-frame-667x290.jpg) [34](34-aria-hud-full-no-frame-844x390.jpg)) |
| 9 | The install guide opens again from the touch settings and from the menu | ok | Settings → Thêm vào Màn hình chính → Xem hướng dẫn, and Menu → Thêm vào Màn hình chính, each open the guide ([35](35-aria-settings-install-row-844x390.jpg) [36](36-aria-install-guide-from-settings-844x390.jpg) [37](37-aria-install-guide-from-menu-844x390.jpg)) |
| 10 | Camera view: Mặc định, Trên cao and Tự do, with and without Khóa xoay, at 667x290 and 844x390; kept after a reload | ok | fresh phone: pitch 1.15, 20.0 m, yaw 0.000; default-locked: pitch 0.80, 15.5 m, drag turned 0.00 rad; default-turned: pitch 0.80, 15.5 m, drag turned 0.96 rad; top-locked: pitch 1.15, 20.0 m, drag turned 0.00 rad; top-turned: pitch 1.15, 20.0 m, drag turned 0.96 rad; free-locked: pitch 0.80, 15.5 m, drag turned 0.00 rad; free-turned: pitch 0.80, 15.5 m, drag turned 0.96 rad; Tự do tilted to 0.54 and pinched to 7.0 m, the same after a reload (0.54, 7.0 m); stored as mmo.touch.v1 = {"compactHud":true,"hideFrame":false,"camera":{"preset":"free","lockYaw":true,"zoom":{"default":0,"top":0,"free":7},"tilt":0.538}}; no mmo.camera.v1 ([38](38-aria-camera-default-locked-667x290.jpg) [39](39-aria-camera-default-locked-844x390.jpg) [40](40-aria-camera-default-turned-667x290.jpg) [41](41-aria-camera-default-turned-844x390.jpg) [42](42-aria-camera-top-locked-667x290.jpg) [43](43-aria-camera-top-locked-844x390.jpg) [44](44-aria-camera-top-turned-667x290.jpg) [45](45-aria-camera-top-turned-844x390.jpg) [46](46-aria-camera-free-locked-667x290.jpg) [47](47-aria-camera-free-locked-844x390.jpg) [48](48-aria-camera-free-turned-667x290.jpg) [49](49-aria-camera-free-turned-844x390.jpg) [50](50-aria-camera-free-kept-after-reload-844x390.jpg) [51](51-aria-settings-camera-667x290.jpg)) |
| 11 | At 844x300 the menu holds Social, House, PK mode and Ladders; their bar is gone | ok | no social bar on the HUD; menu rows shown; Social opened from the menu ([52](52-aria-menu-844x300.jpg) [53](53-aria-social-from-menu.jpg)) |
| 12 | The stick walks the hero | ok | walked 10.3 units ([54](54-aria-stick.jpg)) |
| 13 | Tap Bram from afar: the hero walks up and the talk opens | ok | tapped from 10.0, talk opened, closed with the big button ([55](55-aria-bram-talk.jpg)) |
| 14 | Tap the notice board from afar: the hero walks up and reads it (m1_05 take) | ok | tapped from 7.1 (spot 3), stage 'do' at 2.5 from the board ([56](56-aria-board-before.jpg) [57](57-aria-board-read.jpg)) |
| 15 | Attack with no target picks the nearest monster and fights it | ok | picked sproutling (slot 131, 4.0 away), hp 1 → 0.929 ([58](58-aria-attack.jpg)) |
| 16 | A tap on a skill slot casts it at the target | **FAIL** | timed out after 8000 ms waiting for skill 2 cast ([69](69-aria-failure.jpg)) |

## Screenshots

![01-phone-title-landscape.jpg](01-phone-title-landscape.jpg)

![02-phone-portrait-rotate.jpg](02-phone-portrait-rotate.jpg)

![03-ios-install-guide-ios-390x844.jpg](03-ios-install-guide-ios-390x844.jpg)

![04-ios-install-guide-ios-390x844-end.jpg](04-ios-install-guide-ios-390x844-end.jpg)

![05-ios-install-guide-ios-844x390.jpg](05-ios-install-guide-ios-844x390.jpg)

![06-ios-install-guide-android-tab-844x390.jpg](06-ios-install-guide-android-tab-844x390.jpg)

![07-android-install-guide-android-390x844.jpg](07-android-install-guide-android-390x844.jpg)

![08-android-install-guide-android-button-390x844.jpg](08-android-install-guide-android-button-390x844.jpg)

![09-zalo-install-guide-zalo-390x844.jpg](09-zalo-install-guide-zalo-390x844.jpg)

![10-site-vi-site-phone-vi-390.jpg](10-site-vi-site-phone-vi-390.jpg)

![11-site-vi-site-phone-vi-390-more.jpg](11-site-vi-site-phone-vi-390-more.jpg)

![12-site-vi-site-phone-vi-1280.jpg](12-site-vi-site-phone-vi-1280.jpg)

![13-site-vi-site-phone-vi-1280-more.jpg](13-site-vi-site-phone-vi-1280-more.jpg)

![14-site-en-site-phone-en-390.jpg](14-site-en-site-phone-en-390.jpg)

![15-site-en-site-phone-en-390-more.jpg](15-site-en-site-phone-en-390-more.jpg)

![16-site-en-site-phone-en-1280.jpg](16-site-en-site-phone-en-1280.jpg)

![17-site-en-site-phone-en-1280-more.jpg](17-site-en-site-phone-en-1280-more.jpg)

![18-aria-hud-667x290.jpg](18-aria-hud-667x290.jpg)

![19-aria-hud-690x300.jpg](19-aria-hud-690x300.jpg)

![20-aria-hud-844x300.jpg](20-aria-hud-844x300.jpg)

![21-aria-hud-844x390.jpg](21-aria-hud-844x390.jpg)

![22-aria-hud-932x430.jpg](22-aria-hud-932x430.jpg)

![23-aria-hud-1180x820.jpg](23-aria-hud-1180x820.jpg)

![24-aria-hud-874x286.jpg](24-aria-hud-874x286.jpg)

![25-aria-hud-667x375.jpg](25-aria-hud-667x375.jpg)

![26-aria-settings-touch-667x290.jpg](26-aria-settings-touch-667x290.jpg)

![27-aria-hud-compact-667x290.jpg](27-aria-hud-compact-667x290.jpg)

![28-aria-hud-compact-844x390.jpg](28-aria-hud-compact-844x390.jpg)

![29-aria-hud-compact-no-frame-667x290.jpg](29-aria-hud-compact-no-frame-667x290.jpg)

![30-aria-hud-compact-no-frame-844x390.jpg](30-aria-hud-compact-no-frame-844x390.jpg)

![31-aria-hud-full-667x290.jpg](31-aria-hud-full-667x290.jpg)

![32-aria-hud-full-844x390.jpg](32-aria-hud-full-844x390.jpg)

![33-aria-hud-full-no-frame-667x290.jpg](33-aria-hud-full-no-frame-667x290.jpg)

![34-aria-hud-full-no-frame-844x390.jpg](34-aria-hud-full-no-frame-844x390.jpg)

![35-aria-settings-install-row-844x390.jpg](35-aria-settings-install-row-844x390.jpg)

![36-aria-install-guide-from-settings-844x390.jpg](36-aria-install-guide-from-settings-844x390.jpg)

![37-aria-install-guide-from-menu-844x390.jpg](37-aria-install-guide-from-menu-844x390.jpg)

![38-aria-camera-default-locked-667x290.jpg](38-aria-camera-default-locked-667x290.jpg)

![39-aria-camera-default-locked-844x390.jpg](39-aria-camera-default-locked-844x390.jpg)

![40-aria-camera-default-turned-667x290.jpg](40-aria-camera-default-turned-667x290.jpg)

![41-aria-camera-default-turned-844x390.jpg](41-aria-camera-default-turned-844x390.jpg)

![42-aria-camera-top-locked-667x290.jpg](42-aria-camera-top-locked-667x290.jpg)

![43-aria-camera-top-locked-844x390.jpg](43-aria-camera-top-locked-844x390.jpg)

![44-aria-camera-top-turned-667x290.jpg](44-aria-camera-top-turned-667x290.jpg)

![45-aria-camera-top-turned-844x390.jpg](45-aria-camera-top-turned-844x390.jpg)

![46-aria-camera-free-locked-667x290.jpg](46-aria-camera-free-locked-667x290.jpg)

![47-aria-camera-free-locked-844x390.jpg](47-aria-camera-free-locked-844x390.jpg)

![48-aria-camera-free-turned-667x290.jpg](48-aria-camera-free-turned-667x290.jpg)

![49-aria-camera-free-turned-844x390.jpg](49-aria-camera-free-turned-844x390.jpg)

![50-aria-camera-free-kept-after-reload-844x390.jpg](50-aria-camera-free-kept-after-reload-844x390.jpg)

![51-aria-settings-camera-667x290.jpg](51-aria-settings-camera-667x290.jpg)

![52-aria-menu-844x300.jpg](52-aria-menu-844x300.jpg)

![53-aria-social-from-menu.jpg](53-aria-social-from-menu.jpg)

![54-aria-stick.jpg](54-aria-stick.jpg)

![55-aria-bram-talk.jpg](55-aria-bram-talk.jpg)

![56-aria-board-before.jpg](56-aria-board-before.jpg)

![57-aria-board-read.jpg](57-aria-board-read.jpg)

![58-aria-attack.jpg](58-aria-attack.jpg)

![69-aria-failure.jpg](69-aria-failure.jpg)

## Log tail: api

```
[2m2026-11-30T01:14:15.109330Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug op sent, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mop[0m[32m: {"op":"teleport","x":8,"z":-3}[0m
    [2;3mat[0m crates/app/src/debug.rs:306

  [2m2026-11-30T01:14:15.109430Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug call, [1;32mmethod[0m[32m: POST, [1;32mpath[0m[32m: /debug/characters/01a22a01-5117-7546-a1ce-d5c12e15e76b/op/teleport, [1;32mstatus[0m[32m: 200[0m
    [2;3mat[0m crates/app/src/debug.rs:171

  [2m2026-11-30T01:14:15.519907Z[0m [32m INFO[0m [1;32mrb_kernel_http::middleware[0m[32m: [32mrequest, [1;32mmethod[0m[32m: GET, [1;32mpath[0m[32m: /v1/mmo/characters/{id}/social, [1;32mstatus[0m[32m: 200, [1;32mduration_ms[0m[32m: 11.359, [1;32mrequest_id[0m[32m: 01a22a04-5054-71a6-9188-1e391ecde52e, [1;32mip[0m[32m: 127.0.0.1[0m
    [2;3mat[0m crates/kernel/http/src/middleware.rs:61

  [2m2026-11-30T01:14:15.814922Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug op sent, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mop[0m[32m: {"op":"teleport","x":10,"z":-2}[0m
    [2;3mat[0m crates/app/src/debug.rs:306

  [2m2026-11-30T01:14:15.815021Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug call, [1;32mmethod[0m[32m: POST, [1;32mpath[0m[32m: /debug/characters/01a22a01-5117-7546-a1ce-d5c12e15e76b/op/teleport, [1;32mstatus[0m[32m: 200[0m
    [2;3mat[0m crates/app/src/debug.rs:171

  [2m2026-11-30T01:14:16.518467Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug op sent, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mop[0m[32m: {"op":"teleport","x":11,"z":-1}[0m
    [2;3mat[0m crates/app/src/debug.rs:306

  [2m2026-11-30T01:14:16.518555Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug call, [1;32mmethod[0m[32m: POST, [1;32mpath[0m[32m: /debug/characters/01a22a01-5117-7546-a1ce-d5c12e15e76b/op/teleport, [1;32mstatus[0m[32m: 200[0m
    [2;3mat[0m crates/app/src/debug.rs:171

  [2m2026-11-30T01:14:18.935844Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug op sent, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mop[0m[32m: {"op":"teleport","x":120,"z":60}[0m
    [2;3mat[0m crates/app/src/debug.rs:306

  [2m2026-11-30T01:14:18.936178Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug call, [1;32mmethod[0m[32m: POST, [1;32mpath[0m[32m: /debug/characters/01a22a01-5117-7546-a1ce-d5c12e15e76b/op/teleport, [1;32mstatus[0m[32m: 200[0m
    [2;3mat[0m crates/app/src/debug.rs:171

  [2m2026-11-30T01:14:20.441275Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug op sent, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mop[0m[32m: {"on":true,"op":"god"}[0m
    [2;3mat[0m crates/app/src/debug.rs:306

  [2m2026-11-30T01:14:20.441410Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug call, [1;32mmethod[0m[32m: POST, [1;32mpath[0m[32m: /debug/characters/01a22a01-5117-7546-a1ce-d5c12e15e76b/op/god, [1;32mstatus[0m[32m: 200[0m
    [2;3mat[0m crates/app/src/debug.rs:171

  [2m2026-11-30T01:14:20.448917Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug op sent, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mop[0m[32m: {"level":20,"monster":"sproutling","op":"spawn"}[0m
    [2;3mat[0m crates/app/src/debug.rs:306

  [2m2026-11-30T01:14:20.448993Z[0m [32m INFO[0m [1;32mdebug_kit[0m[32m: [32mdebug call, [1;32mmethod[0m[32m: POST, [1;32mpath[0m[32m: /debug/characters/01a22a01-5117-7546-a1ce-d5c12e15e76b/op/spawn, [1;32mstatus[0m[32m: 200[0m
    [2;3mat[0m crates/app/src/debug.rs:171
```

## Log tail: game

```
[2m2026-11-30T01:14:10.149755Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mdto[0m[32m: Teleport { x: -1, z: 4 }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T01:14:10.865875Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mdto[0m[32m: Teleport { x: -1, z: 2 }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T01:14:11.578019Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mdto[0m[32m: Teleport { x: 0, z: 0 }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T01:14:12.282959Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mdto[0m[32m: Teleport { x: 1, z: -1 }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T01:14:12.989149Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mdto[0m[32m: Teleport { x: 2, z: -2 }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T01:14:13.696572Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mdto[0m[32m: Teleport { x: 4, z: -3 }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T01:14:14.402650Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mdto[0m[32m: Teleport { x: 6, z: -3 }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T01:14:15.109551Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mdto[0m[32m: Teleport { x: 8, z: -3 }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T01:14:15.815088Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mdto[0m[32m: Teleport { x: 10, z: -2 }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T01:14:16.518617Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mdto[0m[32m: Teleport { x: 11, z: -1 }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T01:14:18.935858Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mdto[0m[32m: Teleport { x: 120, z: 60 }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T01:14:20.441545Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mdto[0m[32m: God { on: true }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468

  [2m2026-11-30T01:14:20.449077Z[0m [32m INFO[0m [1;32mrb_game_host::social[0m[32m: [32mdebug op delivered, [1;32mcharacter[0m[32m: 01a22a01-5117-7546-a1ce-d5c12e15e76b, [1;32mdto[0m[32m: Spawn { monster: "sproutling", rank: None, level: Some(20), count: None, x: None, z: None }[0m
    [2;3mat[0m crates/game/host/src/social.rs:468
```


Ports: web 54821, api 54818, game 54819.

