# e2e flow `party-chat`: passed

Two accounts chat in say, form a party through an invite, and chat in the party channel.

Run 2026-11-28T22:03:13.671Z, 9 s, by `pnpm e2e party-chat` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Two accounts, two heroes in hearthmere, seeing each other | ok | Ariarsyzo and Brynrsyzo see each other ([01](01-aria-together.jpg)) |
| 2 | A says a line in say; B receives it | ok | B has the line ([02](02-bryn-chat.jpg)) |
| 3 | A invites B to a party; B accepts | ok | invite accepted; party of 2 ([03](03-bryn-party.jpg)) |
| 4 | A speaks in the party channel; B receives it | ok | B has the party line ([04](04-bryn-party-chat.jpg)) |

## Screenshots

![01-aria-together.jpg](01-aria-together.jpg)

![02-bryn-chat.jpg](02-bryn-chat.jpg)

![03-bryn-party.jpg](03-bryn-party.jpg)

![04-bryn-party-chat.jpg](04-bryn-party-chat.jpg)


Ports: web 49851, api 49848, game 49849.

