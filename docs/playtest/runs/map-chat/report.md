# e2e flow `map-chat`: passed

The pencil map (en, vi), typing and say bubbles between two players, the key list and fullscreen.

Run 2026-11-30T05:05:38.486Z, 46 s, by `pnpm e2e map-chat` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Two heroes in hearthmere, one in English and one in Vietnamese, seeing each other | ok | Ariakchjo and Brynkchjo see each other |
| 2 | M opens the map in English: chart, places, hunting areas, quests and legend | ok | 52 rows (7 hunting areas); Esc closed it ([01](01-aria-map-en.jpg) [02](02-aria-map-en-legend.jpg) [03](03-aria-map-en-row.jpg)) |
| 3 | M opens the map in Vietnamese | ok | M toggled it closed; text starts "Bản đồ · Hearthmere ✕ + − ◎ Kéo để di c" ([04](04-bryn-map-vi.jpg)) |
| 4 | A types in say; B sees the typing bubble over A | ok | B shows the animated dots ([05](05-bryn-typing.jpg)) |
| 5 | A says a line; B sees the say bubble and the typing bubble goes | ok | say bubble shown; 0 typing bubble(s) left ([06](06-bryn-say.jpg)) |
| 6 | Esc menu lists the keys | ok | Click Walk, attack, talk, open Right-drag Turn the camera W A S D Walk (or click the ground) 1 2 3 4 Skills R F Tonics Tab Next creature on screen (Shift: back) ([07](07-aria-keys.jpg)) |
| 7 | The HUD fullscreen button enters fullscreen; the view resizes | ok | fullscreen on (aria-pressed=true); F10 left it: true ([08](08-aria-fullscreen.jpg)) |
| 8 | Settings has the fullscreen switch; On enters fullscreen and is remembered | ok | fullscreen on; the setting saved as on: true ([09](09-aria-settings-fullscreen.jpg)) |

## Screenshots

![01-aria-map-en.jpg](01-aria-map-en.jpg)

![02-aria-map-en-legend.jpg](02-aria-map-en-legend.jpg)

![03-aria-map-en-row.jpg](03-aria-map-en-row.jpg)

![04-bryn-map-vi.jpg](04-bryn-map-vi.jpg)

![05-bryn-typing.jpg](05-bryn-typing.jpg)

![06-bryn-say.jpg](06-bryn-say.jpg)

![07-aria-keys.jpg](07-aria-keys.jpg)

![08-aria-fullscreen.jpg](08-aria-fullscreen.jpg)

![09-aria-settings-fullscreen.jpg](09-aria-settings-fullscreen.jpg)


Ports: web 58042, api 58039, game 58040.

