# e2e flow `follow-online`: passed

The online list shows heroes in this zone first and one in the next zone; Go to walks to a hero and follows them; a key, Esc and the menu Follow work.

Run 2026-11-29T17:56:10.963Z, 49 s, by `pnpm e2e follow-online` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Three Vietnamese heroes: A and B in Hearthmere, K walks east into ow:1:0 | ok | K in ow:1:0; A and B 28.0 m apart in ow:0:0 |
| 2 | The online list (the button by the chat tabs): B here first, K in the next zone | ok | rows Bryntblli, Katotblli; K: Katotblli Cấp 30 · Hộ Vệ · Bìa Rừng Petalwood Đi tới Nhắn riêng Mời vào đội ([01](01-aria-online-list.jpg)) |
| 3 | Go to on B: A walks there by auto-walk and stands beside B, following | ok | beside B at 2.4 m ([02](02-aria-going.jpg) [03](03-aria-following.jpg)) |
| 4 | B walks away: A keeps up behind | ok | largest gap while B walked 5.0 m; 3.8 m after ([04](04-aria-kept-up.jpg)) |
| 5 | A presses W: the follow ends and A stays behind as B walks on | ok | stopped; B walked on to 13.5 m |
| 6 | The player menu has Follow: A follows B again, and Esc ends it | ok | menu Follow, then Esc ([05](05-aria-menu-follow.jpg)) |
| 7 | Go to on K in the next zone heads for the east gate | ok | toward Bìa Rừng Petalwood for Katotblli ([06](06-aria-to-gate.jpg)) |

## Screenshots

![01-aria-online-list.jpg](01-aria-online-list.jpg)

![02-aria-going.jpg](02-aria-going.jpg)

![03-aria-following.jpg](03-aria-following.jpg)

![04-aria-kept-up.jpg](04-aria-kept-up.jpg)

![05-aria-menu-follow.jpg](05-aria-menu-follow.jpg)

![06-aria-to-gate.jpg](06-aria-to-gate.jpg)


Ports: web 62801, api 62798, game 62799.

