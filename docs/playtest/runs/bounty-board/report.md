# e2e flow `bounty-board`: passed

The warden’s board offers bounties; one is taken, hunted and paid.

Run 2026-12-02T17:05:54.860Z, 66 s, by `pnpm e2e bounty-board` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Time | Detail |
| - | ---- | ------ | ---- | ------ |
| 1 | A level 10 warden asks Bram for the board and reads its offers | ok | 11.3 s | bounty_cull ×9 (102 xp, 88 gold); bounty_gather ×6 (102 xp, 180 gold); bounty_elder ×1 (153 xp, 161 gold) ([01](01-aria-board.jpg)) |
| 2 | Take the cull: the journal names the quarry and the count | ok | 0.2 s | Bounty Cull the Wilds Bram’s board pays for this. Hunt Glimmerwisp (0/9) Rewards 102 xp · 88 gold Track Abandon ([02](02-aria-journal.jpg)) |
| 3 | Hunt the quarry until the bounty is ready | ok | 42.6 s | 9 × wisp ([03](03-aria-hunted.jpg)) |
| 4 | Talking to Bram hands it in: the board’s pay arrives and it posts again | ok | 2.3 s | Quest complete: Cull the Wilds 102 xp · 88 gold; gold 237 to 325; now offered: bounty_cull, bounty_cull, bounty_scout ([04](04-aria-paid.jpg) [05](05-aria-posted-again.jpg)) |
| 5 | The same board in Vietnamese | ok | 9.8 s | Bảng Treo Thưởng Dọn Sạch Hoang Địa Săn Mầm Tinh ×4 3 kinh nghiệm · 27 vàng Nhận việc Đơn Thu Gom Thu thập Bào Tử Nấm Phồng ×3 3 kinh nghiệm · 45 vàng Nhận việc ([06](06-bich-board-vi.jpg)) |

## Screenshots

![01-aria-board.jpg](01-aria-board.jpg)

![02-aria-journal.jpg](02-aria-journal.jpg)

![03-aria-hunted.jpg](03-aria-hunted.jpg)

![04-aria-paid.jpg](04-aria-paid.jpg)

![05-aria-posted-again.jpg](05-aria-posted-again.jpg)

![06-bich-board-vi.jpg](06-bich-board-vi.jpg)


Ports: web 53370, api 53367, game 53368.


## Run timing

Stack:

| Phase | Time | Note |
| ----- | ---- | ---- |
| check generated files | 0.4 s |  |
| stack start-up | 181.4 s |  |
| &nbsp;&nbsp;- web dev | 2.1 s |  |
| &nbsp;&nbsp;- browser start | 4.1 s |  |
| &nbsp;&nbsp;- containers | 7.3 s |  |
| &nbsp;&nbsp;- cargo build | 171.0 s |  |
| &nbsp;&nbsp;- migrate and seed | 5.2 s |  |
| &nbsp;&nbsp;- api start | 3.5 s |  |
| &nbsp;&nbsp;- game start | 5.1 s |  |
| teardown | 2.1 s |  |
| **total** | **250.6 s** | |

This flow:

| Phase | Time | Note |
| ----- | ---- | ---- |
| &nbsp;&nbsp;- player setup, summed over players | 11.6 s |  |
| flow | 66.2 s |  |
| **total** | **68.3 s** | |

