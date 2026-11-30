# e2e flow `loader`: passed

The first-load screen: slow 4G cold, every size and language, rotated mode, a return visit, failures.

Run 2026-11-30T09:09:42.793Z, 80 s, by `pnpm e2e loader` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Slow 4G, cold cache (vi, 1280x720): on the first paint, the % rising to 100, then sign-in | ok | first byte 571 ms, first paint (with the screen) 655 ms, 100 % at 6276 ms, gone at 6603 ms; 71 steps of the %, the biggest 7; Đang tải trò chơi… → Đang tải thế giới… → Đang chuẩn bị nét vẽ… → Xong rồi!; 16 frames → bar-slow4g-vi.gif ![the bar over slow 4G](bar-slow4g-vi.gif) ([01](01-slow4g-vi-signin.jpg)) |
| 2 | vi 1280x720: the screen, then sign-in | ok | "Đang tải trò chơi…" 34% while the boot chunk was held; 100 % at 2874 ms ([02](02-vi-1280x720-loading.jpg) [03](03-vi-1280x720-after.jpg)) |
| 3 | vi 1920x1080: the screen, then sign-in | ok | "Đang tải trò chơi…" 34% while the boot chunk was held; 100 % at 2887 ms ([04](04-vi-1920x1080-loading.jpg) [05](05-vi-1920x1080-after.jpg)) |
| 4 | vi 844x390 (touch): the screen, then sign-in | ok | "Đang tải trò chơi…" 34% while the boot chunk was held; 100 % at 2875 ms ([06](06-vi-844x390-loading.jpg) [07](07-vi-844x390-after.jpg)) |
| 5 | vi 390x844 (touch): the screen, then the rotate hint | ok | "Đang tải trò chơi…" 34% while the boot chunk was held; 100 % at 2874 ms ([08](08-vi-390x844-loading.jpg) [09](09-vi-390x844-after.jpg)) |
| 6 | en 1280x720: the screen, then sign-in | ok | "Loading the game…" 35% while the boot chunk was held; 100 % at 2873 ms ([10](10-en-1280x720-loading.jpg) [11](11-en-1280x720-after.jpg)) |
| 7 | en 1920x1080: the screen, then sign-in | ok | "Loading the game…" 35% while the boot chunk was held; 100 % at 2877 ms ([12](12-en-1920x1080-loading.jpg) [13](13-en-1920x1080-after.jpg)) |
| 8 | en 844x390 (touch): the screen, then sign-in | ok | "Loading the game…" 35% while the boot chunk was held; 100 % at 2863 ms ([14](14-en-844x390-loading.jpg) [15](15-en-844x390-after.jpg)) |
| 9 | en 390x844 (touch): the screen, then the rotate hint | ok | "Loading the game…" 35% while the boot chunk was held; 100 % at 2859 ms ([16](16-en-390x844-loading.jpg) [17](17-en-390x844-after.jpg)) |
| 10 | Rotated mode (390x844, vi): the host screen turned, then the frame’s, one at a time | ok | the host’s screen turned like the frame, then the frame’s; never two at once ([18](18-rotated-vi-loading.jpg) [19](19-rotated-vi-signin.jpg)) |
| 11 | Return visit (en, 1280x720): the screen skipped or a flash under 300 ms | ok | three reloads: the screen left 167, 161, 161 ms after it came (the card visible 0, 0, 0 ms) |
| 12 | A boot file that does not load (vi): the reason and Tải lại, which loads the game | ok | "Không tải được trò chơi Mạng bị ngắt hoặc quá chậm. Kiểm tra kết nối rồi tải lại. Failed to fetch dynamically imported module: http://localhost:62436/assets/mmo-boot-C0uV5se2.js Tải lại"; Tải lại brought the sign-in card ([20](20-fail-network-vi.jpg)) |
| 13 | No WebGL2 (en): the reason | ok | "The game could not load This browser has no WebGL2, which the game draws with. Update the browser or turn on hardware acceleration. This game needs WebGL2, which this browser does not provide. Reload" ([21](21-fail-webgl-en.jpg)) |
| 14 | A stall (vi): nothing arrives for 20 s, the card says so with Tải lại | ok | the stall card 21.5 s into the page; the bar held at 55 % ([22](22-stall-vi.jpg)) |
| 15 | Reduced motion (en): the calm screen (no pencil motion, no fade) | ok | boot-calm on, 46 steps to 100 %, gone 174 ms after 100 %, then sign-in |
| 16 | windows-chrome user agent (en, 1920x1080, slow 4G): the screen, to 100 %, then sign-in | ok | 68 steps of the % to 100 at 6038 ms ([23](23-windows-chrome-1920x1080-loading.jpg)) |
| 17 | windows-edge user agent (en, 1920x1080, slow 4G): the screen, to 100 %, then sign-in | ok | 71 steps of the % to 100 at 6005 ms ([24](24-windows-edge-1920x1080-loading.jpg)) |

## Screenshots

![01-slow4g-vi-signin.jpg](01-slow4g-vi-signin.jpg)

![02-vi-1280x720-loading.jpg](02-vi-1280x720-loading.jpg)

![03-vi-1280x720-after.jpg](03-vi-1280x720-after.jpg)

![04-vi-1920x1080-loading.jpg](04-vi-1920x1080-loading.jpg)

![05-vi-1920x1080-after.jpg](05-vi-1920x1080-after.jpg)

![06-vi-844x390-loading.jpg](06-vi-844x390-loading.jpg)

![07-vi-844x390-after.jpg](07-vi-844x390-after.jpg)

![08-vi-390x844-loading.jpg](08-vi-390x844-loading.jpg)

![09-vi-390x844-after.jpg](09-vi-390x844-after.jpg)

![10-en-1280x720-loading.jpg](10-en-1280x720-loading.jpg)

![11-en-1280x720-after.jpg](11-en-1280x720-after.jpg)

![12-en-1920x1080-loading.jpg](12-en-1920x1080-loading.jpg)

![13-en-1920x1080-after.jpg](13-en-1920x1080-after.jpg)

![14-en-844x390-loading.jpg](14-en-844x390-loading.jpg)

![15-en-844x390-after.jpg](15-en-844x390-after.jpg)

![16-en-390x844-loading.jpg](16-en-390x844-loading.jpg)

![17-en-390x844-after.jpg](17-en-390x844-after.jpg)

![18-rotated-vi-loading.jpg](18-rotated-vi-loading.jpg)

![19-rotated-vi-signin.jpg](19-rotated-vi-signin.jpg)

![20-fail-network-vi.jpg](20-fail-network-vi.jpg)

![21-fail-webgl-en.jpg](21-fail-webgl-en.jpg)

![22-stall-vi.jpg](22-stall-vi.jpg)

![23-windows-chrome-1920x1080-loading.jpg](23-windows-chrome-1920x1080-loading.jpg)

![24-windows-edge-1920x1080-loading.jpg](24-windows-edge-1920x1080-loading.jpg)


Ports: web 62436, api 62433, game 62434.

