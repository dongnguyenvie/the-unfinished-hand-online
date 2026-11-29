# e2e flow `reconnect`: passed

The network drops and comes back: the hero sees the other players and the monsters again by themselves.

Run 2026-11-29T05:54:11.177Z, 97 s, by `pnpm e2e reconnect` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Two heroes in hearthmere see each other; monsters stand by A | ok | A sees 1 of B and 2 monsters ([01](01-ada-before.jpg)) |
| 2 | A short dip (3 s): the socket stays open but silent | ok | back in 0.0 s: 1 of B, 20 monsters, 0 reconnects ([02](02-ada-dip.jpg)) |
| 3 | A wifi switch: the socket closes at once | ok | back in 0.5 s: 1 of B, 26 monsters, 1 reconnects ([03](03-ada-switch.jpg)) |
| 4 | A long silence (15 s), past the server session timeout | ok | back in 0.8 s: 1 of B, 26 monsters, 2 reconnects ([04](04-ada-silence.jpg)) |
| 5 | Offline for 45 s: no socket, no fetch, the ticket expires | ok | back in 0.0 s: 1 of B, 27 monsters, 3 reconnects ([05](05-ada-offline.jpg)) |
| 6 | A sleeping tab (20 s, the page frozen by Chrome) | ok | back in 0.0 s: 1 of B, 26 monsters, 3 reconnects ([06](06-ada-woken.jpg)) |

## Screenshots

![01-ada-before.jpg](01-ada-before.jpg)

![02-ada-dip.jpg](02-ada-dip.jpg)

![03-ada-switch.jpg](03-ada-switch.jpg)

![04-ada-silence.jpg](04-ada-silence.jpg)

![05-ada-offline.jpg](05-ada-offline.jpg)

![06-ada-woken.jpg](06-ada-woken.jpg)


Ports: web 56386, api 56383, game 56384.

