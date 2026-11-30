# e2e flow `player-menu`: passed

Left click targets a player and shows the hint, right click opens the menu, a right drag does not, the target frame button and a long press open it, and a click on a duel opponent attacks.

Run 2026-11-30T03:43:32.387Z, 17 s, by `pnpm e2e player-menu` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Two heroes in Vietnamese in Hearthmere, B in view of A | ok | both in view |
| 2 | A left click on B targets them: no menu, the hint and the frame button show | ok | target only ([01](01-aria-targeted-no-menu.jpg)) |
| 3 | A right click (no drag) on B opens the menu | ok | menu open ([02](02-aria-menu-after-right-click.jpg)) |
| 4 | A right drag over B turns the camera and opens nothing | ok | orbit only |
| 5 | The target frame button opens the menu | ok | menu open from the frame ([03](03-aria-target-frame-button.jpg)) |
| 6 | A finger: a tap targets only, a long press opens the menu | ok | tap targets, long press opens the sheet, its ✕ closes it ([04](04-aria-long-press.jpg)) |
| 7 | In a duel the left click on the opponent attacks, without a menu | ok | B 1924 → 1874 by left clicks ([05](05-aria-duel-click.jpg)) |

## Screenshots

![01-aria-targeted-no-menu.jpg](01-aria-targeted-no-menu.jpg)

![02-aria-menu-after-right-click.jpg](02-aria-menu-after-right-click.jpg)

![03-aria-target-frame-button.jpg](03-aria-target-frame-button.jpg)

![04-aria-long-press.jpg](04-aria-long-press.jpg)

![05-aria-duel-click.jpg](05-aria-duel-click.jpg)


Ports: web 62751, api 62748, game 62749.

