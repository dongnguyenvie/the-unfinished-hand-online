# e2e flow `transfer-loop`: passed

Zone changes in a loop through Hearthmere, Larkmeadow and Kitefield with fights between: none stalls.

Run 2026-12-01T04:45:50.084Z, 325 s, by `pnpm e2e transfer-loop` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | 12 rounds of the route, a fight in each zone | ok | 35 changes, median 419 ms, worst 6257 ms; the hero fell 5 times |

## Notes

- Browser errors (first 1): Loop: console: Failed to load resource: net::ERR_BLOCKED_BY_RESPONSE.NotSameOriginAfterDefaultedToSameOriginByCoep

Ports: web 58159, api 58156, game 58157.

