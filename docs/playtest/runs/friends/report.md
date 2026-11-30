# e2e flow `friends`: passed

A sends a friend request from the player menu, B (phone) gets it pushed and accepts, both see the other online, A whispers B from the list and removes B.

Run 2026-11-30T04:41:17.912Z, 17 s, by `pnpm e2e friends` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A on a desktop and B on a phone, both in Vietnamese in Hearthmere | ok | Ariaqudpz (1280x720) and Brynqudpz (844x390, touch) |
| 2 | A opens B's player menu: "Kết bạn" is there; A presses it | ok | 1 request waiting; the menu no longer offers it ([01](01-aria-player-menu-add-friend.jpg)) |
| 3 | B gets the request notice pushed and accepts it on the phone | ok | the notice came 560 ms after A pressed; accepted ([02](02-bryn-request-notice-phone.jpg)) |
| 4 | A hears of it and both lists show the other online | ok | A: Brynqudpz:on; B: Ariaqudpz:on ([03](03-aria-friends-panel-desktop.jpg)) |
| 5 | B opens Friends from the phone menu; it fits 844x390 and 667x375 | ok | 844x390: 3 buttons, ≥36 px, none clipped; 667x375: 3 buttons, ≥36 px, none clipped ([04](04-bryn-friends-panel-phone-844x390.jpg) [05](05-bryn-friends-panel-phone-667x375.jpg)) |
| 6 | B opens A's Details card on the phone: a sheet at 844x390 and 667x290 | ok | 844x390: 7 buttons, ≥44 px, none cut off; 667x290: 7 buttons, ≥44 px, none cut off ([06](06-bryn-person-card-phone-844x390.jpg) [07](07-bryn-person-card-phone-667x290.jpg)) |
| 7 | A whispers B from the list; B gets the line | ok | B has the whisper ([08](08-aria-whisper-from-list.jpg)) |
| 8 | A opens B's Details card from the friend row and presses Theo sau: A follows B | ok | walk going then following; the badge reads "Đang theo sau Brynqudpz Dừng" ([09](09-aria-person-card-desktop-1280x720.jpg) [10](10-aria-following-from-card.jpg)) |
| 9 | A opens the card again: it offers Dừng theo sau, which ends the follow | ok | stopped; the badge is gone and the card offers Theo sau again ([11](11-aria-person-card-following.jpg)) |
| 10 | A removes B from the card (asked twice); both lists are empty | ok | both lists empty; the card now offers Kết bạn ([12](12-aria-removed.jpg)) |
| 11 | B (phone) holds a finger on A: the player sheet offers "Kết bạn" again | ok | in the sheet, 44 px tall ([13](13-bryn-player-sheet-add-friend-phone.jpg)) |

## Screenshots

![01-aria-player-menu-add-friend.jpg](01-aria-player-menu-add-friend.jpg)

![02-bryn-request-notice-phone.jpg](02-bryn-request-notice-phone.jpg)

![03-aria-friends-panel-desktop.jpg](03-aria-friends-panel-desktop.jpg)

![04-bryn-friends-panel-phone-844x390.jpg](04-bryn-friends-panel-phone-844x390.jpg)

![05-bryn-friends-panel-phone-667x375.jpg](05-bryn-friends-panel-phone-667x375.jpg)

![06-bryn-person-card-phone-844x390.jpg](06-bryn-person-card-phone-844x390.jpg)

![07-bryn-person-card-phone-667x290.jpg](07-bryn-person-card-phone-667x290.jpg)

![08-aria-whisper-from-list.jpg](08-aria-whisper-from-list.jpg)

![09-aria-person-card-desktop-1280x720.jpg](09-aria-person-card-desktop-1280x720.jpg)

![10-aria-following-from-card.jpg](10-aria-following-from-card.jpg)

![11-aria-person-card-following.jpg](11-aria-person-card-following.jpg)

![12-aria-removed.jpg](12-aria-removed.jpg)

![13-bryn-player-sheet-add-friend-phone.jpg](13-bryn-player-sheet-add-friend-phone.jpg)


Ports: web 52338, api 52335, game 52336.

