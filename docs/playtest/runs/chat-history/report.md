# e2e flow `chat-history`: passed

A player who joins late reads the last public lines, and World says who came online.

Run 2026-11-30T05:04:27.715Z, 54 s, by `pnpm e2e chat-history` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A comes in alone and speaks three lines on the World tab | ok | Ariasbtgn said 3 lines ([01](01-aria-a-said.jpg)) |
| 2 | B comes in later and finds them, in order, with times, and A’s login line | ok | B sees 3 kept lines and "Ariasbtgn (level 1) has come online" ([02](02-bryn-b-history.jpg)) |
| 3 | C comes in; B sees C’s login line on World | ok | B sees "Casssbtgn (level 1) has come online" ([03](03-bryn-b-login-line.jpg)) |
| 4 | C reloads the page and enters the same hero again: no second login line | ok | still one login line for C |

## Screenshots

![01-aria-a-said.jpg](01-aria-a-said.jpg)

![02-bryn-b-history.jpg](02-bryn-b-history.jpg)

![03-bryn-b-login-line.jpg](03-bryn-b-login-line.jpg)


Ports: web 57859, api 57856, game 57857.

