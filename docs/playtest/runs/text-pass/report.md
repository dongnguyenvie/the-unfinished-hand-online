# e2e flow `text-pass`: passed

Renamed HUD button and Party & Guild panel on desktop 1280x720 and phones 844x390 / 667x375 (vi + en).

Run 2026-11-30T03:58:47.936Z, 30 s, by `pnpm e2e text-pass` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Desktop 1280x720 (vi): HUD button and Party & Guild panel | ok | button="Tổ đội & Bang" (100px) beside "Bạn bè" (62px), sameRow=true, panel="Tổ đội & Bang" ([01](01-videsk-desktop-1280x720-hud-vi.jpg) [02](02-videsk-desktop-1280x720-panel-vi.jpg)) |
| 2 | Desktop 1280x720 (en): HUD button and Party & Guild panel | ok | button="Party & Guild" (98px) beside "Friends" (65px), sameRow=true, panel="Party & Guild" ([03](03-endesk-desktop-1280x720-panel-en.jpg)) |
| 3 | Phone 844x390 (vi): menu button and Party & Guild panel | ok | button="Tổ đội & Bang", height=44px, menuFits=true ([04](04-viphone-phone-844x390-menu-vi.jpg) [05](05-viphone-phone-844x390-panel-vi.jpg)) |
| 4 | Phone 667x375 (vi): menu button and Party & Guild panel | ok | button="Tổ đội & Bang", height=44px, menuFits=true ([06](06-viphone-phone-667x375-menu-vi.jpg) [07](07-viphone-phone-667x375-panel-vi.jpg)) |
| 5 | Phone 844x390 (en): menu button and Party & Guild panel | ok | Party & Guild fits on one line ([08](08-enphone-phone-844x390-menu-en.jpg) [09](09-enphone-phone-844x390-panel-en.jpg)) |

## Screenshots

![01-videsk-desktop-1280x720-hud-vi.jpg](01-videsk-desktop-1280x720-hud-vi.jpg)

![02-videsk-desktop-1280x720-panel-vi.jpg](02-videsk-desktop-1280x720-panel-vi.jpg)

![03-endesk-desktop-1280x720-panel-en.jpg](03-endesk-desktop-1280x720-panel-en.jpg)

![04-viphone-phone-844x390-menu-vi.jpg](04-viphone-phone-844x390-menu-vi.jpg)

![05-viphone-phone-844x390-panel-vi.jpg](05-viphone-phone-844x390-panel-vi.jpg)

![06-viphone-phone-667x375-menu-vi.jpg](06-viphone-phone-667x375-menu-vi.jpg)

![07-viphone-phone-667x375-panel-vi.jpg](07-viphone-phone-667x375-panel-vi.jpg)

![08-enphone-phone-844x390-menu-en.jpg](08-enphone-phone-844x390-menu-en.jpg)

![09-enphone-phone-844x390-panel-en.jpg](09-enphone-phone-844x390-panel-en.jpg)


Ports: web 49777, api 49774, game 49775.

