# Reconnect on `main` before the fix: a hidden tab stays stale

Run 2026-11-29 with the "hidden tab" case of `pnpm e2e reconnect` on `main` (70319f7) with this branch's debug kit
(`__debug.hide`, `net('refuse')`): the tab is hidden, its socket dropped, the game server refuses new sockets for
12 s, and the tab is shown after 20 s. Each sample is `netState/wsClose/reconnects` from `__debug.probe()`, once a
second: the zone never comes back, and the world keeps the frame it last drew (18 entities, none moving).

| When        | Probe                                    |
| ----------- | ---------------------------------------- |
| hidden 0-19 s | `5/1006/r0` every second               |
| shown 0-14 s  | `5/1006/r0`, 18 entities, every second |

![The stale world 15 s after the tab was shown](stuck-on-main.jpg)
