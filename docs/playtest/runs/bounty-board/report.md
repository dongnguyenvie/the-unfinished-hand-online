# e2e flow `bounty-board`: passed

The warden’s board offers bounties; one is taken, hunted and paid.

Run 2026-11-29T01:24:24.660Z, 75 s, by `pnpm e2e bounty-board` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | A level 10 warden asks Bram for the board and reads its offers | ok | bounty_cull ×9 (510 xp, 88 gold); bounty_gather ×6 (475 xp, 180 gold); bounty_elder ×1 (398 xp, 161 gold) ([01](01-aria-board.jpg)) |
| 2 | Take the cull: the journal names the quarry and the count | ok | Bounty Cull the Wilds Bram’s board pays for this. Hunt Glimmerwisp (0/9) Rewards 510 xp · 88 gold Track Abandon ([02](02-aria-journal.jpg)) |
| 3 | Hunt the quarry until the bounty is ready | ok | 9 × wisp ([03](03-aria-hunted.jpg)) |
| 4 | Talking to Bram hands it in: the board’s pay arrives and it posts again | ok | Quest complete: Cull the Wilds 510 xp · 88 gold; gold 181 to 269; now offered: bounty_cull, bounty_cull, bounty_scout ([04](04-aria-paid.jpg) [05](05-aria-posted-again.jpg)) |
| 5 | The same board in Vietnamese | ok | Bảng của Warden Dọn Sạch Hoang Địa Săn Mầm Tinh ×4 40 kinh nghiệm · 27 vàng Nhận việc Đơn Thu Gom Thu thập Bào Tử Nấm Phồng ×3 48 kinh nghiệm · 45 vàng Nhận việ ([06](06-bich-board-vi.jpg)) |

## Screenshots

![01-aria-board.jpg](01-aria-board.jpg)

![02-aria-journal.jpg](02-aria-journal.jpg)

![03-aria-hunted.jpg](03-aria-hunted.jpg)

![04-aria-paid.jpg](04-aria-paid.jpg)

![05-aria-posted-again.jpg](05-aria-posted-again.jpg)

![06-bich-board-vi.jpg](06-bich-board-vi.jpg)


Ports: web 57408, api 57405, game 57406.

