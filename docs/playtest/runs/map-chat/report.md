# e2e flow `map-chat`: passed

The pencil map (en, vi), typing and say bubbles between two players, a shared location, the scrolling chat log, the key list and fullscreen.

Run 2026-12-01T08:43:39.889Z, 24 s, by `pnpm e2e map-chat` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Two heroes in hearthmere, one in English and one in Vietnamese, seeing each other | ok | Ariakbhbt and Brynkbhbt see each other |
| 2 | M opens the map in English: chart, places, hunting areas, quests and legend | ok | 52 rows (7 hunting areas); Esc closed it ([01](01-aria-map-en.jpg) [02](02-aria-map-en-legend.jpg) [03](03-aria-map-en-row.jpg)) |
| 3 | M opens the map in Vietnamese | ok | M toggled it closed; text starts "Bản đồ · Hearthmere 📍 Chia sẻ vị trí ✕ " ([04](04-bryn-map-vi.jpg)) |
| 4 | A types in say; B sees the typing bubble over A | ok | B shows the animated dots ([05](05-bryn-typing.jpg)) |
| 5 | A says a line; B sees the say bubble and the typing bubble goes | ok | say bubble shown; 0 typing bubble(s) left ([06](06-bryn-say.jpg)) |
| 6 | A shares a location in World from the map, with words | ok | A's own line shows the chip "📍 Hearthmere (4, 7)" ([07](07-aria-share-sent.jpg)) |
| 7 | B sees the chip in Vietnamese; one click opens the map on the walk pin | ok | title "Xem trên bản đồ"; the map opened with the walk pin at (4, 7) and its choice, no menu ([08](08-bryn-share-map.jpg)) |
| 8 | A's desktop log keeps the history and scrolls with the wheel; the camera does not zoom over it | ok | 27 lines in a 268 px box; the wheel scrolled it 408 px with the camera at 15.5 unchanged; it stayed put scrolled up and followed at the end ([09](09-aria-chat-scrolled.jpg) [10](10-aria-chat-following.jpg)) |
| 9 | Esc menu lists the keys | ok | Click Walk, attack, talk, open Right-drag Turn the camera W A S D Walk (or click the ground) 1 2 3 4 Skills R F Tonics Tab Next creature on screen (Shift: back) ([11](11-aria-keys.jpg)) |
| 10 | The HUD fullscreen button enters fullscreen; the view resizes | ok | fullscreen on (aria-pressed=true); F10 left it: true ([12](12-aria-fullscreen.jpg)) |
| 11 | Settings has the fullscreen switch; On enters fullscreen and is remembered | ok | fullscreen on; the setting saved as on: true ([13](13-aria-settings-fullscreen.jpg)) |

## Screenshots

![01-aria-map-en.jpg](01-aria-map-en.jpg)

![02-aria-map-en-legend.jpg](02-aria-map-en-legend.jpg)

![03-aria-map-en-row.jpg](03-aria-map-en-row.jpg)

![04-bryn-map-vi.jpg](04-bryn-map-vi.jpg)

![05-bryn-typing.jpg](05-bryn-typing.jpg)

![06-bryn-say.jpg](06-bryn-say.jpg)

![07-aria-share-sent.jpg](07-aria-share-sent.jpg)

![08-bryn-share-map.jpg](08-bryn-share-map.jpg)

![09-aria-chat-scrolled.jpg](09-aria-chat-scrolled.jpg)

![10-aria-chat-following.jpg](10-aria-chat-following.jpg)

![11-aria-keys.jpg](11-aria-keys.jpg)

![12-aria-fullscreen.jpg](12-aria-fullscreen.jpg)

![13-aria-settings-fullscreen.jpg](13-aria-settings-fullscreen.jpg)


Ports: web 60782, api 60779, game 60780.

