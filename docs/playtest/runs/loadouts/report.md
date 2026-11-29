# e2e flow `loadouts`: passed

Two loadouts are saved and switched, and kept across a reload.

Run 2026-11-29T01:48:14.070Z, 16 s, by `pnpm e2e loadouts` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | The sheet shows two empty loadouts and no meditation | ok | two empty slots ([01](01-aria-empty.jpg)) |
| 2 | Save the starting set as loadout 1 | ok | Strike, Cleave · 2 worn items ([02](02-aria-saved-1.jpg)) |
| 3 | Change the bar and the weapon, then save that as loadout 2 | ok | bar 0,2 → 2,0, worn bases 14,0 → 14,1 ([03](03-aria-saved-2.jpg)) |
| 4 | Switch to 1 and back to 2: bar and gear follow | ok | both ways ([04](04-aria-on-1.jpg) [05](05-aria-on-2.jpg)) |
| 5 | A reload keeps both loadouts | ok | saved, and switching still works ([06](06-aria-after-reload.jpg)) |

## Notes

- Browser errors (first 1): Aria: pageerror: Failed to read the 'localStorage' property from 'Window': Access is denied for this document.

## Screenshots

![01-aria-empty.jpg](01-aria-empty.jpg)

![02-aria-saved-1.jpg](02-aria-saved-1.jpg)

![03-aria-saved-2.jpg](03-aria-saved-2.jpg)

![04-aria-on-1.jpg](04-aria-on-1.jpg)

![05-aria-on-2.jpg](05-aria-on-2.jpg)

![06-aria-after-reload.jpg](06-aria-after-reload.jpg)


Ports: web 58487, api 58484, game 58485.

