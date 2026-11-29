# e2e flow `hp-bars`: passed

Health bars over heroes: own and another hero, full and partial health, the setting On and Off, in Vietnamese.

Run 2026-11-29T16:57:05.092Z, 53 s, by `pnpm e2e hp-bars` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Two level 30 heroes (Vietnamese UI), B beside A | ok | A at -2,-1026 |
| 2 | Full health, Health bars On | ok | bars shown 2 of 2 plates ([01](01-aria-full-on.jpg)) |
| 3 | Full health, Health bars Off | ok | bars shown 0 of 2 plates ([02](02-aria-full-off.jpg)) |
| 4 | Both heroes hurt by a monster each | ok | A 2518/2518, B 1046/1531 |
| 5 | Partial health, Health bars Off | ok | bars shown 1 of 2 plates ([03](03-aria-partial-off.jpg)) |
| 6 | Partial health, Health bars On | ok | bars shown 2 of 2 plates ([04](04-aria-partial-on.jpg)) |
| 7 | Settings panel in Vietnamese | ok | shot ([05](05-aria-settings-vi.jpg)) |

## Screenshots

![01-aria-full-on.jpg](01-aria-full-on.jpg)

![02-aria-full-off.jpg](02-aria-full-off.jpg)

![03-aria-partial-off.jpg](03-aria-partial-off.jpg)

![04-aria-partial-on.jpg](04-aria-partial-on.jpg)

![05-aria-settings-vi.jpg](05-aria-settings-vi.jpg)


Ports: web 60164, api 60161, game 60162.

