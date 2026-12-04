# e2e flow `shared-drops`: passed

Two heroes: B sees and takes what A throws out and what A’s kill drops; it is B’s after both come back.

Run 2026-12-04T16:00:43.377Z, 70 s, by `pnpm e2e shared-drops` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | Two heroes side by side in a field | ok | 16.0 s | in view of each other |
| 2 | A throws a rare axe out with the bag’s button; it is saved as A’s before that | ok | 34.2 s | uid 0100000000840000; hint: Món đồ rơi xuống đất: ai ở gần cũng thấy, ai nhặt được là của người đó. ([01](01-aria-bag.jpg)) |
| 3 | B sees it on the ground with its label; it does not fly back to A | ok | 2.1 s | Rìu ([02](02-bryn-sees-thrown.jpg) [03](03-aria-sees-thrown.jpg)) |
| 4 | B takes it; A no longer sees it | ok | 0.6 s | uid 0100000000840000 ([04](04-bryn-took-thrown.jpg)) |
| 5 | A alone kills a boss; B sees its items, and none of the rest | ok | 4.6 s | B sees 4 items: Giày, Khiên, Lọ Mực, Găng Tay ([05](05-bryn-sees-boss-loot.jpg) [06](06-aria-sees-boss-loot.jpg)) |
| 6 | B takes one; A no longer sees that one | ok | 0.6 s | uid 0500000000840000 ([07](07-bryn-took-boss-loot.jpg) [08](08-aria-one-less.jpg)) |
| 7 | Both come back from the database: both items are B’s, A has neither | ok | 12.5 s | B 4 items, A 2 ([09](09-bryn-bag-after.jpg) [10](10-aria-bag-after.jpg)) |

## Notes

- Browser errors (first 2): Aria: pageerror: Failed to read the 'localStorage' property from 'Window': Access is denied for this document. | Bryn: pageerror: Failed to read the 'localStorage' property from 'Window': Access is denied for this document.

## Screenshots

![01-aria-bag.jpg](01-aria-bag.jpg)

![02-bryn-sees-thrown.jpg](02-bryn-sees-thrown.jpg)

![03-aria-sees-thrown.jpg](03-aria-sees-thrown.jpg)

![04-bryn-took-thrown.jpg](04-bryn-took-thrown.jpg)

![05-bryn-sees-boss-loot.jpg](05-bryn-sees-boss-loot.jpg)

![06-aria-sees-boss-loot.jpg](06-aria-sees-boss-loot.jpg)

![07-bryn-took-boss-loot.jpg](07-bryn-took-boss-loot.jpg)

![08-aria-one-less.jpg](08-aria-one-less.jpg)

![09-bryn-bag-after.jpg](09-bryn-bag-after.jpg)

![10-aria-bag-after.jpg](10-aria-bag-after.jpg)


Ports: web 53630, api 53627, game 53628.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| check generated files | 0.1 s |  |
| stack start-up | 11.3 s |  |
| &nbsp;&nbsp;- browser start | 0.6 s |  |
| &nbsp;&nbsp;- cargo build | 1.1 s |  |
| &nbsp;&nbsp;- web dev | 1.3 s |  |
| &nbsp;&nbsp;- containers | 2.6 s |  |
| &nbsp;&nbsp;- migrate and seed | 4.8 s |  |
| &nbsp;&nbsp;- api start | 3.1 s |  |
| &nbsp;&nbsp;- game start | 3.8 s |  |
| teardown | 0.6 s |  |
| **total** | **82.6 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 17.5 s |  |
| &nbsp;&nbsp;- presets, summed over players | 1.3 s |  |
| flow | 70.5 s |  |
| **total** | **71.1 s** | |

