# e2e flow `pk-duel`: passed

PvP refusals that say where to go, the Hearthmere duel ground (only duels, level 1 welcome, leaving loses), then a duel fight in Larkmeadow.

Run 2026-11-29T11:30:48.784Z, 81 s, by `pnpm e2e pk-duel` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Three accounts in Vietnamese in Hearthmere: Aria and Bryn level 30 with gear, Cleo level 1 | ok | levels 30, 30, 1 |
| 2 | Outside the ground Hearthmere stays safe: a duel and open PK are refused, each line says where to go | ok | "Hearthmere là vùng an toàn. Hãy tỉ thí ở Sân Tỉ Thí, hoặc từ Larkmeadow trở đi, bên ngoài thị trấn và Đá Dẫn Đường." / "Từ cấp 20 mới được PK. Trước đó hãy tỉ thí: ở Sân Tỉ Thí tại Hearthmere, hoặc từ Larkmeadow trở đi, bên ngoài thị trấn." ([01](01-aria-refused-safe-zone.jpg) [02](02-cleo-refused-level.jpg)) |
| 3 | The ground in the world (posts, a chalk circle, a sign) and on the map with its name | ok | the map lists Sân Tỉ Thí ([03](03-aria-ground.jpg) [04](04-aria-map.jpg)) |
| 4 | One inside and one outside: refused, both must stand in the ground | ok | Cả hai phải đứng trong Sân Tỉ Thí. ([05](05-aria-refused-ground.jpg)) |
| 5 | Inside: Aria and Bryn duel and a hit lands; Cleo beside them is never hurt; Bryn walks out and loses | ok | Bryn 1856 → 1799, Cleo untouched; Bryn: "Ariaplywo thắng trận tỉ thí." ([06](06-aria-ground-fight.jpg) [07](07-bryn-left-lost.jpg)) |
| 6 | A level 1 hero duels in the ground: it ends at 1 hp, nobody dies | ok | Cleo ends at 1 hp |
| 7 | Larkmeadow: a waystone refuses with its own line | ok | Thị trấn và Đá Dẫn Đường là vùng an toàn: ra ngoài để tỉ thí. ([08](08-aria-refused-town.jpg)) |
| 8 | Out in the open in Larkmeadow, both meet for a duel fight | ok | Ariaplywo sees Brynplywo ([09](09-aria-arena.jpg)) |
| 9 | A challenges B to a duel; B sees the offer and accepts; the countdown runs | ok | phase 2 on both sides ([10](10-bryn-offer.jpg) [11](11-aria-countdown.jpg)) |
| 10 | Both fight with the hotbar until the duel ends | ok | ended after 47 s; lowest hp A 28, B 811; now 7 and 823 ([12](12-aria-fight.jpg) [13](13-aria-after.jpg) [14](14-bryn-after.jpg)) |

## Screenshots

![01-aria-refused-safe-zone.jpg](01-aria-refused-safe-zone.jpg)

![02-cleo-refused-level.jpg](02-cleo-refused-level.jpg)

![03-aria-ground.jpg](03-aria-ground.jpg)

![04-aria-map.jpg](04-aria-map.jpg)

![05-aria-refused-ground.jpg](05-aria-refused-ground.jpg)

![06-aria-ground-fight.jpg](06-aria-ground-fight.jpg)

![07-bryn-left-lost.jpg](07-bryn-left-lost.jpg)

![08-aria-refused-town.jpg](08-aria-refused-town.jpg)

![09-aria-arena.jpg](09-aria-arena.jpg)

![10-bryn-offer.jpg](10-bryn-offer.jpg)

![11-aria-countdown.jpg](11-aria-countdown.jpg)

![12-aria-fight.jpg](12-aria-fight.jpg)

![13-aria-after.jpg](13-aria-after.jpg)

![14-bryn-after.jpg](14-bryn-after.jpg)


Ports: web 51605, api 51602, game 51603.

