# e2e flow `meditation`: passed

An alt meditates in town where the server allows it.

Run 2026-11-29T01:26:12.208Z, 58 s, by `pnpm e2e meditation` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 20 hero on the account, saved | ok | level 20 |
| 2 | The account’s highest hero is refused | ok | too high a level ([01](01-aria-refused.jpg)) |
| 3 | A level 1 alt sits down: the sheet counts the day | ok | data-today 15 s ([02](02-sitter-sitting.jpg)) |
| 4 | Walking gets them up | ok | sitting ended ([03](03-sitter-up.jpg)) |

## Screenshots

![01-aria-refused.jpg](01-aria-refused.jpg)

![02-sitter-sitting.jpg](02-sitter-sitting.jpg)

![03-sitter-up.jpg](03-sitter-up.jpg)


Ports: web 57604, api 57601, game 57602.

