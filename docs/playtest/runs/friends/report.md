# e2e flow `friends`: passed

A sends a friend request from the player menu, B (phone) gets it pushed and accepts, both see the other online, A whispers B from the list and removes B.

Run 2026-11-30T03:33:22.838Z, 13 s, by `pnpm e2e friends` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A on a desktop and B on a phone, both in Vietnamese in Hearthmere | ok | Ariarfkcg (1280x720) and Brynrfkcg (844x390, touch) |
| 2 | A opens B's player menu: "Kết bạn" is there; A presses it | ok | 1 request waiting; the menu no longer offers it ([01](01-aria-player-menu-add-friend.jpg)) |
| 3 | B gets the request notice pushed and accepts it on the phone | ok | the notice came 556 ms after A pressed; accepted ([02](02-bryn-request-notice-phone.jpg)) |
| 4 | A hears of it and both lists show the other online | ok | A: Brynrfkcg:on; B: Ariarfkcg:on ([03](03-aria-friends-panel-desktop.jpg)) |
| 5 | B opens Friends from the phone menu; it fits 844x390 and 667x375 | ok | 844x390: 3 buttons, ≥36 px, none clipped; 667x375: 3 buttons, ≥36 px, none clipped ([04](04-bryn-friends-panel-phone-844x390.jpg) [05](05-bryn-friends-panel-phone-667x375.jpg)) |
| 6 | A whispers B from the list; B gets the line | ok | B has the whisper ([06](06-aria-whisper-from-list.jpg)) |
| 7 | A removes B (asked twice); both lists are empty | ok | both lists empty ([07](07-aria-removed.jpg)) |
| 8 | B (phone) holds a finger on A: the player sheet offers "Kết bạn" again | ok | in the sheet, 44 px tall ([08](08-bryn-player-sheet-add-friend-phone.jpg)) |

## Screenshots

![01-aria-player-menu-add-friend.jpg](01-aria-player-menu-add-friend.jpg)

![02-bryn-request-notice-phone.jpg](02-bryn-request-notice-phone.jpg)

![03-aria-friends-panel-desktop.jpg](03-aria-friends-panel-desktop.jpg)

![04-bryn-friends-panel-phone-844x390.jpg](04-bryn-friends-panel-phone-844x390.jpg)

![05-bryn-friends-panel-phone-667x375.jpg](05-bryn-friends-panel-phone-667x375.jpg)

![06-aria-whisper-from-list.jpg](06-aria-whisper-from-list.jpg)

![07-aria-removed.jpg](07-aria-removed.jpg)

![08-bryn-player-sheet-add-friend-phone.jpg](08-bryn-player-sheet-add-friend-phone.jpg)


Ports: web 61461, api 61458, game 61459.

