# e2e flow `reconnect`: passed

The network drops and comes back: the hero sees the other players and the monsters again by themselves.

Run 2026-11-30T01:04:50.275Z, 440 s, by `pnpm e2e reconnect` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Two heroes in hearthmere see each other; monsters stand by A | ok | A sees 1 of B and 23 monsters ([01](01-ada-before.jpg)) |
| 2 | A short dip (3 s): the socket stays open but silent | ok | back in 0.0 s: 1 of B, 26 monsters, 24/24 NPCs, 0 reconnects ([02](02-ada-dip.jpg)) |
| 3 | A wifi switch: the socket closes at once | ok | back in 0.5 s: 1 of B, 26 monsters, 25/25 NPCs, 1 reconnects ([03](03-ada-switch.jpg)) |
| 4 | A long silence (15 s), past the server session timeout | ok | back in 0.5 s: 1 of B, 26 monsters, 25/25 NPCs, 2 reconnects ([04](04-ada-silence.jpg)) |
| 5 | Offline for 45 s: no socket, no fetch, the ticket expires | ok | back in 0.0 s: 1 of B, 26 monsters, 25/25 NPCs, 3 reconnects; badge "Đang kết nối lại (3/24)…" ([05](05-ada-offline-badge.jpg) [06](06-ada-offline.jpg)) |
| 6 | A sleeping tab (20 s, the page frozen by Chrome) | ok | back in 0.0 s: 1 of B, 26 monsters, 3 reconnects ([07](07-ada-woken.jpg)) |
| 7 | A hidden tab: the socket is lost and the game server refuses for 12 s; shown after 20 s | ok | hidden 20 s (link trying, net 5/1006); back 0.3 s after shown: 1 of B, 26 monsters, 25/25 NPCs, 4 reconnects ([08](08-ada-shown.jpg)) |
| 8 | A tab hidden 3 min while walking keeps its socket: shown, it is back at once, with no reconnect | ok | hidden 180 s (net 3, link up); back 0.0 s after shown, 0 reconnects, own id kept, moved 0.0 units after W held at the hide (4.6 in the second before); Chrome CPU, both tabs hidden, 30–150 s: 7.4 % (browser 0.4, renderer 5.2, GPU 1.4, network.mojom.NetworkService 0.4, storage.mojom.StorageService 0, audio.mojom.AudioService 0) ([09](09-ada-kept.jpg)) |
| 9 | A tab hidden past its hold (15 s here) lets go of its place; shown, it reconnects | ok | hidden 85 s: net 5/4002 at 25 s; back 0.5 s after shown with 1 reconnect; Chrome CPU, both tabs hidden with no socket, 25–85 s: 16.6 % (browser 0.1, renderer 7.1, GPU 9.4, network.mojom.NetworkService 0, storage.mojom.StorageService 0, audio.mojom.AudioService 0); kept alive above: 7.4 % ([10](10-ada-let-go.jpg)) |
| 10 | The tries run out (3 of them, offline 30 s): a modal covers the stale world; Reconnect brings it back | ok | modal "Mất kết nối" 3.6 s into the outage, covering the world, keys held; Reconnect: back in 0.3 s with 1 of B, 28 monsters, 25/25 NPCs ([11](11-ada-gave-up.jpg) [12](12-ada-reconnected.jpg)) |

## Screenshots

![01-ada-before.jpg](01-ada-before.jpg)

![02-ada-dip.jpg](02-ada-dip.jpg)

![03-ada-switch.jpg](03-ada-switch.jpg)

![04-ada-silence.jpg](04-ada-silence.jpg)

![05-ada-offline-badge.jpg](05-ada-offline-badge.jpg)

![06-ada-offline.jpg](06-ada-offline.jpg)

![07-ada-woken.jpg](07-ada-woken.jpg)

![08-ada-shown.jpg](08-ada-shown.jpg)

![09-ada-kept.jpg](09-ada-kept.jpg)

![10-ada-let-go.jpg](10-ada-let-go.jpg)

![11-ada-gave-up.jpg](11-ada-gave-up.jpg)

![12-ada-reconnected.jpg](12-ada-reconnected.jpg)


Ports: web 63757, api 63754, game 63755.

