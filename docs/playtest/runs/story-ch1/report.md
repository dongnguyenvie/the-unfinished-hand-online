# e2e flow `story-ch1`: passed with gaps

A new warden walks chapter 1: arrival, click-to-move, the quest giver, a fight, and the chapter preset.

Run 2026-11-28T22:04:31.240Z, 38 s, by `pnpm e2e story-ch1` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Sign in with the e-mail code (read from /debug/otp), create a warden, enter hearthmere | ok | zone ow:0:0, level 1, at (3.5, 6.5) ([01](01-aria-arrival.jpg)) |
| 2 | Click-to-move: moveTo a point 10 units away and arrive (playtest bug 9) | ok | from (3.5, 6.5) to (12.9, 6.5) ([02](02-aria-moved.jpg)) |
| 3 | Walk to Bram, the first person the story names, and talk to him | ok | Bram at (-4, -6), role 2 ([03](03-aria-bram.jpg)) |
| 4 | Dialogue choices | **gap** | no quest dialogue UI in this build (docs/playtest/README.md bug 1); `choose()` finds no `[data-dialogue-choice]`. The quest UI PR adds it. |
| 5 | Fight: spawn a sproutling, target it, cast until it dies, xp goes up | ok | killed a monster in 1.4 s; xp 0.1 to 0.11 ([04](04-aria-target.jpg) [05](05-aria-dead.jpg)) |
| 6 | Preset ch1-done: level 10, every chapter 1 quest done | ok | level 10, gold 500 ([06](06-aria-ch1-done.jpg)) |
| 7 | The save lands: the database holds chapter 1 quests as done | ok | 24 quests done, level 10, after 18 s |
| 8 | Chapter 2 land: the debug zone op puts the hero in larkmeadow | ok | zone ow:0:-1 ([07](07-aria-larkmeadow.jpg)) |

## Screenshots

![01-aria-arrival.jpg](01-aria-arrival.jpg)

![02-aria-moved.jpg](02-aria-moved.jpg)

![03-aria-bram.jpg](03-aria-bram.jpg)

![04-aria-target.jpg](04-aria-target.jpg)

![05-aria-dead.jpg](05-aria-dead.jpg)

![06-aria-ch1-done.jpg](06-aria-ch1-done.jpg)

![07-aria-larkmeadow.jpg](07-aria-larkmeadow.jpg)


Ports: web 50497, api 50494, game 50495.

