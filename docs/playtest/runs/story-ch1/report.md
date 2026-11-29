# e2e flow `story-ch1`: passed

A new warden plays the tutorial and chapter 1 to its end through the quest UI.

Run 2026-11-29T00:34:14.466Z, 885 s, by `pnpm e2e story-ch1` ([docs/debug-kit.md](../../../debug-kit.md)). Stack: Postgres and Redis containers, `rb_bin_api` and `rb_bin_game` built with `debug-tools` (`DEBUG_TOOLS=1`, `GAME_ZONES=1`), vite with `VITE_DEBUG_TOOLS=1`, headless Chrome.

| # | Step | Result | Detail |
| - | ---- | ------ | ------ |
| 1 | Sign in with the e-mail code (read from /debug/otp), create a warden, enter hearthmere | ok | zone ow:0:0, level 1, at (3.5, 6.5) ([01](01-aria-arrival.jpg)) |
| 2 | Click-to-move: moveTo a point 10 units away and arrive (playtest bug 9) | ok | from (3.5, 6.5) to (12.8, 6.5) ([02](02-aria-moved.jpg)) |
| 3 | Walk to Bram, the first person the story names, and talk to him | ok | Bram at (-4, -6), role 2 ([03](03-aria-bram.jpg)) |
| 4 | Bram’s dialogue opens: pick the first choice, then close it | ok | ([04](04-aria-choice.jpg)) |
| 5 | Fight: spawn a sproutling, target it, cast until it dies, xp goes up | ok | killed a monster in 1.8 s; xp 0.28 to 0.31 ([05](05-aria-target.jpg) [06](06-aria-dead.jpg)) |
| 6 | A strong hero for the fights (kit: level 20, no deaths); the quests stay unplayed | ok | level 20, god mode |
| 7 | Quest 1/22 `m1_01_wet_ink` through the quest UI | ok | done in 3 s ([08](08-aria-m1-01-wet-ink.jpg)) |
| 8 | Quest 2/22 `m1_02_swept_step` through the quest UI | ok | done in 16 s ([11](11-aria-m1-02-swept-step.jpg)) |
| 9 | Quest 3/22 `m1_03_pells_page` through the quest UI | ok | done in 12 s ([12](12-aria-m1-03-pells-page.jpg)) |
| 10 | Quest 4/22 `m1_04_first_line_warden` through the quest UI | ok | done in 33 s ([13](13-aria-m1-04-first-line-warden.jpg)) |
| 11 | Quest 5/22 `m1_05_the_board` through the quest UI | ok | done in 40 s ([14](14-aria-m1-05-the-board.jpg)) |
| 12 | Quest 6/22 `m1_06_odettes_tonics` through the quest UI | ok | done in 140 s ([15](15-aria-m1-06-odettes-tonics.jpg)) |
| 13 | Quest 7/22 `m1_07_linnets_critique` through the quest UI | ok | done in 19 s ([16](16-aria-m1-07-linnets-critique.jpg)) |
| 14 | Quest 8/22 `m1_08_the_stone` through the quest UI | ok | done in 5 s ([17](17-aria-m1-08-the-stone.jpg)) |
| 15 | Quest 9/22 `m1_09_lines_in_the_plaza` through the quest UI | ok | done in 29 s ([18](18-aria-m1-09-lines-in-the-plaza.jpg)) |
| 16 | Quest 10/22 `m1_10_the_cellar` through the quest UI | ok | done in 24 s ([19](19-aria-m1-10-the-cellar.jpg)) |
| 17 | Quest 11/22 `m2_01_blots` through the quest UI | ok | done in 96 s ([20](20-aria-m2-01-blots.jpg)) |
| 18 | Quest 12/22 `m2_02_the_herald` through the quest UI | ok | done in 34 s ([22](22-aria-m2-02-the-herald.jpg)) |
| 19 | Quest 13/22 `m2_03_through_the_keyhole` through the quest UI | ok | done in 8 s ([23](23-aria-m2-03-through-the-keyhole.jpg)) |
| 20 | Quest 14/22 `m2_04_what_the_inkbound_are` through the quest UI | ok | done in 41 s ([24](24-aria-m2-04-what-the-inkbound-are.jpg)) |
| 21 | Quest 15/22 `m2_05_heat_writing` through the quest UI | ok | done in 55 s ([26](26-aria-m2-05-heat-writing.jpg)) |
| 22 | Quest 16/22 `m2_06_gall_night_watch` through the quest UI | ok | done in 45 s ([28](28-aria-m2-06-gall-night-watch.jpg)) |
| 23 | Quest 17/22 `m2_06_plumb_tracing` through the quest UI | ok | done in 18 s ([29](29-aria-m2-06-plumb-tracing.jpg)) |
| 24 | Quest 18/22 `m2_06_whiting_bench` through the quest UI | ok | done in 161 s ([30](30-aria-m2-06-whiting-bench.jpg)) |
| 25 | Quest 19/22 `m2_07_into_the_cellar` through the quest UI | ok | done in 20 s ([31](31-aria-m2-07-into-the-cellar.jpg)) |
| 26 | Quest 20/22 `m2_08_heart_of_the_cellar` through the quest UI | ok | done in 46 s ([32](32-aria-m2-08-heart-of-the-cellar.jpg)) |
| 27 | Quest 21/22 `m2_09_the_mending` through the quest UI | ok | done in 10 s ([33](33-aria-m2-09-the-mending.jpg)) |
| 28 | Quest 22/22 `m2_10_ask_your_master` through the quest UI | ok | done in 2 s ([34](34-aria-m2-10-ask-your-master.jpg)) |
| 29 | Journal, skill tree and character sheet: one button each, a point spent by clicks | ok | skill points 23 to 22; one stat point spent ([35](35-aria-journal.jpg) [36](36-aria-skills.jpg) [37](37-aria-character.jpg)) |
| 30 | The save lands: the database holds the whole chapter as done | ok | 22 chapter quests saved as done, after 0 s |
| 31 | Chapter 2 land: the debug zone op puts the hero in larkmeadow | ok | zone ow:0:-1 ([38](38-aria-larkmeadow.jpg)) |

## Screenshots

![01-aria-arrival.jpg](01-aria-arrival.jpg)

![02-aria-moved.jpg](02-aria-moved.jpg)

![03-aria-bram.jpg](03-aria-bram.jpg)

![04-aria-choice.jpg](04-aria-choice.jpg)

![05-aria-target.jpg](05-aria-target.jpg)

![06-aria-dead.jpg](06-aria-dead.jpg)

![08-aria-m1-01-wet-ink.jpg](08-aria-m1-01-wet-ink.jpg)

![11-aria-m1-02-swept-step.jpg](11-aria-m1-02-swept-step.jpg)

![12-aria-m1-03-pells-page.jpg](12-aria-m1-03-pells-page.jpg)

![13-aria-m1-04-first-line-warden.jpg](13-aria-m1-04-first-line-warden.jpg)

![14-aria-m1-05-the-board.jpg](14-aria-m1-05-the-board.jpg)

![15-aria-m1-06-odettes-tonics.jpg](15-aria-m1-06-odettes-tonics.jpg)

![16-aria-m1-07-linnets-critique.jpg](16-aria-m1-07-linnets-critique.jpg)

![17-aria-m1-08-the-stone.jpg](17-aria-m1-08-the-stone.jpg)

![18-aria-m1-09-lines-in-the-plaza.jpg](18-aria-m1-09-lines-in-the-plaza.jpg)

![19-aria-m1-10-the-cellar.jpg](19-aria-m1-10-the-cellar.jpg)

![20-aria-m2-01-blots.jpg](20-aria-m2-01-blots.jpg)

![22-aria-m2-02-the-herald.jpg](22-aria-m2-02-the-herald.jpg)

![23-aria-m2-03-through-the-keyhole.jpg](23-aria-m2-03-through-the-keyhole.jpg)

![24-aria-m2-04-what-the-inkbound-are.jpg](24-aria-m2-04-what-the-inkbound-are.jpg)

![26-aria-m2-05-heat-writing.jpg](26-aria-m2-05-heat-writing.jpg)

![28-aria-m2-06-gall-night-watch.jpg](28-aria-m2-06-gall-night-watch.jpg)

![29-aria-m2-06-plumb-tracing.jpg](29-aria-m2-06-plumb-tracing.jpg)

![30-aria-m2-06-whiting-bench.jpg](30-aria-m2-06-whiting-bench.jpg)

![31-aria-m2-07-into-the-cellar.jpg](31-aria-m2-07-into-the-cellar.jpg)

![32-aria-m2-08-heart-of-the-cellar.jpg](32-aria-m2-08-heart-of-the-cellar.jpg)

![33-aria-m2-09-the-mending.jpg](33-aria-m2-09-the-mending.jpg)

![34-aria-m2-10-ask-your-master.jpg](34-aria-m2-10-ask-your-master.jpg)

![35-aria-journal.jpg](35-aria-journal.jpg)

![36-aria-skills.jpg](36-aria-skills.jpg)

![37-aria-character.jpg](37-aria-character.jpg)

![38-aria-larkmeadow.jpg](38-aria-larkmeadow.jpg)


Ports: web 55919, api 55916, game 55917.

