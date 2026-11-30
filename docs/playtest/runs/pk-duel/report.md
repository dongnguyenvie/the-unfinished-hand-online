# e2e flow `pk-duel`: passed

PvP refusals that say where to go, the Hearthmere duel ground (only duels, level 1 welcome, leaving loses), a duel fight in Larkmeadow, then key 1 and the phone Attack button going for the duel opponent over a nearer monster.

Run 2026-11-30T03:44:02.858Z, 108 s, by `pnpm e2e pk-duel` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Three accounts in Vietnamese in Hearthmere: Aria and Bryn level 30 with gear, Cleo level 1 | ok | levels 30, 30, 1 |
| 2 | Outside the ground Hearthmere stays safe: a duel and open PK are refused, each line says where to go | ok | "Hearthmere là vùng an toàn. Hãy tỉ thí ở Sân Tỉ Thí, hoặc từ Larkmeadow trở đi, bên ngoài thị trấn và Đá Dẫn Đường." / "Từ cấp 20 mới được PK. Trước đó hãy tỉ thí: ở Sân Tỉ Thí tại Hearthmere, hoặc từ Larkmeadow trở đi, bên ngoài thị trấn." ([01](01-aria-refused-safe-zone.jpg) [02](02-cleo-refused-level.jpg)) |
| 3 | The ground in the world (posts, a chalk circle, a sign) and on the map with its name | ok | the map lists Sân Tỉ Thí ([03](03-aria-ground.jpg) [04](04-aria-map.jpg)) |
| 4 | One inside and one outside: refused, both must stand in the ground | ok | Cả hai phải đứng trong Sân Tỉ Thí. ([05](05-aria-refused-ground.jpg)) |
| 5 | Inside: Aria and Bryn duel and a hit lands; Cleo beside them is never hurt; Bryn walks out and loses | ok | Aria 2520 → 2495, Cleo untouched; Bryn: "Ariaqbxit thắng trận tỉ thí." ([06](06-aria-ground-fight.jpg) [07](07-bryn-left-lost.jpg)) |
| 6 | A level 1 hero duels in the ground: it ends at 1 hp, nobody dies | ok | Cleo ends at 1 hp |
| 7 | Larkmeadow: a waystone refuses with its own line | ok | Thị trấn và Đá Dẫn Đường là vùng an toàn: ra ngoài để tỉ thí. ([08](08-aria-refused-town.jpg)) |
| 8 | Out in the open in Larkmeadow, both meet for a duel fight | ok | Ariaqbxit sees Brynqbxit ([09](09-aria-arena.jpg)) |
| 9 | A challenges B to a duel; B sees the offer and accepts; the countdown runs | ok | phase 2 on both sides ([10](10-bryn-offer.jpg) [11](11-aria-countdown.jpg)) |
| 10 | Both fight with the hotbar until the duel ends | ok | ended after 53 s; lowest hp A 1689, B 15; now 1702 and 5 ([12](12-aria-fight.jpg) [13](13-aria-after.jpg) [14](14-bryn-after.jpg)) |
| 11 | PC, in a duel by a nearer monster it has targeted: key 1 goes for the opponent, never the monster | ok | monster 1.0 away (targeted), Bryn 2.0: key 1 ×1 → target Bryn, hp 2033 → 1943 ([15](15-aria-key-1.jpg)) |
| 12 | Phone, in a duel by a nearer monster it has targeted: the Attack button goes for the opponent | ok | monster 1.9 away (targeted), Bryn 2.1: Attack button ×4 → target Bryn, hp 2033 → 1974 ([16](16-dara-attack-button.jpg)) |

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

![15-aria-key-1.jpg](15-aria-key-1.jpg)

![16-dara-attack-button.jpg](16-dara-attack-button.jpg)


Ports: web 62897, api 62894, game 62895.

