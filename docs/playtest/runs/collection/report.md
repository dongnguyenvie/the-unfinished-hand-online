# e2e flow `collection`: passed

Achievements and the collection book: one toast after a login, a kill counted, nothing given twice.

Run 2026-12-04T23:42:59.469Z, 56 s, by `pnpm e2e collection` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | A hero already at level 15 logs in: one toast for all it reached | ok | 27.6 s | Achievement: Wet Ink250 gold · and 1 more in your Collection; gold 20 to 770 ([01](01-aria-login.jpg)) |
| 2 | The game menu opens the panel; a kill shows in the First Term page | ok | 9.1 s | Sproutling Met 2 / 25 ([02](02-aria-achievements.jpg) [03](03-aria-collection.jpg)) |
| 3 | A reload keeps the book and gives nothing twice | ok | 14.7 s | gold 783, two done, the sproutling met |
| 4 | On an upright Vietnamese phone the panel fits and its buttons take a finger | ok | 4.9 s | {"over":0,"right":390,"low":36}; closed, the panel is out of the page ([04](04-bich-phone-achievements.jpg) [05](05-bich-phone-uniques.jpg)) |

## Notes

- Browser errors (first 2): Aria: pageerror: Failed to read the 'localStorage' property from 'Window': Access is denied for this document. | Aria: pageerror: Failed to read the 'localStorage' property from 'Window': Access is denied for this document.

## Screenshots

![01-aria-login.jpg](01-aria-login.jpg)

![02-aria-achievements.jpg](02-aria-achievements.jpg)

![03-aria-collection.jpg](03-aria-collection.jpg)

![04-bich-phone-achievements.jpg](04-bich-phone-achievements.jpg)

![05-bich-phone-uniques.jpg](05-bich-phone-uniques.jpg)


Ports: web 57664, api 57661, game 57662.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| check generated files | 0.0 s |  |
| stack start-up | 7.6 s |  |
| &nbsp;&nbsp;- browser start | 0.4 s |  |
| &nbsp;&nbsp;- cargo build | 0.3 s |  |
| &nbsp;&nbsp;- web dev | 0.4 s |  |
| &nbsp;&nbsp;- containers | 1.2 s |  |
| &nbsp;&nbsp;- migrate and seed | 3.5 s |  |
| &nbsp;&nbsp;- api start | 2.1 s |  |
| &nbsp;&nbsp;- game start | 3.0 s |  |
| teardown | 0.5 s |  |
| **total** | **64.5 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 12.1 s |  |
| flow | 56.3 s |  |
| **total** | **56.7 s** | |

