# e2e flow `sage-panel`: passed

The Sage's panel: rows, confirm, reset, tree and back, and Show the way on the map.

Run 2026-12-01T09:46:22.975Z, 18 s, by `pnpm e2e sage-panel` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A click on the Sage opens the Sage panel with three rows | ok | Cấp 31: 96 vàng mỗi lần đặt lại ([01](01-aria-desktop.jpg)) |
| 2 | The tree opens with the sage kept (no Show the way line), and back leads to the panel | ok | tree and back |
| 3 | Reset attributes: confirm text, cancel, then confirm | ok | gold 904 ([02](02-aria-confirm.jpg) [03](03-aria-reset-done.jpg)) |
| 4 | The same panel on a phone (390x844) | ok | 358 px wide ([04](04-aria-phone.jpg)) |
| 5 | Away from the Sage: Show the way opens the map with a pin on Alder | ok | pin {"x":-5,"z":5} ([05](05-aria-way-map.jpg)) |
| 6 | A zone with no sage: the way leads to the nearest zone that has one | ok | toast {"title":"Hiền giả ở thị trấn Hearthmere.","sub":""}; walk {"mode":"guide","label":"chỗ của Hiền giả","via":"Hearthmere","points":15,"next":0,"toGate":true,"pin":null,"ended":"","follow":"","followDist":-1,"resume":"","hops":1,"nextZone":"ow:0:0","goalZone":"ow:0:0","carried":false} ([06](06-aria-way-other-zone.jpg)) |

## Screenshots

![01-aria-desktop.jpg](01-aria-desktop.jpg)

![02-aria-confirm.jpg](02-aria-confirm.jpg)

![03-aria-reset-done.jpg](03-aria-reset-done.jpg)

![04-aria-phone.jpg](04-aria-phone.jpg)

![05-aria-way-map.jpg](05-aria-way-map.jpg)

![06-aria-way-other-zone.jpg](06-aria-way-other-zone.jpg)


Ports: web 52527, api 52524, game 52525.

