# e2e flow `market`: passed

Two accounts trade through the market clerk: list, buy, mail both ways, claim.

Run 2026-11-28T22:02:42.334Z, 24 s, by `pnpm e2e market` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Two accounts, two heroes, both in hearthmere | ok | A Ariasbwhf (en), B Brynsbwhf (vi) ([01](01-aria-seller.jpg) [02](02-bryn-buyer.jpg)) |
| 2 | Debug kit: A gets an axe, B gets 1000 gold | ok | A bag has the axe; B gold 1000 |
| 3 | A walks to the market clerk, opens the market, lists the axe at 120 gold | ok | bag slot 0 ([03](03-aria-listing.jpg)) |
| 4 | B sees the listing in the market (REST), at 120 gold | ok | listing 72626d61 at 120 gold ([04](04-bryn-browse.jpg)) |
| 5 | B buys it; B gold falls by 120 | ok | gold 1000 to 880 ([05](05-bryn-bought.jpg)) |
| 6 | The axe arrives for B by mail; B claims it into the bag | ok | mail market_purchase, bag 0 to 1 ([06](06-bryn-claimed.jpg)) |
| 7 | The sale reaches A by mail (120 minus the fee); A claims the gold | ok | sale mail 111 gold; gold 10 to 121 ([07](07-aria-paid.jpg)) |

## Screenshots

![01-aria-seller.jpg](01-aria-seller.jpg)

![02-bryn-buyer.jpg](02-bryn-buyer.jpg)

![03-aria-listing.jpg](03-aria-listing.jpg)

![04-bryn-browse.jpg](04-bryn-browse.jpg)

![05-bryn-bought.jpg](05-bryn-bought.jpg)

![06-bryn-claimed.jpg](06-bryn-claimed.jpg)

![07-aria-paid.jpg](07-aria-paid.jpg)


Ports: web 49608, api 49605, game 49606.

